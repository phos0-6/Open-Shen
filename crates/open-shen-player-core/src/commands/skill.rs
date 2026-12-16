//! `skill`: set the talent levels of a player's active avatar, team or every avatar.

use open_shen_commands::{
    ArgType, Args, Failure, Reply, TargetRule, Text, arg, command, player, text,
};
use open_shen_ecs::prelude::{
    ActiveTeam, Avatar, Entity, World, WorldCommand, WorldExec, target_uid,
};

use crate::avatar::{SkillSlot, avatars, by_id, set_skill_level_by_gm};

/// 7.2's `CONST_VALUE_ACTIVE_SKILL_MAX_LEVEL`; the row itself is checked again on each skill.
const MAX_LEVEL: i64 = 10;
pub(super) const AVATARS: [&str; 3] = ["active", "team", "all"];
const SKILLS: [&str; 7] = ["1", "2", "3", "na", "e", "q", "all"];

pub(super) fn skill() -> WorldCommand {
    let run: WorldExec = run;

    command("skill", "command.skill")
        .summary("Set the talent levels of a player's active avatar, team or every avatar.")
        .target(TargetRule::Online)
        .then(
            player().then(
                arg("avatars", ArgType::choice(&AVATARS)).then(
                    arg("skills", ArgType::choice(&SKILLS))
                        .then(arg("level", ArgType::int(1, MAX_LEVEL)).runs(run)),
                ),
            ),
        )
}

fn slots(choice: &str) -> &'static [SkillSlot] {
    match choice {
        "1" | "na" => &[SkillSlot::Normal],
        "2" | "e" => &[SkillSlot::Elemental],
        "3" | "q" => &[SkillSlot::Burst],
        _ => &SkillSlot::ALL,
    }
}

fn slot_name(slot: SkillSlot) -> &'static str {
    match slot {
        SkillSlot::Normal => "normal attack",
        SkillSlot::Elemental => "elemental skill",
        SkillSlot::Burst => "elemental burst",
    }
}

/// Owned avatars only: a trial avatar in the team is left out.
pub(super) fn targets(world: &World, player: Entity, choice: &str) -> Vec<Entity> {
    let team = world.get::<ActiveTeam>(player);
    let picked = match choice {
        "active" => team.map(|team| vec![team.current]).unwrap_or_default(),
        "team" => team.map(|team| team.avatars.clone()).unwrap_or_default(),
        _ => avatars(world, player),
    };

    picked
        .into_iter()
        .filter(|avatar| {
            world
                .get::<Avatar>(*avatar)
                .is_some_and(|found| by_id(world, player, found.avatar_id) == Some(*avatar))
        })
        .collect()
}

/// A skill that cannot take the level is skipped with its reason; the others are still set.
fn run(world: &mut World, player: Entity, args: &Args) -> Result<Reply, Failure> {
    let uid = target_uid(world, player)?;
    let level = args.u32("level")?;
    let slots = slots(args.str("skills")?);
    let targets = targets(world, player, args.str("avatars")?);
    if targets.is_empty() {
        return Err(Failure::not_found(format!(
            "Player {uid} has no owned avatar there."
        )));
    }

    let mut set: i64 = 0;
    let mut skipped = Vec::new();
    for &avatar in &targets {
        let id = world
            .get::<Avatar>(avatar)
            .map_or(0, |found| found.avatar_id.0);
        for &slot in slots {
            match set_skill_level_by_gm(world, avatar, slot, level) {
                Ok(_) => set += 1,
                Err(error) => skipped.push(format!(
                    "Skipped the {} of avatar {id}: {error}.",
                    slot_name(slot)
                )),
            }
        }
    }

    if set == 0 {
        return Err(Failure::refused(skipped.join("\n")));
    }

    let line = Text::new()
        .plain("Set ")
        .counted(set, "skill", "skills")
        .plain(" of ")
        .counted(targets.len() as i64, "avatar", "avatars")
        .append(text!(
            " of player {uid:player} to level {level:value}.",
            uid,
            level
        ));

    Ok(skipped
        .into_iter()
        .fold(Reply::success(line), |reply, skip| reply.line(skip)))
}

#[cfg(test)]
mod tests {
    use open_shen_commands::{ArgValue, render};
    use open_shen_proto::game::ActionReasonType;

    use super::*;
    use crate::avatar::{AddNotify, AvatarDepots, obtain};
    use crate::basic::testing::{Harness, OTHER_AVATAR};

    fn args(avatars: &str, skills: &str, level: i64) -> Args {
        [
            ("avatars", ArgValue::Choice(avatars.into())),
            ("skills", ArgValue::Choice(skills.into())),
            ("level", ArgValue::Int(level)),
        ]
        .into_iter()
        .collect()
    }

    fn with_avatar() -> (Harness, Entity) {
        let mut harness = Harness::spawned();
        let player = harness.player;
        let reason = ActionReasonType::ADD_AVATAR;
        obtain(
            &mut harness.world,
            player,
            OTHER_AVATAR,
            reason,
            AddNotify::Skip,
        );
        harness.settle();
        harness.sent();
        let avatar = by_id(&harness.world, player, OTHER_AVATAR).unwrap();

        (harness, avatar)
    }

    fn ran(harness: &mut Harness, args: &Args) -> Result<String, String> {
        let player = harness.player;
        match run(&mut harness.world, player, args) {
            Ok(reply) => Ok(render::plain(&reply).join("\n")),
            Err(failure) => Err(failure.text.to_plain()),
        }
    }

    fn levels(harness: &Harness, avatar: Entity) -> Vec<u32> {
        let depots = harness.world.get::<AvatarDepots>(avatar).unwrap();
        depots
            .current_state()
            .unwrap()
            .skill_levels
            .values()
            .copied()
            .collect()
    }

    #[test]
    fn the_short_names_pick_one_slot_and_all_picks_three() {
        assert_eq!(slots("1"), slots("na"));
        assert_eq!(slots("e"), [SkillSlot::Elemental]);
        assert_eq!(slots("q"), [SkillSlot::Burst]);
        assert_eq!(slots("all"), SkillSlot::ALL);
    }

    #[test]
    fn every_skill_of_every_avatar_sets_what_it_can_and_names_the_rest() {
        let (mut harness, avatar) = with_avatar();

        let reply = ran(&mut harness, &args("all", "all", 2)).unwrap();

        let lines: Vec<&str> = reply.lines().collect();
        assert_eq!(
            lines[0],
            "Set 1 skill of 1 avatar of player 10001 to level 2."
        );
        assert_eq!(
            lines[1..],
            [
                "Skipped the elemental skill of avatar 10000901: the skill has no level 2.",
                "Skipped the elemental burst of avatar 10000901: the skill has no level 2.",
            ]
        );
        assert!(levels(&harness, avatar).contains(&2));
    }

    #[test]
    fn a_level_no_skill_can_take_is_refused() {
        let (mut harness, avatar) = with_avatar();
        let before = levels(&harness, avatar);

        let refused = ran(&mut harness, &args("all", "2", 5)).unwrap_err();

        let reply = "Skipped the elemental skill of avatar 10000901: the skill has no level 5.";
        assert_eq!(refused, reply);
        assert_eq!(levels(&harness, avatar), before);
    }
}
