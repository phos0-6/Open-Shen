//! `banner`: a player's own event wish for any five-star character or weapon (ours, ACC-909).

use open_shen_commands::{
    ArgType, Args, Failure, LookupKey, Reply, TargetRule, arg, command, literal, player, text,
};
use open_shen_ecs::prelude::{Entity, GameData, World, WorldCommand, WorldExec};
use open_shen_feature_gacha::pick::{PickError, PickOpened, pick_avatar, pick_item};
use open_shen_resources::{Lang, NameKind};
use open_shen_types::{AvatarId, ItemId};

pub(crate) fn banner() -> WorldCommand {
    let character: WorldExec = character;
    let weapon: WorldExec = weapon;

    command("banner", "command.banner")
        .summary("Open a five-star's event wish for a player, in place of the last one picked.")
        .target(TargetRule::Online)
        .then(
            literal("character")
                .summary("A lost 50/50 gives another limited character, and pity runs on.")
                .then(
                    player()
                        .then(arg("avatar", ArgType::lookup(LookupKey::Avatar)).runs(character)),
                ),
        )
        .then(
            literal("weapon")
                .summary("A lost 75/25 gives another limited weapon, and pity runs on.")
                .then(player().then(arg("item", ArgType::lookup(LookupKey::Item)).runs(weapon))),
        )
}

fn character(world: &mut World, player: Entity, args: &Args) -> Result<Reply, Failure> {
    let id = args.id("avatar")?;
    let opened = pick_avatar(world, player, AvatarId(id)).map_err(refused)?;

    Ok(reply(world, NameKind::Avatar, id, opened))
}

fn weapon(world: &mut World, player: Entity, args: &Args) -> Result<Reply, Failure> {
    let id = args.id("item")?;
    let opened = pick_item(world, player, ItemId(id)).map_err(refused)?;

    Ok(reply(world, NameKind::Item, id, opened))
}

fn refused(error: PickError) -> Failure {
    Failure::refused(match error {
        PickError::Off => {
            "Picked wishes are off on this server. Set pick_banner = true under [game.gacha]."
        }
        PickError::NoBanner => {
            "Only a five-star character other than the Traveler, or a five-star weapon, has an \
             event wish."
        }
    })
}

fn reply(world: &World, kind: NameKind, id: u32, opened: PickOpened) -> Reply {
    let data = &world.resource::<GameData>().0;
    let name = data.names().name(kind, Lang::En, id);
    let name = name.map_or_else(|| id.to_string(), str::to_owned);
    let line = text!(
        "Opened the event wish of {name:value}. Open the wish menu again to see it.",
        name
    );

    Reply::success(match opened.own_art {
        true => line,
        false => line.plain(" The pack knows no panel of its own, so it shows the newest one's."),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::line::handler::Handler;
    use crate::commands::testing::{refused as refused_line, world_args};

    #[test]
    fn banner_hands_its_world_the_named_avatar_or_weapon() {
        let command = || banner().map_runs(Handler::World);

        let character = world_args(command(), "banner character @s 10000089");
        let weapon = world_args(command(), "banner weapon @s 11513");

        assert_eq!(character.id("avatar"), Ok(10000089));
        assert_eq!(weapon.id("item"), Ok(11513));
        for line in ["banner", "banner character", "banner @s 10000089"] {
            let reply = refused_line(command(), line);
            assert!(reply.starts_with("Error: "), "{line}: {reply}");
        }
    }
}
