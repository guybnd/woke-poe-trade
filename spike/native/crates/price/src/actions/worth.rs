//! How much of a rare's price each mod explains, and the "By value" ranges made
//! from it (TypeScript's mod-worth.ts).

use super::rolls::{is_open_bound, round};
use super::{lone, lone_mut};
use crate::filters::types::*;
use std::collections::HashSet;
use woke_core::js;

/// Best source first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorthSource {
    /// The price drivers search.
    Measured,
    /// poeprices.info's breakdown of its estimate.
    PoePrices,
    /// The known-valuable mods, and how well each rolled.
    Guess,
}
impl WorthSource {
    pub fn label(self) -> &'static str {
        match self {
            Self::Measured => "measured with trade searches",
            Self::PoePrices => "from poeprices.info",
            Self::Guess => "rough guess from the mod and its roll",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ModWorth {
    pub stat_ref: String,
    /// Of the item's price, 0 to 1.
    pub share: f64,
    pub chaos: Option<f64>,
    pub source: WorthSource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorthBand { Carry, Adds, Nothing }

impl ModWorth {
    pub fn band(&self) -> WorthBand {
        if self.share >= 0.25 { return WorthBand::Carry }
        // A guess is never sure enough to drop a mod from the search.
        if self.share < 0.05 && self.source != WorthSource::Guess { WorthBand::Nothing } else { WorthBand::Adds }
    }
}

/// The mods worth the most, best first: words of a stat's reference text.
pub const DEFAULT_SEED: [&str; 23] = [
    "+# to Level of all",
    "to Level of Socketed",
    "increased Movement Speed",
    // A rare's life usually reaches the search as its total.
    "total maximum Life",
    "to maximum Life",
    "total maximum Energy Shield",
    "to maximum Energy Shield",
    "increased maximum Energy Shield",
    "to all Elemental Resistances",
    "Resistance",
    "increased Spell Damage",
    "Critical Strike Multiplier",
    "increased Critical Strike Chance",
    "increased Attack Speed",
    "increased Cast Speed",
    "increased Physical Damage",
    "Adds # to # Physical Damage",
    "to Strength",
    "to Dexterity",
    "to Intelligence",
    "to all Attributes",
    "Suppress Spell Damage",
    "to Accuracy Rating",
];

/// How high the stat is in the seed, 1 for the last; `None` when it isn't there.
fn seed_rank(stat_ref: &str, seed: &[&str]) -> Option<f64> {
    let text = stat_ref.to_lowercase();
    let at = seed.iter().position(|s| !s.trim().is_empty() && text.contains(&s.trim().to_lowercase()))?;
    Some((seed.len() - at) as f64)
}

/// A local mod in a total is worth what the total is: it isn't counted again.
fn counts(f: &&StatFilter) -> bool {
    f.hidden.is_none() && !f.not && !f.in_total
}

const NOTES: [&str; 8] = ["pseudo", "total", "implicit", "crafted", "fractured", "enchant", "explicit", "scourge"];
const STOP_WORDS: [&str; 13] =
    ["to", "total", "pseudo", "implicit", "crafted", "fractured", "enchant", "explicit", "of", "a", "an", "the", ""];

/// A mod's words with its numbers as "#", to match texts from other sites.
fn tokens(text: &str) -> HashSet<String> {
    let mut text = text.to_lowercase();
    for note in NOTES.iter().chain(&["crucible"]) { text = text.replace(&format!("({note})"), " ") }
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii_digit() {
            while chars.next_if(char::is_ascii_digit).is_some() {}
            // "1.5" is one number, "1." one and a stop.
            let mut ahead = chars.clone();
            if ahead.next() == Some('.') && ahead.next().is_some_and(|c| c.is_ascii_digit()) {
                chars.next();
                while chars.next_if(char::is_ascii_digit).is_some() {}
            }
            out.push('#');
        } else if matches!(c, '+' | '-') && chars.peek().is_some_and(char::is_ascii_digit) {
            // The sign goes with its number.
        } else {
            out.push(if c.is_ascii_lowercase() || c == '#' { c } else { ' ' });
        }
    }
    out.split(' ').filter(|w| !STOP_WORDS.contains(w)).map(Into::into).collect()
}

/// The row a mod text from another site is about.
pub fn match_row<'s>(text: &str, rows: &[&'s StatFilter]) -> Option<&'s StatFilter> {
    let want = tokens(text);
    let (mut best, mut score) = (None, 0.75);
    for f in rows {
        let have = tokens(&f.text);
        if want.is_empty() || have.is_empty() { continue }
        let alike = want.intersection(&have).count() as f64 / want.len().max(have.len()) as f64;
        if alike >= score { (best, score) = (Some(*f), alike) }
    }
    best
}

#[derive(Debug, Clone, Default)]
pub struct WorthInput<'a> {
    /// (stat ref, share) from the price drivers.
    pub measured: Vec<(String, Option<f64>)>,
    /// poeprices.info's (mod text, percent).
    pub explanation: Vec<(String, f64)>,
    pub seed: &'a [&'a str],
    /// The item's price in chaos.
    pub fair: Option<f64>,
}

