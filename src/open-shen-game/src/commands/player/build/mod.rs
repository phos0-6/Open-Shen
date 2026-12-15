//! `build`: list an avatar's artifact builds, or give and equip one of them.

mod catalog;

use open_shen_commands::{
    ArgType, Args, CommandDef, Failure, LookupKey, Reply, TargetRule, arg, command, player, text,
};
use open_shen_ecs::prelude::{Entity, Equipment, GameData, ObjectGuid, World, target_uid};
use open_shen_player_core::avatar::by_id;
use open_shen_player_core::equip::{EquipSlot, check_takeoff, check_wear, takeoff, wear};
use open_shen_player_core::item::{ActionReason, check_grant, gm_set_rolls, grant};
use open_shen_proto::game::ActionReasonType;
use open_shen_types::{AvatarId, Guid, ItemCount, Uid};

use self::catalog::{Build, Character, Relic, catalog};
use crate::commands::line::handler::Handler;

/// `UI_AvatarIcon_Arlecchino`: the builds name avatars by what is left.
const AVATAR_ICON_PREFIX: &str = "UI_AvatarIcon_";

const RELIC_SLOTS: [EquipSlot; 5] = [
    EquipSlot::Bracer,
    EquipSlot::Necklace,
    EquipSlot::Shoes,
    EquipSlot::Ring,
    EquipSlot::Dress,
];

pub(in crate::commands) fn build() -> CommandDef<Handler> {
    let avatar = arg("avatar", ArgType::lookup(LookupKey::Avatar));
    let name = arg("build", ArgType::word("<build>"));

    command("build", "command.build")
        .summary("List an avatar's artifact builds, or give and equip one of them.")
        .target(TargetRule::Online)
        .then(player().then(avatar.optional(name).runs(Handler::World(run))))
}

fn run(world: &mut World, player: Entity, args: &Args) -> Result<Reply, Failure> {
    let uid = target_uid(world, player)?;
    let avatar_id = AvatarId(args.id("avatar")?);
    let character = character(world, avatar_id)?;
    let names = character.build_names().join(", ");
    if args.get("build").is_none() {
        return Ok(Reply::success(text!(
            "Builds of {name:value}: {names:value}.",
            name = character.name,
            names
        )));
    }

    let wanted = args.str("build")?;
    let build = character.build(wanted).ok_or_else(|| {
        Failure::not_found(format!(
            "{} has no build \"{wanted}\". Pick one of {names}.",
            character.name
        ))
    })?;

    let avatar = by_id(world, player, avatar_id).ok_or_else(|| {
        Failure::not_found(format!("Player {uid} does not own {}.", character.name))
    })?;
    let avatar_guid = world
        .get::<ObjectGuid>(avatar)
        .map(|guid| guid.0)
        .ok_or_else(|| Failure::not_found(format!("{} has no guid yet.", character.name)))?;
    let slots = build_slots(world, build)?;
    equip_build(world, player, uid, avatar, avatar_guid, build, &slots)?;

    Ok(Reply::success(text!(
        "Equipped {title:value} on {name:value} of player {uid:player}.",
        title = build.title,
        name = character.name,
        uid
    )))
}

fn character(world: &World, avatar_id: AvatarId) -> Result<&'static Character, Failure> {
    let data = &world.resource::<GameData>().0;
    let row = data
        .avatar()
        .avatars
        .get(avatar_id)
        .ok_or_else(|| Failure::not_found(format!("No avatar has the id {}.", avatar_id.0)))?;
    let icon = &row.icon_name;
    let icon = icon.strip_prefix(AVATAR_ICON_PREFIX).unwrap_or(icon);

    catalog().character(icon).ok_or_else(|| {
        Failure::not_found(format!("Avatar {} ({icon}) has no builds.", avatar_id.0))
    })
}

