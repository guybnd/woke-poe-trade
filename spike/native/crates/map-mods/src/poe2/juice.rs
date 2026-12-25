//! What to put on a map for what you want more of: the tablet mods that give
//! it, and the waystone mods that add the same (TypeScript's juice-plan.ts).
use super::Reward;
use regex::Regex;
use std::sync::LazyLock;
use woke_price::maps::num;
use woke_price::maps::poe2::{Family, WaystoneMods};

pub struct Goal {
    pub id: &'static str,
    pub label: &'static str,
    /// What the search takes for it.
    pub words: &'static [&'static str],
    pub reward: Option<Reward>,
    /// The tablet mods that give it, by a line of theirs.
    lines: Option<LazyLock<Regex>>,
    /// The tablet of a league's own mechanic: all its mods count.
    pub tablet: Option<&'static str>,
}
macro_rules! by { ($id:expr, $label:expr, $words:expr, $reward:expr, $re:expr) => { Goal { id: $id, label: $label, words: &$words, reward: $reward, lines: Some(LazyLock::new(|| Regex::new($re).unwrap())), tablet: None } } }
macro_rules! tablet { ($id:expr, $label:expr, $words:expr, $tablet:expr) => { Goal { id: $id, label: $label, words: &$words, reward: None, lines: None, tablet: Some($tablet) } } }
pub static GOALS: [Goal; 14] = [
    by!("rarity", "Item rarity", ["rarity", "item rarity", "iir"], Some(Reward::Rarity), "Rarity of Items"),
    by!("pack", "Pack size", ["pack", "pack size", "packs", "density"], Some(Reward::Pack), r"(?i)Pack Size|extra packs?\b"),
    by!("waystones", "Waystones", ["waystones", "waystone", "sustain", "maps", "quantity", "quant"], Some(Reward::Waystones), "Quantity of Waystones"),
    // "Monster Rarity" is more magic and rare monsters, not better items.
    by!("monsters", "Magic and rare monsters", ["magic", "rares", "rare monsters", "monsters", "monster rarity"], Some(Reward::Monsters), "increased (?:number of )?(?:Magic|Rare) Monsters|Monster Rarity|additional Rare Monsters"),
    by!("encounters", "Encounters", ["encounters", "shrines", "strongboxes", "essences", "exiles", "chests", "spirits"], None, "Shrine|Strongbox|Essence|Rogue Exile|Rare Chest|Azmeri Spirit|Summoning Circle"),
    by!("gold", "Gold", ["gold"], None, "Gold found"),
    by!("xp", "Experience", ["xp", "exp", "experience"], None, "Experience"),
    tablet!("abyss", "Abyss", ["abyss"], "Abyss"), tablet!("breach", "Breach", ["breach"], "Breach"), tablet!("delirium", "Delirium", ["delirium"], "Delirium"),
    tablet!("expedition", "Expedition", ["expedition"], "Expedition"), tablet!("ritual", "Ritual", ["ritual"], "Ritual"), tablet!("temple", "Temple", ["temple"], "Temple"),
    tablet!("overseer", "Map bosses", ["boss", "bosses", "overseer"], "Overseer"),
];
/// One the settings don't know is the first.
pub fn goal(id: &str) -> &'static Goal { GOALS.iter().find(|g| g.id == id).unwrap_or(&GOALS[0]) }

/// Any tablet's mods first, then by their best roll; and the waystone mods, the most first.
pub fn mods<'a>(goal: &Goal, data: &'a WaystoneMods) -> (Vec<&'a Family>, Vec<&'a Family>) {
    let top = |m: &Family| m.rolls.first().map_or(0., |r| r.1);
    let mut tablet: Vec<&Family> = data.tablet.mods.iter().filter(|m| {
        goal.tablet.is_some_and(|t| m.tablets.iter().flatten().any(|o| o == t)) || goal.lines.as_ref().is_some_and(|re| m.lines.iter().any(|l| re.is_match(l)))
    }).collect();
    tablet.sort_by(|a, b| a.tablets.is_some().cmp(&b.tablets.is_some()).then(top(b).total_cmp(&top(a))));
    let mut waystone: Vec<&Family> = goal.reward.map_or(vec![], |r| data.waystone.mods.iter().filter(|m| r.from(m) > 0.).collect());
    if let Some(r) = goal.reward { waystone.sort_by(|a, b| r.from(b).total_cmp(&r.from(a))) }
    (tablet, waystone)
}
/// The Temple's have only ids for names.
pub fn name(m: &Family) -> String {
    if m.name.is_empty() || m.name.starts_with("TowerIncursion") { format!("{} mod", m.tablets.as_ref().and_then(|t| t.first()).map_or("Tablet", String::as_str)) } else { m.name.clone() }
}
/// "Map has 30-40% increased Magic Monsters".
fn rolled(m: &Family, rolls: &[(f64, f64)]) -> String {
    let all = m.lines.join(" / ");
    let mut parts = all.split('#');
    let mut out = parts.next().unwrap_or("").to_owned();
    for (i, p) in parts.enumerate() {
        out += &rolls.get(i).map_or("#".into(), |&(a, b)| if a == b { num(a) } else { format!("{}-{}", num(a), num(b)) });
        out += p;
    }
    out
}
pub fn tablet_line(m: &Family) -> String { rolled(m, &m.rolls) }
/// With its best tier's rolls.
pub fn waystone_line(m: &Family) -> String { rolled(m, m.tiers.last().map_or(&[], |t| t.as_slice())) }
pub fn tablets(m: &Family) -> String { m.tablets.as_ref().filter(|t| !t.is_empty()).map_or("Any tablet".into(), |t| t.join(", ")) }
