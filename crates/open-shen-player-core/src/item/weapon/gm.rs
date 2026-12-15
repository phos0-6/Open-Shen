//! GM weapons: a new weapon's level and refinement, checked against its rows.

use open_shen_resources::ResourcePack;
use open_shen_types::ItemId;

use super::awaken::max_refinement;
use crate::item::EquipInit;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum GmWeaponError {
    #[error("item {0} is not a weapon")]
    NotWeapon(u32),
    #[error("this weapon reaches at most level {0}")]
    LevelOutOfRange(u32),
    #[error("this weapon refines at most to rank {0}")]
    RankOutOfRange(u32),
}

/// `rank` is the refinement players see, 1 to 5; a left out value stays as a new weapon has it.
///
/// The ascension is the lowest whose `unlockMaxLevel` reaches `level`, so level 80 is 80/80.
pub fn gm_weapon_init(
    pack: &ResourcePack,
    item: ItemId,
    level: Option<u32>,
    rank: Option<u32>,
) -> Result<EquipInit, GmWeaponError> {
    let row = pack
        .weapon()
        .weapons
        .get(item)
        .ok_or(GmWeaponError::NotWeapon(item.0))?;
    let promotes = pack.weapon().promotes.get(row.weapon_promote_id);
    let level = level.unwrap_or(1);
    let top_level = promotes
        .iter()
        .map(|promote| promote.unlock_max_level)
        .max()
        .unwrap_or(1);
    let promote_level = promotes
        .iter()
        .filter(|promote| promote.unlock_max_level >= level)
        .map(|promote| promote.promote_level)
        .min()
        .filter(|_| level > 0)
        .ok_or(GmWeaponError::LevelOutOfRange(top_level))?;

    let top_rank = max_refinement(pack, row) + 1;
    let rank = rank.unwrap_or(1);
    if rank == 0 || rank > top_rank {
        return Err(GmWeaponError::RankOutOfRange(top_rank));
    }

    Ok(EquipInit::Weapon { level, promote_level, refinement: rank - 1 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::basic::testing::{AQUILA_FAVONIA, DULL_BLADE, RELIC_NECKLACE, test_pack};

    fn init(
        item: ItemId,
        level: Option<u32>,
        rank: Option<u32>,
    ) -> Result<EquipInit, GmWeaponError> {
        gm_weapon_init(&test_pack(), item, level, rank)
    }

    fn weapon(level: u32, promote_level: u32, refinement: u32) -> Result<EquipInit, GmWeaponError> {
        Ok(EquipInit::Weapon { level, promote_level, refinement })
    }

    #[test]
    fn the_level_takes_the_lowest_ascension_that_reaches_it_and_the_rank_counts_from_one() {
        assert_eq!(init(AQUILA_FAVONIA, None, None), weapon(1, 0, 0));
        assert_eq!(init(AQUILA_FAVONIA, Some(20), Some(5)), weapon(20, 0, 4));
        assert_eq!(init(AQUILA_FAVONIA, Some(21), Some(2)), weapon(21, 1, 1));
        assert_eq!(init(AQUILA_FAVONIA, Some(40), None), weapon(40, 1, 0));
    }

    #[test]
    fn a_level_or_rank_past_the_rows_or_an_item_that_is_no_weapon_is_refused() {
        let past_level = init(AQUILA_FAVONIA, Some(41), None);
        let zero_level = init(AQUILA_FAVONIA, Some(0), None);
        let past_rank = init(AQUILA_FAVONIA, None, Some(6));
        let no_affix = init(DULL_BLADE, None, Some(2));
        let relic = init(RELIC_NECKLACE, Some(20), None);

        assert_eq!(past_level, Err(GmWeaponError::LevelOutOfRange(40)));
        assert_eq!(zero_level, Err(GmWeaponError::LevelOutOfRange(40)));
        assert_eq!(past_rank, Err(GmWeaponError::RankOutOfRange(5)));
        assert_eq!(no_affix, Err(GmWeaponError::RankOutOfRange(1)));
        assert_eq!(relic, Err(GmWeaponError::NotWeapon(RELIC_NECKLACE.0)));
    }
}
