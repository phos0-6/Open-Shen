//! Event wishes a player picks for itself: any five-star, a lost 50/50 giving another limited one.
//!
//! Ours (ACC-909), off unless `[game.gacha] pick_banner` is on. Everything but the five-star up
//! item and the panel art comes from the newest whole event row, so pity runs on across picks.

use std::collections::{BTreeMap, BTreeSet};

use open_shen_ecs::prelude::*;
use open_shen_player_core::intent::RequestSave;
use open_shen_resources::{
    AvatarIdentityType, GachaBannerRow, GachaPoolRow, GachaTables, QualityType, ResourcePack,
};
use open_shen_types::{AvatarId, ItemId, UnixMillis};
use tracing::warn;

use crate::banner::{BannerEntry, BannerOverrides, BannerSet, PERMANENT_END, check_draws};
use crate::handlers::notify_simple_info;
use crate::state::GachaState;
use crate::types::{GachaItemType, GachaType, Rarity};
use crate::wish::card::client_item;

/// Added to the picked item's id, clear of every schedule id the client knows.
const SCHEDULE_BASE: u32 = 900_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PickKind {
    Character,
    Weapon,
}

impl PickKind {
    const ALL: [Self; 2] = [Self::Character, Self::Weapon];

    /// The wish the pick opens under.
    const fn gacha_type(self) -> GachaType {
        match self {
            Self::Character => GachaType::ActivityAvatar,
            Self::Weapon => GachaType::ActivityWeapon,
        }
    }

    const fn five_star(self) -> GachaItemType {
        match self {
            Self::Character => GachaItemType::AvatarS5,
            Self::Weapon => GachaItemType::WeaponS5,
        }
    }

    /// The rows whose panel can show the pick.
    fn shows(self, row: &GachaBannerRow) -> bool {
        match self {
            Self::Character => matches!(
                row.gacha_type,
                GachaType::ActivityAvatar | GachaType::SpecialActivityAvatar
            ),
            Self::Weapon => row.gacha_type == GachaType::ActivityWeapon,
        }
    }

    /// The schedule its record counts under, the same for every pick, so a change resets nothing.
    pub(crate) const fn record_schedule(self) -> u32 {
        SCHEDULE_BASE - self.gacha_type().code()
    }
}

/// What a player picked last, saved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Picks {
    pub character: Option<ItemId>,
    pub weapon: Option<ItemId>,
}

/// A banner's picked item and the five-stars its panel names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Pick {
    pub kind: PickKind,
    pub target: ItemId,
    pub shown: Vec<ItemId>,
}

#[derive(Debug)]
pub(crate) struct PickedBanner {
    pub schedule_id: u32,
    pub row: GachaBannerRow,
    pub entry: BannerEntry,
    pub pick: Pick,
    /// Is the panel the picked item's own?
    pub own_art: bool,
}

/// Every five-star's banner, built once per banner set.
#[derive(Debug, Default)]
pub(crate) struct PickTables {
    pools: BTreeMap<PickKind, Vec<GachaPoolRow>>,
    banners: BTreeMap<ItemId, PickedBanner>,
}

impl PickTables {
    pub(crate) fn build(data: &ResourcePack, tables: &GachaTables, valid: &BTreeSet<u32>) -> Self {
        let mut built = Self::default();
        for kind in PickKind::ALL {
            let rows: Vec<&GachaBannerRow> = tables
                .banners
                .iter()
                .filter(|row| valid.contains(&row.id) && kind.shows(row))
                .filter(|row| !up_items(data, row, Rarity::S5).is_empty())
                .collect();
            let Some(template) = template(tables, kind, &rows) else {
                warn!("no whole {kind:?} event wish in the pack, so none can be picked");
                continue;
            };

            let pool = pool(data, tables, kind, template, &rows);
            built.add_banners(data, tables, kind, template, &rows, &pool);
            built.pools.insert(kind, pool);
        }

        built
    }

    fn add_banners(
        &mut self,
        data: &ResourcePack,
        tables: &GachaTables,
        kind: PickKind,
        template: &GachaBannerRow,
        rows: &[&GachaBannerRow],
        pool: &[GachaPoolRow],
    ) {
        let Some(rule) = tables.prob_rules.get(template.prob_rule_id) else {
            return;
        };

        for five in pool.iter().filter(|row| row.item_type == kind.five_star()) {
            let target = five.item_id;
            let picked = picked_banner(data, kind, template, rows, target);
            if let Err(error) = check_draws(rule, pool, &picked.row.up) {
                warn!("five-star {target} cannot be picked: {error}");
                continue;
            }

            self.banners.insert(target, picked);
        }
    }