pub fn estimate(stats: &[FilterOrGroup], input: &WorthInput) -> Vec<ModWorth> {
    let list: Vec<&StatFilter> = lone(stats).filter(counts).collect();
    let mut out: Vec<ModWorth> = Vec::new();
    let put = |out: &mut Vec<ModWorth>, stat_ref: &str, share: f64, source| {
        let share = share.clamp(0.0, 1.0);
        let worth = ModWorth { stat_ref: stat_ref.into(), share, chaos: input.fair.map(|f| share * f), source };
        match out.iter_mut().find(|w| w.stat_ref == stat_ref) { Some(w) => *w = worth, None => out.push(worth) }
    };
    for (stat_ref, share) in &input.measured {
        if let Some(share) = share && list.iter().any(|f| f.stat_ref == *stat_ref) {
            put(&mut out, stat_ref, *share, WorthSource::Measured);
        }
    }
    let mut named: Vec<(&str, f64)> = Vec::new();
    for (text, percent) in &input.explanation {
        let Some(f) = match_row(text, &list) else { continue };
        match named.iter_mut().find(|n| n.0 == f.stat_ref) {
            Some(n) => n.1 += percent / 100.0,
            None => named.push((&f.stat_ref, percent / 100.0)),
        }
    }
    // Nothing matched: the texts differ too much to trust, so it's a guess.
    if !named.is_empty() {
        for f in &list {
            if out.iter().any(|w| w.stat_ref == f.stat_ref) { continue }
            // It explains every mod it weighs; one it never names adds nothing.
            let share = named.iter().find(|n| n.0 == f.stat_ref).map_or(0.0, |n| n.1);
            put(&mut out, &f.stat_ref, share, WorthSource::PoePrices);
        }
    }
    let rest: Vec<&&StatFilter> = list.iter().filter(|f| !out.iter().any(|w| w.stat_ref == f.stat_ref)).collect();
    let left = js::max(1.0 - out.iter().fold(0.0, |a, w| a + w.share), 0.0);
    let scores: Vec<f64> = rest.iter().map(|f| {
        let roll = f.roll.as_ref().and_then(|r| r.goodness).unwrap_or(0.5);
        let known = seed_rank(&f.stat_ref, input.seed).map_or(0.15, |rank| 1.0 + rank / input.seed.len() as f64);
        known * (0.5 + roll)
    }).collect();
    let total = js::truthy(Some(scores.iter().fold(0.0, |a, b| a + b))).unwrap_or(1.0);
    for (f, score) in rest.iter().zip(scores) { put(&mut out, &f.stat_ref, left * score / total, WorthSource::Guess) }
    out
}

/// How far a mod that carries the price drops its min, of the way down its tier.
const CARRY_SLACK: f64 = 0.3;

/// The range "By value" gives a row, as (min, max).
fn range_for(r: &RowRoll, band: WorthBand) -> (Option<f64>, Option<f64>) {
    let (Some(b), Some(better)) = (r.bounds, r.better.filter(|b| *b != 0)) else { return (r.min, r.max) };
    let open = is_open_bound(b.min) || is_open_bound(b.max);
    let closed = |n: f64| (!is_open_bound(n)).then_some(n);
    match (band, better == 1) {
        // No tier to take slack from: this roll or better.
        (WorthBand::Carry, true) if open => (Some(r.value), None),
        (WorthBand::Carry, false) if open => (None, Some(r.value)),
        (WorthBand::Carry, true) => {
            (Some(js::max(b.min, round(r.value - (r.value - b.min) * CARRY_SLACK, r.dp, f64::floor))), None)
        }
        (WorthBand::Carry, false) => {
            (None, Some(js::min(b.max, round(r.value + (b.max - r.value) * CARRY_SLACK, r.dp, f64::ceil))))
        }
        (_, true) => (closed(b.min), None),
        (_, false) => (None, closed(b.max)),
    }
}

/// "By value": the mods that carry the price keep close to their roll, the rest
/// search any roll of their tier, and one worth nothing is unticked.
pub fn apply(stats: &mut [FilterOrGroup], worth: &[ModWorth]) {
    // Two rows can share a stat: the last ticked one's change goes to both.
    let mut changes: Vec<(String, Option<Bounds>)> = Vec::new();
    for f in lone(stats).filter(counts).filter(|f| !f.disabled) {
        let Some(w) = worth.iter().find(|w| w.stat_ref == f.stat_ref) else { continue };
        let range = f.roll.as_ref().map_or((None, None), |r| range_for(r, w.band()));
        changes.push((f.stat_ref.clone(), (w.band() != WorthBand::Nothing).then_some(range)));
    }
    for f in lone_mut(stats).filter(|f| counts(&&**f)) {
        match changes.iter().rfind(|c| c.0 == f.stat_ref) {
            None => {}
            Some((_, None)) => f.disabled = true,
            Some((_, Some(range))) => if let Some(r) = &mut f.roll { (r.min, r.max) = *range },
        }
    }
}
type Bounds = (Option<f64>, Option<f64>);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_one_word() {
        let words = |t: &str| { let mut w: Vec<String> = tokens(t).into_iter().collect(); w.sort(); w.join(" ") };
        assert_eq!(words("+74 to maximum Life (pseudo)"), "# life maximum");
        assert_eq!(words("Adds 5-10 Damage, 1.5% x"), "## # adds damage x".split(' ').collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>().join(" "));
    }
}
