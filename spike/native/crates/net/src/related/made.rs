//! An item made from its name, for a price check with no copy behind it: a
//! click on a related item (today's ui/tooltip/item-menu-logic.ts).

use super::re;
use super::tips::{Poe2Unique, Tips, UniqueRow, UniqueTip};
use super::unique::{MOST_EXPLICITS, MOST_IMPLICITS, plain_line};
use crate::prices::variable::is_variable;
use std::collections::HashMap;
use std::sync::Arc;
use woke_core::GameData;
use woke_core::data::{BaseType, Namespace, StatBetter};
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::meta::ItemCategory;

/// The mods the data gives a unique, on the base they're of.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModLines {
    pub base: String,
    pub implicits: Vec<String>,
    pub explicits: Vec<String>,
}
impl ModLines {
    fn some(self) -> Option<ModLines> {
        (!self.implicits.is_empty() || !self.explicits.is_empty()).then_some(self)
    }
}

/// PoE 1: the mods of one version, or without one those every version has.
pub fn mod_lines(tip: &UniqueTip, variant: Option<&str>) -> Option<ModLines> {
    let one = tip.v.iter().find(|r| variant.is_some() && r.n.as_deref() == variant);
    let rows: Vec<&UniqueRow> = one.map_or_else(|| tip.v.iter().collect(), |r| vec![r]);
    let first = rows.first()?;
    let common = |pick: fn(&UniqueRow) -> &Vec<String>, most: usize| {
        let all: Vec<String> = pick(first).iter().filter(|l| rows.iter().all(|r| pick(r).contains(l))).cloned().collect();
        // Past these the data lists a pool to pick from.
        if all.len() > most { vec![] } else { all }
    };
    ModLines { base: tip.b.clone(), implicits: common(|r| &r.i, MOST_IMPLICITS), explicits: common(|r| &r.e, MOST_EXPLICITS) }.some()
}

/// The same for a tooltip: a version the data has no lines for (Mageblood's "5 Flasks") doesn't leave it empty.
pub fn shown_mods(data: &GameData, tips: &Tips, info: &BaseType) -> Option<ModLines> {
    unique_mods(data, tips, info, None).or_else(|| {
        let tip = tips.uniques.get(&info.ref_name).filter(|_| !data.is_poe2())?;
        mod_lines(&UniqueTip { b: tip.b.clone(), v: tip.v.iter().filter(|r| !r.i.is_empty() || !r.e.is_empty()).cloned().collect() }, None)
    })
}
/// One Foulborn kind's lines and those only it has; the first kind when none is named.
pub fn foul_mods(tip: &UniqueTip, kind: Option<&str>) -> Option<(ModLines, Vec<String>)> {
    let row = tip.v.iter().find(|r| kind.is_some() && r.n.as_deref() == kind).or_else(|| tip.v.iter().find(|r| !r.m.is_empty()))?;
    Some((ModLines { base: tip.b.clone(), implicits: row.i.clone(), explicits: row.e.clone() }, row.m.clone()))
}

/// PoE 2: the lines every version on the base has. A random or hidden line isn't on a copy.
pub fn poe2_mod_lines(u: &Poe2Unique, base: Option<&str>) -> Option<ModLines> {
    let base = base?;
    let on_base: Vec<&Poe2Unique> = if u.variants.is_empty() {
        // The wiki can name a base the data has since renamed.
        vec![u]
    } else {
        std::iter::once(u).chain(&u.variants).filter(|v| v.base.as_deref() == Some(base)).collect()
    };
    let first = on_base.first()?;
    let keep = |pick: fn(&Poe2Unique) -> &Vec<String>| -> Vec<String> {
        let real = |l: &&String| !l.contains(['<', '>']) && !l.contains("(Hidden)") && on_base.iter().all(|v| pick(v).contains(l));
        pick(first).iter().filter(real).cloned().collect()
    };
    ModLines { base: base.into(), implicits: keep(|v| &v.implicit), explicits: keep(|v| &v.explicit) }.some()
}