    pub(crate) fn banner(&self, item: ItemId) -> Option<(&PickedBanner, &[GachaPoolRow])> {
        let banner = self.banners.get(&item)?;
        let pool = self.pools.get(&banner.pick.kind)?;

        Some((banner, pool))
    }
}

/// The newest row of the kind's own type whose rule rolls all three rarities.
fn template<'a>(
    tables: &GachaTables,
    kind: PickKind,
    rows: &[&'a GachaBannerRow],
) -> Option<&'a GachaBannerRow> {
    let whole = |row: &&&GachaBannerRow| {
        let rule = tables.prob_rules.get(row.prob_rule_id);
        rule.is_some_and(|rule| {
            Rarity::ALL.iter().all(|rarity| {
                let mut types = rule.item_types.iter();
                types.any(|row| row.item_type.rarity() == *rarity)
            })
        })
    };

    rows.iter()
        .filter(|row| row.gacha_type == kind.gacha_type())
        .filter(whole)
        .max_by_key(|row| row.id)
        .copied()
}

/// The template's lower rarities with every featured four-star, and all five-stars.
///
/// A permanent five-star, or one no event wish featured, weighs 0: it is picked, never lost to.
fn pool(
    data: &ResourcePack,
    tables: &GachaTables,
    kind: PickKind,
    template: &GachaBannerRow,
    rows: &[&GachaBannerRow],
) -> Vec<GachaPoolRow> {
    let source = tables.pools.get(template.pool_id);
    let like = |item_type| {
        let row = source.iter().find(|row| row.item_type == item_type);
        row.copied().unwrap_or(GachaPoolRow {
            pool_id: template.pool_id,
            item_id: ItemId(0),
            item_type,
            weight: 1,
            flash_card_prob: 0,
        })
    };

    let mut pool: Vec<GachaPoolRow> = source
        .iter()
        .filter(|row| row.item_type.rarity() != Rarity::S5)
        .map(|row| GachaPoolRow { item_id: client_item(data, row.item_id), ..*row })
        .collect();
    let mut held: BTreeSet<ItemId> = pool.iter().map(|row| row.item_id).collect();
    for item in rows.iter().flat_map(|row| up_items(data, row, Rarity::S4)) {
        let item_type = match data.weapon().weapons.contains(item) {
            true => GachaItemType::WeaponS4,
            false => GachaItemType::AvatarS4,
        };
        if held.insert(item) {
            pool.push(GachaPoolRow { item_id: item, ..like(item_type) });
        }
    }

    let permanent = permanent_five_stars(data, tables);
    let featured = rows.iter().flat_map(|row| up_items(data, row, Rarity::S5));
    let limited: BTreeSet<ItemId> = featured.filter(|item| !permanent.contains(item)).collect();
    let five = GachaPoolRow { weight: 1, ..like(kind.five_star()) };
    for item in five_stars(data, kind) {
        // With one limited five-star or none, a lost 50/50 still has to give something.
        let weight = u32::from(limited.contains(&item) || limited.len() < 2);
        pool.push(GachaPoolRow { item_id: item, weight, ..five });
    }

    pool
}

/// The five-stars of the standard wishes' pools.
fn permanent_five_stars(data: &ResourcePack, tables: &GachaTables) -> BTreeSet<ItemId> {
    let standard = [
        GachaType::Standard,
        GachaType::StandardAvatar,
        GachaType::StandardWeapon,
    ];

    tables
        .banners
        .iter()
        .filter(|row| standard.contains(&row.gacha_type))
        .flat_map(|row| tables.pools.get(row.pool_id))
        .filter(|row| row.item_type.rarity() == Rarity::S5)
        .map(|row| client_item(data, row.item_id))
        .collect()
}

/// Every five-star of the kind the game ships, the Traveler left out.
fn five_stars(data: &ResourcePack, kind: PickKind) -> BTreeSet<ItemId> {
    match kind {
        PickKind::Character => data
            .avatar()
            .avatars
            .iter()
            .filter(|row| row.is_playable() && row.quality_type == QualityType::Orange)
            .filter(|row| row.avatar_identity_type != AvatarIdentityType::Master)
            .map(|row| client_item(data, ItemId(row.id.0)))
            .collect(),
        PickKind::Weapon => data
            .weapon()
            .weapons
            .iter()
            .filter(|row| row.rank_level == 5)
            .map(|row| row.id)
            .collect(),
    }
}

