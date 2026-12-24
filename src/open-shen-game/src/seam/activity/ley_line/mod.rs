//! The ley line challenge: team confirm into its dungeon, reliquary claims and settled fights.

mod context;

use std::collections::HashMap;
use std::time::Duration;

use open_shen_ecs::prelude::*;
use open_shen_feature_activity::ActivityDungeon;
use open_shen_feature_activity::activities::ley_line::{
    LeyLineBoss, LeyLineFight, claim_paid, end_reliquary_claim, fight_battlefields, fight_lost,
    fight_won_by_round, reliquary_claim, roll_reliquary_items, start_ley_line,
};
use open_shen_lua::MonsterScript;
use open_shen_player_core::avatar::{self, AvatarCore};
use open_shen_player_core::item::{ActionReason, check_loose, flush_item_notifies, grant};
use open_shen_player_core::team::specified::{set_entry_team, set_scene_team};
use open_shen_proto::game::{
    ActionReasonType, DungeonTeamBuilderAvatarInfo, DungeonTeamBuilderTeamInfo, GadgetBornType,
    ItemParam, LeyLineChallengeConfirmTeamReq, LeyLineChallengeConfirmTeamRsp,
    LeyLineChallengeContextNotify, LeyLineChallengePlayerInfo, LeyLineChallengeStage,
    LeyLineChallengeTakeReliquaryRewardReq, LeyLineChallengeTakeReliquaryRewardRsp,
    LeyLineChallengeTeamInfo, LeyLineChallengeTeamRecord, MonsterBornType, ResinCostType,
    SocialShowAvatarInfo, VisionType,
};
use open_shen_types::{
    AvatarId, DropId, DungeonId, EntityId, GadgetId, GroupId, Guid, ItemCount, ItemLimitType,
    LifeState, PointId, Retcode, SceneId, Uid, Vec3,
};
use open_shen_world_combat::{HpReason, Life, ReviveHp, revive, set_hp_ratio};
use open_shen_world_dungeon::def::StatueDef;
use open_shen_world_dungeon::{
    DungeonDef, DungeonOutcome, DungeonPhase, DungeonScene, DungeonSettled, DungeonStarted,
    FailReason, dungeon_of, settle as settle_dungeon,
};
use open_shen_world_gadget::interact::worktop::WorktopSelected;
use open_shen_world_gadget::interact::{InteractReward, ItemLimit};
use open_shen_world_gadget::loot::reward::{CONDENSED_ROLLS, ClaimCost, stand_in_cost};
use open_shen_world_gadget::monster::{MonsterSpawn, spawn_monster};
use open_shen_world_gadget::{GadgetSpawn, Interactable, MonsterDied, set_options, spawn_gadget};
use open_shen_world_group::challenge::ChallengeStarted;
use open_shen_world_group::group::{FromGroup, GroupIndex, MemberKind};
use open_shen_world_scene::entity::{VisionContext, despawn_entities};
use open_shen_world_scene::events::SceneInitFinished;
use open_shen_world_scene::ids::InScene;
use open_shen_world_scene::info::InfoHooks;
use open_shen_world_scene::scene::{SceneLayouts, SceneStamp, scene_entity};
use open_shen_world_scene::team::resend_scene_team;
use tracing::{debug, warn};

use super::ley_line_challenge::{self as challenge, Shown};
use crate::seam::dungeon::enter_activity_dungeon;
use crate::seam::interact::{check_claim_cost, pay_claim, reward_items};

const CLAIM_REASON: ActionReasonType = ActionReasonType::LEY_LINE_CHALLENGE;
/// The domain statue's limit type.
///
/// The claim's own is not known.
const CLAIM_ITEM_LIMIT: ItemLimitType = ItemLimitType::NORMAL_DUNGEON;

pub(in crate::seam) fn register(r: &mut Registrar) {
    r.init_world(|world, _| {
        world.init_resource::<DespawnedFights>();
        world.init_resource::<FightBosses>();
        // Ahead of world-dungeon's hook, whose settle event arrives once the scene is gone.
        let mut hooks = world.resource_mut::<InfoHooks>();
        hooks.despawning.insert(0, keep_despawned_fight);
        hooks.player_leaving.push(end_reliquary_claim);
        // After player-core's `specified::enter_scene`, which drops the scene team.
        hooks.joining.push(on_joining);
    });

    r.on_request(confirm_team);
    r.on_request(take_reliquary_reward);
    r.on_event(on_challenge_started);
    r.on_event(on_dungeon_started);
    r.on_event(on_prepare_selected);
    r.on_event(on_boss_died);
    r.on_event(on_scene_init_finished);
    r.on_event(on_dungeon_settled);
    r.on_event(context::on_arrived);
}

/// How far ahead of the scene's born point a boss spawns, in metres.
const BOSS_AHEAD_M: f32 = 12.0;

/// How far ahead of the scene's born point the preparation's worktop stands, in metres.
const PREPARE_AHEAD_M: f32 = 5.0;

/// The worktop that starts a battlefield.
///
/// The common one, for a client whose key page does not start it.
const PREPARE_GADGET: GadgetId = GadgetId(70_360_001);

/// The mode's own key by its config name, stood beside the worktop.
const PREPARE_KEY: &str = "SceneObj_Level_Nt_Property_Ani_Prop_LeyLineChallengeKey_01";

/// A battlefield's time limit in seconds, as the official 7.3 client counts it.
pub(super) const TIME_LIMIT_S: u32 = 600;

/// The worktop option that starts a challenge.
const START_OPTION: u32 = 7;

/// Each running fight's battlefields, by scene, until the fight settles or the attempt restarts.
///
/// The scene id finds a death, which may arrive after the monster's entity is gone.
#[derive(Resource, Default)]
struct FightBosses(HashMap<Entity, FightProgress>);

#[derive(Default)]
struct FightProgress {
    /// The worktop while a battlefield is being prepared.
    prepare: Option<Entity>,
    /// The mode's key standing with the worktop.
    key: Option<Entity>,
    alive: Option<(Entity, EntityId)>,
    /// The battlefield started and its boss is not here yet.
    is_opening: bool,
    /// The living boss's row, for a retry.
    fighting: Option<LeyLineBoss>,
    /// The key's page changed the prepared battlefield's team.
    teams_changed: bool,
    ahead: Vec<LeyLineBoss>,
    /// The scene clock when the living boss spawned.
    round_started_ms: u64,
    /// Each cleared battlefield's time, from its boss's spawn to its death.
    round_times_s: Vec<u32>,
}

impl FightProgress {
    /// The fight's battlefields, cleared ones included.
    fn battlefields(&self) -> usize {
        self.round_times_s.len() + usize::from(self.alive.is_some()) + self.ahead.len()
    }

    fn is_battle(&self) -> bool {
        self.is_opening || self.alive.is_some()
    }

    /// The battlefield being prepared or fought, 1 for the first.
    fn round(&self) -> u32 {
        u32::try_from(self.round_times_s.len())
            .unwrap_or(u32::MAX)
            .saturating_add(1)
    }
}

/// The scene clock at the first challenge start of the instance's current attempt.
#[derive(Component, Clone, Copy, Debug)]
struct FightStartedMs(u64);

/// Fights of scenes that despawned mid-run, a teleport or logout out, kept for their settle.
#[derive(Resource, Default)]
struct DespawnedFights(HashMap<Entity, LeyLineFight>);

/// Confirms the team into the dungeon at point 0, so leaving returns where the player stood.
fn confirm_team(
    world: &mut World,
    ctx: &HandlerCtx,
    req: LeyLineChallengeConfirmTeamReq,
) -> LeyLineChallengeConfirmTeamRsp {
    let start =
        refuse_from_here(world, ctx.player).and_then(|()| start_ley_line(world, ctx.player, &req));
    let entered =
        start.and_then(|start| enter_activity_dungeon(world, ctx.player, start, PointId(0)));
    let retcode = match entered {
        Ok(_) => {
            end_reliquary_claim(world, ctx.player);
            Retcode::SUCC
        }
        Err(retcode) => {
            debug!(
                "{} cannot start the ley line challenge: {retcode:?}",
                ctx.uid
            );
            retcode
        }
    };

    LeyLineChallengeConfirmTeamRsp {
        retcode: retcode.0,
        ..LeyLineChallengeConfirmTeamRsp::default()
    }
}

/// Claims the picked domain's artifacts.
///
/// Rolls the domain's drop row, else its statue's drop, priced as that statue.
fn take_reliquary_reward(
    world: &mut World,
    ctx: &HandlerCtx,
    req: LeyLineChallengeTakeReliquaryRewardReq,
) -> LeyLineChallengeTakeReliquaryRewardRsp {
    let items = match claim_reliquary(world, ctx.player, req.resin_cost_type) {
        Ok(items) => items,
        Err(retcode) => {
            debug!(
                "{} cannot claim the ley line artifacts: {retcode:?}",
                ctx.uid
            );
            return LeyLineChallengeTakeReliquaryRewardRsp {
                retcode: retcode.0,
                ..LeyLineChallengeTakeReliquaryRewardRsp::default()
            };
        }
    };
    let item_param = |line: &ItemCount| ItemParam {
        item_id: line.item.0,
        count: line.count,
        ..ItemParam::default()
    };

    LeyLineChallengeTakeReliquaryRewardRsp {
        item_list: items.iter().map(item_param).collect(),
        ..LeyLineChallengeTakeReliquaryRewardRsp::default()
    }
}

/// Checks the cost, rolls the items, checks the bag, then pays and grants.
fn claim_reliquary(
    world: &mut World,
    player: Entity,
    cost_type: ResinCostType,
) -> Result<Vec<ItemCount>, Retcode> {
    let claim = reliquary_claim(world, player, cost_type)?;
    let statue = domain_statue(world, claim.dungeon_id)?;
    let cost = claim_cost(world, statue, cost_type)?;
    let payment =
        check_claim_cost(world, player, cost, CLAIM_REASON).map_err(|code| Retcode(code.0))?;

    let items = match &claim.drops {
        Some(drops) => {
            let mut rng = world.resource_mut::<WorldRng>();
            roll_reliquary_items(drops, |bound| rng.below(bound))
        }
        None => roll_statue_drop(world, player, statue.drop, cost_type)?,
    };

    if items.is_empty() {
        return Err(Retcode::FAIL);
    }

    let reason = ActionReason::limited(CLAIM_REASON, CLAIM_ITEM_LIMIT);
    check_loose(world, player, &items, reason).map_err(|code| Retcode(code.0))?;

    pay_claim(world, player, payment);
    grant(world, player, &items, reason);
    flush_item_notifies(world, player);
    claim_paid(world, player, statue.cost_count * claim_rolls(cost_type));

    Ok(items)
}

