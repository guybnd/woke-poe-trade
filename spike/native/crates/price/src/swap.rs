//! Mods a Harvest craft or a Genteel's Ducat can change into another element or
//! attribute, and the searches that price each result (harvest-swap/).
use crate::filters::types::*;
use crate::trade::search_body;
use serde_json::Value;
use std::sync::Arc;
use woke_core::GameData;
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::modifiers::ModifierType as T;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FamilyId { Res, MaxRes, EleDamage, FlatDamage, Attribute }

/// Which mods a craft covers. The list is hand-made in today's app too: which mods
/// it really hits is decided by tags the app doesn't have.
#[derive(Debug, PartialEq)]
pub struct Family {
    pub id: FamilyId,
    label: &'static str,
    /// Each member's stat, "{}" for the key's word.
    members: &'static [&'static str],
    pub words: [&'static str; 3],
    /// The outcome is random among the other keys.
    pub random: bool,
    /// Tiers differ between keys: searched at any roll.
    pub any_roll: bool,
    /// Only while its row is ticked: plain resistance changes nothing in a total's search.
    only_ticked: bool,
    default_on: bool,
}
const ELEMENTS: [&str; 3] = ["Fire", "Cold", "Lightning"];
const fn family(id: FamilyId, label: &'static str, members: &'static [&'static str], default_on: bool) -> Family {
    Family { id, label, members, words: ELEMENTS, random: false, any_roll: false, only_ticked: false, default_on }
}
static FAMILIES: [Family; 5] = [
    Family { only_ticked: true, ..family(FamilyId::Res, "Resistance", &["+#% to {} Resistance", "+#% total to {} Resistance"], true) },
    family(FamilyId::MaxRes, "Maximum resistance", &["+#% to maximum {} Resistance"], true),
    family(FamilyId::EleDamage, "Elemental damage", &["#% increased {} Damage"], true),
    Family { any_roll: true, ..family(FamilyId::FlatDamage, "Added elemental damage", &["Adds # to # {} Damage", "Adds # to # {} Damage to Attacks", "Adds # to # {} Damage to Spells"], false) },
    Family { words: ["Strength", "Dexterity", "Intelligence"], random: true, ..family(FamilyId::Attribute, "Attributes", &["+# to {}", "+# total to {}"], false) },
];

fn has_word(text: &str, words: &[&str]) -> bool {
    words.iter().any(|w| text.match_indices(w).any(|(i, _)| {
        let edge = |c: Option<char>| c.is_none_or(|c| !c.is_ascii_alphanumeric() && c != '_');
        edge(text[..i].chars().next_back()) && edge(text[i + w.len()..].chars().next())
    }))
}

impl Family {
    fn stat(&self, member: usize, key: usize) -> String { self.members[member].replace("{}", self.words[key]) }
    /// Whether the craft hits this stat too, for the random-target warning.
    fn catches(&self, stat: &str) -> bool {
        let after = |start: usize| ELEMENTS.iter().filter_map(|w| stat[start..].match_indices(w).map(|(i, _)| start + i + w.len()).next()).min();
        match self.id {
            FamilyId::Res => has_word(stat, &ELEMENTS) && (stat.ends_with("Resistance") || stat.ends_with("Resistances")),
            FamilyId::MaxRes => stat.find("maximum ").and_then(after).is_some_and(|i| stat[i..].contains("Resistance")),
            FamilyId::EleDamage | FamilyId::FlatDamage => ELEMENTS.iter().any(|w| stat.contains(&format!("{w} Damage"))),
            FamilyId::Attribute => has_word(stat, &["Strength", "Dexterity", "Intelligence", "all Attributes"]),
        }
    }
    /// The craft that does it.
    pub fn craft(&self) -> &'static str { if self.random { "Genteel's Ducat" } else { "Harvest swap" } }
    /// What it changes, beside the craft's name.
    pub fn what(&self) -> &'static str { self.label }
    /// What changing it costs: the items, and how many of each. 3.30: 300 of the
    /// lifeforce of both elements, a damage swap a Crystallised Rancour too.
    pub fn cost(&self, from: usize, to: usize) -> Vec<(&'static str, f64)> {
        const LIFEFORCE: [&str; 3] = ["Wild Crystallised Lifeforce", "Primal Crystallised Lifeforce", "Vivid Crystallised Lifeforce"];
        if self.random { return vec![("Genteel's Ducat", 1.)] }
        let mut parts = vec![(LIFEFORCE[from], 300.), (LIFEFORCE[to], 300.)];
        if matches!(self.id, FamilyId::EleDamage | FamilyId::FlatDamage) { parts.push(("Crystallised Rancour", 1.)) }
        parts
    }
}
/// In chaos; `None` when a part has no price.
pub fn chaos(cost: &[(&str, f64)], price: impl Fn(&str) -> Option<f64>) -> Option<f64> {
    cost.iter().map(|(item, n)| Some(price(item).filter(|c| *c > 0.)? * n)).sum()
}
/// "300 Wild + 300 Primal + 1 Rancour"
pub fn cost_text(cost: &[(&str, f64)]) -> String {
    cost.iter().map(|(item, n)| format!("{n} {}", item.replace(" Crystallised Lifeforce", "").replace("Crystallised ", ""))).collect::<Vec<_>>().join(" + ")
}
/// The Flip tab's heading: the crafts its mods can take, each once.
pub fn panel_name(all: &[Candidate]) -> String {
    let mut names: Vec<&str> = vec![];
    for c in all { if !names.contains(&c.family.craft()) { names.push(c.family.craft()) } }
    if names.is_empty() { "Harvest swap".into() } else { names.join(" · ") }
}

/// Families switched away from their default, and the highlight limit in chaos.
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Config { on: std::collections::HashMap<String, bool>, highlight_chaos: Option<f64> }
impl Config {
    fn is_on(&self, f: &Family) -> bool {
        let id = match f.id { FamilyId::Res => "res", FamilyId::MaxRes => "maxRes", FamilyId::EleDamage => "eleDamage", FamilyId::FlatDamage => "flatDamage", FamilyId::Attribute => "attribute" };
        self.on.get(id).copied().unwrap_or(f.default_on)
    }
    /// A swap cheaper than this is lit.
    pub fn limit(&self) -> f64 { self.highlight_chaos.unwrap_or(20.) }
}

/// What a row is searched as: every key it can be, or one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode { Any, Key(usize) }

#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    pub row: RowId,
    pub family: &'static Family,
    member: usize,
    /// The key the mod has now.
    pub from: usize,
    pub targets: Vec<usize>,
    /// Another mod is hit by the same craft: the game picks one of the two.
    pub random_target: bool,
    /// The bottom of its tier: a swap rerolls inside the tier.
    tier_min: Option<f64>,
}

