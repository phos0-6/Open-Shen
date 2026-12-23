//! What the client's pages inside a running fight ask for.
//!
//! The key's page starts or rearranges a battlefield, the exit dialog retries it or gives the fight
//! up. Which reply is a start's is not known. Of the four that could be, A and B together leave the
//! key's page open and its team slots empty, and all four close it, so a start sends C and D.

use open_shen_ecs::prelude::*;
use open_shen_feature_activity::ActivityDungeon;
use open_shen_feature_activity::activities::ley_line::{check_fight_teams, team_avatars};
use open_shen_proto::game::{
    LeyLineChallengeGiveUpReq, LeyLineChallengeRoundTeamReq, LeyLineChallengeStageReqA,
    LeyLineChallengeStageReqB, LeyLineChallengeStageReqC, LeyLineChallengeStageRspC,
    LeyLineChallengeStageRspD, LeyLineChallengeTeamOrderReq,
};
use open_shen_types::AvatarId;
use open_shen_world_dungeon::{QuitReason, RestartReason, quit, restart};
use tracing::debug;

use super::ley_line::{
    battlefields, cur_round, fight_scene, is_fighting, is_opening, is_preparing, leave_battlefield,
    mark_teams_changed, retry_battlefield, start_prepared,
};

pub(in crate::seam) fn register(r: &mut Registrar) {
    r.on_notify(on_give_up);
    r.on_notify(|world, ctx, _: LeyLineChallengeStageReqA| on_stage(world, ctx, "a"));
    r.on_notify(|world, ctx, _: LeyLineChallengeStageReqB| on_stage(world, ctx, "b"));
    r.on_notify(|world, ctx, _: LeyLineChallengeStageReqC| on_stage(world, ctx, "c"));
    r.on_notify(on_round_team);
    r.on_notify(on_team_order);
}

fn on_give_up(world: &mut World, ctx: &HandlerCtx, _: LeyLineChallengeGiveUpReq) {
    let Some(scene) = fight_scene(world, ctx.player) else {
        return;
    };

    debug!("{} gives the ley line fight up", ctx.uid);
    leave_battlefield(world, scene);
    if let Err(error) = quit(world, ctx.player, QuitReason::Client) {
        debug!("{} stays in the ley line fight: {error}", ctx.uid);
    }
}

/// One of the three requests that carry only the popular characters.
///
/// Which of them starts and which retries is not known, so the fight's state tells: a prepared
/// battlefield starts, a fought one is prepared again, a settled fight restarts.
fn on_stage(world: &mut World, ctx: &HandlerCtx, request: &str) {
    let Some(scene) = fight_scene(world, ctx.player) else {
        return;
    };

    debug!("{} sends the ley line stage request {request}", ctx.uid);
    if is_preparing(world, scene) {
        reply_start(world, ctx);
        start_prepared(world, scene);
    } else if is_fighting(world, scene) {
        retry_battlefield(world, scene);
    } else if is_opening(world, scene) {
        debug!("{} waits for its ley line boss", ctx.uid);
    } else if let Err(error) = restart(world, ctx.player, RestartReason::Reenter) {
        debug!("{} cannot restart the ley line fight: {error}", ctx.uid);
    }
}

fn on_round_team(world: &mut World, ctx: &HandlerCtx, req: LeyLineChallengeRoundTeamReq) {
    let team = req.team.as_ref().map(team_avatars).unwrap_or_default();
    let first = req.round.max(1);
    set_teams(world, ctx, first, vec![team]);
}

/// A full list replaces every team, a shorter one the teams from the current battlefield on.
fn on_team_order(world: &mut World, ctx: &HandlerCtx, req: LeyLineChallengeTeamOrderReq) {
    let teams: Vec<Vec<AvatarId>> = req.team_list.iter().map(team_avatars).collect();
    let Some(scene) = fight_scene(world, ctx.player) else {
        return;
    };

    let first = if teams.len() >= battlefields(world, scene) {
        1
    } else {
        cur_round(world, scene)
    };
    set_teams(world, ctx, first, teams);
}

/// Puts the teams on the prepared fight's battlefields from `first` on, then starts the next one.
fn set_teams(world: &mut World, ctx: &HandlerCtx, first: u32, new: Vec<Vec<AvatarId>>) {
    let Some(scene) = fight_scene(world, ctx.player) else {
        return;
    };
    if !is_preparing(world, scene) {
        debug!("{} changes ley line teams outside a preparation", ctx.uid);
        return;
    }

    let context = world.get::<ActivityDungeon>(scene).cloned();
    let Some(ActivityDungeon::LeyLine(mut fight)) = context else {
        return;
    };

    let slots = battlefields(world, scene).max(fight.teams.len());
    fight.teams.resize(slots, Vec::new());
    let skip = usize::try_from(first - 1).unwrap_or(usize::MAX);
    for (held, team) in fight.teams.iter_mut().skip(skip).zip(new) {
        if !team.is_empty() {
            *held = team;
        }
    }

    if let Err(retcode) = check_fight_teams(world, ctx.player, &fight, &fight.teams) {
        debug!("{} keeps its ley line teams: {retcode:?}", ctx.uid);
        return;
    }

    debug!("{} sets its ley line teams: {:?}", ctx.uid, fight.teams);
    world
        .entity_mut(scene)
        .insert(ActivityDungeon::LeyLine(fight));
    mark_teams_changed(world, scene);
    reply_start(world, ctx);
    start_prepared(world, scene);
}

fn reply_start(world: &mut World, ctx: &HandlerCtx) {
    let to = || Recipient::Players(vec![ctx.uid]);
    send(world, to(), LeyLineChallengeStageRspC::default());
    send(world, to(), LeyLineChallengeStageRspD::default());
}
