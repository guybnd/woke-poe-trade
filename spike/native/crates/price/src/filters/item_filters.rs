//! The chips a check opens with: base or category, corrupted, rarity, levels,
//! quality, sockets... (TypeScript's create-item-filters.ts).

use super::magic_base::MagicBase;
use super::presets::VIRTUAL;
use super::types::*;
use super::waystone;
use crate::{Error, trade::category};
use std::sync::Arc;
use woke_core::data::{BaseType, GameData, Namespace};
use woke_core::js;
use woke_core::parser::item::{ItemRarity, ParsedItem, SocketColours};
use woke_core::parser::meta::ItemCategory::{self, *};
use woke_core::parser::meta::is_corpse;
use woke_core::parser::modifiers::{ModifierMechanic, ModifierType};
use super::wanted::Start;
use woke_core::parser::q20::prop_quality;

/// Settings and the league, as the app hands them to a new check.
#[derive(Debug, Clone)]
pub struct Options {
    pub league: String,
    pub merchant_only: bool,
    pub currency: Option<String>,
    pub collapse_listings: Collapse,
    pub activate_stock_filter: bool,
    /// How far around a roll the search looks, in %.
    pub search_stat_range: f64,
    /// Names go to the trade site in English.
    pub use_en: bool,
    /// Settings › Price check › "Mods ticked on rares".
    pub start: Start,
    /// How many of the best it ticks, with `Start::Best`.
    pub most: usize,
    pub obvious: super::wanted::Obvious,
    /// Which fractured mods start ticked.
    pub fractured: super::wanted::Fractured,
    /// A check starts on items as corrupted or sanctified as its own, not on any.
    pub like_mine: bool,
    /// Which magic gear starts on its base type.
    pub magic_base: MagicBase,
    /// A white or magic map gets the map search too, not Bulk alone, and every number a map can have.
    pub map_search: bool,
    /// "Next price checks, tick this mod", by `wanted::tick_key`: laid over the check later, but they count here.
    pub ticks: std::collections::BTreeMap<String, bool>,
}

impl Options {
    /// The first versions' start, which the recorded checks were made with. The app's own comes from `Choices`.
    pub fn new(league: impl Into<String>) -> Options {
        Options {
            league: league.into(),
            merchant_only: true,
            currency: None,
            collapse_listings: Collapse::Api,
            activate_stock_filter: false,
            search_stat_range: 10.0,
            use_en: false,
            start: Start::Best,
            most: super::wanted::MOST,
            obvious: Default::default(),
            fractured: super::wanted::Fractured::Always,
            like_mine: true,
            magic_base: MagicBase::Groups(Vec::new()),
            map_search: false,
            ticks: Default::default(),
        }
    }
}

/// The unique line that locks an item's sockets (Skin of the Loyal / Lords).
const SOCKETS_LOCKED: &str = "Sockets cannot be modified";


/// PoE 2's data files tablets under its own class name.
pub(crate) const POE2_TABLET: &str = "TowerAugment";

pub(crate) fn is(item: &ParsedItem, category: ItemCategory) -> bool {
    item.category == Some(category)
}
pub(crate) fn is_any(item: &ParsedItem, test: fn(&ItemCategory) -> bool) -> bool {
    item.category.as_ref().is_some_and(test)
}
/// A fractured item still worth crafting on is bought for its mod on that base. A finished one isn't.
pub(super) fn fractured_base(item: &ParsedItem) -> bool {
    let mods = || item.new_mods.iter().filter(|m| crate::look::order::is_random(m.info.kind)).count();
    item.is_fractured && (item.rarity == Some(ItemRarity::Magic) || !item.is_corrupted && !item.is_sanctified && mods() <= 4)
}
/// A new check doesn't mind fractured items. One is asked for only where the mod can't say it:
/// a PoE 2 copy can read "Fractured Item" with no mod marked.
fn fractured_at_start(item: &ParsedItem) -> Option<bool> {
    (item.is_fractured && !item.new_mods.iter().any(|m| m.info.kind == ModifierType::Fractured)).then_some(true)
}
/// Gear that comes fractured, whether this one is or not.
pub fn can_be_fractured(item: &ParsedItem) -> bool {
    use ItemCategory::*;
    item.info.craftable.is_some() && item.rarity != Some(ItemRarity::Unique) && !is_tablet(item)
        && !is_any(item, |c| matches!(c, Flask | Tincture | Charm | SanctumRelic | Idol | Map))
}
pub(crate) fn is_tablet(item: &ParsedItem) -> bool {
    item.category.as_ref().is_some_and(|c| c.as_str() == POE2_TABLET)
}