/// The rows a swap can change.
pub fn detect(item: &ParsedItem, stats: &[FilterOrGroup], config: &Config) -> Vec<Candidate> {
    if !matches!(item.rarity, Some(ItemRarity::Rare | ItemRarity::Magic)) || item.is_corrupted || item.is_mirrored || item.is_unmodifiable { return vec![] }
    stats.iter().filter_map(|s| {
        let FilterOrGroup::Row(f) = s else { return None };
        let (family, member, from) = FAMILIES.iter().find_map(|fam| (0..fam.members.len()).flat_map(|m| (0..3).map(move |k| (m, k))).find(|(m, k)| fam.stat(*m, *k) == f.stat_ref).map(|(m, k)| (fam, m, k)))?;
        if !config.is_on(family) || !matches!(f.tag, FilterTag::Type(T::Explicit | T::Pseudo)) { return None }
        // A picked row keeps its picker while unticked, so the pick can be undone.
        if family.only_ticked && f.disabled && f.swap_pick.is_none() { return None }
        // Its number must come from the one plain mod the craft changes. A swap search
        // would mix a fractured-only row's id with the others' any-copy ids.
        let [source] = &f.sources[..] else { return None };
        if source.modifier.info.kind != T::Explicit || source.modifier.stats.len() != 1 || source.stat.stat.ref_ != family.stat(0, from) { return None }
        if f.trade_id.first().is_some_and(|id| id.starts_with("fractured.")) { return None }
        let others: Vec<&str> = item.new_mods.iter().filter(|m| matches!(m.info.kind, T::Explicit | T::Fractured | T::Crafted) && !Arc::ptr_eq(m, &source.modifier))
            .flat_map(|m| &m.stats).map(|s| s.stat.ref_.as_str()).collect();
        let caught = |r: &&&str| family.catches(r);
        // The ducat needs the item's only attribute mod.
        if family.random && others.iter().any(|r| caught(&r)) { return None }
        // The game won't put a second mod of the same kind on the item.
        let targets: Vec<usize> = (0..3).filter(|k| *k != from && !(0..family.members.len()).any(|m| others.contains(&family.stat(m, *k).as_str()))).collect();
        if targets.is_empty() { return None }
        Some(Candidate {
            row: f.id, family, member, from, targets,
            random_target: !family.random && others.iter().any(|r| caught(&r) && r.contains(family.words[from])),
            tier_min: if family.any_roll { None } else { source.stat.roll.as_ref().map(|r| r.min) },
        })
    }).collect()
}

