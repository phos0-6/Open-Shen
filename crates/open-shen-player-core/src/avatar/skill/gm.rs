//! GM skill levels: any level up to the cap, lower than the current one included, for free.

use open_shen_ecs::prelude::*;
use open_shen_proto::game::AvatarSkillChangeNotify;
use open_shen_resources::AvatarSkillDepotRow;
use open_shen_types::SkillId;

use super::active_skill_max_level;
use crate::avatar::{AvatarDepots, info, props};
use crate::event::{PlayerEventKind, emit_player};

/// The talent page's three levelled skills, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkillSlot {
    Normal,
    Elemental,
    Burst,
}

impl SkillSlot {
    pub const ALL: [Self; 3] = [Self::Normal, Self::Elemental, Self::Burst];

    fn skill(self, depot: &AvatarSkillDepotRow) -> Option<SkillId> {
        let skill = match self {
            Self::Normal => depot.skills.first().copied(),
            Self::Elemental => depot.skills.get(1).copied(),
            Self::Burst => Some(depot.energy_skill),
        };

        skill.filter(|skill| skill.0 != 0)
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SkillGmError {
    #[error("the avatar has no current skill depot")]
    NoDepot,
    #[error("the depot has no levelled skill in that slot")]
    NoSkill,
    #[error("level must be in 1..={0}")]
    OutOfRange(u32),
    #[error("the skill has no level {0}")]
    NoLevel(u32),
}

/// Answers the old and new level; the ascension a level needs is not checked.
pub fn set_skill_level_by_gm(
    world: &mut World,
    avatar: Entity,
    slot: SkillSlot,
    level: u32,
) -> Result<(u32, u32), SkillGmError> {
    let max = active_skill_max_level(world);
    if level == 0 || level > max {
        return Err(SkillGmError::OutOfRange(max));
    }

    let mut depots = world
        .get::<AvatarDepots>(avatar)
        .cloned()
        .ok_or(SkillGmError::NoDepot)?;
    let current = depots.current;
    let data = world.resource::<GameData>().0.clone();
    let tables = data.avatar();
    let row = tables
        .skill_depots
        .get(current)
        .ok_or(SkillGmError::NoDepot)?;
    let skill = slot.skill(row).ok_or(SkillGmError::NoSkill)?;
    let group = tables
        .skills
        .get(skill)
        .map_or(0, |row| row.proud_skill_group_id);
    if group == 0 {
        return Err(SkillGmError::NoSkill);
    }

    let has_level = tables
        .proud_skills
        .iter()
        .any(|row| row.proud_skill_group_id == group && row.level == level);
    if !has_level {
        return Err(SkillGmError::NoLevel(level));
    }

    let held = depots
        .depots
        .get_mut(&current)
        .and_then(|state| state.skill_levels.get_mut(&skill))
        .ok_or(SkillGmError::NoSkill)?;
    let old_level = std::mem::replace(held, level);
    if old_level == level {
        return Ok((old_level, level));
    }

    world.entity_mut(avatar).insert(depots);
    props::rebuild_talent(world, avatar);
    info::write_scene_info(world, avatar);

    let (Some((player, uid)), Some(guid)) = (
        owner_of(world, avatar),
        world.get::<ObjectGuid>(avatar).map(|guid| guid.0),
    ) else {
        return Ok((old_level, level));
    };

    let notify = AvatarSkillChangeNotify {
        avatar_guid: guid.0,
        entity_id: info::entity_id(world, avatar),
        skill_depot_id: current.0,
        avatar_skill_id: skill.0,
        old_level,
        cur_level: level,
        ..Default::default()
    };

    send(world, Recipient::Player(uid), notify);
    if level > old_level {
        let kind = PlayerEventKind::SkillUpgraded { guid, skill, level };
        emit_player(world, player, kind);
    }

    Ok((old_level, level))
}

#[cfg(test)]
mod tests {
    use open_shen_proto::game::ActionReasonType;
    use open_shen_types::Guid;

    use super::*;
    use crate::avatar::{AddNotify, ObtainOutcome, by_id, obtain};
    use crate::basic::testing::{Harness, OTHER_AVATAR};

    /// `OTHER_AVATAR`'s `skills[0]`, with proud rows at levels 1 to 3, the third at ascension 1.
    const ATTACK: SkillId = SkillId(90031);

    fn with_avatar() -> (Harness, Entity, Guid) {
        let mut harness = Harness::spawned();
        let player = harness.player;
        let reason = ActionReasonType::ADD_AVATAR;
        let outcome = obtain(
            &mut harness.world,
            player,
            OTHER_AVATAR,
            reason,
            AddNotify::Skip,
        );
        let ObtainOutcome::Created { guid } = outcome else {
            panic!("no avatar: {outcome:?}");
        };

        harness.settle();
        harness.sent();
        let avatar = by_id(&harness.world, player, OTHER_AVATAR).unwrap();

        (harness, avatar, guid)
    }

    fn level_of(harness: &Harness, avatar: Entity) -> u32 {
        let depots = harness.world.get::<AvatarDepots>(avatar).unwrap();
        depots.current_state().unwrap().skill_levels[&ATTACK]
    }

    fn changes(harness: &mut Harness) -> Vec<(u32, u32)> {
        harness
            .sent()
            .into_iter()
            .filter_map(|packet| AvatarSkillChangeNotify::try_from(packet).ok())
            .map(|change| (change.old_level, change.cur_level))
            .collect()
    }

    #[test]
    fn a_gm_level_skips_the_ascension_and_can_be_lowered_again() {
        let (mut harness, avatar, guid) = with_avatar();

        let raised = set_skill_level_by_gm(&mut harness.world, avatar, SkillSlot::Normal, 3);
        assert_eq!(raised, Ok((1, 3)));
        assert_eq!(changes(&mut harness), [(1, 3)]);
        harness.settle();
        let upgraded = PlayerEventKind::SkillUpgraded { guid, skill: ATTACK, level: 3 };
        assert!(harness.events().contains(&upgraded));

        let lowered = set_skill_level_by_gm(&mut harness.world, avatar, SkillSlot::Normal, 2);
        assert_eq!(lowered, Ok((3, 2)));
        assert_eq!(changes(&mut harness), [(3, 2)]);
        assert_eq!(level_of(&harness, avatar), 2);
        let scene = &harness.world.get::<AvatarSceneInfo>(avatar).unwrap().0;
        assert_eq!(scene.skill_level_map[&ATTACK.0], 2);
    }

    #[test]
    fn the_same_level_sends_nothing() {
        let (mut harness, avatar, _) = with_avatar();

        let kept = set_skill_level_by_gm(&mut harness.world, avatar, SkillSlot::Normal, 1);

        assert_eq!(kept, Ok((1, 1)));
        assert!(changes(&mut harness).is_empty());
    }

    #[test]
    fn a_level_past_the_cap_or_without_its_row_is_refused_and_changes_nothing() {
        let (mut harness, avatar, _) = with_avatar();
        let world = &mut harness.world;

        let zero = set_skill_level_by_gm(world, avatar, SkillSlot::Normal, 0);
        let past = set_skill_level_by_gm(world, avatar, SkillSlot::Normal, 11);
        let no_row = set_skill_level_by_gm(world, avatar, SkillSlot::Normal, 4);
        let burst = set_skill_level_by_gm(world, avatar, SkillSlot::Burst, 2);

        assert_eq!(zero, Err(SkillGmError::OutOfRange(10)));
        assert_eq!(past, Err(SkillGmError::OutOfRange(10)));
        assert_eq!(no_row, Err(SkillGmError::NoLevel(4)));
        assert_eq!(burst, Err(SkillGmError::NoLevel(2)));
        assert_eq!(level_of(&harness, avatar), 1);
        assert!(changes(&mut harness).is_empty());
    }
}
