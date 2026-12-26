//! Rewards raised past the official amounts, for a server meant to be played alone and faster.
//!
//! Ours (ACC-908, ACC-910), from `[game.boost]`. The default changes nothing.

use open_shen_ecs::prelude::*;
use open_shen_proto::game::ActionReasonType;
use open_shen_resources::ResourcePack;
use open_shen_types::{FightProp, ItemCount, ItemId, ItemLimitType};

use super::use_item::chest_choices;
use super::{ActionReason, Currency, ItemClass, classify, grant, stack_limit};

const PRIMOGEM: ItemId = Currency::Primogem.item_id();
const MORA: ItemId = Currency::Mora.item_id();
/// Wanderer's Advice, Adventurer's Experience and Hero's Wit.
const EXP_BOOKS: [ItemId; 3] = [ItemId(104_001), ItemId(104_002), ItemId(104_003)];

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct RewardBoost {
    pub chest: ChestBoost,
    pub ley_line: LeyLineBoost,
    pub explore: ExploreBoost,
    pub monster: MonsterBoost,
    pub daily: DailyBoost,
    pub abyss: AbyssBoost,
    pub resin: ResinBoost,
    pub relic: RelicBoost,
    pub battle_pass: BattlePassBoost,
    pub welkin: WelkinBoost,
}

/// `None` keeps the chest's own Primogems.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChestBoost {
    pub common: Option<u32>,
    pub exquisite: Option<u32>,
    pub precious: Option<u32>,
    pub luxurious: Option<u32>,
    /// Mora, books and materials times this; exp and weapons stay.
    pub items: u32,
    pub relics: u32,
}

impl Default for ChestBoost {
    fn default() -> Self {
        Self {
            common: None,
            exquisite: None,
            precious: None,
            luxurious: None,
            items: 1,
            relics: 1,
        }
    }
}

impl ChestBoost {
    pub fn is_on(&self) -> bool {
        *self != Self::default()
    }

    /// The roll with its Primogems replaced by `primogems` and the rest multiplied.
    pub fn apply(
        &self,
        data: &ResourcePack,
        items: &[ItemCount],
        primogems: Option<u32>,
    ) -> Vec<ItemCount> {
        let times = |item| match classify(data, item) {
            Some(ItemClass::Currency(Currency::Primogem)) => 1,
            Some(ItemClass::Currency(_) | ItemClass::Material) => self.items.max(1),
            Some(ItemClass::Reliquary) => self.relics.max(1),
            _ => 1,
        };
        let raised: Vec<ItemCount> = items
            .iter()
            .map(|line| ItemCount {
                item: line.item,
                count: line.count.saturating_mul(times(line.item)),
            })
            .collect();

        with_primogems(raised, primogems)
    }
}

/// Mora and character exp books of a ley line blossom times this.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LeyLineBoost {
    pub times: u32,
}

impl Default for LeyLineBoost {
    fn default() -> Self {
        Self { times: 1 }
    }
}

impl LeyLineBoost {
    /// Whether the boost is on; the exp a blossom gives stays official.
    pub fn apply(&self, items: &mut [ItemCount]) -> bool {
        if self.times <= 1 {
            return false;
        }

        let raised = |line: &&mut ItemCount| line.item == MORA || EXP_BOOKS.contains(&line.item);
        for line in items.iter_mut().filter(raised) {
            line.count = line.count.saturating_mul(self.times);
        }

        true
    }
}

/// Primogems of what a player opens on the map, `None` for the official amount.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExploreBoost {
    pub waypoint: Option<u32>,
    pub domain: Option<u32>,
    pub statue: Option<u32>,
    /// Each level a Statue of The Seven gains.
    pub statue_level: Option<u32>,
}

/// Materials a killed monster drops, and those of a boss's resin chest, times these.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonsterBoost {
    pub materials: u32,
    pub boss_materials: u32,
}

impl Default for MonsterBoost {
    fn default() -> Self {
        Self { materials: 1, boss_materials: 1 }
    }
}

/// `items` split into its materials, each times `times`, and the rest as rolled.
pub fn raise_materials(
    data: &ResourcePack,
    items: &[ItemCount],
    times: u32,
) -> (Vec<ItemCount>, Vec<ItemCount>) {
    let is_material = |line: &ItemCount| classify(data, line.item) == Some(ItemClass::Material);
    let (mut materials, rest): (Vec<_>, Vec<_>) = items.iter().copied().partition(is_material);
    for line in &mut materials {
        line.count = line.count.saturating_mul(times.max(1));
    }

    (materials, rest)
}

/// What a finished commission and Katheryne's bonus give, `None` for the official amount.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DailyBoost {
    pub commission: Option<u32>,
    pub bonus: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AbyssBoost {
    /// Chamber and star chest rewards times this.
    pub items: u32,
    /// Floor numbers whose star chests also hold elixirs.
    pub elixir_floors: Vec<u32>,
    /// By star chest: 3, 6 and 9 stars.
    pub elixirs: [u32; 3],
}