/// The domain's statue cost in original resin, or the stand-in its cost type replaces it with.
fn claim_cost(
    world: &World,
    statue: StatueDef,
    cost_type: ResinCostType,
) -> Result<ClaimCost, Retcode> {
    let original = ItemCount { item: statue.cost_item, count: statue.cost_count };
    if cost_type == ResinCostType::NORMAL {
        return Ok(ClaimCost::Items(original));
    }

    match stand_in_cost(world, cost_type, Some(original)) {
        Some(cost) => cost.map_err(|code| Retcode(code.0)),
        None => Err(Retcode::LEY_LINE_CHALLENGE_PARAM_ERROR),
    }
}

/// Without a pack row: the domain statue's own roll, once, or `CONDENSED_ROLLS` for a stand-in.
fn roll_statue_drop(
    world: &mut World,
    player: Entity,
    drop: DropId,
    cost_type: ResinCostType,
) -> Result<Vec<ItemCount>, Retcode> {
    let roll = InteractReward::Drop {
        drop,
        count: claim_rolls(cost_type),
        owner_items: ItemLimit::None,
    };
    reward_items(world, player, &roll).map_err(|code| Retcode(code.0))
}

/// A stand-in pays `CONDENSED_ROLLS` claims, so it counts that many claims' resin too.
fn claim_rolls(cost_type: ResinCostType) -> u32 {
    if cost_type == ResinCostType::NORMAL {
        1
    } else {
        CONDENSED_ROLLS
    }
}

fn domain_statue(world: &World, dungeon_id: DungeonId) -> Result<StatueDef, Retcode> {
    let def = DungeonDef::resolve(world.resource::<GameData>(), dungeon_id).ok();
    def.and_then(|def| def.statue)
        .ok_or(Retcode::NOT_FOUND_CONFIG)
}

/// The mode's own refusals for a confirm from inside its fight or from a co-op world.
fn refuse_from_here(world: &World, player: Entity) -> Result<(), Retcode> {
    let scene = dungeon_of(world, player);
    let context = scene.and_then(|scene| world.get::<ActivityDungeon>(scene));
    if matches!(context, Some(ActivityDungeon::LeyLine(_))) {
        return Err(Retcode::IN_LEY_LINE_CHALLENGE);
    }

    if world.resource::<PlayerIndex>().len() > 1 {
        return Err(Retcode::LEY_LINE_CHALLENGE_MULTI_PLAYER_SINGLE_ENTER);
    }

    Ok(())
}

/// Sets up the fight's first battlefield, at the creation and on each restart.
///
/// The pack's fight scenes hold no monsters, so the server places the recorded bosses itself.
fn on_dungeon_started(world: &mut World, event: &DungeonStarted) {
    let context = world.get::<ActivityDungeon>(event.scene);
    let Some(ActivityDungeon::LeyLine(fight)) = context.cloned() else {
        return;
    };

    let stale = world.resource_mut::<FightBosses>().0.remove(&event.scene);
    if let Some(stale) = stale {
        clear_stage(world, event.scene, &stale);
    }

    let tables = &world.resource::<GameData>().0.activity().ley_line;
    let mut ahead = fight_battlefields(tables, fight.schedule_id, fight.difficulty);
    if ahead.is_empty() {
        warn!(
            "ley line fight {} at difficulty {} has no recorded boss, none spawned",
            fight.schedule_id, fight.difficulty
        );
        return;
    }

    debug!(
        "ley line fight {} difficulty {} has {} battlefields",
        fight.schedule_id,
        fight.difficulty,
        ahead.len()
    );
    ahead.reverse();
    let progress = FightProgress { ahead, ..FightProgress::default() };
    world
        .resource_mut::<FightBosses>()
        .0
        .insert(event.scene, progress);

    field_round_team(world, event.scene);
    prepare_battlefield(world, event.scene);
}

/// Takes a fight's worktop, key, living boss and gallery away.
fn clear_stage(world: &mut World, scene: Entity, progress: &FightProgress) {
    let boss = progress.alive.map(|(boss, _)| boss);
    let standing: Vec<Entity> = progress
        .prepare
        .into_iter()
        .chain(progress.key)
        .chain(boss)
        .filter(|entity| world.get::<InScene>(*entity).is_some())
        .collect();
    if !standing.is_empty() {
        let miss = VisionContext { kind: VisionType::MISS, param: 0 };
        despawn_entities(world, &standing, miss);
    }

    if boss.is_some() {
        finish_challenge(world, scene, false);
    }
    stop_galleries(world, scene, false);
}

/// Puts the worktop that starts the next battlefield, or starts it when none can stand.
fn prepare_battlefield(world: &mut World, scene: Entity) {
    match spawn_worktop(world, scene) {
        Ok(worktop) => {
            let key = spawn_key(world, scene);
            if let Some(progress) = world.resource_mut::<FightBosses>().0.get_mut(&scene) {
                progress.prepare = Some(worktop);
                progress.key = key;
            }
        }
        Err(error) => {
            warn!("ley line worktop not spawned, the battlefield starts at once: {error}");
            start_battlefield(world, scene);
        }
    }
}

/// The mode's key at the worktop's place; none in a pack without it.
fn spawn_key(world: &mut World, scene: Entity) -> Option<Entity> {
    let data = world.resource::<GameData>().0.clone();
    let mut gadgets = data.gadget().gadgets.iter();
    let key = gadgets.find(|row| row.json_name == PREPARE_KEY)?.id;

    match spawn_prepare_gadget(world, scene, key) {
        Ok(key) => Some(key),
        Err(error) => {
            debug!("ley line key {key:?} not spawned: {error}");
            None
        }
    }
}

fn spawn_prepare_gadget(
    world: &mut World,
    scene: Entity,
    gadget_id: GadgetId,
) -> Result<Entity, String> {
    let (pos, rot) = point_ahead(world, scene, PREPARE_AHEAD_M).ok_or("no scene layout")?;
    let spawn = GadgetSpawn {
        entity: None,
        scene,
        gadget_id,
        pos,
        rot,
        born: GadgetBornType::NONE,
        state: 0,
        interact: Interactable::Enabled,
        owner: None,
        script: None,
        level: 1,
    };

    spawn_gadget(world, spawn).map_err(|error| error.to_string())
}

fn spawn_worktop(world: &mut World, scene: Entity) -> Result<Entity, String> {
    let worktop = spawn_prepare_gadget(world, scene, PREPARE_GADGET)?;
    if let Err(error) = set_options(world, worktop, &[START_OPTION]) {
        let miss = VisionContext { kind: VisionType::MISS, param: 0 };
        despawn_entities(world, &[worktop], miss);
        return Err(error.to_string());
    }

    Ok(worktop)
}

/// The worktop's option starts the battlefield it prepares.
fn on_prepare_selected(world: &mut World, event: &WorktopSelected) {
    if event.gadget_id != PREPARE_GADGET || event.option != START_OPTION {
        return;
    }

    let player = world.resource::<PlayerIndex>().get(event.uid);
    let Some(scene) = player.and_then(|player| dungeon_of(world, player)) else {
        return;
    };

    start_prepared(world, scene);
}

/// Starts the prepared battlefield; nothing when none is.
pub(super) fn start_prepared(world: &mut World, scene: Entity) {
    let worktop = world
        .resource_mut::<FightBosses>()
        .0
        .get_mut(&scene)
        .and_then(|progress| Some((progress.prepare.take()?, progress.key.take())));
    let Some((worktop, key)) = worktop else {
        return;
    };

    let standing: Vec<Entity> = [worktop].into_iter().chain(key).collect();
    let miss = VisionContext { kind: VisionType::MISS, param: 0 };
    despawn_entities(world, &standing, miss);
    start_battlefield(world, scene);
}

/// Ends an unwon battlefield, its boss ahead again; false when none runs.
///
/// The context leaves `BATTLE`, which the client keeps outside the fight too.
pub(super) fn leave_battlefield(world: &mut World, scene: Entity) -> bool {
    let mut fights = world.resource_mut::<FightBosses>();
    let Some(progress) = fights.0.get_mut(&scene) else {
        return false;
    };
    if !progress.is_battle() {
        return false;
    }

    progress.is_opening = false;
    let boss = progress.alive.take();
    let fought = progress.fighting.take();
    progress.ahead.extend(fought);
    if let Some((boss, _)) = boss {
        let miss = VisionContext { kind: VisionType::MISS, param: 0 };
        despawn_entities(world, &[boss], miss);
        finish_challenge(world, scene, false);
    }
    stop_galleries(world, scene, false);
    send_context_to_all(world, scene);

    true
}

/// The boss fought now leaves and its battlefield is prepared again.
pub(super) fn retry_battlefield(world: &mut World, scene: Entity) {
    if !leave_battlefield(world, scene) {
        return;
    }

    debug!("ley line battlefield is prepared again");
    refill_teams(world, scene);
    prepare_battlefield(world, scene);
    send_context_to_all(world, scene);
}

/// Every fielded avatar back alive at full HP, as each official battlefield starts.
fn refill_teams(world: &mut World, scene: Entity) {
    let players: Vec<Entity> = players_of(world, scene)
        .into_iter()
        .filter_map(|uid| world.resource::<PlayerIndex>().get(uid))
        .collect();

    for player in players {
        let team = world.get::<ActiveTeam>(player);
        let avatars = team.map(|team| team.avatars.clone()).unwrap_or_default();
        for avatar in avatars {
            let life = world.get::<Life>(avatar).map(|life| life.state);
            if life == Some(LifeState::Alive) {
                set_hp_ratio(world, avatar, 1.0);
            } else if let Err(error) =
                revive(world, avatar, ReviveHp::Ratio(1.0), HpReason::AddRevive)
            {
                debug!("ley line avatar {avatar:?} stays down: {error}");
            }
        }
    }
}

/// Fields the battlefield's team, then opens it: its gallery's start brings the boss.
///
/// The first battlefield's team is fielded on entering the scene. The context comes first: the
/// client is in `BATTLE` before the gallery and the boss reach it.
fn start_battlefield(world: &mut World, scene: Entity) {
    let mut fights = world.resource_mut::<FightBosses>();
    let is_new_team = fights.0.get_mut(&scene).is_some_and(|progress| {
        std::mem::take(&mut progress.teams_changed) || progress.round() > 1
    });
    let fielded = fielded_avatars(world, scene);
    if is_new_team {
        field_round_team(world, scene);
    }
    // The key's page closes on a team update, which an unchanged team does not send.
    if fielded_avatars(world, scene) == fielded {
        resend_scene_team(world);
    }
    refill_teams(world, scene);

    if let Some(progress) = world.resource_mut::<FightBosses>().0.get_mut(&scene) {
        progress.is_opening = true;
    }
    send_context_to_all(world, scene);
    if !start_battle_gallery(world, scene) {
        begin_fight(world, scene);
    }
}

fn fielded_avatars(world: &World, scene: Entity) -> Vec<Entity> {
    let index = world.resource::<PlayerIndex>();
    let players = players_of(world, scene)
        .into_iter()
        .filter_map(|uid| index.get(uid));
    players
        .filter_map(|player| world.get::<ActiveTeam>(player))
        .flat_map(|team| team.avatars.clone())
        .collect()
}

