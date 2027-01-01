//! Pale Sovereign's Demand (PoE 2): 1 Lesser, 1 Moderate and at most 1 Greater Affinity of 97.
//! Each has a tag, and its lines unlock with the number of equipped items that carry it
//! (affinities.ts).
use crate::megalo::price_filter;
use serde::Deserialize;
use serde_json::{Value, json};
use woke_base::text::locale_cmp;
use woke_core::GameData;

pub const NAME: &str = "Pale Sovereign's Demand";
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub enum Tier { Lesser, Moderate, Greater }
pub const TIERS: [Tier; 3] = [Tier::Lesser, Tier::Moderate, Tier::Greater];
impl Tier {
    pub fn word(self) -> &'static str { ["Lesser", "Moderate", "Greater"][self as usize] }
    pub fn letter(self) -> &'static str { ["L", "M", "G"][self as usize] }
}
#[derive(Clone, Debug, Deserialize)]
pub struct Affinity { pub tier: Tier, pub name: String, pub tag: String, pub lines: Vec<String> }
#[derive(Deserialize)]
struct File { list: Vec<Affinity> }
pub fn read(bytes: &[u8]) -> Option<Vec<Affinity>> { serde_json::from_slice::<File>(bytes).ok().map(|f| f.list).filter(|l| !l.is_empty()) }

/// Damage first, then defences, then the rest.
pub const TAGS: [&str; 19] = ["Attack", "Caster", "Physical", "Fire", "Cold", "Lightning", "Chaos", "Minion", "Critical", "Speed", "Ailment", "Curse", "Aura", "Life", "Mana", "Armour", "Evasion", "Energy Shield", "Resistance"];
pub fn counts(list: &[Affinity]) -> Vec<(&'static str, usize)> { TAGS.iter().map(|t| (*t, list.iter().filter(|a| a.tag == *t).count())).filter(|t| t.1 > 0).collect() }

/// One name under a tag, with the tiers it comes in.
#[derive(Clone, Debug)]
pub struct Row<'a> { pub name: &'a str, pub tiers: [Option<&'a Affinity>; 3] }
impl<'a> Row<'a> {
    /// The highest tier has the most to say.
    pub fn best(&self) -> &'a Affinity { self.tiers.iter().rev().flatten().next().expect("a row is made of one") }
}
/// Those of the tags; with something typed, all that have every word of it, whatever their tag.
pub fn groups<'a>(list: &'a [Affinity], tags: &[String], query: &str) -> Vec<(&'static str, Vec<Row<'a>>)> {
    let query = query.to_lowercase();
    let words: Vec<&str> = query.split_whitespace().collect();
    let hit = |a: &Affinity| if words.is_empty() { tags.contains(&a.tag) } else { let t = format!("{}\n{}", a.name, a.lines.join("\n")).to_lowercase(); words.iter().all(|w| t.contains(w)) };
    TAGS.iter().filter_map(|tag| {
        let mut rows: Vec<Row> = vec![];
        for a in list.iter().filter(|a| a.tag == *tag && hit(a)) {
            let i = rows.iter().position(|r| r.name == a.name).unwrap_or_else(|| { rows.push(Row { name: &a.name, tiers: [None; 3] }); rows.len() - 1 });
            rows[i].tiers[a.tier as usize] = Some(a);
        }
        // The names every tier has first.
        rows.sort_by(|a, b| a.tiers[0].is_none().cmp(&b.tiers[0].is_none()).then_with(|| locale_cmp(a.name, b.name)));
        (!rows.is_empty()).then_some((*tag, rows))
    }).collect()
}

pub fn key(tier: Tier, name: &str) -> String { format!("{}|{name}", tier.word()) }
pub fn of_key(key: &str) -> Option<(Tier, &str)> { let (t, name) = key.split_once('|')?; Some((*TIERS.iter().find(|x| x.word() == t)?, name.split('|').next().filter(|n| !n.is_empty())?)) }

/// The trade site's id for one.
pub fn stat(data: &GameData, tier: Tier, name: &str) -> Option<String> {
    let s = data.stat_by_ref(&format!("Grants {} {name} Affinity", tier.word()))?;
    match s { woke_core::data::StatOrGroup::Stat(s) => s.trade.ids.get("explicit")?.first().cloned(), _ => None }
}
/// `any`: that many of all of them; else one for each tier something is ticked in, as a jewel has one of each.
pub fn query(picks: &[(Tier, String)], any: Option<usize>, max_div: Option<f64>) -> Value {
    let group = |min: usize, of: Vec<&String>| json!({ "type": "count", "value": { "min": min }, "filters": of.iter().map(|id| json!({ "id": id, "disabled": false })).collect::<Vec<_>>() });
    let stats: Vec<Value> = match any {
        Some(_) if picks.is_empty() => vec![],
        Some(need) => vec![group(need.min(picks.len()).clamp(1, 3), picks.iter().map(|p| &p.1).collect())],
        None => TIERS.iter().map(|t| picks.iter().filter(|p| p.0 == *t).map(|p| &p.1).collect::<Vec<_>>()).filter(|g| !g.is_empty()).map(|g| group(1, g)).collect(),
    };
    let mut q = json!({ "name": NAME, "type": "Diamond", "stats": stats });
    if let Some(p) = price_filter(max_div) { q["filters"] = json!({ "trade_filters": p }) }
    q
}
/// "Jewels with Crushing or Subdual (Moderate) and Assault (Greater)."
pub fn summary(picks: &[(Tier, &str)], any: Option<usize>) -> String {
    if picks.is_empty() { return "Select at least one Affinity to search.".into() }
    if let Some(need) = any { return format!("Jewels with at least {} of these {} Affinities.", need.min(picks.len()).clamp(1, 3), picks.len()) }
    let parts: Vec<String> = TIERS.iter().map(|t| (t, picks.iter().filter(|p| p.0 == *t).map(|p| p.1).collect::<Vec<_>>())).filter(|p| !p.1.is_empty()).map(|(t, n)| format!("{} ({})", n.join(" or "), t.word())).collect();
    format!("Jewels with {}.", parts.join(" and "))
}