impl Default for AbyssBoost {
    fn default() -> Self {
        Self {
            items: 1,
            elixir_floors: Vec::new(),
            elixirs: [0; 3],
        }
    }
}

impl AbyssBoost {
    pub fn apply(&self, items: &mut [ItemCount]) {
        for line in items {
            line.count = line.count.saturating_mul(self.items.max(1));
        }
    }

    /// The elixirs of the star chests `taken..reached` of a floor, chests counted from 0.
    pub fn elixirs(&self, floor_index: u32, taken: u32, reached: u32) -> u32 {
        if !self.elixir_floors.contains(&floor_index) {
            return 0;
        }

        (0..)
            .zip(self.elixirs)
            .filter(|(chest, _)| (taken..reached).contains(chest))
            .map(|(_, count)| count)
            .sum()
    }

    /// A raised reward passes the tower's output caps, which are set for the official amounts.
    pub fn reason(&self, reason: ActionReason) -> ActionReason {
        match self.items > 1 {
            true => ActionReason { item_limit: ItemLimitType::NONE, ..reason },
            false => reason,
        }
    }
}

/// `None` keeps the pack's cap and minutes per point.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResinBoost {
    pub cap: Option<u32>,
    pub minutes: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RelicBoost {
    /// Times the weight of CRIT Rate and CRIT DMG, main stat, new sub stat and enhancement alike.
    pub crit_weight: u32,
    /// No limit on how often a set is defined in the Artifact Transmuter.
    pub unlimited_defines: bool,
}