fn trade_ids(data: &GameData, f: &StatFilter, own: &[String], to: &str) -> Vec<String> {
    let kind = f.tag.as_str();
    let ids = |s: &woke_core::data::Stat| s.trade.ids.get(kind).map(<[String]>::to_vec);
    let stats = |r: &str| data.stat_by_ref(r).map(|s| s.stats().to_vec()).unwrap_or_default();
    let (from, to) = (stats(&f.stat_ref), stats(to));
    // The one that stands where the row's own ids stand for its stat.
    let at = from.iter().position(|s| ids(s).is_some_and(|i| own.first().is_some_and(|o| i.contains(o))));
    at.and_then(|i| ids(to.get(i)?)).or_else(|| to.iter().find_map(ids)).unwrap_or_default()
}

impl Candidate {
    pub fn word(&self, key: usize) -> &'static str { self.family.words[key] }
    pub fn keys(&self, mode: Mode) -> Vec<usize> {
        match mode { Mode::Any => std::iter::once(self.from).chain(self.targets.iter().copied()).collect(), Mode::Key(k) => vec![k] }
    }
    /// The plain mod's stat under a key, as a listing has it.
    pub fn plain_stat(&self, key: usize) -> String { self.family.stat(0, key) }
    /// The lowest roll a swap is sure to give.
    pub fn lowest(&self, f: &StatFilter) -> Option<f64> {
        if self.family.any_roll { None } else { self.tier_min.or_else(|| f.roll.as_ref()?.min) }
    }
    fn ids(&self, data: &GameData, f: &StatFilter, own: &[String], mode: Mode) -> Vec<String> {
        self.keys(mode).into_iter().flat_map(|k| if k == self.from { own.to_vec() } else { trade_ids(data, f, own, &self.family.stat(self.member, k)) }).collect()
    }
    /// The row's search with the mod as any of these keys, every other filter as it is.
    pub fn body(&self, data: &GameData, filters: &ItemFilters, stats: &[FilterOrGroup], mode: Mode) -> Option<Value> {
        let next: Vec<FilterOrGroup> = stats.iter().map(|s| match s {
            FilterOrGroup::Row(f) if f.id == self.row => {
                let own = f.swap_pick.as_ref().map_or(&f.trade_id, |p| &p.trade_id);
                let mut f = StatFilter { trade_id: self.ids(data, f, own, mode), disabled: false, ..f.clone() };
                let low = self.lowest(&f);
                if let Some(r) = &mut f.roll { (r.min, r.max) = (low, None) }
                FilterOrGroup::Row(f)
            }
            s => s.clone(),
        }).collect();
        search_body(data, filters, &next).ok()
    }
    /// What the row is picked to search as; `None`: the item's own.
    pub fn picked(&self, f: &StatFilter) -> Option<Mode> {
        let p = f.swap_pick.as_ref()?;
        Some(self.family.words.iter().position(|w| *w == p.mode).map_or(Mode::Any, Mode::Key))
    }
    /// Makes the row search as `mode`; `None` puts the item's own back. True when it changed.
    pub fn pick(&self, data: &GameData, f: &mut StatFilter, mode: Option<Mode>) -> bool {
        if self.picked(f) == mode { return false }
        let was = f.swap_pick.take();
        let own = was.as_ref().map_or_else(|| f.trade_id.clone(), |p| p.trade_id.clone());
        let roll = was.map_or_else(|| f.roll.as_ref().map(|r| (r.min, r.max)), |p| p.roll);
        // The row's own roll first: a pick from another pick starts from the item.
        if let (Some(r), Some(own)) = (&mut f.roll, roll) { (r.min, r.max) = own }
        let Some(mode) = mode else { f.trade_id = own; return true };
        if self.family.any_roll && let Some(r) = &mut f.roll { (r.min, r.max) = (None, None) }
        let mut keys = self.keys(mode);
        keys.sort_unstable();
        f.trade_id = self.ids(data, f, &own, mode);
        f.swap_pick = Some(SwapPick {
            mode: match mode { Mode::Any => "any", Mode::Key(k) => self.word(k) }.into(), own: self.word(self.from).into(),
            keys: keys.into_iter().map(|k| (self.word(k).into(), self.family.stat(self.member, k))).collect(), trade_id: own, roll,
        });
        f.disabled = false;
        true
    }
}