/// Brings an opened battlefield's boss, its challenge and its clock.
pub(super) fn begin_fight(world: &mut World, scene: Entity) {
    let mut fights = world.resource_mut::<FightBosses>();
    let opened = fights
        .0
        .get_mut(&scene)
        .is_some_and(|progress| std::mem::take(&mut progress.is_opening));
    if !opened {
        return;
    }

    if !spawn_next_boss(world, scene) {
        settle_dungeon(world, scene, DungeonOutcome::Fail(FailReason::Script));
        return;
    }

    let uids = players_of(world, scene);
    begin_challenge(world, scene, &uids);
    send_context_to_all(world, scene);
}

/// Shows the running battlefield's challenge to `uids`.
fn begin_challenge(world: &mut World, scene: Entity, uids: &[Uid]) {
    let fights = world.resource::<FightBosses>();
    let progress = fights.0.get(&scene);
    let Some(progress) = progress.filter(|progress| progress.alive.is_some()) else {
        return;
    };

    let start_s = u32::try_from(progress.round_started_ms / 1000).unwrap_or(u32::MAX);
    let shown = Shown { start_s, limit_s: TIME_LIMIT_S };
    let groups = world.resource::<GroupIndex>().of_scene(scene);
    let group_id = groups.first().map_or(GroupId(0), |(group_id, _)| *group_id);
    challenge::begin(world, uids, group_id, shown);
}

/// Takes the battlefield's challenge off the screens.
fn finish_challenge(world: &mut World, scene: Entity, is_success: bool) {
    let started_ms = world
        .resource::<FightBosses>()
        .0
        .get(&scene)
        .map(|progress| progress.round_started_ms);
    let now_ms = scene_ms(world, scene);
    let elapsed_s = now_ms.saturating_sub(started_ms.unwrap_or(now_ms)) / 1000;
    let uids = players_of(world, scene);
    let time_cost_s = u32::try_from(elapsed_s).unwrap_or(u32::MAX);
    challenge::finish(world, &uids, is_success, time_cost_s);
}

fn players_of(world: &World, scene: Entity) -> Vec<Uid> {
    world
        .get::<DungeonScene>(scene)
        .map(|instance| instance.players.clone())
        .unwrap_or_default()
}

/// Spawns the battlefield's boss; false when none is left or it could not spawn.
fn spawn_next_boss(world: &mut World, scene: Entity) -> bool {
    let next = world
        .resource_mut::<FightBosses>()
        .0
        .get_mut(&scene)
        .and_then(|progress| progress.ahead.pop());
    let Some(boss) = next else {
        return false;
    };

    let Some((pos, rot)) = point_ahead(world, scene, BOSS_AHEAD_M) else {
        warn!(
            "ley line boss {:?} not spawned: no scene layout",
            boss.monster_id
        );
        return false;
    };

    let script = boss_script(&boss, pos, rot);
    let member = group_member(world, scene, &boss);
    let spawn = MonsterSpawn {
        entity: member,
        scene,
        monster_id: boss.monster_id,
        pos,
        rot,
        level: boss.level,
        born: MonsterBornType::DEFAULT,
        script: Some(&script),
        affixes: &[],
        is_elite: false,
    };
    let monster = match spawn_monster(world, spawn) {
        Ok(monster) => monster,
        Err(error) => {
            warn!("ley line boss {:?} not spawned: {error}", boss.monster_id);
            if let Some(member) = member {
                world.despawn(member);
            }
            return false;
        }
    };

    let Some(id) = world.get::<InScene>(monster).map(|in_scene| in_scene.id) else {
        return false;
    };
    let now_ms = scene_ms(world, scene);
    if let Some(progress) = world.resource_mut::<FightBosses>().0.get_mut(&scene) {
        progress.alive = Some((monster, id));
        progress.round_started_ms = now_ms;
        progress.fighting = Some(boss.clone());
    }

    debug!("ley line boss {:?} spawned", boss.monster_id);
    true
}

/// An entity of the fight scene's one group under the boss's config id; none without the group.
///
/// The client's level row lists its bosses by that config id.
fn group_member(world: &mut World, scene: Entity, boss: &LeyLineBoss) -> Option<Entity> {
    let groups = world.resource::<GroupIndex>().of_scene(scene);
    let Some((group_id, group)) = groups.first().copied() else {
        debug!("ley line scene has no loaded group, its boss stands outside one");
        return None;
    };

    let from = FromGroup {
        group,
        group_id,
        config_id: boss.config_id,
        kind: MemberKind::Monster,
    };
    Some(world.spawn(from).id())
}

/// The boss as a group entry, which gives it its title and special name.
///
/// The named bar at the top of the screen needs more than the two: the client opens it from a table
/// of its own, and in this mode it stays closed.
fn boss_script(boss: &LeyLineBoss, pos: Vec3, rot: Vec3) -> MonsterScript {
    MonsterScript {
        config_id: boss.config_id,
        monster_id: boss.monster_id,
        pos,
        rot,
        level: boss.level,
        area_id: None,
        room: 0,
        drop_id: None,
        drop_tag: None,
        pose_id: None,
        affix: boss.affixes.clone(),
        is_oneoff: false,
        persistent: false,
        disable_wander: false,
        is_elite: false,
        is_light_config: false,
        title_id: None,
        special_name_id: None,
        ai_config_id: None,
        vision_level: None,
        tag: 0,
        kill_score: 0,
        guest_ban_drop: 0,
        ban_excel_drop: false,
        climate_area_id: 0,
        mark_flag: 0,
    }
}

/// Some metres ahead of the scene's born point, facing back towards it.
fn point_ahead(world: &World, scene: Entity, metres: f32) -> Option<(Vec3, Vec3)> {
    let scene_id = world.get::<DungeonScene>(scene)?.def.scene_id;
    let layouts = world.resource::<SceneLayouts>();
    let layout = layouts.0.get(&scene_id)?;

    let yaw = layout.born_rot.y.to_radians();
    let pos = Vec3::new(
        layout.born_pos.x + yaw.sin() * metres,
        layout.born_pos.y,
        layout.born_pos.z + yaw.cos() * metres,
    );
    let rot = Vec3::new(0.0, (layout.born_rot.y + 180.0) % 360.0, 0.0);

    Some((pos, rot))
}

/// A boss's death brings the next battlefield's preparation; the last one's wins the fight.
fn on_boss_died(world: &mut World, event: &MonsterDied) {
    let now_ms = scene_ms(world, event.scene);
    if !boss_down(&mut world.resource_mut::<FightBosses>(), event, now_ms) {
        return;
    }

    finish_challenge(world, event.scene, true);
    stop_galleries(world, event.scene, true);
    // Before a settle too: out of `BATTLE` the exit button leaves without the mode's dialog.
    send_context_to_all(world, event.scene);
    let fights = world.resource::<FightBosses>();
    let is_last = fights
        .0
        .get(&event.scene)
        .is_none_or(|progress| progress.ahead.is_empty());
    if !is_last {
        prepare_battlefield(world, event.scene);
        return;
    }

    // The progress stays for the settle, which reads each battlefield's time.
    debug!("ley line battlefields cleared, the fight settles as won");
    settle_dungeon(world, event.scene, DungeonOutcome::Success);
}

/// Clears the scene's living boss and keeps its battlefield's time; true when the death was that
/// boss's.
fn boss_down(fights: &mut FightBosses, event: &MonsterDied, now_ms: u64) -> bool {
    let Some(progress) = fights.0.get_mut(&event.scene) else {
        return false;
    };

    let killed = progress.alive.is_some_and(|(_, id)| id == event.entity_id);
    if killed {
        progress.alive = None;
        progress.fighting = None;
        let elapsed_s = now_ms.saturating_sub(progress.round_started_ms) / 1000;
        let elapsed_s = u32::try_from(elapsed_s).unwrap_or(u32::MAX);
        progress.round_times_s.push(elapsed_s);
    }

    killed
}

fn scene_ms(world: &World, scene: Entity) -> u64 {
    world
        .get::<PausableClock>(scene)
        .map_or(0, PausableClock::now_ms)
}

/// The confirmed team of a battlefield, 1 for the first.
///
/// Fewer teams than battlefields keep the last one; none keeps the player's own team (Normal to
/// Hard confirm without teams).
fn team_of_round(teams: &[Vec<AvatarId>], round: u32) -> Option<&[AvatarId]> {
    let index = usize::try_from(round.max(1) - 1).unwrap_or(usize::MAX);
    let team = teams.get(index).or_else(|| teams.last())?;
    Some(team.as_slice()).filter(|team| !team.is_empty())
}

/// The creator's guids of the current battlefield's team; empty without one.
fn round_guids(world: &World, scene: Entity, player: Entity) -> Vec<Guid> {
    let context = world.get::<ActivityDungeon>(scene);
    let Some(ActivityDungeon::LeyLine(fight)) = context else {
        return Vec::new();
    };

    let fights = world.resource::<FightBosses>();
    let round = fights.0.get(&scene).map_or(1, FightProgress::round);
    let Some(team) = team_of_round(&fight.teams, round) else {
        return Vec::new();
    };

    let guid_of = |avatar_id: &AvatarId| {
        let avatar = avatar::by_id(world, player, *avatar_id)?;
        world.get::<ObjectGuid>(avatar).map(|guid| guid.0)
    };
    team.iter().filter_map(guid_of).collect()
}

/// The current battlefield's team on entering the fight's scene, a rejoin included.
fn on_joining(world: &mut World, player: Entity, scene_id: SceneId) {
    let Some(scene) = scene_entity(world, scene_id) else {
        return;
    };

    let is_creator = world
        .get::<DungeonScene>(scene)
        .zip(world.get::<PlayerUid>(player))
        .is_some_and(|(instance, uid)| instance.creator == uid.0);
    if !is_creator {
        return;
    }

    let guids = round_guids(world, scene, player);
    if !guids.is_empty() {
        debug!("ley line fight fields its battlefield team: {guids:?}");
        set_entry_team(world, player, &guids);
    }
}

/// The new battlefield's team for the creator standing in the fight's scene.
fn field_round_team(world: &mut World, scene: Entity) {
    let Some(creator) = world
        .get::<DungeonScene>(scene)
        .map(|instance| instance.creator)
    else {
        return;
    };

    let player = world.resource::<PlayerIndex>().get(creator);
    let Some(player) = player.filter(|player| dungeon_of(world, *player) == Some(scene)) else {
        return;
    };

    let guids = round_guids(world, scene, player);
    if guids.is_empty() {
        return;
    }

    debug!("ley line battlefield team for {creator}: {guids:?}");
    set_scene_team(world, player, &guids);
}

