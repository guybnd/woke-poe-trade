//! PoE 2: which essences an imprisoned monster holds, what they're worth, and whether a
//! Vaal Orb pays on average. The odds are players' counts, not the game's own.
use super::text::{similarity, simplify};
use serde::Serialize;
use std::sync::LazyLock;

pub const TIERS: [&str; 3] = ["Lesser", "Greater", "Perfect"];
const TYPES: [&str; 19] = [
    "Abrasion", "Alacrity", "Battle", "Command", "Electricity", "Enhancement", "Flames", "Grounding", "Haste", "Ice",
    "Insulation", "Opulence", "Ruin", "Seeking", "Sorcery", "Thawing", "the Body", "the Infinite", "the Mind",
];
/// Only come from corrupting, and have no tier.
pub const CORRUPTION_ONLY: [&str; 4] = ["Hysteria", "Horror", "Delirium", "Insanity"];
const NO_TIER: [&str; 3] = ["the Abyss", "the Breach", "the Sanguar"];

/// What a Vaal Orb does, by players' counts: all rerolled, one more, one Greater made a
/// corruption-only one. In the rest nothing changes.
const REROLL: f64 = 0.35;
const MORE: f64 = 0.25;
const SPECIAL: f64 = 0.01;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Tier { Lesser, Normal, Greater, Perfect, None }
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Essence { pub name: String, pub tier: Tier }
fn named(kind: &str, tier: Tier) -> String {
    match tier { Tier::Normal | Tier::None => format!("Essence of {kind}"), t => format!("{t:?} Essence of {kind}") }
}

static KINDS: LazyLock<Vec<(&str, bool, String)>> = LazyLock::new(|| {
    let of = |k: &'static str, tiered| (k, tiered, simplify(&format!("Essence of {k}")));
    TYPES.iter().map(|k| of(k, true)).chain(CORRUPTION_ONLY.iter().chain(&NO_TIER).map(|k| of(k, false))).collect()
});
const ALIKE: f64 = 0.78;