/// A picked row says what it searches: "Fire, Cold or Lightning" for "Fire".
pub fn picked_text(text: &str, pick: &SwapPick) -> String {
    let words: Vec<&str> = pick.keys.iter().map(|k| k.0.as_str()).collect();
    let said = match &words[..] { [] => return text.into(), [one] => one.to_string(), [first @ .., last] => format!("{} or {last}", first.join(", ")) };
    text.replacen(&pick.own, &said, 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn families_and_costs() {
        let [res, max, damage, flat, attribute] = &FAMILIES;
        assert_eq!(max.stat(0, 1), "+#% to maximum Cold Resistance");
        assert!(res.catches("+#% to Fire and Cold Resistances") && !res.catches("#% increased Fire Damage") && !res.catches("+#% to Chaos Resistance"));
        assert!(max.catches("+#% to maximum Fire Resistance") && !max.catches("+#% to Fire Resistance"));
        assert!(damage.catches("Adds # to # Cold Damage to Attacks") && attribute.catches("+# to all Attributes"));
        assert_eq!(cost_text(&flat.cost(0, 2)), "300 Wild + 300 Vivid + 1 Rancour");
        assert_eq!(chaos(&res.cost(0, 1), |n| Some(if n.starts_with("Wild") { 0.02 } else { 0.01 })), Some(9.));
        assert_eq!(chaos(&attribute.cost(0, 1), |_| None), None);
    }

    #[test]
    fn a_picked_row_says_so() {
        let keys = |w: &[&str]| SwapPick { mode: "any".into(), own: "Fire".into(), keys: w.iter().map(|w| (w.to_string(), String::new())).collect(), trade_id: vec![], roll: None };
        assert_eq!(picked_text("+#% to Fire Resistance", &keys(&["Fire", "Cold", "Lightning"])), "+#% to Fire, Cold or Lightning Resistance");
        assert_eq!(picked_text("+#% to Fire Resistance", &keys(&["Cold"])), "+#% to Cold Resistance");
    }

    #[test]
    fn a_config_as_kept() {
        let c: Config = serde_json::from_str(r#"{"on":{"flatDamage":true,"res":false},"highlightChaos":5}"#).unwrap();
        assert_eq!((c.is_on(&FAMILIES[0]), c.is_on(&FAMILIES[1]), c.is_on(&FAMILIES[3]), c.limit()), (false, true, true, 5.));
    }
}
