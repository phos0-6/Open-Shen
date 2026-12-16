//! `element`: move a player's Traveler to another element, as a Statue of The Seven does.

use open_shen_commands::{
    ArgType, Args, CommandDef, Failure, Reply, TargetRule, arg, command, player, text,
};
use open_shen_ecs::prelude::{Entity, World, target_uid};
use open_shen_player_core::avatar::{change_element, check_avatar_element, traveler};
use open_shen_proto::game::Retcode;
use open_shen_types::ElementType;
use open_shen_world_combat::zero_energy;

use crate::commands::line::handler::Handler;

const ELEMENTS: [&str; 7] = ["anemo", "geo", "electro", "dendro", "hydro", "pyro", "cryo"];

pub(in crate::commands) fn element() -> CommandDef<Handler> {
    command("element", "command.element")
        .summary("Move a player's Traveler to another element, as a Statue of The Seven does.")
        .target(TargetRule::Online)
        .then(player().then(arg("element", ArgType::choice(&ELEMENTS)).runs(Handler::World(run))))
}

/// `None` for a name outside `ELEMENTS`.
fn element_type(name: &str) -> ElementType {
    match name {
        "anemo" => ElementType::Wind,
        "geo" => ElementType::Rock,
        "electro" => ElementType::Electric,
        "dendro" => ElementType::Grass,
        "hydro" => ElementType::Water,
        "pyro" => ElementType::Fire,
        "cryo" => ElementType::Ice,
        _ => ElementType::None,
    }
}

/// The statue's change without the statue: no area or scene check, the old energy zeroed first.
fn run(world: &mut World, player: Entity, args: &Args) -> Result<Reply, Failure> {
    let uid = target_uid(world, player)?;
    let name = args.str("element")?;
    let avatar = traveler(world, player)
        .ok_or_else(|| Failure::not_found(format!("Player {uid} has no Traveler.")))?;

    let plan = check_avatar_element(world, avatar, element_type(name)).map_err(|retcode| {
        if retcode == Retcode::SKILL_DEPOT_IS_THE_SAME {
            Failure::refused(format!("The Traveler of player {uid} is {name} already."))
        } else {
            Failure::refused(format!(
                "The Traveler of player {uid} has no {name} skill depot in the pack."
            ))
        }
    })?;

    zero_energy(world, plan.avatar());
    change_element(world, plan);

    Ok(Reply::success(text!(
        "Moved the Traveler of player {uid:player} to {name:value}.",
        uid,
        name
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_listed_name_reads_as_its_element() {
        let read: Vec<ElementType> = ELEMENTS.iter().map(|name| element_type(name)).collect();

        let elements = [
            ElementType::Wind,
            ElementType::Rock,
            ElementType::Electric,
            ElementType::Grass,
            ElementType::Water,
            ElementType::Fire,
            ElementType::Ice,
        ];
        assert_eq!(read, elements);
        assert_eq!(element_type("frozen"), ElementType::None);
    }
}