/// A unique's mods from the game's own file of them.
pub fn unique_mods(data: &GameData, tips: &Tips, info: &BaseType, variant: Option<&str>) -> Option<ModLines> {
    if data.is_poe2() {
        poe2_mod_lines(tips.poe2.get(&info.ref_name)?, info.unique.as_ref().map(|u| u.base.as_str()))
    } else {
        mod_lines(tips.uniques.get(&info.ref_name)?, variant)
    }
}

/// Game text as Ctrl+Alt+C gives it, every roll at the bottom of its range.
pub fn unique_text(name: &str, base: &str, category: Option<&ItemCategory>, mods: &ModLines) -> String {
    let mut out = vec![format!("Item Class: {}", category.map_or("Unique", |c| c.as_str())), "Rarity: Unique".into(), name.into(), base.into()];
    for (header, lines) in [("{ Implicit Modifier }", &mods.implicits), ("{ Unique Modifier }", &mods.explicits)] {
        if lines.is_empty() { continue }
        out.push("--------".into());
        for l in lines {
            out.push(header.into());
            let low = re!(r"\((-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)\)").replace_all(l, "$1$0");
            out.extend(plain_line(&low).split('\n').map(String::from));
        }
    }
    out.join("\n")
}

/// Game text for a stackable item, as Ctrl+C gives it.
fn stack_text(name: &str, card: bool) -> String {
    let (rarity, class) = if card { ("Divination Card", "Divination Cards") } else { ("Currency", "Stackable Currency") };
    format!("Item Class: {class}\nRarity: {rarity}\n{name}\n--------\nStack Size: 1/1\n")
}

fn base_of(data: &GameData, info: &BaseType) -> Option<Arc<BaseType>> {
    data.items_by_ref(Namespace::Item, &info.unique.as_ref()?.base)?.into_iter().next()
}

/// A unique with its base, and its mods as unticked rows when the data has them.
/// `identified`: a rolled unique too, for the price check's Unidentified chip.
pub fn virtual_unique(data: &GameData, info: &Arc<BaseType>, mods: Option<&ModLines>, identified: bool) -> ParsedItem {
    let unique_base = base_of(data, info);
    let category = unique_base.as_ref().and_then(|b| b.craftable.as_ref()).map(|c| c.category.clone());
    let plain = |is_unidentified| ParsedItem {
        rarity: Some(ItemRarity::Unique),
        unique_base: unique_base.clone(),
        category: category.clone(),
        is_unidentified,
        ..ParsedItem::from_info(info.clone())
    };
    // A rolled unique is priced as it drops: unidentified, with no mods.
    let rolled = is_variable(&info.ref_name, data.is_poe2());
    let mut item = if rolled && !identified {
        plain(true)
    } else {
        // The data has one base's mods for a unique on several (Grand Spectrum).
        let on_base = mods.zip(unique_base.as_ref()).filter(|(m, b)| m.base == b.ref_name);
        on_base.and_then(|(m, b)| read_mods(data, info, b, m)).unwrap_or_else(|| plain(false))
    };
    // These only ever drop corrupted.
    if matches!(info.ref_name.as_str(), "Cortex" | "Replica Cortex") { item.is_corrupted = true }
    item.unid_unticked = rolled && identified;
    item
}

