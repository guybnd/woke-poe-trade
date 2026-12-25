//! Prices a player types, and prices kept in divines: one set of rules for
//! turning an amount in a unit into chaos and back, in both games.
use super::units::{PriceUnit, Rates};
use crate::js;

/// The unit a price is typed in, and what one is worth in chaos.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unit { /** "c", "ex" or "div". */ pub label: &'static str, pub chaos: f64 }
impl Unit {
    /// Behind a number: "40c", "12 ex", "3 div".
    pub fn suffix(&self) -> &'static str { match self.label { "c" => "c", "ex" => " ex", _ => " div" } }
    /// "chaos", "exalts", "divines".
    pub fn word(&self) -> &'static str { match self.label { "c" => "chaos", "ex" => "exalts", _ => "divines" } }
}

impl Rates {
    /// The player's own. What is priced in its own orb is typed in the unit under it, never "1".
    pub fn typed(&self, item: &str) -> Unit {
        let there = |r: Option<f64>, orb: &str| r.filter(|r| *r > 0. && item != orb);
        if self.pick == PriceUnit::Divine && let Some(chaos) = there(self.divine, "Divine Orb") { return Unit { label: "div", chaos } }
        if self.pick != PriceUnit::Chaos && let Some(chaos) = there(self.exalt, "Exalted Orb") { return Unit { label: "ex", chaos } }
        Unit { label: "c", chaos: 1. }
    }
}

/// For a box: no long tails, and what was typed reads as typed.
pub fn number(n: f64) -> f64 { js::precision(n, 6) }

/// Beside a box, with no more digits than a price has: 8 chaos kept in divines
/// comes back as 7.8637 once the divine moved, and reads "7.86".
pub fn text(n: f64) -> String {
    let size = n.abs();
    let short = if size < 1. { js::precision(n, 3) } else { js::fixed(n, if size >= 1000. { 0 } else if size >= 100. { 1 } else { 2 }) };
    js::locale_to(short, 6)
}

/// What a price kept "in divines" is counted in, in chaos. The Divine Orb's own is in chaos: in divines it's always 1.
pub fn scale(item: &str, divine: f64) -> f64 { if item == "Divine Orb" { 1. } else { divine } }