impl Default for RelicBoost {
    fn default() -> Self {
        Self { crit_weight: 1, unlimited_defines: false }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BattlePassBoost {
    /// Every season starts with the Gnostic Hymn's track unlocked.
    pub premium: bool,
    /// Level rewards times this, weapons and the chests that offer them aside.
    pub times: u32,
}

impl Default for BattlePassBoost {
    fn default() -> Self {
        Self { premium: false, times: 1 }
    }
}

impl BattlePassBoost {
    pub fn is_raised(&self) -> bool {
        self.times > 1
    }

    pub fn apply(&self, data: &ResourcePack, items: &[ItemCount]) -> Vec<ItemCount> {
        let raise = |line: &ItemCount| {
            let count = line.count.saturating_mul(self.times.max(1));
            let is_raised = match classify(data, line.item) {
                Some(ItemClass::Currency(_) | ItemClass::Reliquary) => true,
                // More than the bag holds of an item, such as a name card, would refuse the claim.
                Some(ItemClass::Material) => {
                    count <= stack_limit(data, line.item) && !offers_weapon(data, line.item)
                }
                _ => false,
            };

            ItemCount {
                item: line.item,
                count: if is_raised { count } else { line.count },
            }
        };

        items.iter().map(raise).collect()
    }
}

fn offers_weapon(data: &ResourcePack, chest: ItemId) -> bool {
    chest_choices(data, chest)
        .into_iter()
        .any(|item| classify(data, item) == Some(ItemClass::Weapon))
}

/// The Blessing of the Welkin Moon, `None` for the official terms.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WelkinBoost {
    /// Mora its shop page takes, which sells it with `free_recharge` off too.
    pub price: Option<u32>,
    /// Primogems of each day.
    pub primogems: Option<u32>,
}

/// The boost of `world`, all off where none is set.
pub fn boost(world: &World) -> RewardBoost {
    world
        .get_resource::<RewardBoost>()
        .cloned()
        .unwrap_or_default()
}

/// The factor on a CRIT roll's weight, 1 for every other stat.
pub(super) fn crit_times(prop: FightProp, crit: u32) -> u32 {
    match prop {
        FightProp::Critical | FightProp::CriticalHurt => crit.max(1),
        _ => 1,
    }
}

/// `items` with their Primogems replaced by `amount`, first in the list.
pub fn with_primogems(items: Vec<ItemCount>, amount: Option<u32>) -> Vec<ItemCount> {
    let Some(count) = amount else {
        return items;
    };

    let primogems = (count > 0).then_some(ItemCount { item: PRIMOGEM, count });
    let rest = items.into_iter().filter(|line| line.item != PRIMOGEM);

    primogems.into_iter().chain(rest).collect()
}

/// `grant` with the Primogems set to `amount`, which skip the source's output cap.
pub fn grant_with_primogems(
    world: &mut World,
    player: Entity,
    items: Vec<ItemCount>,
    amount: Option<u32>,
    reason: ActionReason,
) -> Vec<ItemCount> {
    let items = with_primogems(items, amount);
    if amount.is_none() {
        grant(world, player, &items, reason);
        return items;
    }

    let (primogems, rest): (Vec<_>, Vec<_>) = items
        .iter()
        .copied()
        .partition(|line| line.item == PRIMOGEM);
    let uncapped = ActionReason { item_limit: ItemLimitType::NONE, ..reason };
    grant(world, player, &primogems, uncapped);
    if !rest.is_empty() {
        grant(world, player, &rest, reason);
    }

    items
}

/// The elixirs an Abyss star chest adds, and the transmuter itself for a player without one.
pub fn grant_elixirs(world: &mut World, player: Entity, elixirs: u32) {
    if elixirs == 0 {
        return;
    }

    let data = world.resource::<GameData>().0.clone();
    let Some(rules) = &data.item().reliquary_offer_rules else {
        return;
    };

    let mut items = vec![ItemCount { item: rules.elixir, count: elixirs }];
    if super::count(world, player, rules.widget) == 0 {
        items.push(ItemCount { item: rules.widget, count: 1 });
    }
    let reason = ActionReason::new(ActionReasonType::TOWER_FLOOR_STAR_REWARD);
    grant(world, player, &items, reason);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::basic::testing::{ELIXIR, Harness, RELIC, TRANSMUTER, UNCTION};
    use crate::item::count;

    const ADVENTURE_EXP: ItemId = ItemId(102);

    fn line(item: ItemId, count: u32) -> ItemCount {
        ItemCount { item, count }
    }

    #[test]
    fn a_boosted_chest_sets_its_primogems_and_multiplies_all_but_exp() {
        let harness = Harness::spawned();
        let data = harness.world.resource::<GameData>().0.clone();
        let boost = ChestBoost { items: 3, relics: 2, ..ChestBoost::default() };
        let rolled = [
            line(ADVENTURE_EXP, 20),
            line(PRIMOGEM, 2),
            line(MORA, 100),
            line(UNCTION, 1),
            line(RELIC, 1),
        ];

        let raised = boost.apply(&data, &rolled, Some(500));

        let expected = [
            line(PRIMOGEM, 500),
            line(ADVENTURE_EXP, 20),
            line(MORA, 300),
            line(UNCTION, 3),
            line(RELIC, 2),
        ];
        assert_eq!(raised, expected);
    }

    #[test]
    fn a_chest_without_primogems_gains_them_and_the_default_changes_nothing() {
        let harness = Harness::spawned();
        let data = harness.world.resource::<GameData>().0.clone();
        let rolled = [line(MORA, 100)];

        let off = ChestBoost::default();
        assert!(!off.is_on());
        assert_eq!(off.apply(&data, &rolled, None), rolled);

        let gained = off.apply(&data, &rolled, Some(1000));
        assert_eq!(gained, [line(PRIMOGEM, 1000), line(MORA, 100)]);
    }

    #[test]
    fn a_ley_line_boost_multiplies_mora_and_exp_books_alone() {
        let rolled = [
            line(MORA, 60_000),
            line(EXP_BOOKS[2], 4),
            line(ADVENTURE_EXP, 100),
            line(UNCTION, 1),
        ];

        let mut raised = rolled;
        assert!(LeyLineBoost { times: 100 }.apply(&mut raised));
        let expected = [
            line(MORA, 6_000_000),
            line(EXP_BOOKS[2], 400),
            line(ADVENTURE_EXP, 100),
            line(UNCTION, 1),
        ];
        assert_eq!(raised, expected);

        let mut official = rolled;
        assert!(!LeyLineBoost::default().apply(&mut official));
        assert_eq!(official, rolled);
    }

    #[test]
    fn raised_materials_leave_mora_exp_and_artifacts_as_rolled() {
        let harness = Harness::spawned();
        let data = harness.world.resource::<GameData>().0.clone();
        let rolled = [
            line(MORA, 100),
            line(UNCTION, 2),
            line(ADVENTURE_EXP, 20),
            line(RELIC, 1),
        ];

        let (materials, rest) = raise_materials(&data, &rolled, 3);

        assert_eq!(materials, [line(UNCTION, 6)]);
        assert_eq!(
            rest,
            [line(MORA, 100), line(ADVENTURE_EXP, 20), line(RELIC, 1)]
        );
    }

    #[test]
    fn each_star_chest_of_a_listed_floor_gives_its_elixirs_once() {
        let boost = AbyssBoost {
            items: 10,
            elixir_floors: vec![11, 12],
            elixirs: [1, 1, 2],
        };

        assert_eq!(boost.elixirs(12, 0, 3), 4);
        assert_eq!(boost.elixirs(11, 0, 1), 1);
        assert_eq!(boost.elixirs(11, 1, 3), 3);
        assert_eq!(boost.elixirs(11, 3, 3), 0);
        assert_eq!(boost.elixirs(10, 0, 3), 0);
    }

    #[test]
    fn the_first_elixirs_bring_the_transmuter_and_later_ones_do_not() {
        let mut harness = Harness::spawned();
        let player = harness.player;

        grant_elixirs(&mut harness.world, player, 1);
        grant_elixirs(&mut harness.world, player, 2);

        assert_eq!(count(&harness.world, player, ELIXIR), 3);
        assert_eq!(count(&harness.world, player, TRANSMUTER), 1);
    }
}
