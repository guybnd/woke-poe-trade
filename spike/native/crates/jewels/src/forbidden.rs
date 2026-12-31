//! Which notables a Forbidden Flame and Flesh pair can give a class, and the trade searches
//! for one (PoE 1; forbidden/notables.ts). Both jewels name the same notable, of any of the
//! class's ascendancies or the one only these jewels give, and a build has one pair.
use serde_json::{Value, json};
use std::collections::BTreeMap;
use woke_base::text::locale_cmp;
use woke_core::GameData;
use woke_price::filters::pick_list::{class_of as ascendancy_class, only_here, stat_lines};
pub use woke_price::filters::pick_list::{CLASSES, ONLY_HERE};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Jewel { Flame, Flesh }
impl Jewel {
    pub fn name(self) -> &'static str { ["Forbidden Flame", "Forbidden Flesh"][self as usize] }
    pub fn base(self) -> &'static str { ["Crimson Jewel", "Cobalt Jewel"][self as usize] }
}
/// The class of a class's or an ascendancy's name, PoB's, the game's or the tree's, which still
/// calls the Warden "Raider".
pub fn class_of(name: &str) -> Option<&'static str> { CLASSES.iter().copied().find(|c| *c == name).or_else(|| ascendancy_class(if name == "Warden" { "Raider" } else { name })) }
/// The ascendancy as it's shown; none for a class.
pub fn ascendancy(name: &str) -> Option<&str> { if name.is_empty() || CLASSES.contains(&name) { return None } class_of(name)?; Some(if name == "Raider" { "Warden" } else { name }) }

#[derive(Clone, Debug)]
pub struct Notable { pub name: String, pub node: u64, pub class: &'static str, pub group: String, pub stats: Vec<String>, flame: String, flesh: String }
/// One the tree no longer has is left out. `tree`: a passive's lines and its ascendancy.
pub fn notables<'a>(data: &GameData, tree: impl Fn(u64) -> Option<(&'a [String], Option<&'a str>)>) -> Vec<Notable> {
    let mut halves: BTreeMap<u64, (String, [Option<String>; 2])> = BTreeMap::new();
    for s in data.stats("matching modifier on Forbidden", &[]) {
        let Some((name, other)) = s.ref_.strip_prefix("Allocates ").and_then(|r| r.split_once(" if you have the matching modifier on Forbidden ")) else { continue };
        let Some((stat, node)) = s.trade.ids.get("explicit").and_then(|i| i.first()).and_then(|i| i.split_once('|')) else { continue };
        let (Ok(node), true) = (node.parse(), stat.starts_with("explicit.stat_")) else { continue };
        // The mod that names the other jewel: "...on Forbidden Flesh" sits on Forbidden Flame.
        let at = match other { "Flesh" => Jewel::Flame, "Flame" => Jewel::Flesh, _ => continue };
        halves.entry(node).or_insert_with(|| (name.to_string(), [None, None])).1[at as usize] = Some(stat.to_string());
    }
    let mut out: Vec<Notable> = halves.into_iter().filter_map(|(node, (name, stats))| {
        let [Some(flame), Some(flesh)] = stats else { return None };
        let (lines, asc) = tree(node)?;
        let class = match asc { Some(a) => ascendancy_class(a), None => only_here(&name) }?;
        let group = match asc { Some("Raider") => "Warden", Some(a) => a, None => ONLY_HERE }.to_string();
        Some(Notable { name, node, class, group, stats: lines.iter().flat_map(|s| stat_lines(s)).collect(), flame, flesh })
    }).collect();
    out.sort_by(|a, b| locale_cmp(&a.group, &b.group).then_with(|| locale_cmp(&a.name, &b.name)));
    out
}
pub struct Set<'a> { pub group: &'a str, pub mine: bool, pub rows: Vec<&'a Notable> }
/// One class's by ascendancy: yours first, what only these jewels give last.
pub fn groups<'a>(all: &'a [Notable], class: &str, mine: Option<&str>) -> Vec<Set<'a>> {
    let mut out: Vec<Set> = vec![];
    for n in all.iter().filter(|n| n.class == class) { match out.iter_mut().find(|s| s.group == n.group) { Some(s) => s.rows.push(n), None => out.push(Set { group: &n.group, mine: mine == Some(&n.group), rows: vec![n] }) } }
    out.sort_by_key(|s| if s.mine { 0 } else if s.group == ONLY_HERE { 2 } else { 1 });
    out
}
impl Notable {
    /// The search for one of the two, the cheapest first. The site has an id for each notable: as an option's value it finds nothing.
    pub fn query(&self, jewel: Jewel, status: &str) -> Value {
        json!({ "query": { "status": { "option": status }, "name": jewel.name(), "type": jewel.base(), "stats": [{ "type": "and", "filters": [{ "id": format!("{}|{}", if jewel == Jewel::Flame { &self.flame } else { &self.flesh }, self.node) }] }] }, "sort": { "price": "asc" } })
    }
    /// The jewel as if it was copied in the game, for the price check. It reads mods only under a header.
    pub fn text(&self, jewel: Jewel) -> String {
        let other = if jewel == Jewel::Flame { Jewel::Flesh } else { Jewel::Flame };
        ["Item Class: Jewels", "Rarity: Unique", jewel.name(), jewel.base(), "--------", "Limited to: 1", "--------", "Item Level: 86", "--------", "{ Unique Modifier }",
            &format!("Allocates {} if you have the matching modifier on {}", self.name, other.name()), "--------", "Corrupted"].join("\n")
    }
}
/// poe.ninja's price of both: only when it has exactly one row for each.
pub fn estimate(rows: &[f64]) -> Option<f64> { match rows { [a, b] if *a > 0. && *b > 0. => Some(a + b), _ => None } }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cheapest { pub chaos: Option<f64>, pub listings: u32 }
pub fn cheapest<'a>(listings: impl Iterator<Item = (f64, &'a str)>, total: u32, divine: f64) -> Cheapest {
    let chaos = listings.filter_map(|(n, c)| match c { "chaos" => Some(n), "divine" => Some(n * divine), _ => None }).filter(|n| *n > 0.).reduce(f64::min);
    Cheapest { chaos, listings: total }
}