/// "R-G B": three sockets. Abyssal (A) and delve (D) sockets take no links.
pub fn socket_count(layout: &str) -> usize {
    layout.split([' ', '-']).filter(|s| matches!(*s, "R" | "G" | "B" | "W")).count()
}
/// "R-G B": the largest linked group is two.
pub fn max_links(layout: &str) -> usize {
    layout.trim().split(' ').map(|g| g.split('-').filter(|s| !s.is_empty()).count()).max().unwrap_or(0)
}

/// Red, green and blue at the item's own counts; a colour it lacks waits at 1.
pub fn socket_colour_filters(colours: &SocketColours, on: bool) -> [FilterNumeric; 3] {
    [colours.r, colours.g, colours.b].map(|n| match n {
        0 => FilterNumeric { value: 1.0, max: None, disabled: true, suggested: true },
        n => numeric(f64::from(n), !on),
    })
}

fn numeric(value: f64, disabled: bool) -> FilterNumeric {
    FilterNumeric { value, max: None, disabled, suggested: false }
}

/// Off, and waiting at 20: the usual question is what a 20% copy is worth.
fn suggested_quality(quality: f64) -> FilterNumeric {
    if quality >= 20.0 {
        numeric(quality, true)
    } else {
        FilterNumeric { value: 20.0, max: None, disabled: true, suggested: true }
    }
}

const SPECIAL_SUPPORT_GEM: [&str; 3] = ["Empower Support", "Enlighten Support", "Enhance Support"];

fn trade_name(opts: &Options, info: &BaseType) -> Option<String> {
    Some(if opts.use_en { info.ref_name.clone() } else { info.name.clone() })
}
fn base_search(opts: &Options, info: &BaseType) -> SearchFilter {
    SearchFilter {
        base_type: Some(info.name.clone()),
        base_type_trade: trade_name(opts, info),
        ..SearchFilter::default()
    }
}
/// A map or chart's area, searched by the item's own discriminator.
fn area_search(item: &ParsedItem, area: &BaseType) -> Option<Box<SubSearch>> {
    let search = SearchFilter {
        base_type: Some(area.name.clone()),
        base_type_trade: area.trade_disc.clone(),
        discriminator_trade: item.info.trade_disc.clone(),
        ..SearchFilter::default()
    };
    Some(Box::new(SubSearch { search, disabled: false }))
}

pub fn floor_to_bracket(value: f64, brackets: &[f64]) -> f64 {
    let above = brackets.iter().position(|&b| b > value).unwrap_or(brackets.len());
    brackets[above.max(1) - 1]
}
fn ceil_to_bracket(value: f64, brackets: &[f64]) -> f64 {
    let below = brackets.iter().position(|&b| b < value).unwrap_or(brackets.len());
    brackets[below.max(1) - 1]
}

/// Gear, jewels and the other rolled items the trade site sorts by rarity.
pub fn has_rarity_chip(item: &ParsedItem) -> bool {
    let chip = |c: &ItemCategory| {
        c.is_armour()
            || c.is_weapon()
            || c.is_jewellery()
            || c.is_heist_equipment()
            || (c.is_magic_only_or_unique() && *c != Voidstone)
            || matches!(
                c,
                Quiver | Jewel | AbyssJewel | ClusterJewel | Map | Chart | Idol | HeistContract | HeistBlueprint
            )
            || c.as_str() == POE2_TABLET
    };
    is_any(item, chip) && !matches!(item.rarity, None | Some(ItemRarity::Unique))
}