/// The essence a read line names. The tier is read apart: "Greater Essence of Ice" holds "Essence of Ice" too.
pub fn match_line(line: &str) -> Option<Essence> {
    let line = simplify(line);
    let (mut best, mut score) = (None, 0.);
    for (kind, tiered, name) in KINDS.iter() {
        // At a word's start; strays may follow it.
        for at in std::iter::once(0).chain(line.match_indices(' ').map(|(i, _)| i + 1)) {
            let rest = &line.as_bytes()[at..];
            let v = similarity(&rest[..name.len().min(rest.len())], name.as_bytes());
            if v > score { (best, score) = (Some((*kind, *tiered, at)), v) }
        }
    }
    let (kind, tiered, at) = best.filter(|_| score >= ALIKE)?;
    let before = line[..at].split(' ').rfind(|w| !w.is_empty()).unwrap_or_default();
    let tier = [Tier::Lesser, Tier::Greater, Tier::Perfect].into_iter().zip(TIERS)
        .map(|(t, w)| (t, similarity(before.as_bytes(), w.to_lowercase().as_bytes()))).filter(|t| t.1 >= 0.6).max_by(|a, b| a.1.total_cmp(&b.1)).map_or(Tier::Normal, |t| t.0);
    let tier = if tiered { tier } else { Tier::None };
    Some(Essence { name: named(kind, tier), tier })
}
/// The essences an option of a passive names, in its order: "Greater/Perfect Essence of Ice and Greater/Perfect Essence of
/// Thawing" is four. Each kind comes in every tier the line has: the game writes no option another way.
pub fn match_option(line: &str) -> Vec<Essence> {
    let line = simplify(line);
    let has = |w: &str| line.split(' ').any(|x| similarity(x.as_bytes(), w.as_bytes()) >= 0.55);
    let tiers: Vec<Tier> = [(Tier::Greater, "greater"), (Tier::Perfect, "perfect")].into_iter().filter(|t| has(t.1)).map(|t| t.0).collect();
    let mut all: Vec<(f64, usize, usize, &str)> = std::iter::once(0).chain(line.match_indices(' ').map(|(i, _)| i + 1)).filter_map(|at| {
        let rest = &line.as_bytes()[at..];
        KINDS.iter().filter(|k| k.1).map(|(kind, _, name)| (similarity(&rest[..name.len().min(rest.len())], name.as_bytes()), at, at + name.len(), *kind)).max_by(|a, b| a.0.total_cmp(&b.0))
    }).filter(|k| k.0 >= ALIKE).collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut kinds: Vec<(usize, usize, &str)> = vec![];
    for (_, from, to, kind) in all { if kinds.iter().all(|k| (to <= k.0 || from >= k.1) && k.2 != kind) { kinds.push((from, to, kind)) } }
    // By where each is named first, not by its best read name.
    kinds.sort();
    kinds.into_iter().flat_map(|(_, _, kind)| tiers.iter().map(move |t| Essence { name: named(kind, *t), tier: *t })).collect()
}
/// The game's own word on a monster that was corrupted already.
pub fn says_corrupted(line: &str) -> bool { similarity(simplify(line).as_bytes(), b"corrupted") >= ALIKE }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Traded { pub chaos: f64, /** Divines traded. */ pub vol: Option<f64> }
type Price<'a> = &'a dyn Fn(&str) -> Option<Traded>;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Counted { pub chaos: f64, /** poe.ninja's, when that isn't counted. */ pub said: Option<f64> }
/// A Lesser or plain one can't be worth more than its Greater: priced so on fewer trades,
/// it counts at the Greater's price.
fn counted(kind: &str, tier: Tier, price: Price) -> Option<Counted> {
    let own = price(&named(kind, tier))?;
    let over = matches!(tier, Tier::Lesser | Tier::Normal).then(|| price(&named(kind, Tier::Greater))).flatten().filter(|g| {
        let many = |t: &Traded| t.vol.map(|v| v / t.chaos);
        g.chaos < own.chaos && many(&own).zip(many(g)).is_none_or(|(o, g)| o < g)
    });
    Some(match over { Some(g) => Counted { chaos: g.chaos, said: Some(own.chaos) }, None => Counted { chaos: own.chaos, said: None } })
}
fn mean(all: impl Iterator<Item = Option<f64>>) -> Option<f64> {
    let (n, sum) = all.flatten().fold((0, 0.), |(n, s), v| (n + 1, s + v));
    (n > 0).then(|| sum / n as f64)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict { Vaal, Open, Even, Done }
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Rated {
    pub rows: Vec<Option<Counted>>,
    pub total: Option<f64>,
    /// None: too few prices to tell.
    pub verdict: Option<Verdict>,
    /// What a Vaal Orb changes on average, itself paid.
    pub gain: Option<f64>,
}
/// `even`: a gain or loss up to this is neither.
pub fn rate(held: &[Essence], corrupted: bool, price: Price, even: f64) -> Rated {
    let kind = |e: &Essence| e.name.split_once("ssence of ").map_or(String::new(), |n| n.1.to_owned());
    let rows: Vec<_> = held.iter().map(|e| counted(&kind(e), e.tier, price)).collect();
    let total = rows.iter().flatten().map(|c| c.chaos).reduce(|a, b| a + b);
    let done = corrupted || held.iter().any(|e| CORRUPTION_ONLY.iter().any(|k| e.name.ends_with(k)));
    let gain = || {
        let now = total.filter(|_| rows.iter().all(Option::is_some))?;
        // Each as likely as the next: nobody has counted the kinds.
        let any = |e: &Essence, now: &Option<Counted>| match e.tier { Tier::None => now.map(|n| n.chaos), t => mean(TYPES.iter().map(|k| counted(k, t, price).map(|c| c.chaos))) };
        let new: f64 = held.iter().zip(&rows).map(|(e, n)| any(e, n)).sum::<Option<f64>>()?;
        let special = if held.iter().any(|e| e.tier == Tier::Greater) { mean(CORRUPTION_ONLY.iter().map(|k| price(&named(k, Tier::None)).map(|p| p.chaos)))? } else { 0. };
        Some(REROLL * (new - now) + MORE * new / held.len() as f64 + SPECIAL * special - price("Vaal Orb")?.chaos)
    };
    let gain = if done { None } else { gain() };
    let verdict = if done { Some(Verdict::Done) } else { gain.map(|g| if g.abs() <= even { Verdict::Even } else if g > 0. { Verdict::Vaal } else { Verdict::Open }) };
    Rated { rows, total, verdict, gain }
}
