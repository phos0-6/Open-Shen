//! `relic`: give a player an artifact with the level, main stat and sub stats asked for.

use open_shen_commands::{
    ArgType, Args, Failure, LookupKey, Reply, TargetRule, arg, command, player, text,
};
use open_shen_ecs::prelude::{Entity, GameData, World, WorldCommand, WorldExec, target_uid};
use open_shen_proto::game::ActionReasonType;
use open_shen_types::{FightProp, ItemCount, ItemId};

use crate::item::{ActionReason, gm_rewrite, grant};

const MAX_SUBS: usize = 4;

pub(super) fn relic() -> WorldCommand {
    let run: WorldExec = run;
    let subs = ArgType::repeat(ArgType::word("<stat>[:rolls]"), 1);

    command("relic", "command.relic")
        .summary("Give a player an artifact with a chosen level, main stat and sub stats.")
        .target(TargetRule::Online)
        .then(
            player().then(
                arg("item", ArgType::lookup(LookupKey::Item)).then(
                    arg("level", ArgType::int(0, 20)).then(
                        arg("main", ArgType::word("<main stat>"))
                            .optional(arg("subs", subs))
                            .runs(run),
                    ),
                ),
            ),
        )
}

/// `cr`, `cd`, `atk%`, `hp`, `pyro`: the short names, else any `FightProp` name.
fn stat(word: &str) -> Result<FightProp, Failure> {
    let prop = match word.to_ascii_lowercase().as_str() {
        "hp" => FightProp::Hp,
        "hp%" => FightProp::HpPercent,
        "atk" => FightProp::Attack,
        "atk%" => FightProp::AttackPercent,
        "def" => FightProp::Defense,
        "def%" => FightProp::DefensePercent,
        "em" => FightProp::ElementMastery,
        "er" => FightProp::ChargeEfficiency,
        "cr" => FightProp::Critical,
        "cd" => FightProp::CriticalHurt,
        "heal" => FightProp::HealAdd,
        "phys" => FightProp::PhysicalAddHurt,
        "pyro" => FightProp::FireAddHurt,
        "electro" => FightProp::ElecAddHurt,
        "hydro" => FightProp::WaterAddHurt,
        "dendro" => FightProp::GrassAddHurt,
        "anemo" => FightProp::WindAddHurt,
        "geo" => FightProp::RockAddHurt,
        "cryo" => FightProp::IceAddHurt,
        _ => FightProp::from_name(word).ok_or_else(|| {
            Failure::invalid(format!(
                "\"{word}\" is not a stat. Use hp, hp%, atk, atk%, def, def%, em, er, cr, cd, \
                 heal, phys, pyro, electro, hydro, dendro, anemo, geo or cryo."
            ))
        })?,
    };

    Ok(prop)
}

/// `cr` or `cr:3`: a sub stat and, optionally, how many rolls go into it.
fn sub(word: &str) -> Result<(FightProp, Option<u32>), Failure> {
    let Some((name, rolls)) = word.split_once(':') else {
        return Ok((stat(word)?, None));
    };

    let rolls = rolls.parse().map_err(|_| {
        Failure::invalid(format!(
            "\"{word}\" is not a sub stat. Write it as cr or cr:3."
        ))
    })?;

    Ok((stat(name)?, Some(rolls)))
}

fn run(world: &mut World, player: Entity, args: &Args) -> Result<Reply, Failure> {
    let item = ItemId(args.id("item")?);
    let level = args.u32("level")? + 1;
    let main = stat(args.str("main")?)?;
    let mut subs = Vec::new();
    if args.get("subs").is_some() {
        for word in args.strs("subs")? {
            subs.push(sub(word)?);
        }
    }

    if subs.len() > MAX_SUBS {
        return Err(Failure::invalid(format!(
            "An artifact has at most {MAX_SUBS} sub stats."
        )));
    }

    let uid = target_uid(world, player)?;
    let data = world.resource::<GameData>().0.clone();
    if data.item().reliquaries.get(item).is_none() {
        return Err(Failure::not_found(format!(
            "Item {} is not an artifact.",
            item.0
        )));
    }

    let reason = ActionReason::new(ActionReasonType::GM);
    let report = grant(world, player, &[ItemCount { item, count: 1 }], reason);
    let Some(guid) = report.obtained.first().and_then(|got| got.guid) else {
        return Err(Failure::refused(format!(
            "Player {uid} was not given artifact {}. Their bag may be full.",
            item.0
        )));
    };

    gm_rewrite(world, player, guid, level, main, &subs).map_err(|error| {
        Failure::invalid(format!(
            "{error}. The artifact was added with random stats instead."
        ))
    })?;

    Ok(Reply::success(text!(
        "Gave artifact {item:value} to player {uid:player}.",
        item = item.0,
        uid
    )))
}
