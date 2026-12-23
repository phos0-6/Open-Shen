//! Stygian Onslaught's battlefield gallery with its time limit.
//!
//! The preparation's gallery stays off: its team ability bars skills.

use open_shen_ecs::prelude::*;
use open_shen_feature_activity::ActivityDungeon;
use open_shen_proto::game::SceneGalleryInfo;
use open_shen_world_dungeon::{DungeonOutcome, DungeonScene, FailReason, settle};
use open_shen_world_play::gallery::{scene_info, start_timed_for, stop};
use open_shen_world_play::{
    GalleryId, GalleryKind, GallerySettled, GalleryStarted, SceneGalleries, StopReason,
};
use open_shen_world_scene::scene::players_in_scene;
use tracing::{debug, warn};

use super::ley_line::{TIME_LIMIT_S, begin_fight};

/// The seconds between a battlefield's start and its boss, for the client to put its pages away.
const PREPARE_S: u32 = 2;

pub(in crate::seam) fn register(r: &mut Registrar) {
    r.on_event(on_gallery_started);
    r.on_event(on_gallery_settled);
}

/// The battlefield's gallery with its prepare and its time limit, which the gallery rows do not name.
///
/// Its start brings the boss; false when none runs.
pub(super) fn start_battle(world: &mut World, scene: Entity) -> bool {
    let Some(id) = battle_gallery(world, scene) else {
        warn!("ley line scene has no battle gallery, the battlefield runs without a clock");
        return false;
    };

    let players = players_in_scene(world, scene);
    match start_timed_for(world, scene, id, players, PREPARE_S, TIME_LIMIT_S) {
        Ok(_) => {
            debug!("ley line gallery {} prepares", id.0);
            true
        }
        Err(error) => {
            warn!("ley line gallery {} not started: {error}", id.0);
            false
        }
    }
}

/// Stops the scene's galleries.
pub(super) fn stop_all(world: &mut World, scene: Entity, success: bool) {
    let reason = if success {
        StopReason::LuaSuccess
    } else {
        StopReason::LuaFail
    };

    let galleries: Vec<Entity> = running(world, scene).collect();
    for gallery in galleries {
        stop(world, gallery, reason, false);
    }
}

/// The scene's gallery as the fight context carries it.
pub(super) fn gallery_info(world: &World, scene: Entity) -> Option<SceneGalleryInfo> {
    let gallery = running(world, scene).next()?;
    scene_info(world, gallery)
}

fn running(world: &World, scene: Entity) -> impl Iterator<Item = Entity> + use<> {
    let galleries = world
        .get::<SceneGalleries>(scene)
        .map(|held| held.0.values().copied().collect::<Vec<_>>())
        .unwrap_or_default();
    galleries.into_iter()
}

/// The fight scene's own battle gallery.
fn battle_gallery(world: &World, scene: Entity) -> Option<GalleryId> {
    let scene_id = world.get::<DungeonScene>(scene)?.def.scene_id;
    let galleries = &world.resource::<GameData>().0.dungeon().galleries;
    let mut rows = galleries.iter();
    let row = rows.find(|row| {
        row.scene_id == scene_id
            && GalleryKind::from_name(&row.gallery_type) == GalleryKind::LeyLineChallengeBattle
    });
    row.map(|row| GalleryId(row.id))
}

fn on_gallery_started(world: &mut World, event: &GalleryStarted) {
    begin_fight(world, event.scene);
}

/// A battlefield whose time runs out, or that the client gives up, loses the fight.
fn on_gallery_settled(world: &mut World, event: &GallerySettled) {
    let context = world.get::<ActivityDungeon>(event.scene);
    if !matches!(context, Some(ActivityDungeon::LeyLine(_))) {
        return;
    }

    let fail = match event.result.reason {
        StopReason::TimeUp => FailReason::TimeOut,
        StopReason::ClientInterrupt => FailReason::Quit,
        _ => return,
    };

    debug!(
        "ley line gallery {} ended the fight: {fail:?}",
        event.gallery_id.0
    );
    settle(world, event.scene, DungeonOutcome::Fail(fail));
}