/// The up items of one rarity, avatars as their cards.
fn up_items(data: &ResourcePack, row: &GachaBannerRow, rarity: Rarity) -> Vec<ItemId> {
    let up = row.up.iter().find(|config| config.rarity == rarity);
    let items = up.map_or(&[][..], |config| &config.items);

    items.iter().map(|&item| client_item(data, item)).collect()
}

fn picked_banner(
    data: &ResourcePack,
    kind: PickKind,
    template: &GachaBannerRow,
    rows: &[&GachaBannerRow],
    target: ItemId,
) -> PickedBanner {
    let own = rows
        .iter()
        .filter(|row| up_items(data, row, Rarity::S5).contains(&target))
        .max_by_key(|row| row.id)
        .copied();
    let art = own.unwrap_or(template);

    let mut up = template.up.clone();
    for config in &mut up {
        config.items = match config.rarity {
            Rarity::S5 => vec![target],
            rarity => {
                let mut items = up_items(data, art, rarity);
                if items.is_empty() {
                    items = up_items(data, template, rarity);
                }
                items
            }
        };
    }

    let mut shown = up_items(data, art, Rarity::S5);
    if !shown.contains(&target) {
        shown[0] = target;
    }

    let row = GachaBannerRow {
        id: art.id,
        up,
        display_up4: art.display_up4.clone(),
        prefab_path: art.prefab_path.clone(),
        preview_prefab_path: art.preview_prefab_path.clone(),
        title_textmap: art.title_textmap.clone(),
        permanent_schedule_id: None,
        ..template.clone()
    };
    let entry = BannerEntry {
        banner: row.id,
        begin: UnixMillis(0),
        end: PERMANENT_END,
        conditions: Vec::new(),
        overrides: BannerOverrides::default(),
    };

    PickedBanner {
        schedule_id: SCHEDULE_BASE.saturating_add(target.0),
        row,
        entry,
        pick: Pick { kind, target, shown },
        own_art: own.is_some(),
    }
}

/// Why `pick_banner` opened nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PickError {
    #[error("picked wishes are off on this server")]
    Off,
    #[error("only a five-star character other than the Traveler, or a five-star weapon, has one")]
    NoBanner,
}

/// The wish `pick_banner` opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PickOpened {
    pub kind: PickKind,
    /// False when the pack knows no panel of the item, so the newest one stands in.
    pub own_art: bool,
}

/// Opens the event wish of a five-star avatar.
pub fn pick_avatar(
    world: &mut World,
    player: Entity,
    avatar: AvatarId,
) -> Result<PickOpened, PickError> {
    pick_item(world, player, ItemId(avatar.0))
}

/// Opens `item`'s event wish for `player` in place of the last one of its kind.
pub fn pick_item(world: &mut World, player: Entity, item: ItemId) -> Result<PickOpened, PickError> {
    let data = world.resource::<GameData>().0.clone();
    let item = client_item(&data, item);
    let picks = world.resource::<BannerSet>().picks.clone();
    let picks = picks.ok_or(PickError::Off)?;
    let (banner, _) = picks.banner(item).ok_or(PickError::NoBanner)?;

    let mut entity = world.entity_mut(player);
    let mut state = entity.entry::<GachaState>().or_default().into_mut();
    match banner.pick.kind {
        PickKind::Character => state.picks.character = Some(item),
        PickKind::Weapon => state.picks.weapon = Some(item),
    }

    if let Some(uid) = world.get::<PlayerUid>(player).map(|uid| uid.0) {
        request(world, RequestSave { uid });
    }
    notify_simple_info(world, player);

    Ok(PickOpened { kind: banner.pick.kind, own_art: banner.own_art })
}

#[cfg(test)]
mod tests {
    use open_shen_player_core::item::{BagLimits, Cost, Limit, check_cost, pay};
    use open_shen_proto::game::{
        ActionReasonType, DoGachaReq, DoGachaRsp, GachaInfo, GachaWishReq, GetGachaInfoReq,
    };
    use open_shen_types::{ItemCount, Retcode};