pub(crate) fn create_filters(
    data: &GameData,
    item: &ParsedItem,
    opts: &Options,
    exact: bool,
) -> Result<ItemFilters, Error> {
    let info = &item.info;
    let unique = item.rarity == Some(ItemRarity::Unique);
    let mut f = ItemFilters::new(TradeOptions {
        offline: false,
        online_in_league: false,
        // Divination cards, and some items at a league's start that are on the
        // Currency Exchange but not in the site's bulk section yet.
        merchant_only: opts.merchant_only && !(info.exchangeable == Some(true) && info.trade_tag.is_none()),
        listed: None,
        currency: opts.currency.clone(),
        league: opts.league.clone(),
        collapse_listings: opts.collapse_listings,
        collapse_merchant: false,
    });

    if (info.craftable.is_none() || is_any(item, ItemCategory::is_consumable_craftable)) && !unique {
        if js::filled(opts.currency.as_deref()).is_none() {
            f.trade.currency = Some("chaos_divine".into());
        }
        if info.ref_name != "Mercenary Warrant" {
            f.trade.collapse_merchant = true;
        }
    }

    if is(item, Gem) {
        gem_filters(data, item, opts, &mut f)?;
        return Ok(f);
    }
    f.search_exact = base_search(opts, info);
    if is(item, CapturedBeast) {
        return Ok(f);
    }
    if item.stack_size.is_some() || info.trade_tag.is_some() || info.exchangeable == Some(true) {
        let stack = item.stack_size.as_ref().map(|s| s.value);
        f.stack_size = Some(numeric(
            js::truthy(stack).unwrap_or(1.0),
            !(stack.is_some_and(|n| n > 1.0) && opts.activate_stock_filter),
        ));
    }
    if is(item, Invitation) {
        return Ok(f);
    }
    let item_level = item.item_level.unwrap_or(f64::NAN);
    let area_level = item.area_level.unwrap_or(f64::NAN);
    if is(item, MetamorphSample) {
        f.item_level = Some(numeric(item_level, false));
        return Ok(f);
    }
    if info.ref_name == "Scrying Orb" {
        f.search_exact.sub = item.map_area.as_ref().and_then(|area| area_search(item, area));
        return Ok(f);
    }
    // A Chronicle has no category in the data.
    let chronicle = info.ref_name == "Chronicle of Atzoatl";
    if is(item, DivinationCard) || is(item, Currency) || info.ref_name == "Charged Compass" || chronicle {
        if chronicle {
            let brackets = [1.0, 68.0, 73.0, 75.0, 78.0, 80.0, 84.0];
            f.area_level = Some(numeric(floor_to_bracket(area_level, &brackets), false));
        } else if info.ref_name == "Mirrored Tablet" {
            f.area_level = Some(numeric(area_level, false));
        } else if info.ref_name == "Forbidden Tome" {
            let max = (area_level < 83.0).then_some(area_level);
            f.area_level = Some(FilterNumeric { max, ..numeric(area_level, false) });
        } else if let Some(level) = js::truthy(item.item_level) {
            // Incubators, Wombgifts. A corpse's level doesn't change its price.
            f.item_level = Some(numeric(level, is_corpse(&info.ref_name)));
        }
        return Ok(f);
    }

    searched_base(data, item, opts, exact, &mut f)?;

    if let Some(charge) = item.sentinel_charge {
        f.sentinel_charge = Some(numeric(charge, false));
    }

    let jewellery = is_any(item, ItemCategory::is_jewellery);
    let quality = js::truthy(item.quality);
    if jewellery && quality.is_none() {
        f.not_catalysed = Some(Switch { disabled: true, hidden: false });
    }
    // PoE 2's site has no catalyst stats, only the item's quality.
    if jewellery && js::filled(item.catalyst_kind.as_deref()).is_some() {
        f.quality = quality.map(|q| numeric(q, true));
    }
    if let Some(q) = quality.filter(|&q| q >= 20.0 && !jewellery)
        && (is(item, Flask) || is(item, Tincture) || prop_quality(item) == 0.0 || exact)
    {
        f.quality = Some(numeric(q, q <= 20.0));
    }
    // Any item that takes quality gets the box, so you can ask for more than it has.
    let takes_quality = is_any(item, |c| {
        c.is_weapon() || c.is_armour() || matches!(c, Flask | Tincture | Map)
    }) || (is(item, Charm) && data.is_poe2());
    if f.quality.is_none() && takes_quality && item.map_completion_reward.is_none() {
        f.quality = Some(suggested_quality(item.quality.unwrap_or(0.0)));
    }

    sockets(item, data.is_poe2(), &mut f);

    let adorned_jewel = item.rarity == Some(ItemRarity::Magic) && (is(item, Jewel) || is(item, AbyssJewel));
    if !item.is_unmodifiable && (info.craftable.is_some() || unique) {
        // A corruption implicit only comes from corrupting, so an item with one
        // is priced against other corrupted items.
        let corrupt_implicit =
            item.new_mods.iter().any(|m| m.info.mechanic == Some(ModifierMechanic::Corruption));
        f.corrupted = Some(CorruptedFilter {
            search: if !item.is_corrupted {
                // Some jewels only ever drop corrupted: "Not Corrupted" would find none of them.
                if !opts.like_mine || is_any(item, |c| matches!(c, Jewel | AbyssJewel | ClusterJewel)) { CorruptedSearch::Any } else { CorruptedSearch::NotCorrupted }
            } else if adorned_jewel || corrupt_implicit {
                CorruptedSearch::Corrupted
            } else {
                CorruptedSearch::Any
            },
            twice: item.is_twice_corrupted,
        });
    }

    f.rarity = rarity(data, item, exact, adorned_jewel);

    if item.is_mirrored {
        f.mirrored = Some(Switch { disabled: false, hidden: false });
    } else if info.craftable.is_some() && !item.is_corrupted {
        f.mirrored = Some(Switch { disabled: true, hidden: true });
    }
    if item.is_split {
        f.split = Some(Switch { disabled: false, hidden: false });
    } else if (opts.league != "Standard" || exact)
        && info.craftable.is_some()
        && !item.is_corrupted
        && !item.is_mirrored
        && !item.is_synthesised
        && !item.is_fractured
        && item.influences.is_empty()
    {
        f.split = Some(Switch { disabled: true, hidden: true });
    }
    f.fractured = fractured_at_start(item).filter(|_| exact || opts.fractured == super::wanted::Fractured::Always);
    if item.is_foil {
        f.foil = Some(Switch::default());
    }
    if item.influences.len() <= 2 {
        f.influences =
            item.influences.iter().map(|&value| InfluenceFilter { value, disabled: !exact }).collect();
    }

    levels(item, exact, unique, &mut f);

    if item.is_unidentified {
        f.unidentified = Some(Switch { disabled: !unique, hidden: false });
    } else if item.unid_unticked {
        f.unidentified = Some(Switch { disabled: true, hidden: false });
    }
    if item.is_veiled {
        // PoE 2 has no veiled mods to name: its rows count the unrevealed ones (tweaks.rs).
        f.veiled = (!data.is_poe2()).then(|| VeiledFilter {
            stat_refs: item
                .stats_by_type
                .iter()
                .filter(|c| c.kind == ModifierType::Veiled)
                .map(|c| c.stat.ref_.clone())
                .collect(),
            disabled: false,
        });
        if !unique && let Some(level) = &mut f.item_level {
            level.disabled = false;
        }
    }
    if unique {
        f.foulborn = Some(item.is_foulborn);
        f.vestigial = Some(item.is_vestigial);
    } else if is_any(item, |c| matches!(c, HeistContract | HeistBlueprint | Chart)) {
        f.area_level = Some(numeric(area_level, false));
    }
    Ok(f)
}