/// The fight context once the player's client has loaded the fight's scene.
fn on_scene_init_finished(world: &mut World, event: &SceneInitFinished) {
    let Some(scene) = scene_entity(world, event.scene_id) else {
        return;
    };

    send_context(world, scene, event.uid);
    begin_challenge(world, scene, &[event.uid]);
}

/// The scene of the running or settled fight `player` stands in.
pub(super) fn fight_scene(world: &World, player: Entity) -> Option<Entity> {
    let scene = dungeon_of(world, player)?;
    let context = world.get::<ActivityDungeon>(scene);
    matches!(context, Some(ActivityDungeon::LeyLine(_))).then_some(scene)
}

pub(super) fn is_preparing(world: &World, scene: Entity) -> bool {
    let fights = world.resource::<FightBosses>();
    fights
        .0
        .get(&scene)
        .is_some_and(|progress| progress.prepare.is_some())
}

/// The battlefield started and still waits for its boss.
pub(super) fn is_opening(world: &World, scene: Entity) -> bool {
    let fights = world.resource::<FightBosses>();
    fights
        .0
        .get(&scene)
        .is_some_and(|progress| progress.is_opening)
}

pub(super) fn is_fighting(world: &World, scene: Entity) -> bool {
    let fights = world.resource::<FightBosses>();
    fights
        .0
        .get(&scene)
        .is_some_and(|progress| progress.alive.is_some())
}

/// The fight's battlefields, cleared ones included.
pub(super) fn battlefields(world: &World, scene: Entity) -> usize {
    let fights = world.resource::<FightBosses>();
    fights.0.get(&scene).map_or(0, FightProgress::battlefields)
}

pub(super) fn cur_round(world: &World, scene: Entity) -> u32 {
    let fights = world.resource::<FightBosses>();
    fights.0.get(&scene).map_or(1, FightProgress::round)
}

pub(super) fn mark_teams_changed(world: &mut World, scene: Entity) {
    if let Some(progress) = world.resource_mut::<FightBosses>().0.get_mut(&scene) {
        progress.teams_changed = true;
    }
}

/// The fight context to every player of the fight's scene, as each battlefield starts.
fn send_context_to_all(world: &mut World, scene: Entity) {
    for uid in players_of(world, scene) {
        send_context(world, scene, uid);
    }
}

/// The fight context (7.2's 21710, 7.3's 3815), which the client's exit button waits on.
///
/// The stage is `BATTLE` while a boss fights: in `PREPARE` the 7.3 client shows a battlefield no
/// skills, clock or boss bar. The player list holds the one owner, a solo run.
pub(super) fn send_context(world: &mut World, scene: Entity, uid: Uid) {
    let context = world.get::<ActivityDungeon>(scene);
    let Some(ActivityDungeon::LeyLine(fight)) = context.cloned() else {
        return;
    };

    let transaction = world
        .get::<SceneStamp>(scene)
        .map(|stamp| stamp.transaction.clone())
        .unwrap_or_default();
    let fights = world.resource::<FightBosses>();
    let progress = fights.0.get(&scene);
    let last_round = u32::try_from(battlefields(world, scene)).unwrap_or(u32::MAX);
    let cur_round = progress
        .map_or(1, FightProgress::round)
        .min(last_round.max(1));
    let stage = match progress {
        Some(progress) if progress.is_battle() => LeyLineChallengeStage::BATTLE,
        _ => LeyLineChallengeStage::PREPARE,
    };
    let round_times_s = progress
        .map(|progress| progress.round_times_s.clone())
        .unwrap_or_default();
    let teams = shown_teams(world, scene, uid, &fight.teams);

    let notify = LeyLineChallengeContextNotify {
        transaction,
        stage_begin_time: world.resource::<WallClock>().now().0,
        stage,
        difficulty: fight.difficulty,
        owner_uid: uid.0,
        cur_round,
        player_list: vec![context::brief(world, uid)],
        gallery_info: gallery_info(world, scene),
        player_info_list: vec![player_info(uid, &teams)],
        team_record_list: battlefield_records(uid, &teams, &round_times_s),
        ..LeyLineChallengeContextNotify::default()
    };

    debug!(
        "ley line context to {uid}: difficulty {} battlefield {cur_round} {stage:?}",
        fight.difficulty
    );
    send(world, Recipient::Player(uid), notify);
}

#[derive(Clone, Copy, Debug)]
struct ShownAvatar {
    avatar_id: AvatarId,
    guid: Guid,
    level: u32,
}

/// Each battlefield's team as the key's page lists it: the fielded team without a confirmed one.
fn shown_teams(
    world: &World,
    scene: Entity,
    uid: Uid,
    confirmed: &[Vec<AvatarId>],
) -> Vec<Vec<ShownAvatar>> {
    let Some(player) = world.resource::<PlayerIndex>().get(uid) else {
        return Vec::new();
    };

    let shown = |avatar_id: AvatarId, avatar: Entity| {
        let level = world.get::<AvatarCore>(avatar)?.level;
        let guid = world.get::<ObjectGuid>(avatar)?.0;
        Some(ShownAvatar { avatar_id, guid, level })
    };
    let held = |avatar_id: &AvatarId| {
        let avatar = avatar::by_id(world, player, *avatar_id)?;
        shown(*avatar_id, avatar)
    };
    let fielded = || {
        let team = world.get::<ActiveTeam>(player);
        let fielded = team.map(|team| team.avatars.clone()).unwrap_or_default();
        let owned = avatar::ids(world, player);
        fielded
            .into_iter()
            .filter_map(|avatar| {
                let mut owned = owned.iter();
                let is_it = |id: &&AvatarId| avatar::by_id(world, player, **id) == Some(avatar);
                owned.find(is_it).and_then(|id| shown(*id, avatar))
            })
            .collect()
    };

    let rounds = u32::try_from(battlefields(world, scene)).unwrap_or(u32::MAX);
    (1..=rounds)
        .map(|round| match team_of_round(confirmed, round) {
            Some(team) => team.iter().filter_map(held).collect(),
            None => fielded(),
        })
        .collect()
}

fn player_info(uid: Uid, teams: &[Vec<ShownAvatar>]) -> LeyLineChallengePlayerInfo {
    let avatar = |shown: &ShownAvatar| DungeonTeamBuilderAvatarInfo {
        guid: shown.guid.0,
        avatar_id: shown.avatar_id.0,
        ..DungeonTeamBuilderAvatarInfo::default()
    };
    let team = |team: &Vec<ShownAvatar>| DungeonTeamBuilderTeamInfo {
        avatar_info_list: team.iter().map(avatar).collect(),
        ..DungeonTeamBuilderTeamInfo::default()
    };

    LeyLineChallengePlayerInfo {
        uid: uid.0,
        team_info_list: teams.iter().map(team).collect(),
        ..LeyLineChallengePlayerInfo::default()
    }
}

/// One record for each battlefield with its team, finished once cleared.
///
/// The key's page reads an unfought battlefield's team from its record too.
fn battlefield_records(
    uid: Uid,
    teams: &[Vec<ShownAvatar>],
    round_times_s: &[u32],
) -> Vec<LeyLineChallengeTeamRecord> {
    let avatar = |shown: &ShownAvatar| SocialShowAvatarInfo {
        avatar_id: shown.avatar_id.0,
        level: shown.level,
        ..SocialShowAvatarInfo::default()
    };

    let times_s = round_times_s
        .iter()
        .copied()
        .map(Some)
        .chain(std::iter::repeat(None));
    let battlefields = (1..).zip(times_s).zip(teams);
    battlefields
        .map(|((round, time_s), team)| LeyLineChallengeTeamRecord {
            is_finished: time_s.is_some(),
            cost_time: time_s.unwrap_or_default(),
            round,
            team_info_list: vec![LeyLineChallengeTeamInfo {
                uid: uid.0,
                avatar_info_list: team.iter().map(avatar).collect(),
                ..LeyLineChallengeTeamInfo::default()
            }],
            ..LeyLineChallengeTeamRecord::default()
        })
        .collect()
}

fn on_challenge_started(world: &mut World, event: &ChallengeStarted) {
    let Some(scene) = scene_entity(world, event.scene_id) else {
        return;
    };

    let context = world.get::<ActivityDungeon>(scene);
    if !matches!(context, Some(ActivityDungeon::LeyLine(_))) {
        return;
    }

    let attempt_ms = world
        .get::<DungeonScene>(scene)
        .and_then(|instance| instance.started_ms);
    let fight_ms = world.get::<FightStartedMs>(scene).map(|started| started.0);
    // Kept for this attempt; a restart begins a later attempt, which makes the old start stale.
    if fight_ms.is_some_and(|fight_ms| Some(fight_ms) >= attempt_ms) {
        return;
    }

    let now_ms = world
        .get::<PausableClock>(scene)
        .map_or(0, PausableClock::now_ms);
    world.entity_mut(scene).insert(FightStartedMs(now_ms));
}

/// From the attempt's first challenge start when one was seen, else from the instance start.
fn clear_time(use_time: Duration, attempt_ms: Option<u64>, fight_ms: Option<u64>) -> Duration {
    match (attempt_ms, fight_ms) {
        (Some(attempt_ms), Some(fight_ms)) if fight_ms >= attempt_ms => {
            use_time.saturating_sub(Duration::from_millis(fight_ms - attempt_ms))
        }
        _ => use_time,
    }
}

fn keep_despawned_fight(world: &mut World, scene: Entity) {
    let running = world
        .get::<DungeonScene>(scene)
        .is_some_and(|instance| instance.phase == DungeonPhase::Running);
    let context = world.get::<ActivityDungeon>(scene).filter(|_| running);
    let Some(ActivityDungeon::LeyLine(fight)) = context.cloned() else {
        return;
    };

    world
        .resource_mut::<DespawnedFights>()
        .0
        .insert(scene, fight);
}

/// Only the confirming player settles until co-op is designed.
fn on_dungeon_settled(world: &mut World, event: &DungeonSettled) {
    leave_battlefield(world, event.scene);
    let progress = world.resource_mut::<FightBosses>().0.remove(&event.scene);
    if let Some(progress) = &progress {
        clear_stage(world, event.scene, progress);
    }
    let round_times_s = progress
        .map(|progress| progress.round_times_s)
        .unwrap_or_default();

    let kept = world
        .resource_mut::<DespawnedFights>()
        .0
        .remove(&event.scene);
    let fight = match world.get::<ActivityDungeon>(event.scene) {
        Some(ActivityDungeon::LeyLine(fight)) => Some(fight.clone()),
        _ => kept,
    };

    let Some(fight) = fight else {
        return;
    };

    let creator = event.result.creator;
    let settled = event.players.iter().any(|settle| settle.uid == creator);
    let player = world.resource::<PlayerIndex>().get(creator);
    let Some(player) = player.filter(|_| settled) else {
        return;
    };

    if event.result.outcome != DungeonOutcome::Success {
        fight_lost(world, player, &fight);
        return;
    }

    let attempt_ms = world
        .get::<DungeonScene>(event.scene)
        .and_then(|instance| instance.started_ms);
    let fight_ms = world
        .get::<FightStartedMs>(event.scene)
        .map(|started| started.0);
    let use_time = clear_time(event.result.use_time, attempt_ms, fight_ms);
    // The battlefields' sum, as the client totals them.
    let cost_time_s = if round_times_s.is_empty() {
        u32::try_from(use_time.as_secs()).unwrap_or(u32::MAX)
    } else {
        round_times_s.iter().sum()
    };
    fight_won_by_round(world, player, &fight, cost_time_s, &round_times_s);
    // Republished so a friend's profile shows the new best clear.
    #[cfg(feature = "feature-social")]
    crate::multi::social::mark_changed(world, player);
}