    use super::*;
    use crate::handlers::{on_gacha_wish, on_get_gacha_info};
    use crate::testing::*;
    use crate::types::PityKey;
    use crate::wish::on_do_gacha;

    fn harness() -> Harness {
        let mut harness = Harness::over(pick_pack(), &[]);
        harness.world.resource_mut::<BannerSet>().allow_picks();
        // Thousands of pulls fill the weapon bag with three-stars.
        let room = Limit { soft: 100_000, hard: 100_000 };
        let limits = BagLimits { weapons: room, ..BagLimits::default() };
        harness.world.insert_resource(limits);

        harness
    }

    fn pick(harness: &mut Harness, avatar: ItemId) -> Result<PickOpened, PickError> {
        let opened = pick_avatar(&mut harness.world, harness.player, AvatarId(avatar.0));
        harness.settle();

        opened
    }

    fn listed(harness: &mut Harness) -> Vec<GachaInfo> {
        let ctx = harness.ctx();
        on_get_gacha_info(&mut harness.world, &ctx, GetGachaInfoReq::default()).gacha_info_list
    }

    fn pull(harness: &mut Harness, item: ItemId, gacha_type: u32) -> DoGachaRsp {
        let ctx = harness.ctx();
        let req = DoGachaReq {
            gacha_times: 1,
            gacha_type,
            gacha_random: harness.random(),
            gacha_schedule_id: SCHEDULE_BASE + item.0,
            ..DoGachaReq::default()
        };
        let rsp = on_do_gacha(&mut harness.world, &ctx, req);
        harness.settle();

        rsp
    }

    /// Thousands of pulls would fill the stack.
    fn spend(harness: &mut Harness, item: ItemId) {
        let count = harness.count(item);
        if count > 0 {
            let cost = Cost(vec![ItemCount { item, count }]);
            let reason = ActionReasonType::GM;
            let token = check_cost(&harness.world, harness.player, &cost, reason).unwrap();
            pay(&mut harness.world, token);
        }
    }

    /// The five-stars of `wishes` single pulls, in order.
    fn five_stars_of(harness: &mut Harness, item: ItemId, kind: u32, wishes: u32) -> Vec<ItemId> {
        let five = [
            card(PROMO),
            card(OTHER_PROMO),
            card(STANDARD_FIVE),
            card(ROWLESS_FIVE),
            WEAPON_UP[0],
            WEAPON_UP[1],
            OTHER_FIVE_WEAPON,
        ];
        harness.give(FATE, wishes);
        let mut won = Vec::new();
        for _ in 0..wishes {
            spend(harness, STARDUST);
            let rsp = pull(harness, item, kind);
            assert_eq!(rsp.retcode, 0);
            let pulled = rsp.gacha_item_list[0].gacha_item.as_ref().unwrap();
            won.extend(
                five.contains(&ItemId(pulled.item_id))
                    .then_some(ItemId(pulled.item_id)),
            );
        }

        won
    }

    #[test]
    fn picks_are_refused_while_the_switch_is_off() {
        let mut harness = Harness::over(pick_pack(), &[]);

        assert_eq!(pick(&mut harness, PROMO), Err(PickError::Off));
        assert!(listed(&mut harness).is_empty());
    }

    #[test]
    fn a_picked_character_opens_its_own_panel_as_a_character_event_wish() {
        let mut harness = harness();

        let opened = pick(&mut harness, OTHER_PROMO).unwrap();

        assert_eq!(
            opened,
            PickOpened { kind: PickKind::Character, own_art: true }
        );
        assert_eq!(harness.saves(), [UID]);
        let infos = listed(&mut harness);
        assert_eq!(infos.len(), 1);
        let info = &infos[0];
        assert_eq!(info.schedule_id, SCHEDULE_BASE + card(OTHER_PROMO).0);
        assert_eq!(info.gacha_type, 301);
        assert_eq!(info.gacha_prefab_path, "GachaShowPanel_A044");
        assert_eq!(info.display_up5_item_list, [card(OTHER_PROMO).0]);
        assert_eq!(info.display_up4_item_list, [card(FOUR).0]);
    }