fn read_mods(data: &GameData, info: &BaseType, base: &BaseType, mods: &ModLines) -> Option<ParsedItem> {
    let category = base.craftable.as_ref().map(|c| &c.category);
    let read = |l: &ModLines| woke_core::parse(data, &unique_text(&info.ref_name, &base.ref_name, category, l)).ok().filter(|i| i.info.ref_name == info.ref_name);
    let whole = |l: &ModLines| read(l).filter(|i| i.new_mods.len() == l.implicits.len() + l.explicits.len());
    // A negative range has no lowest roll the reader takes the same way.
    let plain = |l: &Vec<String>| l.iter().filter(|l| !l.contains("-(") && !l.contains("(-")).cloned().collect::<Vec<_>>();
    let mut lines = ModLines { base: mods.base.clone(), implicits: plain(&mods.implicits), explicits: plain(&mods.explicits) };
    let first = match whole(&lines) {
        Some(i) => i,
        None => {
            // A line the reader can't take stays out; the others still become rows.
            let implicit = |l: &&String| whole(&ModLines { implicits: vec![l.to_string()], ..ModLines::default() }).is_some();
            let explicit = |l: &&String| whole(&ModLines { explicits: vec![l.to_string()], ..ModLines::default() }).is_some();
            lines = ModLines {
                implicits: lines.implicits.iter().filter(implicit).cloned().collect(),
                explicits: lines.explicits.iter().filter(explicit).cloned().collect(),
                base: lines.base,
            }.some()?;
            whole(&lines)?
        }
    };
    // A stat on more than one line of a section is a choice the data lists in
    // full, and one that isn't a roll (a jewel's seed) has no lowest value.
    let split = lines.implicits.len();
    let mut count: HashMap<(bool, &str), usize> = HashMap::new();
    for (i, m) in first.new_mods.iter().enumerate() {
        let mut refs: Vec<&str> = m.stats.iter().map(|s| s.stat.ref_.as_str()).collect();
        refs.sort_unstable();
        refs.dedup();
        refs.into_iter().for_each(|r| *count.entry((i < split, r)).or_default() += 1);
    }
    let keep: Vec<bool> = first.new_mods.iter().enumerate()
        .map(|(i, m)| m.stats.iter().all(|s| count[&(i < split, s.stat.ref_.as_str())] == 1 && s.stat.better != StatBetter::NotComparable))
        .collect();
    let mut item = if keep.iter().all(|k| *k) {
        first
    } else {
        let kept = |l: &Vec<String>, from: usize| l.iter().enumerate().filter(|(i, _)| keep[from + i]).map(|(_, l)| l.clone()).collect::<Vec<_>>();
        read(&ModLines { base: lines.base.clone(), implicits: kept(&lines.implicits, 0), explicits: kept(&lines.explicits, split) })?
    };
    item.unknown_modifiers.clear();
    item.rolls_from_data = true;
    Some(item)
}

/// One of a unique's versions, on its own base. `variant`: poe.ninja's; `tip`: the data's name for it.
pub fn make_version(data: &GameData, tips: &Tips, own: &Arc<BaseType>, variant: &str, tip: Option<&str>) -> Option<ParsedItem> {
    let on = |b: &Arc<BaseType>| b.unique.as_ref().is_some_and(|u| variant.split(", ").any(|v| v == u.base));
    let info = data.items_by_ref(Namespace::Unique, &own.ref_name).unwrap_or_default().into_iter().find(on).unwrap_or_else(|| own.clone());
    let mods = unique_mods(data, tips, &info, tip);
    // A rolled unique is checked by name as an unidentified copy, its version as that version's mods.
    if tip.is_some() && is_variable(&info.ref_name, data.is_poe2())
        && let (Some(m), Some(base)) = (&mods, base_of(data, &info))
    {
        let text = unique_text(&info.ref_name, &base.ref_name, base.craftable.as_ref().map(|c| &c.category), m);
        return woke_core::parse(data, &text).ok();
    }
    make(data, &info, false, mods.as_ref())
}

/// Priced by what the copy says, which a name can't stand for.
const NOT_BY_NAME: [&str; 5] = ["Scrying Orb", "Mercenary Warrant", "Viscera", "Inscribed Ultimatum", "Message in a Bottle"];
const NO_BASE: [&str; 4] = ["Timeless Jewel", "Map", "Blighted Map", "Blight-ravaged Map"];
const BY_AREA: [&str; 4] = ["Chronicle of Atzoatl", "Mirrored Tablet", "Forbidden Tome", "Expedition Logbook"];
const AREA_LEVEL: f64 = 83.0;

