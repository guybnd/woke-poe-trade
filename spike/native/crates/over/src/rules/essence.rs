//! Which essences a monolith holds, what they're worth, and what a Vaal Orb
//! could make of them. From renderer/src/web/woke/essence-scan/essences.ts.
use super::text::{similarity, simplify};
use serde::Serialize;
use std::sync::LazyLock;

pub const TIERS: [&str; 7] = ["Whispering", "Muttering", "Weeping", "Wailing", "Screaming", "Shrieking", "Deafening"];
/// In groups of four by the lowest tier they come in.
const TYPES: [&str; 20] = [
    "Greed", "Contempt", "Hatred", "Woe", "Fear", "Anger", "Torment", "Sorrow", "Rage", "Suffering",
    "Wrath", "Doubt", "Loathing", "Zeal", "Anguish", "Spite", "Scorn", "Envy", "Misery", "Dread",
];
/// Only come from corrupting a monolith, and have no tier.
pub const CORRUPTION_ONLY: [&str; 4] = ["Insanity", "Horror", "Delirium", "Hysteria"];
/// A corrupt can turn one of these into one of the above.
pub const MEDS: [&str; 4] = ["Misery", "Envy", "Dread", "Scorn"];

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Essence { pub name: String, #[serde(rename = "type")] pub kind: &'static str, pub tier: Option<&'static str> }
impl Essence {
    fn new(kind: &'static str, tier: Option<usize>) -> Essence {
        let tier = tier.map(|t| TIERS[t]);
        Essence { name: tier.map_or_else(|| format!("Essence of {kind}"), |t| format!("{t} Essence of {kind}")), kind, tier }
    }
    /// "Scr. Misery".
    pub fn short(&self) -> String { self.tier.map_or_else(|| self.kind.to_string(), |t| format!("{}. {}", &t[..3], self.kind)) }
    fn next(&self) -> Option<String> {
        let at = TIERS.iter().position(|t| Some(*t) == self.tier)?;
        Some(Essence::new(self.kind, Some((at + 1).min(TIERS.len() - 1))).name)
    }
}

/// Only those that exist, so a misread tier can't match a name no monolith holds.
static ALL: LazyLock<Vec<(Essence, String)>> = LazyLock::new(|| {
    let tiered = TYPES.iter().enumerate().flat_map(|(i, k)| (i / 4..TIERS.len()).map(|t| Essence::new(k, Some(t))));
    tiered.chain(CORRUPTION_ONLY.iter().map(|k| Essence::new(k, None))).map(|e| { let s = simplify(&e.name); (e, s) }).collect()
});
const ALIKE: f64 = 0.78;

/// The essence a read line names.
pub fn match_line(line: &str) -> Option<&'static Essence> {
    let s = simplify(line);
    let of = s.match_indices("of ").any(|(i, _)| s.as_bytes().get(i + 3).is_some_and(|c| *c != b' '));
    if !(s.contains("ess") || s.contains("ence") || of) { return None }
    let (mut best, mut score) = (None, 0.);
    for (e, name) in ALL.iter() {
        let v = in_window(s.as_bytes(), name.as_bytes());
        if v > score { (best, score) = (Some(e), v) }
    }
    best.filter(|_| score >= ALIKE)
}
/// The best part of the line as long as the name: the reader may put strays before or after it.
fn in_window(line: &[u8], name: &[u8]) -> f64 {
    if line.len() <= name.len() + 2 { return similarity(line, name) }
    (0..=line.len() + 2 - name.len()).step_by(2).map(|i| similarity(&line[i.min(line.len())..(i + name.len()).min(line.len())], name)).fold(0., f64::max)
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Monolith { pub essences: Vec<&'static Essence>, pub corrupted: bool }
pub fn parse(lines: &[impl AsRef<str>]) -> Option<Monolith> {
    let essences: Vec<_> = lines.iter().filter_map(|l| match_line(l.as_ref())).collect();
    if essences.is_empty() { return None }
    let word = lines.iter().any(|l| l.as_ref().to_ascii_lowercase().contains("corrupt"));
    Some(Monolith { corrupted: word || essences.iter().any(|e| e.tier.is_none()), essences })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict { Corrupt, Open, Done }

/// The best a corrupt can do: every essence up a tier, or one of MEDS into the
/// dearest corruption-only one. The odds aren't published, so it's no advice.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Estimate { pub now: f64, pub best: f64, /** Less the Vaal Orb. */ pub best_gain: f64, /** False: some prices were missing. */ pub complete: bool }

type Price<'a> = &'a dyn Fn(&str) -> Option<f64>;
fn estimate(essences: &[&Essence], price: Price, vaal: f64) -> Estimate {
    let mut complete = true;
    let mut worth = |name: &str| price(name).unwrap_or_else(|| { complete = false; 0. });
    let values: Vec<f64> = essences.iter().map(|e| worth(&e.name)).collect();
    let now: f64 = values.iter().sum();
    let upgraded: f64 = essences.iter().zip(&values).map(|(e, v)| e.next().map_or(*v, |n| worth(&n))).sum();
    // One with no price isn't counted as 0: the gain would look bigger than it is.
    let turned = essences.iter().zip(&values).filter(|(e, _)| MEDS.contains(&e.kind) && price(&e.name).is_some()).map(|(_, v)| *v).reduce(f64::min);
    let special = turned.map_or(now, |v| now - v + CORRUPTION_ONLY.iter().map(|k| worth(&format!("Essence of {k}"))).fold(f64::NEG_INFINITY, f64::max));
    let best = upgraded.max(special);
    Estimate { now, best, best_gain: best - now - vaal, complete }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Row { pub essence: &'static Essence, pub chaos: Option<f64>, pub flagged: bool }
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Special { pub name: String, pub chaos: Option<f64> }
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rated {
    pub verdict: Verdict,
    pub flagged: Vec<&'static str>,
    pub rows: Vec<Row>,
    pub total_chaos: f64,
    /// What a Vaal Orb can turn a flagged one into, dearest first.
    pub specials: Vec<Special>,
    pub estimate: Option<Estimate>,
}
/// Corrupt when a flagged type is there, whatever the prices say.
pub fn rate(m: &Monolith, flags: &[String], price: Price, vaal: f64) -> Rated {
    let rows: Vec<Row> = m.essences.iter().map(|e| Row { essence: e, chaos: price(&e.name), flagged: flags.iter().any(|f| f.eq_ignore_ascii_case(e.kind)) }).collect();
    let mut flagged: Vec<&'static str> = vec![];
    for r in rows.iter().filter(|r| r.flagged) { if !flagged.contains(&r.essence.kind) { flagged.push(r.essence.kind) } }
    let verdict = if m.corrupted { Verdict::Done } else if flagged.is_empty() { Verdict::Open } else { Verdict::Corrupt };
    let mut specials = vec![];
    if verdict == Verdict::Corrupt {
        specials = CORRUPTION_ONLY.iter().map(|k| format!("Essence of {k}")).map(|name| Special { chaos: price(&name), name }).collect();
        specials.sort_by(|a, b| b.chaos.unwrap_or(-1.).total_cmp(&a.chaos.unwrap_or(-1.)));
    }
    Rated { verdict, flagged, total_chaos: rows.iter().filter_map(|r| r.chaos).sum(), specials, estimate: (!m.corrupted).then(|| estimate(&m.essences, price, vaal)), rows }
}