    #[test]
    fn a_new_pick_replaces_the_last_and_a_weapon_stands_beside_it() {
        let mut harness = harness();
        pick(&mut harness, PROMO).unwrap();
        pick(&mut harness, OTHER_PROMO).unwrap();
        pick_item(&mut harness.world, harness.player, WEAPON_UP[1]).unwrap();

        let infos = listed(&mut harness);

        let mut listed: Vec<(u32, u32)> = infos
            .iter()
            .map(|info| (info.gacha_type, info.schedule_id - SCHEDULE_BASE))
            .collect();
        listed.sort_unstable();
        assert_eq!(listed, [(301, card(OTHER_PROMO).0), (302, WEAPON_UP[1].0)]);
    }

    #[test]
    fn a_lost_fifty_fifty_gives_a_limited_character_and_the_next_is_the_picked_one() {
        let mut harness = harness();
        pick(&mut harness, PROMO).unwrap();

        let won = five_stars_of(&mut harness, card(PROMO), 301, 3000);

        assert!(won.len() > 30, "{}", won.len());
        assert!(won.contains(&card(OTHER_PROMO)));
        assert!(!won.contains(&card(STANDARD_FIVE)) && !won.contains(&card(ROWLESS_FIVE)));
        assert!(won.windows(2).all(|pair| pair.contains(&card(PROMO))));
    }

    #[test]
    fn a_picked_weapon_is_guaranteed_after_another_limited_one() {
        let mut harness = harness();
        pick_item(&mut harness.world, harness.player, WEAPON_UP[0]).unwrap();

        let won = five_stars_of(&mut harness, WEAPON_UP[0], 302, 1500);

        assert!(won.contains(&WEAPON_UP[1]) && !won.contains(&OTHER_FIVE_WEAPON));
        assert!(won.windows(2).all(|pair| pair.contains(&WEAPON_UP[0])));
    }

    #[test]
    fn pity_and_the_guarantee_carry_over_to_the_next_pick() {
        let mut harness = harness();
        pick(&mut harness, PROMO).unwrap();
        while five_stars_of(&mut harness, card(PROMO), 301, 1) != [card(OTHER_PROMO)] {}
        five_stars_of(&mut harness, card(PROMO), 301, 5);
        let key = PityKey(GachaType::ActivityAvatar);
        let before = harness.state().records[&key].clone();

        pick(&mut harness, OTHER_PROMO).unwrap();
        five_stars_of(&mut harness, card(OTHER_PROMO), 301, 1);

        let after = &harness.state().records[&key];
        assert_eq!(before.pity.up_lost[&Rarity::S5], 1);
        assert_eq!(after.pity.up_lost[&Rarity::S5], 1);
        assert_eq!(
            after.pity.since_rarity[&Rarity::S5],
            before.pity.since_rarity[&Rarity::S5] + 1
        );
        assert_eq!(
            after.pity.guarantees[&FIVE_STAR_RULE],
            before.pity.guarantees[&FIVE_STAR_RULE] + 1
        );
        assert_eq!(after.schedule_total, before.schedule_total + 1);
    }

    #[test]
    fn a_picked_weapons_path_is_set_to_it_and_takes_no_other() {
        let mut harness = harness();
        pick_item(&mut harness.world, harness.player, WEAPON_UP[1]).unwrap();

        let info = listed(&mut harness).remove(0);
        assert_eq!(
            (info.wish_item_id, info.wish_max_progress),
            (WEAPON_UP[1].0, 1)
        );
        assert!(!info.is_new_wish);
        assert_eq!(info.display_up5_item_list, WEAPON_UP.map(|item| item.0));

        let ctx = harness.ctx();
        let req = GachaWishReq {
            gacha_schedule_id: SCHEDULE_BASE + WEAPON_UP[1].0,
            item_id: WEAPON_UP[0].0,
            gacha_type: 302,
            ..GachaWishReq::default()
        };
        let rsp = on_gacha_wish(&mut harness.world, &ctx, req);
        assert_eq!(rsp.retcode, Retcode::GACHA_WISH_INVALID_ITEM.0);
    }

    #[test]
    fn a_five_star_without_a_row_borrows_a_panel_and_a_four_star_has_no_wish() {
        let mut harness = harness();

        let opened = pick(&mut harness, ROWLESS_FIVE).unwrap();

        assert!(!opened.own_art);
        let info = listed(&mut harness).remove(0);
        assert_eq!(info.gacha_prefab_path, "GachaShowPanel_A022");
        assert_eq!(info.display_up5_item_list, [card(ROWLESS_FIVE).0]);
        assert_eq!(pick(&mut harness, FOUR), Err(PickError::NoBanner));
    }
}