/// A base as a white copy at item level 86.
fn base_item(info: &Arc<BaseType>, poe2: bool) -> Option<ParsedItem> {
    use ItemCategory::*;
    if info.namespace != Namespace::Item {
        return None;
    }
    let item = ParsedItem::from_info(info.clone());
    if BY_AREA.contains(&info.ref_name.as_str()) && !(poe2 && info.trade_tag.is_some()) {
        let area_level = Some(AREA_LEVEL);
        return Some(if info.ref_name == "Expedition Logbook" {
            ParsedItem { category: Some(ExpeditionLogbook), rarity: Some(ItemRarity::Normal), area_level, logbook_area_mods: Some(vec![vec![]]), ..item }
        } else {
            ParsedItem { category: Some(Currency), area_level, ..item }
        });
    }
    let category = info.craftable.as_ref()?.category.clone();
    let never = matches!(category, Chart | Viscera | MercenaryWarrant | HeistBlueprint) || category.as_str() == "Unique Fragment";
    if never || info.trade_tag.is_some() || NO_BASE.contains(&info.ref_name.as_str()) {
        return None;
    }
    let item_level = Some(if category == ClusterJewel { 84.0 } else { 86.0 });
    Some(ParsedItem { category: Some(category), rarity: Some(ItemRarity::Normal), item_level, ..item })
}

/// What a check of the item reads. None: it can't be checked by name.
/// `white`: a base named as one, whatever else has its name.
pub fn make(data: &GameData, info: &Arc<BaseType>, white: bool, mods: Option<&ModLines>) -> Option<ParsedItem> {
    let known = |ns| data.items_by_ref(ns, &info.ref_name).is_some();
    let kind = match info.namespace {
        Namespace::Item if !white => [Namespace::Unique, Namespace::Gem, Namespace::DivinationCard].into_iter().find(|ns| known(*ns)).unwrap_or(Namespace::Item),
        ns => ns,
    };
    let read = |card| woke_core::parse(data, &stack_text(&info.ref_name, card)).ok();
    if kind == Namespace::Unique {
        return Some(virtual_unique(data, info, mods, false));
    }
    let item = ParsedItem::from_info(info.clone());
    if info.namespace == Namespace::CapturedBeast {
        return Some(ParsedItem { category: Some(ItemCategory::CapturedBeast), ..item });
    }
    if info.craftable.as_ref().is_some_and(|c| c.category == ItemCategory::Invitation) {
        return Some(ParsedItem { category: Some(ItemCategory::Invitation), rarity: Some(ItemRarity::Normal), ..item });
    }
    if kind == Namespace::Gem {
        // Vaal gems are always corrupted.
        let is_corrupted = info.gem.as_ref().is_some_and(|g| g.vaal == Some(true));
        return Some(ParsedItem { category: Some(ItemCategory::Gem), gem_level: Some(1.0), is_corrupted, ..item });
    }
    if let Some(base) = base_item(info, data.is_poe2()) {
        return Some(base);
    }
    if kind == Namespace::DivinationCard {
        return read(true);
    }
    by_stack(info).then(|| read(false)).flatten()
}