/// Name, base type or category.
fn searched_base(
    data: &GameData,
    item: &ParsedItem,
    opts: &Options,
    exact: bool,
    f: &mut ItemFilters,
) -> Result<(), Error> {
    let info = &item.info;
    let unique_base = item.unique_base.as_ref().filter(|_| item.rarity == Some(ItemRarity::Unique));
    let named = |base: &BaseType| SearchFilter {
        name: Some(info.name.clone()),
        name_trade: trade_name(opts, info),
        base_type_trade: trade_name(opts, base),
        ..SearchFilter::default()
    };
    if is(item, Map) {
        if info.area.as_ref().is_some_and(|a| a.blighted == Some(true)) {
            let map = data
                .items_by_ref(Namespace::Item, "Map")
                .and_then(|maps| maps.into_iter().next())
                .ok_or(Error("no Map in the data"))?;
            f.search_exact.base_type_trade = trade_name(opts, &map);
            f.search_exact.discriminator_trade = Some("map".into());
            // A white Tier 16's copy names no area: any blighted map of its tier.
            f.search_exact.sub = item.map_area.as_ref().and_then(|area| area_search(item, area));
        } else if let Some(base) = unique_base {
            f.search_exact = named(base);
        }
        if info.ref_name == "Map" || item.unique_base.as_ref().is_some_and(|b| b.ref_name == "Map") {
            f.search_exact.discriminator_trade = Some("map".into());
        }
        f.map_blighted = match info.ref_name.as_str() {
            "Blighted Map" => Some(MapBlighted::Blighted),
            "Blight-ravaged Map" => Some(MapBlighted::BlightRavaged),
            "Map" => Some(MapBlighted::No),
            _ => None,
        };
        f.map_unread_implicit = item.unknown_modifiers.iter().any(|m| m.kind == ModifierType::Implicit);
        if let Some(reward) = &item.map_completion_reward {
            f.map_completion_reward = Some(MapReward {
                name: reward.name.clone(),
                name_trade: trade_name(opts, reward).unwrap_or_default(),
                disabled: false,
            });
        }
        // A magic waystone's own name hides the tier ("Waystone (Tier 2) of Smothering"): its base has it.
        f.map_tier = js::truthy(item.map_tier.or_else(|| waystone::tier_of(&info.ref_name))).map(|tier| numeric(tier, false));
    } else if info.ref_name == "Expedition Logbook" && item.area_level.is_some() {
        let brackets = [1.0, 68.0, 73.0, 78.0, 81.0, 83.0];
        f.area_level = item.area_level.map(|level| numeric(floor_to_bracket(level, &brackets), false));
    } else if is(item, Chart) {
        let area = item.map_area.as_ref().ok_or(Error("a chart without its area"))?;
        f.search_relaxed = Some(RelaxedSearch {
            search: SearchFilter {
                category: item.category.clone(),
                sub: area_search(item, area),
                ..SearchFilter::default()
            },
            ..RelaxedSearch::default()
        });
    } else if let Some(base) = unique_base {
        f.search_exact = named(base);
    } else if let Some(c) = item.category.as_ref().filter(|c| category::trade_id(c).is_some()) {
        f.search_relaxed = Some(RelaxedSearch {
            search: SearchFilter {
                category: Some(c.clone()),
                category_trade: item
                    .viscera_slot
                    .filter(|_| *c == Viscera)
                    .map(|slot| category::viscera_id(slot).to_owned()),
                ..SearchFilter::default()
            },
            disabled: match c {
                ClusterJewel | Idol | Graft | HeistBlueprint => true,
                SanctumRelic | Charm | HeistContract => false,
                _ => exact || fractured_base(item),
            },
            magic_group: None,
        });
    }
    Ok(())
}

