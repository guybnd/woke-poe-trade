//! PoE 2's tabs: what waystone and tablet mods give, the Planner for
//! waystones, juice by goal, trials and expedition.
pub mod expedition;
pub mod juice;
pub mod plan;
pub mod trials;

use woke_price::maps::num;
use woke_price::maps::poe2::Family;

/// What a waystone mod can add, as the file names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reward { Rarity, Pack, Monsters, Effect, Waystones }
impl Reward {
    /// As they stand on a row.
    pub const ALL: [Reward; 5] = [Reward::Rarity, Reward::Pack, Reward::Monsters, Reward::Effect, Reward::Waystones];
    pub fn key(self) -> &'static str { ["rarity", "pack", "magicRare", "effect", "waystones"][self as usize] }
    pub fn of(key: &str) -> Option<Reward> { Reward::ALL.into_iter().find(|r| r.key() == key) }
    /// As the tooltip says it: "15% more Waystones found".
    pub fn word(self) -> &'static str { ["Item Rarity", "Pack Size", "Monster Rarity", "Monster Effectiveness", "Waystones found"][self as usize] }
    pub fn from(self, m: &Family) -> f64 { m.reward(self.key()).unwrap_or(0.) }
}
/// "15% more Waystones found, 5% more Item Rarity", in the file's order.
pub fn adds(m: &Family) -> String {
    m.rewards.iter().filter_map(|(k, v)| Some(format!("{}% more {}", num(v.as_f64()?), Reward::of(k)?.word()))).collect::<Vec<_>>().join(", ")
}
/// "5–9" for one number, "80–120 / 11–15" for two.
pub fn rolls(all: &[(f64, f64)]) -> String {
    all.iter().map(|&(a, b)| if a == b { num(a) } else { format!("{}–{}", num(a), num(b)) }).collect::<Vec<_>>().join(" / ")
}
pub fn tiers(m: &Family) -> String { m.tiers.iter().map(|t| rolls(t)).collect::<Vec<_>>().join(", ") }

/// The hover card of a mod: its heading, its lines and what's under them.
#[derive(Debug, Clone, PartialEq)]
pub struct Tip { pub head: String, pub text: Vec<String>, pub notes: Vec<String> }
pub fn waystone_tip(m: &Family) -> Tip {
    let head = if m.desecrated() { "Desecrated waystone mod" } else if m.prefix() { "Waystone prefix" } else { "Waystone suffix" };
    let mut notes = vec![];
    if !m.tiers.is_empty() { notes.push(format!("Rolls {}", tiers(m))) }
    if !m.rewards.is_empty() { notes.push(format!("Adds {}", adds(m))) }
    Tip { head: head.into(), text: m.lines.clone(), notes }
}
pub fn tablet_tip(m: &Family) -> Tip {
    let name = if m.name.is_empty() { String::new() } else { format!(" \"{}\"", m.name) };
    let mut notes = vec![];
    if !m.rolls.is_empty() { notes.push(format!("Rolls {}", rolls(&m.rolls))) }
    notes.push(m.tablets.as_ref().map_or_else(|| "Every tablet type".into(), |t| format!("{} Tablet only", t.join(", "))));
    Tip { head: format!("Tablet {}{name}", if m.prefix() { "prefix" } else { "suffix" }), text: m.lines.clone(), notes }
}
