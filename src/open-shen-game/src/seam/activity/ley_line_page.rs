//! What the client's pages inside a running fight ask for.
//!
//! The key's page starts a battlefield or rearranges the teams, the exit dialog retries the
//! battlefield or gives the fight up.

use open_shen_ecs::prelude::*;
use open_shen_feature_activity::ActivityDungeon;
use open_shen_feature_activity::activities::ley_line::{check_fight_teams, team_avatars};
use open_shen_proto::game::{
    LeyLineChallengeChangeTeamReq, LeyLineChallengeChangeTeamRsp, LeyLineChallengeQuitBattleReq,
    LeyLineChallengeRestartBattleReq, LeyLineChallengeStartRoundReq,
};
use open_shen_types::{AvatarId, Retcode};
use open_shen_world_dungeon::{QuitReason, RestartReason, quit, restart};
use tracing::debug;

use super::ley_line::{
    battlefields, cur_round, fight_scene, is_fighting, is_opening, is_preparing, leave_battlefield,
    mark_teams_changed, retry_battlefield, send_context, start_prepared,
};

pub(in crate::seam) fn register(r: &mut Registrar) {
    r.on_notify(on_give_up);
    r.on_notify(on_restart);
    r.on_notify(on_start_round);
    r.on_request(change_team);
}

fn on_give_up(world: &mut World, ctx: &HandlerCtx, _: LeyLineChallengeQuitBattleReq) {
    let Some(scene) = fight_scene(world, ctx.player) else {
        return;
    };

    debug!("{} gives the ley line fight up", ctx.uid);
    leave_battlefield(world, scene);
    if let Err(error) = quit(world, ctx.player, QuitReason::Client) {
        debug!("{} stays in the ley line fight: {error}", ctx.uid);
    }
}

/// The exit dialog's reset, or the settle page's try again.
fn on_restart(world: &mut World, ctx: &HandlerCtx, _: LeyLineChallengeRestartBattleReq) {
    let Some(scene) = fight_scene(world, ctx.player) else {
        return;
    };

    if is_fighting(world, scene) {
        retry_battlefield(world, scene);
    } else if is_preparing(world, scene) || is_opening(world, scene) {
        debug!("{} has no ley line battle to restart", ctx.uid);
    } else if let Err(error) = restart(world, ctx.player, RestartReason::Reenter) {
        debug!("{} cannot restart the ley line fight: {error}", ctx.uid);
    }
}

/// The key page's start, with the battlefield's team when the page changed it.
fn on_start_round(world: &mut World, ctx: &HandlerCtx, req: LeyLineChallengeStartRoundReq) {
    let Some(scene) = fight_scene(world, ctx.player) else {
        return;
    };
    if !is_preparing(world, scene) {
        debug!("{} starts no prepared ley line battlefield", ctx.uid);
        return;
    }

    let team = req.team.as_ref().map(team_avatars).unwrap_or_default();
    let set = set_teams(world, ctx, scene, req.round.max(1), vec![team]);
    let retcode = set.err().unwrap_or(Retcode::SUCC);

    // The start's own reply has no name yet; the client closes the key's page on this one.
    let close = LeyLineChallengeChangeTeamRsp {
        retcode: retcode.0,
        ..LeyLineChallengeChangeTeamRsp::default()
    };
    send(world, Recipient::Player(ctx.uid), close);
    if retcode == Retcode::SUCC {
        start_prepared(world, scene);
    } else {
        debug!("{} keeps its ley line teams: {retcode:?}", ctx.uid);
    }
}

/// Puts the page's teams on the battlefields and leaves the current one prepared.
///
/// A full list replaces every team, a shorter one the teams from the current battlefield on.
fn change_team(
    world: &mut World,
    ctx: &HandlerCtx,
    req: LeyLineChallengeChangeTeamReq,
) -> LeyLineChallengeChangeTeamRsp {
    let retcode = match change_teams(world, ctx, &req) {
        Ok(()) => Retcode::SUCC,
        Err(retcode) => {
            debug!("{} keeps its ley line teams: {retcode:?}", ctx.uid);
            retcode
        }
    };

    LeyLineChallengeChangeTeamRsp {
        retcode: retcode.0,
        ..LeyLineChallengeChangeTeamRsp::default()
    }
}

fn change_teams(
    world: &mut World,
    ctx: &HandlerCtx,
    req: &LeyLineChallengeChangeTeamReq,
) -> Result<(), Retcode> {
    let scene = fight_scene(world, ctx.player).ok_or(Retcode::FAIL)?;
    if !is_preparing(world, scene) {
        return Err(Retcode::FAIL);
    }

    let teams: Vec<Vec<AvatarId>> = req.team_list.iter().map(team_avatars).collect();
    let first = if teams.len() >= battlefields(world, scene) {
        1
    } else {
        cur_round(world, scene)
    };
    set_teams(world, ctx, scene, first, teams)?;
    send_context(world, scene, ctx.uid);

    Ok(())
}

/// Puts the teams on the fight's battlefields from `first` on; an empty one keeps what is there.
fn set_teams(
    world: &mut World,
    ctx: &HandlerCtx,
    scene: Entity,
    first: u32,
    new: Vec<Vec<AvatarId>>,
) -> Result<(), Retcode> {
    let context = world.get::<ActivityDungeon>(scene).cloned();
    let Some(ActivityDungeon::LeyLine(mut fight)) = context else {
        return Err(Retcode::FAIL);
    };
    if new.iter().all(Vec::is_empty) {
        return Ok(());
    }

    let slots = battlefields(world, scene).max(fight.teams.len());
    fight.teams.resize(slots, Vec::new());
    let skip = usize::try_from(first - 1).unwrap_or(usize::MAX);
    for (held, team) in fight.teams.iter_mut().skip(skip).zip(new) {
        if !team.is_empty() {
            *held = team;
        }
    }
    check_fight_teams(world, ctx.player, &fight, &fight.teams)?;

    debug!("{} sets its ley line teams: {:?}", ctx.uid, fight.teams);
    world
        .entity_mut(scene)
        .insert(ActivityDungeon::LeyLine(fight));
    mark_teams_changed(world, scene);

    Ok(())
}