/// The item a tool's page asks a price check of, as it sent it (`createVirtualItem`, or a unique read
/// from the data's lines). `text`: its text, "VIRTUAL_ITEM" for one that has none.
pub fn from_page(data: &GameData, text: &str, v: &serde_json::Value) -> Option<ParsedItem> {
    let word = |v: &serde_json::Value| v.as_str().map(str::to_owned);
    let on = |k: &str| v[k] == true;
    let mut item = if text != "VIRTUAL_ITEM" {
        woke_core::parse(data, text).ok()?
    } else {
        let info = &v["info"];
        let kind = info["namespace"].as_str()?;
        let ns = [Namespace::Item, Namespace::Unique, Namespace::DivinationCard, Namespace::Gem, Namespace::CapturedBeast].into_iter().find(|n| n.as_str() == kind)?;
        let named = data.items_by_ref(ns, info["refName"].as_str()?)?;
        // A unique on several bases is one of each.
        let base = info["unique"]["base"].as_str();
        let one = named.iter().find(|i| i.unique.as_ref().map(|u| u.base.as_str()) == base).or(named.first())?.clone();
        ParsedItem {
            rarity: match v["rarity"].as_str() { Some("Normal") => Some(ItemRarity::Normal), Some("Magic") => Some(ItemRarity::Magic), Some("Rare") => Some(ItemRarity::Rare), Some("Unique") => Some(ItemRarity::Unique), _ => None },
            category: v["category"].as_str().map(ItemCategory::from),
            unique_base: word(&v["uniqueBase"]["refName"]).and_then(|b| data.items_by_ref(Namespace::Item, &b)?.into_iter().next()),
            item_level: v["itemLevel"].as_f64(),
            area_level: v["areaLevel"].as_f64(),
            gem_level: v["gemLevel"].as_f64(),
            logbook_area_mods: v["logbookAreaMods"].is_array().then(|| vec![vec![]]),
            is_unidentified: on("isUnidentified"),
            ..ParsedItem::from_info(one)
        }
    };
    if on("rollsFromData") {
        // Lines of the data, not of a copy: nothing in them is the game's own wording.
        item.unknown_modifiers.clear();
        item.rolls_from_data = true;
    }
    if on("isCorrupted") { item.is_corrupted = true }
    item.unid_unticked = on("unidUnticked");
    Some(item)
}

/// What trades in bulk, and what has no category: searched by name.
fn by_stack(info: &BaseType) -> bool {
    info.trade_tag.is_some()
        || info.ref_name == "Facetor's Lens"
        || (info.craftable.is_none() && info.namespace == Namespace::Item && !NOT_BY_NAME.contains(&info.ref_name.as_str()))
}