#[cfg(feature = "world-play")]
use super::ley_line_gallery::{
    gallery_info, start_battle as start_battle_gallery, stop_all as stop_galleries,
};

/// A build without world-play fights with no gallery, so no clock and no time limit.
#[cfg(not(feature = "world-play"))]
mod no_gallery {
    use open_shen_ecs::prelude::*;
    use open_shen_proto::game::SceneGalleryInfo;

    pub(super) fn start_battle_gallery(_: &mut World, _: Entity) -> bool {
        false
    }
    pub(super) fn stop_galleries(_: &mut World, _: Entity, _: bool) {}
    pub(super) fn gallery_info(_: &World, _: Entity) -> Option<SceneGalleryInfo> {
        None
    }
}
#[cfg(not(feature = "world-play"))]
use no_gallery::{gallery_info, start_battle_gallery, stop_galleries};

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use open_shen_feature_activity::activities::ley_line::fight_won;
    use open_shen_feature_activity::{ActivityId, RawActivityEntry, apply_calendar};
    use open_shen_player_core::item;
    use open_shen_proto::Command;
    use open_shen_proto::game::{
        LeyLineChallengeContextNotify, LeyLineChallengeSetReliquaryReq,
        LeyLineChallengeSetReliquaryRsp, LeyLineChallengeSettleNotify, LeyLineChallengeStage,
    };
    use open_shen_resources::{
        ActivityTables, ConstValueRow, ConstValues, CountRange, DropEntry, DropRow, DropTables,
        DungeonRow, DungeonTables, GadgetRow, GadgetTables, GalleryRow, ItemTables,
        LeyLineDifficultyRow, LeyLineDropItem, LeyLineFightMonster, LeyLineFightRow,
        LeyLineReliquaryDropRow, LeyLineReliquaryRow, LeyLineScheduleRow, LeyLineTables, LocalTime,
        MaterialRow, MonsterDescribeRow, MonsterRow, MonsterSpecialNameRow, MonsterTables,
        MultiTable, NewActivityRow, NewActivityType, ResourcePack, SceneRow, SceneTables, Table,
        TypeName,
    };
    use open_shen_types::{
        ClientSeq, ConfigId, DropId, ItemId, ItemType, MonsterId, SceneType, Uid, UnixMillis, Vec2,
    };
    use open_shen_world_dungeon::{DungeonDef, PlayerSettle, PlayerStats, SettleResult};
    use open_shen_world_gadget::{Monster, kill_monster};
    use open_shen_world_scene::enter::{ScenePresence, TransferReason, leave_world};
    use open_shen_world_scene::events::TransferFinished;
    use open_shen_world_scene::kind::SceneKind;
    use open_shen_world_scene::scene::{SceneLayout, despawn_scene, get_or_spawn_scene_of_kind};

    use super::*;
    use crate::runtime::testing::{LEVEL, fixture_pack};

    const OWNER: Uid = Uid(1);
    const GUEST: Uid = Uid(2);
    const LEY_LINE: u32 = 5269;
    const SEASON: u32 = 5_269_013;
    const DUNGEON: DungeonId = DungeonId(20_000);
    /// An artifact domain whose statue costs 20 original resin and drops `STATUE_DROP`.
    const DOMAIN: DungeonId = DungeonId(5_123);
    const RELIQUARY: u32 = 3;
    /// `DOMAIN` again, with no drop rows.
    const RELIQUARY_WITHOUT_ROWS: u32 = 4;
    /// A domain with no drop rows whose statue drop the drop table lacks.
    const RELIQUARY_WITHOUT_TREE: u32 = 12;
    const DOMAIN_WITHOUT_TREE: DungeonId = DungeonId(5_063);
    const RESIN: ItemId = ItemId(106);
    /// Replaces the statue's 20 original resin.
    const CONDENSED_RESIN: ItemId = ItemId(220_007);
    const ORE: ItemId = ItemId(900_001);
    /// Always five ore.
    const STATUE_DROP: DropId = DropId(9_000_000);
    /// 2026-11-18 03:00 UTC.
    const NOW: UnixMillis = UnixMillis(1_794_970_800_000);
    const DAY_MS: u64 = 86_400_000;

    struct Fixture {
        world: World,
        registry: Arc<Registry>,
        owner: Entity,
        scene: Entity,
    }

    fn pack() -> ResourcePack {
        let mut pack = fixture_pack();
        let activity = NewActivityRow {
            activity_id: LEY_LINE,
            activity_type: TypeName::Known(NewActivityType::LeyLineChallenge),
            ..NewActivityRow::default()
        };

        pack.set_activity(ActivityTables {
            activities: Table::from_rows("activities", vec![activity]).unwrap(),
            ley_line: ley_line_tables(),
            ..ActivityTables::default()
        });

        let dungeon = DungeonRow {
            id: DUNGEON,
            dungeon_type: "DUNGEON_LEY_LINE_CHALLENGE".to_owned(),
            ..DungeonRow::default()
        };
        let domain = |id, statue_drop| DungeonRow {
            id,
            statue_cost_id: RESIN,
            statue_cost_count: 20,
            statue_drop,
            ..DungeonRow::default()
        };

        let dungeons = vec![
            dungeon,
            domain(DOMAIN, STATUE_DROP),
            domain(DOMAIN_WITHOUT_TREE, DropId(9_000_001)),
        ];
        pack.set_dungeon(DungeonTables {
            dungeons: Table::from_rows("dungeons", dungeons).unwrap(),
            ..DungeonTables::default()
        });
        pack.set_item(item_tables());
        let ore = DropEntry {
            id: ORE.0,
            count: CountRange::Fixed(5),
            weight: 10_000,
        };

        let statue_drop = DropRow {
            id: STATUE_DROP,
            random_type: 1,
            entries: vec![ore],
            ..DropRow::default()
        };

        pack.set_drops(DropTables {
            drops: Table::from_rows("drops", vec![statue_drop]).unwrap(),
            ..DropTables::default()
        });

        pack
    }

    fn item_tables() -> ItemTables {
        let material = |id, stack_limit| MaterialRow {
            id,
            item_type: ItemType::Material,
            stack_limit,
            ..MaterialRow::default()
        };
        let materials = vec![material(ORE, 9_999), material(CONDENSED_RESIN, 5)];
        let condense = ConstValueRow {
            name: "CONST_VALUE_CONDENSE_RESINRE_PLACE_RESIN_COUNT".into(),
            value: ["220007", "20", "", "", "", ""].map(String::from).to_vec(),
        };

        ItemTables {
            materials: Table::from_rows("materials", materials).unwrap(),
            const_values: ConstValues::from_rows("consts", vec![condense]).unwrap(),
            ..ItemTables::default()
        }
    }

    /// Domain `RELIQUARY`, whose original resin claims always gave 12 ore, `NOW` in the outbreak.
    fn ley_line_tables() -> LeyLineTables {
        let schedule = LeyLineScheduleRow {
            schedule_id: SEASON,
            begin_time: LocalTime::parse("2026-11-11 10:00:00").unwrap(),
            end_time: LocalTime::parse("2026-12-23 09:59:59").unwrap(),
            outbreak_days: 10,
            ..LeyLineScheduleRow::default()
        };

        let hard = LeyLineDifficultyRow {
            id: 3,
            pays_reliquary: true,
            ..LeyLineDifficultyRow::default()
        };

        let reliquary = |id, dungeon_id| LeyLineReliquaryRow { id, dungeon_id };
        let reliquaries = vec![
            reliquary(RELIQUARY, DOMAIN),
            reliquary(RELIQUARY_WITHOUT_ROWS, DOMAIN),
            reliquary(RELIQUARY_WITHOUT_TREE, DOMAIN_WITHOUT_TREE),
        ];
        let ore = LeyLineDropItem { item_id: ORE, count: 12, weight: 2 };
        let drops = LeyLineReliquaryDropRow {
            reliquary_id: RELIQUARY,
            dungeon_id: DOMAIN,
            cost_type: 1,
            claims: 2,
            items: vec![ore],
        };

        LeyLineTables {
            schedules: Table::from_rows("schedules", vec![schedule]).unwrap(),
            difficulties: Table::from_rows("difficulties", vec![hard]).unwrap(),
            reliquaries: Table::from_rows("reliquaries", reliquaries).unwrap(),
            reliquary_drops: Table::from_rows("reliquary drops", vec![drops]).unwrap(),
            ..LeyLineTables::default()
        }
    }

    fn fight() -> LeyLineFight {
        LeyLineFight {
            activity: ActivityId(LEY_LINE),
            schedule_id: SEASON,
            difficulty: 1,
            teams: Vec::new(),
        }
    }

    /// The owner with the activity open, and a scene of `DUNGEON` holding `fight`.
    fn fixture() -> Fixture {
        let mut registrar = Registrar::new();
        registrar.add(crate::login::plugin());
        registrar.add(open_shen_world_dungeon::PLUGIN);
        registrar.add(open_shen_feature_activity::PLUGIN);
        registrar.add(crate::seam::PLUGIN);
        registrar.persist(LEVEL);
        let registry = Arc::new(registrar.finish().unwrap());

        fixture_of(registry, pack(), |world, instance| {
            world.spawn(instance).id()
        })
    }

    /// `place` puts the fight's instance on a scene.
    fn fixture_of(
        registry: Arc<Registry>,
        pack: ResourcePack,
        place: impl FnOnce(&mut World, (DungeonScene, ActivityDungeon)) -> Entity,
    ) -> Fixture {
        let init = WorldInit {
            owner: OWNER,
            kind: WorldKind::Big,
            seed: 1,
            data: Arc::new(pack),
            now: NOW,
        };

        let mut world = registry.new_world(&init, &|_| {}).world;
        let envelope = SaveEnvelope::default();
        let owner = registry
            .restore_player(&mut world, OWNER, &envelope, WorldRole::Owner)
            .unwrap();

        let entry = RawActivityEntry {
            id: SEASON,
            ref_id: LEY_LINE,
            begin: NOW,
            end: UnixMillis(NOW.0 + DAY_MS),
            conditions: Vec::new(),
            payload: Vec::new(),
        };

        apply_calendar(&mut world, 1, [entry]);

        let def = DungeonDef::resolve(world.resource::<GameData>(), DUNGEON).unwrap();
        let context = ActivityDungeon::LeyLine(fight());
        let instance = (DungeonScene::new(def, OWNER, None), context);
        let scene = place(&mut world, instance);
        world.resource_mut::<Outbox>().take();

        Fixture { world, registry, owner, scene }
    }

    fn join_guest(fixture: &mut Fixture) {
        let envelope = SaveEnvelope::default();
        fixture
            .registry
            .restore_player(&mut fixture.world, GUEST, &envelope, WorldRole::Guest)
            .unwrap();
    }

    fn settled(fixture: &Fixture, outcome: DungeonOutcome, uids: &[Uid]) -> DungeonSettled {
        let player = |uid: &Uid| PlayerSettle { uid: *uid, stats: PlayerStats::default() };
        DungeonSettled {
            scene: fixture.scene,
            dungeon_id: DUNGEON,
            result: SettleResult {
                outcome,
                use_time: Duration::from_secs(90),
                close_at: NOW,
                creator: OWNER,
                fail_conds: Vec::new(),
            },
            players: uids.iter().map(player).collect(),
        }
    }

    /// (recipient, `is_succ`, `is_new_record`, `cost_time`) of each settle notify sent.
    fn settles(fixture: &mut Fixture) -> Vec<(Recipient, bool, bool, u32)> {
        let sent = fixture.world.resource_mut::<Outbox>().take();
        let row = |out: Outbound| {
            let notify = LeyLineChallengeSettleNotify::try_from(out.packet).ok()?;
            let record = notify.team_record.unwrap_or_default();

            Some((
                out.to,
                notify.is_succ,
                notify.is_new_record,
                record.cost_time,
            ))
        };

        sent.into_iter().filter_map(row).collect()
    }

    fn to_owner() -> Recipient {
        Recipient::Player(OWNER)
    }

    fn ctx(fixture: &Fixture) -> HandlerCtx {
        HandlerCtx {
            uid: OWNER,
            player: fixture.owner,
            client_seq: ClientSeq(1),
            sent_ms: None,
        }
    }

    fn pick(fixture: &mut Fixture, reliquary_id: u32) {
        let req = LeyLineChallengeSetReliquaryReq {
            reliquary_id,
            ..LeyLineChallengeSetReliquaryReq::default()
        };

        let ctx = ctx(fixture);
        let registry = fixture.registry.clone();
        let Some(Handler::Request(handler)) =
            registry.handler(LeyLineChallengeSetReliquaryReq::KIND)
        else {
            panic!("no request handler for the domain pick");
        };

        let rsp = handler(&mut fixture.world, &ctx, req.into());

        let rsp = LeyLineChallengeSetReliquaryRsp::try_from(rsp).unwrap();
        assert_eq!(rsp.retcode, 0);
    }

    fn take(
        fixture: &mut Fixture,
        cost_type: ResinCostType,
    ) -> LeyLineChallengeTakeReliquaryRewardRsp {
        let req = LeyLineChallengeTakeReliquaryRewardReq {
            resin_cost_type: cost_type,
            ..LeyLineChallengeTakeReliquaryRewardReq::default()
        };
        let ctx = ctx(fixture);

        take_reliquary_reward(&mut fixture.world, &ctx, req)
    }

    fn held(fixture: &Fixture, item: ItemId) -> u32 {
        item::count(&fixture.world, fixture.owner, item)
    }

    /// `count` original resin and a won Hard fight, whose blossom pays artifacts.
    fn with_resin(count: u32) -> Fixture {
        let mut fixture = fixture();
        let reason = ActionReason::new(ActionReasonType::GM);
        let resin = ItemCount { item: RESIN, count };
        grant(&mut fixture.world, fixture.owner, &[resin], reason);

        let hard = LeyLineFight { difficulty: 3, ..fight() };
        fight_won(&mut fixture.world, fixture.owner, &hard, 90);

        fixture
    }

    fn ore(count: u32) -> ItemParam {
        ItemParam { item_id: ORE.0, count, ..ItemParam::default() }
    }

    #[test]
    fn each_battlefield_takes_its_confirmed_team_and_a_later_one_the_last() {
        let teams = [
            vec![AvatarId(1)],
            vec![AvatarId(2), AvatarId(3)],
            vec![AvatarId(4)],
        ];
        let ids = |round| team_of_round(&teams, round).map(<[AvatarId]>::to_vec);

        assert_eq!(ids(0), Some(vec![AvatarId(1)]));
        assert_eq!(ids(1), Some(vec![AvatarId(1)]));
        assert_eq!(ids(2), Some(vec![AvatarId(2), AvatarId(3)]));
        assert_eq!(ids(3), Some(vec![AvatarId(4)]));
        assert_eq!(team_of_round(&teams[..1], 3), Some(&teams[0][..]));
    }

    #[test]
    fn a_confirm_without_teams_or_with_an_empty_one_keeps_the_player_team() {
        let empty = [vec![AvatarId(1)], Vec::new()];

        assert_eq!(team_of_round(&[], 1), None);
        assert_eq!(team_of_round(&empty, 2), None);
    }

    #[test]
    fn a_reliquary_claim_pays_the_statue_resin_and_grants_its_drop_rows_over_the_statue_drop() {
        let mut fixture = with_resin(30);
        pick(&mut fixture, RELIQUARY);

        let rsp = take(&mut fixture, ResinCostType::NORMAL);

        assert_eq!((rsp.retcode, rsp.item_list), (0, vec![ore(12)]));
        assert_eq!(held(&fixture, RESIN), 10);
        assert_eq!(held(&fixture, ORE), 12);
    }

    #[test]
    fn a_reliquary_claim_without_drop_rows_grants_the_domain_statue_roll() {
        let mut fixture = with_resin(30);
        pick(&mut fixture, RELIQUARY_WITHOUT_ROWS);

        let rsp = take(&mut fixture, ResinCostType::NORMAL);

        assert_eq!((rsp.retcode, rsp.item_list), (0, vec![ore(5)]));
        assert_eq!(held(&fixture, RESIN), 10);
        assert_eq!(held(&fixture, ORE), 5);
    }

    #[test]
    fn a_stand_in_claim_without_drop_rows_grants_three_statue_rolls() {
        let mut fixture = with_resin(30);
        let condensed = ItemCount { item: CONDENSED_RESIN, count: 1 };
        let reason = ActionReason::new(ActionReasonType::GM);
        grant(&mut fixture.world, fixture.owner, &[condensed], reason);
        pick(&mut fixture, RELIQUARY_WITHOUT_ROWS);

        let rsp = take(&mut fixture, ResinCostType::CONDENSE);

        assert_eq!((rsp.retcode, rsp.item_list), (0, vec![ore(15)]));
        assert_eq!(held(&fixture, CONDENSED_RESIN), 0);
        assert_eq!(held(&fixture, RESIN), 30);
    }

    #[test]
    fn a_claim_whose_statue_drop_the_drop_table_lacks_fails_and_charges_nothing() {
        let mut fixture = with_resin(30);
        pick(&mut fixture, RELIQUARY_WITHOUT_TREE);

        let rsp = take(&mut fixture, ResinCostType::NORMAL);

        assert_eq!((rsp.retcode, rsp.item_list), (Retcode::FAIL.0, Vec::new()));
        assert_eq!(held(&fixture, RESIN), 30);
    }

    #[test]
    fn a_reliquary_claim_without_a_pick_or_enough_resin_pays_nothing() {
        let mut fixture = with_resin(30);
        let unpicked = take(&mut fixture, ResinCostType::NORMAL);
        pick(&mut fixture, RELIQUARY);
        let material = take(&mut fixture, ResinCostType::MATERIAL);
        let mut poor = with_resin(19);
        pick(&mut poor, RELIQUARY);

        let short = take(&mut poor, ResinCostType::NORMAL);

        let no_pick = Retcode::LEY_LINE_CHALLENGE_PARAM_ERROR;
        assert_eq!(unpicked.retcode, no_pick.0);
        assert_eq!(material.retcode, Retcode::LEY_LINE_CHALLENGE_PARAM_ERROR.0);
        assert_ne!(short.retcode, 0);
        assert!(short.item_list.is_empty());
        assert_eq!(held(&fixture, RESIN), 30);
        assert_eq!(held(&poor, RESIN), 19);
    }

    #[test]
    fn a_second_claim_of_one_clear_is_refused_and_charges_nothing() {
        let mut fixture = with_resin(50);
        pick(&mut fixture, RELIQUARY);

        let first = take(&mut fixture, ResinCostType::NORMAL);
        let second = take(&mut fixture, ResinCostType::NORMAL);

        assert_eq!(first.retcode, 0);
        let taken = Retcode::LEY_LINE_CHALLENGE_RELIQUARY_REWARD_ALREADY_TAKEN;
        assert_eq!(second.retcode, taken.0);
        assert_eq!(held(&fixture, RESIN), 30);
    }

    #[test]
    fn a_claim_cost_is_the_statue_resin_or_its_stand_in_and_refuses_the_rest() {
        let fixture = fixture();
        let statue = domain_statue(&fixture.world, DOMAIN).unwrap();
        let cost = |cost_type| claim_cost(&fixture.world, statue, cost_type);

        let resin = ItemCount { item: RESIN, count: 20 };
        assert_eq!(cost(ResinCostType::NORMAL), Ok(ClaimCost::Items(resin)));
        let refused = Err(Retcode::LEY_LINE_CHALLENGE_PARAM_ERROR);
        assert_eq!(cost(ResinCostType::MATERIAL), refused);
        assert_eq!(cost(ResinCostType::OP_ACTIVITY), refused);
        assert_eq!(
            domain_statue(&fixture.world, DUNGEON),
            Err(Retcode::NOT_FOUND_CONFIG)
        );
    }

    #[test]
    fn the_clear_time_runs_from_the_attempt_first_challenge_start() {
        let use_time = Duration::from_secs(90);

        assert_eq!(
            clear_time(use_time, Some(1_000), Some(31_000)),
            Duration::from_secs(60)
        );
        assert_eq!(clear_time(use_time, Some(1_000), None), use_time);
        assert_eq!(clear_time(use_time, Some(1_000), Some(500)), use_time);
        assert_eq!(clear_time(use_time, None, Some(500)), use_time);
    }

    #[test]
    fn a_won_fight_settles_its_creator_with_a_kept_clear() {
        let mut fixture = fixture();
        let won = settled(&fixture, DungeonOutcome::Success, &[OWNER]);

        on_dungeon_settled(&mut fixture.world, &won);
        let first = settles(&mut fixture);
        on_dungeon_settled(&mut fixture.world, &won);
        let again = settles(&mut fixture);

        assert_eq!(first, [(to_owner(), true, true, 90)]);
        assert_eq!(again, [(to_owner(), true, false, 90)]);
    }

    #[test]
    fn a_lost_or_left_fight_settles_unsuccessful_and_keeps_nothing() {
        let mut fixture = fixture();
        let dead = DungeonOutcome::Fail(FailReason::AllDead);

        for outcome in [dead, DungeonOutcome::Cancel] {
            let lost = settled(&fixture, outcome, &[OWNER]);
            on_dungeon_settled(&mut fixture.world, &lost);
        }

        let lost = settles(&mut fixture);
        let won = settled(&fixture, DungeonOutcome::Success, &[OWNER]);
        on_dungeon_settled(&mut fixture.world, &won);

        assert_eq!(
            lost,
            [(to_owner(), false, false, 0), (to_owner(), false, false, 0)]
        );
        assert_eq!(settles(&mut fixture), [(to_owner(), true, true, 90)]);
    }

    #[test]
    fn a_fight_whose_scene_goes_with_its_last_player_settles_unsuccessful() {
        let mut fixture = fixture();
        let mut instance = fixture
            .world
            .get_mut::<DungeonScene>(fixture.scene)
            .unwrap();
        instance.phase = DungeonPhase::Running;
        instance.players = vec![OWNER];
        let mut react = fixture.registry.build_react();

        despawn_scene(&mut fixture.world, fixture.scene);
        let routes = fixture.registry.routes();
        settle(
            &mut fixture.world,
            routes,
            &mut react,
            SettleLimits::default(),
        );

        assert_eq!(settles(&mut fixture), [(to_owner(), false, false, 0)]);
    }

    #[test]
    fn a_guest_in_the_fight_is_not_settled() {
        let mut fixture = fixture();
        join_guest(&mut fixture);
        fixture.world.resource_mut::<Outbox>().take();
        let won = settled(&fixture, DungeonOutcome::Success, &[OWNER, GUEST]);

        on_dungeon_settled(&mut fixture.world, &won);

        assert_eq!(settles(&mut fixture), [(to_owner(), true, true, 90)]);
    }

    fn stand_in_fight(fixture: &mut Fixture) {
        let scene_id = fixture
            .world
            .get::<DungeonScene>(fixture.scene)
            .unwrap()
            .def
            .scene_id;
        let presence = ScenePresence {
            scene: fixture.scene,
            scene_id,
            kind: SceneKind::Dungeon,
        };
        fixture.world.entity_mut(fixture.owner).insert(presence);
    }

    /// The contexts sent to the owner once a transfer to the scene they stand in is done.
    fn contexts(fixture: &mut Fixture) -> Vec<LeyLineChallengeContextNotify> {
        let arrived = TransferFinished {
            uid: OWNER,
            scene_id: SceneId(30_002),
            reason: TransferReason::DungeonEnter,
        };
        context::on_arrived(&mut fixture.world, &arrived);

        let sent = fixture.world.resource_mut::<Outbox>().take();
        let to_owner = sent.into_iter().filter(|out| out.to == to_owner());

        to_owner
            .filter_map(|out| LeyLineChallengeContextNotify::try_from(out.packet).ok())
            .collect()
    }

    #[test]
    fn an_arena_without_a_fight_gets_a_context_and_a_place_outside_none() {
        let mut fixture = fixture();
        let outside = contexts(&mut fixture);
        stand_in_fight(&mut fixture);
        let fighting = contexts(&mut fixture);
        let scene = fixture.scene;
        fixture.world.entity_mut(scene).remove::<ActivityDungeon>();

        let bare = contexts(&mut fixture);

        assert!(outside.is_empty() && fighting.is_empty());
        let difficulties: Vec<u32> = bare.iter().map(|context| context.difficulty).collect();
        assert_eq!(difficulties, [1]);
    }

    #[test]
    fn a_claim_after_leaving_the_fight_is_refused_as_outside_the_challenge() {
        let mut fixture = with_resin(30);
        pick(&mut fixture, RELIQUARY);
        stand_in_fight(&mut fixture);

        leave_world(&mut fixture.world, fixture.owner);
        let rsp = take(&mut fixture, ResinCostType::NORMAL);

        assert_eq!(rsp.retcode, Retcode::NOT_IN_LEY_LINE_CHALLENGE.0);
        assert_eq!(held(&fixture, RESIN), 30);
    }

    #[test]
    fn a_confirm_from_inside_the_fight_or_a_co_op_world_is_refused_with_the_mode_codes() {
        let mut fixture = fixture();
        let alone = refuse_from_here(&fixture.world, fixture.owner);
        stand_in_fight(&mut fixture);
        let inside = refuse_from_here(&fixture.world, fixture.owner);
        fixture
            .world
            .entity_mut(fixture.owner)
            .remove::<ScenePresence>();
        join_guest(&mut fixture);
        let co_op = refuse_from_here(&fixture.world, fixture.owner);

        assert_eq!(alone, Ok(()));
        assert_eq!(inside, Err(Retcode::IN_LEY_LINE_CHALLENGE));
        assert_eq!(
            co_op,
            Err(Retcode::LEY_LINE_CHALLENGE_MULTI_PLAYER_SINGLE_ENTER)
        );
    }

    const FIGHT_SCENE: SceneId = SceneId(30_002);
    const BOSSES: [MonsterId; 2] = [MonsterId(21_010_101), MonsterId(21_010_201)];
    const TITLE: u32 = 7452;

    /// Two bosses on difficulty 1, each a battlefield, and the worktop that starts them.
    fn fight_pack() -> ResourcePack {
        let mut pack = pack();
        let fight_row = |boss: u32, monster_id| LeyLineFightRow {
            schedule_id: SEASON,
            difficulty_id: 1,
            level_config_id: boss,
            monsters: vec![LeyLineFightMonster {
                round: 1,
                wave: 1,
                group_id: GroupId(230_002_001),
                config_id: ConfigId(1003),
                monster_id,
                level: 40,
                affix_ids: Vec::new(),
            }],
            ..LeyLineFightRow::default()
        };
        let fights = vec![fight_row(1, BOSSES[0]), fight_row(2, BOSSES[1])];
        let activity = NewActivityRow {
            activity_id: LEY_LINE,
            activity_type: TypeName::Known(NewActivityType::LeyLineChallenge),
            ..NewActivityRow::default()
        };
        pack.set_activity(ActivityTables {
            activities: Table::from_rows("activities", vec![activity]).unwrap(),
            ley_line: LeyLineTables {
                fights: Table::from_rows("fights", fights).unwrap(),
                ..ley_line_tables()
            },
            ..ActivityTables::default()
        });

        let monster = |id| MonsterRow { id, describe_id: 1, ..MonsterRow::default() };
        let describe = MonsterDescribeRow { id: 1, title_id: TITLE, special_name_lab_id: 1 };
        let name = MonsterSpecialNameRow { special_name_id: 2_814_701, special_name_lab_id: 1 };
        pack.set_monster(MonsterTables {
            monsters: Table::from_rows("monsters", Vec::from(BOSSES.map(monster))).unwrap(),
            describes: Table::from_rows("describes", vec![describe]).unwrap(),
            special_names: MultiTable::from_rows("names", vec![name]),
            ..MonsterTables::default()
        });

        let worktop = GadgetRow {
            id: PREPARE_GADGET,
            gadget_type: "Worktop".into(),
            ..GadgetRow::default()
        };
        let key = GadgetRow {
            id: GadgetId(73_051_002),
            json_name: PREPARE_KEY.into(),
            ..GadgetRow::default()
        };
        pack.set_gadget(GadgetTables {
            gadgets: Table::from_rows("gadgets", vec![worktop, key]).unwrap(),
            ..GadgetTables::default()
        });

        let scene = SceneRow {
            id: FIGHT_SCENE,
            scene_type: SceneType::Dungeon,
            ..SceneRow::default()
        };
        pack.set_scene(SceneTables {
            scenes: Table::from_rows("scenes", vec![scene]).unwrap(),
            ..SceneTables::default()
        });

        let dungeon = DungeonRow {
            id: DUNGEON,
            scene_id: FIGHT_SCENE,
            ..DungeonRow::default()
        };
        let gallery = |id, kind: &str| GalleryRow {
            id,
            gallery_type: kind.into(),
            scene_id: FIGHT_SCENE,
            is_enable_single_prepare: true,
            single_prepare_secs: 9999,
            ..GalleryRow::default()
        };
        let prepare = GalleryRow {
            is_enable_single_prepare: false,
            ..gallery(83_301, "GALLERY_TYPE_LEY_LINE_CHALLENGE_PREPARE")
        };
        let battle = gallery(83_302, "GALLERY_TYPE_LEY_LINE_CHALLENGE_BATTLE");
        pack.set_dungeon(DungeonTables {
            dungeons: Table::from_rows("dungeons", vec![dungeon]).unwrap(),
            galleries: Table::from_rows("galleries", vec![prepare, battle]).unwrap(),
            ..DungeonTables::default()
        });

        pack
    }

    /// The owner standing in a running fight of `fight_pack`, its first battlefield prepared.
    fn running_fight() -> Fixture {
        let registry = crate::GameBuilder::stock().assemble().unwrap().registry;
        let mut fixture = fixture_of(Arc::new(registry), fight_pack(), |world, instance| {
            let layout = SceneLayout {
                begin: Vec2::default(),
                size: Vec2::new(1000.0, 1000.0),
                born_pos: Vec3::new(512.0, 250.0, 500.0),
                born_rot: Vec3::ZERO,
                die_y: 0.0,
            };
            let mut layouts = world.resource_mut::<SceneLayouts>();
            Arc::make_mut(&mut layouts.0).insert(FIGHT_SCENE, layout);
            let scene = get_or_spawn_scene_of_kind(world, FIGHT_SCENE, SceneKind::Dungeon).unwrap();
            world.entity_mut(scene).insert(instance);
            scene
        });
        stand_in_fight(&mut fixture);
        let started = DungeonStarted {
            scene: fixture.scene,
            dungeon_id: DUNGEON,
            players: vec![OWNER],
        };
        on_dungeon_started(&mut fixture.world, &started);
        fixture
    }

    fn run_events(fixture: &mut Fixture) {
        let mut react = fixture.registry.build_react();
        let registry = fixture.registry.clone();
        settle(
            &mut fixture.world,
            registry.routes(),
            &mut react,
            SettleLimits::default(),
        );
    }

    fn wait_prepare(fixture: &mut Fixture) {
        let now = fixture.world.resource::<WallClock>().now();
        let later = UnixMillis(now.0 + 2_000);
        fixture.world.insert_resource(WallClock::new(later));
        advance_clocks(&mut fixture.world);
        fire_due(&mut fixture.world, &mut |_| {});
        run_events(fixture);
    }

    fn progress(fixture: &Fixture) -> &FightProgress {
        &fixture.world.resource::<FightBosses>().0[&fixture.scene]
    }

    /// Presses the worktop's option and waits the gallery's prepare out.
    fn press(fixture: &mut Fixture) {
        let selected = WorktopSelected {
            uid: OWNER,
            gadget_id: PREPARE_GADGET,
            group_id: GroupId(0),
            config_id: ConfigId(0),
            option: START_OPTION,
        };
        emit(&mut fixture.world, selected);
        run_events(fixture);
        wait_prepare(fixture);
    }

    fn stages(fixture: &mut Fixture) -> Vec<LeyLineChallengeStage> {
        let sent = fixture.world.resource_mut::<Outbox>().take();
        let stage = |out: Outbound| LeyLineChallengeContextNotify::try_from(out.packet).ok();
        sent.into_iter()
            .filter_map(stage)
            .map(|context| context.stage)
            .collect()
    }

    #[test]
    fn the_context_names_the_battle_stage_only_while_a_boss_fights() {
        let mut fixture = running_fight();
        let mut instance = fixture
            .world
            .get_mut::<DungeonScene>(fixture.scene)
            .unwrap();
        instance.players = vec![OWNER];
        fixture.world.resource_mut::<Outbox>().take();

        press(&mut fixture);
        let fighting = stages(&mut fixture);
        kill_boss(&mut fixture);
        let between = stages(&mut fixture);

        // Once before the gallery and the boss, once with them.
        assert_eq!(fighting, [LeyLineChallengeStage::BATTLE; 2]);
        assert_eq!(between, [LeyLineChallengeStage::PREPARE]);
    }

    /// Runs one of the client's requests as its registered handler.
    fn ask<M: Command + 'static>(fixture: &mut Fixture, request: M) {
        let ctx = ctx(fixture);
        let registry = fixture.registry.clone();
        let Some(Handler::Notify(handler)) = registry.handler(M::KIND) else {
            panic!("{:?} has no notify handler", M::KIND);
        };
        handler(&mut fixture.world, &ctx, request.into());
        run_events(fixture);
    }

    #[test]
    fn a_retried_battlefield_waits_again_for_the_same_boss() {
        let mut fixture = running_fight();
        press(&mut fixture);
        let (boss, _) = progress(&fixture).alive.expect("a boss fights");

        retry_battlefield(&mut fixture.world, fixture.scene);
        run_events(&mut fixture);

        assert!(fixture.world.get::<InScene>(boss).is_none());
        let waiting = progress(&fixture);
        assert!(waiting.prepare.is_some() && waiting.alive.is_none());
        assert_eq!((waiting.round(), waiting.battlefields()), (1, 2));

        press(&mut fixture);
        let (boss, _) = progress(&fixture).alive.expect("the boss is back");
        let monster = fixture.world.get::<Monster>(boss).unwrap();
        assert_eq!(monster.monster_id, BOSSES[0]);
    }

    #[test]
    fn a_running_battlefield_shows_its_challenge_until_the_boss_dies() {
        use open_shen_proto::game::{DungeonChallengeBeginNotify, DungeonChallengeFinishNotify};

        let mut fixture = running_fight();
        let mut instance = fixture
            .world
            .get_mut::<DungeonScene>(fixture.scene)
            .unwrap();
        instance.players = vec![OWNER];
        fixture.world.resource_mut::<Outbox>().take();

        press(&mut fixture);
        let sent = fixture.world.resource_mut::<Outbox>().take();
        let begun = sent
            .into_iter()
            .find_map(|out| DungeonChallengeBeginNotify::try_from(out.packet).ok())
            .unwrap();
        assert_eq!(begun.param_list, [1, 600]);
        assert_eq!(begun.uid_list, [OWNER.0]);

        kill_boss(&mut fixture);
        let sent = fixture.world.resource_mut::<Outbox>().take();
        let finished = sent
            .into_iter()
            .find_map(|out| DungeonChallengeFinishNotify::try_from(out.packet).ok());
        assert!(finished.unwrap().is_success);
    }

    #[test]
    fn the_context_lists_a_team_and_a_record_for_each_battlefield() {
        let avatar = ShownAvatar {
            avatar_id: AvatarId(10_000_005),
            guid: Guid(7),
            level: 90,
        };
        let teams = vec![vec![avatar], vec![avatar], Vec::new()];

        let info = player_info(OWNER, &teams);
        let records = battlefield_records(OWNER, &teams, &[30]);

        assert_eq!((info.uid, info.team_info_list.len()), (OWNER.0, 3));
        assert_eq!(
            info.team_info_list[0].avatar_info_list[0].avatar_id,
            10_000_005
        );
        assert_eq!(records.len(), 3);
        assert!(records[0].is_finished && !records[1].is_finished);
        assert_eq!((records[0].round, records[0].cost_time), (1, 30));
        assert_eq!(records[0].team_info_list[0].avatar_info_list[0].level, 90);
    }

    #[test]
    fn a_round_start_opens_the_prepared_battlefield_and_a_restart_prepares_it_again() {
        use open_shen_proto::game::{
            LeyLineChallengeRestartBattleReq, LeyLineChallengeStartRoundReq,
        };

        let mut fixture = running_fight();
        ask(&mut fixture, LeyLineChallengeRestartBattleReq::default());
        assert!(progress(&fixture).prepare.is_some());

        ask(&mut fixture, LeyLineChallengeStartRoundReq::default());
        wait_prepare(&mut fixture);
        assert!(progress(&fixture).alive.is_some());

        ask(&mut fixture, LeyLineChallengeRestartBattleReq::default());
        assert!(progress(&fixture).prepare.is_some());
    }

    #[test]
    fn a_round_start_is_answered_by_the_reply_that_closes_the_key_page() {
        use open_shen_proto::game::{LeyLineChallengeChangeTeamRsp, LeyLineChallengeStartRoundReq};

        let mut fixture = running_fight();
        fixture.world.resource_mut::<Outbox>().take();
        ask(&mut fixture, LeyLineChallengeStartRoundReq::default());

        let sent = fixture.world.resource_mut::<Outbox>().take();
        let replies = sent
            .iter()
            .filter(|out| out.packet.kind() == LeyLineChallengeChangeTeamRsp::KIND);
        assert_eq!(replies.count(), 1);
    }

    #[test]
    fn a_team_change_leaves_the_battlefield_prepared() {
        use open_shen_proto::game::{LeyLineChallengeChangeTeamReq, LeyLineChallengeChangeTeamRsp};

        let mut fixture = running_fight();
        let ctx = ctx(&fixture);
        let registry = fixture.registry.clone();
        let Some(Handler::Request(handler)) = registry.handler(LeyLineChallengeChangeTeamReq::KIND)
        else {
            panic!("the team change has no request handler");
        };
        let request = LeyLineChallengeChangeTeamReq::default();
        let reply = handler(&mut fixture.world, &ctx, request.into());

        let reply = LeyLineChallengeChangeTeamRsp::try_from(reply).unwrap();
        assert_eq!(reply.retcode, Retcode::SUCC.0);
        assert!(progress(&fixture).prepare.is_some());
    }

    #[test]
    fn giving_up_settles_the_fight_as_left() {
        use open_shen_proto::game::LeyLineChallengeQuitBattleReq;

        let mut fixture = running_fight();
        let mut instance = fixture
            .world
            .get_mut::<DungeonScene>(fixture.scene)
            .unwrap();
        instance.players = vec![OWNER];
        instance.phase = DungeonPhase::Running;
        press(&mut fixture);
        fixture.world.resource_mut::<Outbox>().take();

        ask(&mut fixture, LeyLineChallengeQuitBattleReq::default());

        assert_eq!(stages(&mut fixture), [LeyLineChallengeStage::PREPARE]);
        let fights = fixture.world.resource::<FightBosses>();
        assert!(!fights.0.contains_key(&fixture.scene));
    }

    fn kill_boss(fixture: &mut Fixture) {
        let (boss, _) = progress(fixture).alive.expect("a boss fights");
        kill_monster(&mut fixture.world, boss, None);
        run_events(fixture);
    }

    #[test]
    fn each_battlefield_waits_for_its_worktop_and_its_boss_carries_a_title() {
        let mut fixture = running_fight();
        let waiting = progress(&fixture);
        assert!(waiting.prepare.is_some() && waiting.alive.is_none());
        assert_eq!(waiting.round(), 1);
        let key = waiting.key.expect("the pack has the mode's key");

        press(&mut fixture);

        assert!(fixture.world.get::<InScene>(key).is_none());

        let fighting = progress(&fixture);
        assert!(fighting.prepare.is_none());
        let (boss, _) = fighting.alive.expect("the press brings the boss");
        let monster = fixture.world.get::<Monster>(boss).unwrap();
        assert_eq!((monster.monster_id, monster.title_id), (BOSSES[0], TITLE));

        kill_boss(&mut fixture);

        let next = progress(&fixture);
        assert!(next.prepare.is_some() && next.alive.is_none());
        assert_eq!(next.round(), 2);
    }

    #[test]
    fn the_last_boss_settles_the_fight_as_won() {
        let mut fixture = running_fight();
        press(&mut fixture);
        kill_boss(&mut fixture);
        press(&mut fixture);
        fixture.world.resource_mut::<Outbox>().take();

        kill_boss(&mut fixture);

        assert!(
            !fixture
                .world
                .resource::<FightBosses>()
                .0
                .contains_key(&fixture.scene)
        );
        let instance = fixture.world.get::<DungeonScene>(fixture.scene).unwrap();
        let won = DungeonPhase::Settled(DungeonOutcome::Success);
        assert_eq!(instance.phase, won);
    }

    #[cfg(feature = "world-play")]
    #[test]
    fn a_battlefield_runs_ten_minutes_and_loses_the_fight_when_they_run_out() {
        use open_shen_world_play::gallery::stop;
        use open_shen_world_play::{GalleryStage, SceneGalleries, StopReason};

        let mut fixture = running_fight();
        press(&mut fixture);
        let running = |fixture: &Fixture| {
            let held = fixture.world.get::<SceneGalleries>(fixture.scene);
            let held = held.map(|held| held.0.clone()).unwrap_or_default();
            held.into_iter()
                .map(|(id, entity)| (id.0, entity))
                .collect::<Vec<_>>()
        };
        let battle = running(&fixture);
        assert_eq!(battle.len(), 1);
        assert_eq!(battle[0].0, 83_302);
        let stage = fixture
            .world
            .get::<open_shen_world_play::Gallery>(battle[0].1)
            .unwrap()
            .stage;
        let GalleryStage::Started { start_s, end_s } = stage else {
            panic!("{stage:?}");
        };
        assert_eq!(end_s - start_s, 600);

        stop(&mut fixture.world, battle[0].1, StopReason::TimeUp, false);
        run_events(&mut fixture);

        let instance = fixture.world.get::<DungeonScene>(fixture.scene).unwrap();
        let lost = DungeonOutcome::Fail(FailReason::TimeOut);
        assert_eq!(instance.phase, DungeonPhase::Settled(lost));
        assert!(running(&fixture).is_empty());
    }
}