/// The slot of each relic, in order, refusing a relic the pack lacks or two in one slot.
fn build_slots(world: &World, build: &Build) -> Result<Vec<EquipSlot>, Failure> {
    let data = &world.resource::<GameData>().0;
    let mut slots = Vec::with_capacity(build.relics.len());
    for relic in &build.relics {
        let slot = data
            .item()
            .reliquaries
            .get(relic.item)
            .and_then(|row| EquipSlot::from_equip_type(row.equip_type))
            .ok_or_else(|| {
                Failure::not_found(format!("Item {} is not an artifact.", relic.item.0))
            })?;
        if slots.contains(&slot) {
            return Err(Failure::invalid(format!(
                "Build {} has two artifacts for one slot.",
                build.name
            )));
        }

        slots.push(slot);
    }

    Ok(slots)
}

/// Gives the build's relics, wears them in place of the worn ones and takes off the rest.
///
/// The replaced artifacts stay in the bag.
fn equip_build(
    world: &mut World,
    player: Entity,
    uid: Uid,
    avatar: Entity,
    avatar_guid: Guid,
    build: &Build,
    slots: &[EquipSlot],
) -> Result<(), Failure> {
    let reason = ActionReason::new(ActionReasonType::GM);
    let items: Vec<ItemCount> = build
        .relics
        .iter()
        .map(|relic| ItemCount { item: relic.item, count: 1 })
        .collect();
    check_grant(world, player, &items, reason).map_err(|retcode| {
        Failure::refused(format!(
            "Player {uid} cannot take the build's artifacts ({retcode:?}). Their bag may be full."
        ))
    })?;

    for relic in &build.relics {
        let guid = give_relic(world, player, uid, relic, reason)?;
        let plan = check_wear(world, player, avatar_guid, guid).map_err(|retcode| {
            Failure::refused(format!(
                "Artifact {} could not be worn ({retcode:?}).",
                relic.item.0
            ))
        })?;
        wear(world, plan);
    }

    take_off_unused(world, player, avatar, avatar_guid, slots);
    for slot in RELIC_SLOTS {
        crate::seam::send_equip_change(world, avatar, slot);
    }

    Ok(())
}

fn give_relic(
    world: &mut World,
    player: Entity,
    uid: Uid,
    relic: &Relic,
    reason: ActionReason,
) -> Result<Guid, Failure> {
    let report = grant(
        world,
        player,
        &[ItemCount { item: relic.item, count: 1 }],
        reason,
    );
    let guid = report
        .obtained
        .first()
        .and_then(|got| got.guid)
        .ok_or_else(|| {
            Failure::refused(format!(
                "Player {uid} was not given artifact {}. Their bag may be full.",
                relic.item.0
            ))
        })?;

    let level = relic.level + 1;
    let rolls = relic.append_props.clone();
    gm_set_rolls(world, player, guid, level, relic.main_prop, rolls).map_err(|error| {
        Failure::invalid(format!(
            "Artifact {}: {error}. It was added with random stats instead.",
            relic.item.0
        ))
    })?;

    Ok(guid)
}

/// Takes off whatever the avatar wears in a slot the build leaves empty.
fn take_off_unused(
    world: &mut World,
    player: Entity,
    avatar: Entity,
    avatar_guid: Guid,
    used: &[EquipSlot],
) {
    let worn = world.get::<Equipment>(avatar).copied().unwrap_or_default();
    for slot in RELIC_SLOTS.into_iter().filter(|slot| !used.contains(slot)) {
        let occupied = slot
            .relic_index()
            .is_some_and(|index| worn.relics[index].is_some());
        if !occupied {
            continue;
        }

        if let Ok(plan) = check_takeoff(world, player, avatar_guid, slot.code()) {
            takeoff(world, plan);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::testing::{TRAVELLER, refused, world_args};

    #[test]
    fn build_takes_the_target_an_avatar_and_an_optional_build() {
        let listed = world_args(build(), "build @s 10000901");
        let chosen = world_args(build(), "build @s 10000901 anemo");

        assert_eq!(listed.id("avatar"), Ok(TRAVELLER));
        assert!(listed.get("build").is_none());
        assert_eq!(chosen.str("build"), Ok("anemo"));
        for line in ["build", "build @s", "build @s 10000901 anemo extra"] {
            assert!(refused(build(), line).starts_with("Error: "), "{line}");
        }
    }
}