/// Whether `make` gives an item, without making it.
pub fn can_make(info: &Arc<BaseType>, poe2: bool) -> bool {
    info.namespace != Namespace::Item
        || info.craftable.as_ref().is_some_and(|c| c.category == ItemCategory::Invitation)
        || base_item(info, poe2).is_some()
        || by_stack(info)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use woke_core::Game;

    fn load(game: Game) -> (GameData, Tips) {
        let public = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public");
        let data = GameData::load(&public, game).unwrap();
        let tips = Tips::load(&public, &data);
        (data, tips)
    }
    fn of(data: &GameData, tips: &Tips, ns: Namespace, name: &str) -> Option<ParsedItem> {
        let info = data.items_by_ref(ns, name).unwrap().remove(0);
        make(data, &info, false, unique_mods(data, tips, &info, None).as_ref())
    }

    #[test]
    fn items_made_by_name_read_as_todays_do() {
        let (data, tips) = load(Game::Poe1);
        let hh = of(&data, &tips, Namespace::Unique, "Headhunter").unwrap();
        assert!(hh.rolls_from_data && !hh.is_unidentified);
        assert_eq!(hh.unique_base.as_ref().unwrap().ref_name, "Leather Belt");
        assert!(!hh.new_mods.is_empty());
        assert!(of(&data, &tips, Namespace::Unique, "Watcher's Eye").unwrap().is_unidentified);
        assert!(of(&data, &tips, Namespace::Unique, "Cortex").unwrap().is_corrupted);
        assert_eq!(of(&data, &tips, Namespace::DivinationCard, "The Doctor").unwrap().category, Some(ItemCategory::DivinationCard));
        assert_eq!(of(&data, &tips, Namespace::Item, "Divine Orb").unwrap().info.ref_name, "Divine Orb");
        assert_eq!(of(&data, &tips, Namespace::Item, "Leather Belt").unwrap().item_level, Some(86.0));
        assert_eq!(of(&data, &tips, Namespace::Gem, "Enlighten Support").unwrap().gem_level, Some(1.0));
        assert!(of(&data, &tips, Namespace::Item, "Timeless Jewel").is_none());
        let (data, tips) = load(Game::Poe2);
        assert!(of(&data, &tips, Namespace::Unique, "Headhunter").unwrap().rolls_from_data);
        assert_eq!(of(&data, &tips, Namespace::Item, "Exalted Orb").unwrap().info.ref_name, "Exalted Orb");
    }

    /// The page's item comes over as JSON of the same shape as ours.
    #[test]
    fn a_pages_item_is_the_same_one() {
        for (game, all) in [
            (Game::Poe1, &[(Namespace::Unique, "Headhunter"), (Namespace::Unique, "Watcher's Eye"), (Namespace::Unique, "Cortex"), (Namespace::Unique, "Mageblood"), (Namespace::Item, "Leather Belt"), (Namespace::Item, "Expedition Logbook"),
                (Namespace::Item, "Chronicle of Atzoatl"), (Namespace::Item, "Divine Orb"), (Namespace::DivinationCard, "The Doctor"), (Namespace::Gem, "Enlighten Support"), (Namespace::Gem, "Vaal Grace"), (Namespace::CapturedBeast, "Craicic Croaker"),
                (Namespace::Item, "Incandescent Invitation")][..]),
            (Game::Poe2, &[(Namespace::Unique, "Headhunter"), (Namespace::Unique, "Mageblood"), (Namespace::Item, "Heavy Belt"), (Namespace::Item, "Exalted Orb"), (Namespace::Item, "Iron Rune"), (Namespace::Gem, "Fireball")][..]),
        ] {
            let (data, tips) = load(game);
            for (ns, name) in all {
                let ours = of(&data, &tips, *ns, name).unwrap_or_else(|| panic!("{name}"));
                let sent = serde_json::to_value(&ours).unwrap();
                let got = from_page(&data, &ours.raw_text, &sent).unwrap_or_else(|| panic!("{name}"));
                assert_eq!(serde_json::to_value(&got).unwrap(), sent, "{name}");
                assert_eq!((got.rolls_from_data, got.is_unidentified, got.info.unique.as_ref().map(|u| &u.base)), (ours.rolls_from_data, ours.is_unidentified, ours.info.unique.as_ref().map(|u| &u.base)));
            }
        }
        // Each base of a unique on several is its own item.
        let (data, _) = load(Game::Poe1);
        for i in data.items_by_ref(Namespace::Unique, "Grand Spectrum").unwrap() {
            let ours = virtual_unique(&data, &i, None, false);
            let got = from_page(&data, &ours.raw_text, &serde_json::to_value(&ours).unwrap()).unwrap();
            assert_eq!(got.info.unique.as_ref().unwrap().base, i.unique.as_ref().unwrap().base);
        }
    }

    #[test]
    fn a_version_takes_its_own_mods() {
        let row = |n: &str, e: &[&str]| UniqueRow { n: Some(n.into()), e: e.iter().map(|s| s.to_string()).collect(), ..UniqueRow::default() };
        let tip = UniqueTip { b: "Ring".into(), v: vec![row("Fire", &["a", "f"]), row("Cold", &["a", "c"])] };
        assert_eq!(mod_lines(&tip, Some("Cold")).unwrap().explicits, ["a", "c"]);
        assert_eq!(mod_lines(&tip, None).unwrap().explicits, ["a"]);
        let mods = ModLines { base: "Ring".into(), implicits: vec![], explicits: vec!["+(10-20) to [Life|Life]".into()] };
        assert_eq!(unique_text("X", "Ring", None, &mods), "Item Class: Unique\nRarity: Unique\nX\nRing\n--------\n{ Unique Modifier }\n+10(10-20) to Life");
    }
}