fn sockets(item: &ParsedItem, poe2: bool, f: &mut ItemFilters) {
    let five_link_gear = is_any(item, |c| {
        matches!(c, BodyArmour | Bow | Staff | Warstaff | TwoHandedAxe | TwoHandedMace | TwoHandedSword)
    });
    // One known by its name only can be asked for with all the links it can have.
    if item.raw_text == VIRTUAL && !poe2 && item.rarity != Some(ItemRarity::Unique) {
        let most = if five_link_gear { Some(6.0) } else { is_any(item, |c| matches!(c, Helmet | Gloves | Boots)).then_some(4.0) };
        f.linked_sockets = most.map(|n| numeric(n, true));
    }
    let Some(sockets) = &item.sockets else { return };
    // Colours only where nothing can change them.
    let c = &sockets.colours;
    if c.r + c.g + c.b > 0 {
        let locked = item.stats_by_type.iter().any(|c| c.stat.ref_ == SOCKETS_LOCKED);
        if locked || (item.is_corrupted && sockets.linked.unwrap_or(0) >= 5) {
            f.socket_colours = Some(socket_colour_filters(c, locked));
        }
    }
    if let Some(linked) = sockets.linked {
        f.linked_sockets = Some(numeric(f64::from(linked), false));
    } else if five_link_gear && socket_count(&sockets.layout) >= 2 {
        // Under 5 links the box shows the item's own, off, so a 4-link can ask for 6.
        f.linked_sockets = Some(numeric(max_links(&sockets.layout) as f64, true));
    }
}

fn rarity(data: &GameData, item: &ParsedItem, exact: bool, adorned_jewel: bool) -> Option<RarityFilter> {
    let chip = |value: &str, disabled| Some(RarityFilter { value: value.into(), disabled });
    let magic = item.rarity == Some(ItemRarity::Magic);
    let has_chip = has_rarity_chip(item);
    if adorned_jewel || (!exact && !item.is_fractured && magic && has_chip) {
        return chip("magic", false);
    }
    if exact && magic && !is_any(item, |c| c.is_consumable_craftable() || c.is_magic_only_or_unique()) {
        return chip("magic", true);
    }
    // White maps, charts, contracts and flask-like items sell by base with no
    // regard to rarity; other white bases are priced against white ones.
    let keep_any = is_any(item, |c| {
        c.is_magic_only_or_unique() || matches!(c, Map | Chart | HeistContract | HeistBlueprint)
    });
    if item.rarity == Some(ItemRarity::Normal) && has_chip && !keep_any {
        return chip("normal", false);
    }
    let rolled = !matches!(item.rarity, None | Some(ItemRarity::Unique));
    if item.info.craftable.is_some() && rolled {
        return chip("nonunique", false);
    }
    // PoE 2's copy of an unidentified unique names only its base.
    if item.rarity == Some(ItemRarity::Unique) && item.is_unidentified && data.is_poe2() {
        return chip("unique", false);
    }
    if has_chip { chip("nonunique", false) } else { None }
}

fn levels(item: &ParsedItem, exact: bool, unique: bool, f: &mut ItemFilters) {
    if !unique && !is_any(item, |c| matches!(c, Gem | Chart | Viscera | Charm | SanctumRelic)) {
        f.required_level = js::truthy(item.required_level).map(|level| numeric(level, true));
    }
    let Some(level) = js::truthy(item.item_level) else { return };
    let ignored = is_any(item, |c| {
        matches!(
            c,
            Map | Jewel | HeistBlueprint | HeistContract | Chart | MemoryLine | SanctumRelic | Charm | Idol
        )
    });
    if !unique && !ignored && item.info.ref_name != "Expedition Logbook" {
        f.item_level = Some(if is(item, ClusterJewel) {
            FilterNumeric {
                value: floor_to_bracket(level, &[1.0, 50.0, 68.0, 75.0, 84.0]),
                max: Some(ceil_to_bracket(level, &[100.0, 74.0, 67.0, 49.0])),
                disabled: !exact || item.raw_text == VIRTUAL,
                suggested: false,
            }
        } else {
            // What a name says nothing of isn't asked for.
            numeric(js::min(level, 86.0), !exact || item.raw_text == VIRTUAL || is(item, Flask) || is(item, Tincture))
        });
    }
    if unique {
        let name = item.info.ref_name.as_str();
        if item.is_unidentified && name == "Watcher's Eye" {
            f.item_level = Some(numeric(level, false));
        }
        // https://pathofexile.gamepedia.com/The_Vinktar_Square
        let vinktar = ["Agnerod", "Agnerod East", "Agnerod North", "Agnerod South", "Agnerod West"];
        if level >= 75.0 && vinktar.contains(&name) {
            f.item_level = Some(numeric(floor_to_bracket(level, &[75.0, 78.0, 80.0, 82.0]), false));
        }
    }
}

fn gem_filters(data: &GameData, item: &ParsedItem, opts: &Options, f: &mut ItemFilters) -> Result<(), Error> {
    let info = &item.info;
    let gem = info.gem.as_ref().ok_or(Error("a gem without gem data"))?;
    let transfigured = gem.transfigured == Some(true);
    f.search_exact = base_search(opts, info);
    if transfigured {
        let normal: Arc<BaseType> = gem
            .normal_variant
            .as_deref()
            .and_then(|name| data.items_by_ref(Namespace::Gem, name))
            .and_then(|gems| gems.into_iter().next())
            .ok_or(Error("a transfigured gem without its normal one"))?;
        f.search_exact.base_type_trade = trade_name(opts, &normal);
        f.search_exact.discriminator_trade = info.trade_disc.clone();
    }
    if let Some(vaal) = &item.vaal_gem {
        let search =
            SearchFilter { discriminator_trade: info.trade_disc.clone(), ..base_search(opts, vaal) };
        f.search_exact.sub = Some(Box::new(SubSearch { search, disabled: false }));
    }
    f.corrupted = Some(CorruptedFilter {
        search: if item.is_corrupted { CorruptedSearch::Any } else { CorruptedSearch::NotCorrupted },
        twice: item.is_twice_corrupted,
    });
    f.imbued_gem = !item.imbued_gem && item.is_corrupted && item.gem_level.is_some_and(|l| l >= 20.0);
    // A PoE 2 lineage support has no Level line; PoE 2's data has no max level.
    f.gem_level = item
        .gem_level
        .map(|level| numeric(level, gem.max_level.is_some_and(|max| level < f64::from(max))));
    f.quality = match js::truthy(item.quality) {
        None => {
            // Empower, Enlighten and Enhance take no quality, Awakened ones included.
            let name = info.ref_name.strip_prefix("Awakened ").unwrap_or(&info.ref_name);
            (!SPECIAL_SUPPORT_GEM.contains(&name)).then(|| suggested_quality(0.0))
        }
        Some(q) => Some(numeric(
            q,
            match gem.max_level {
                Some(1) => false,
                Some(20) if !transfigured => q < 16.0,
                _ => q < 20.0,
            },
        )),
    };
    Ok(())
}
