//! What a Divine Orb can do to this item: each number's place in its tier's range,
//! and what the item's totals come to at the worst roll, the best, and typically,
//! with the chance to beat what it has now.
use crate::Random;
use crate::item::CraftItem;
use crate::pool::Gen;
use crate::actions::Does;
use crate::sim::{divinable, implicits_only, valued};
use crate::text::{RANGE, n, re};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Value { pub now: f64, pub lo: f64, pub hi: f64 }
impl Value {
    /// Where it is in its range, 0 (worst) to 1 (best).
    pub fn place(&self) -> f64 { if self.hi == self.lo { 1. } else { (self.now - self.lo) / (self.hi - self.lo) } }
}
#[derive(Clone, Debug, PartialEq)]
pub struct RollRow { /** The mod by its place, and its line. */ pub at: (usize, usize), pub side: Gen, pub tier: Option<i32>, /** A unique's own: no side. */ pub unique: bool, pub text: String, pub values: Vec<Value> }

/// Each line a Divine Orb rolls, with its numbers and their ranges; with an omen, those it rolls then.
pub fn roll_rows(item: &CraftItem, does: Option<Does>) -> Vec<RollRow> {
    if does == Some(Does::Implicits) { return roll_rows(&implicits_only(item), None) }
    let on = divinable(item);
    let mut out = vec![];
    for (i, m) in item.mods.iter().enumerate().filter(|m| on[m.0]) {
        let data: Vec<&str> = m.data.as_ref().map_or(vec![], |d| d.text.split('\n').collect());
        for (j, line) in m.lines.iter().enumerate() {
            // The copy's own range when it shows one ("177(170-179)%"), else the data's tier. (A unique has no data.)
            let text = if re!(r"[0-9]\(-?[0-9.]+--?[0-9.]+\)").is_match(line) { re!(r"-?[0-9.]+(\(-?[0-9.]+--?[0-9.]+\))").replace_all(line, "$1").into_owned() } else { data.get(j).map_or_else(|| line.clone(), |d| (*d).to_owned()) };
            if !RANGE.is_match(&text) { continue }
            // The line's own numbers, in order, by the ranges' places among the text's.
            let bare = RANGE.replace_all(line, "");
            let own: Vec<f64> = re!(r"-?[0-9]+(?:\.[0-9]+)?").find_iter(&bare).map(|x| n(x.as_str())).collect();
            let values = re!(r"\((-?[0-9.]+)-(-?[0-9.]+)\)|-?[0-9]+(?:\.[0-9]+)?").captures_iter(&text).enumerate().filter_map(|(k, c)| {
                let (a, b) = (n(c.get(1)?.as_str()), n(c.get(2)?.as_str()));
                Some(Value { now: own.get(k).copied().unwrap_or(a), lo: a.min(b), hi: a.max(b) })
            }).collect();
            out.push(RollRow { at: (i, j), side: m.side, tier: m.tier, unique: m.unique, text, values });
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct Total { pub key: &'static str, pub label: &'static str, pub value: f64 }
#[derive(Clone, Debug, PartialEq)]
pub struct StatOutcome { pub key: &'static str, pub label: &'static str, pub now: f64, pub worst: f64, pub typical: f64, pub best: f64, /** The chance a press beats the item as it is. */ pub beat: f64 }

/// Each total now and after a Divine Orb, over `times` presses. Some thousand sums: off the window's thread.
pub fn divine_outcome(item: &CraftItem, totals: impl Fn(&CraftItem) -> Vec<Total>, rnd: Random, times: usize, does: Option<Does>) -> Vec<StatOutcome> {
    let now = totals(item);
    if now.is_empty() { return vec![] }
    let find = |list: &[Total], key: &str| list.iter().find(|t| t.key == key).map(|t| t.value);
    let (lo, hi) = (totals(&valued(item, does, &mut || 0.)), totals(&valued(item, does, &mut || 0.999999)));
    let mut samples = vec![Vec::with_capacity(times); now.len()];
    for _ in 0..times {
        let s = totals(&valued(item, does, rnd));
        for (x, list) in now.iter().zip(&mut samples) { list.push(find(&s, x.key).unwrap_or(0.)) }
    }
    now.iter().zip(samples).map(|(x, mut list)| {
        list.sort_by(f64::total_cmp);
        let (a, b) = (find(&lo, x.key).unwrap_or(x.value), find(&hi, x.key).unwrap_or(x.value));
        let beat = list.iter().filter(|&&v| v > x.value + 1e-9).count() as f64 / list.len() as f64;
        StatOutcome { key: x.key, label: x.label, now: x.value, worst: a.min(b), best: a.max(b), typical: list[list.len() / 2], beat }
    }).collect()
}

/// Life, mana, resistances and attributes from an item's lines.
pub fn line_totals(lines: &[String]) -> Vec<Total> {
    let (mut life, mut mana, mut res, mut chaos, mut attr) = (0., 0., 0., 0., 0.);
    for c in lines.iter().filter_map(|l| re!(r"^\+([0-9]+)(%?) to (.+)$").captures(l)) {
        let v = n(&c[1]);
        let (to, times) = match (&c[2], &c[3]) {
            ("", "maximum Life") => (&mut life, 1.), ("", "maximum Mana") => (&mut mana, 1.),
            ("%", "Fire Resistance" | "Cold Resistance" | "Lightning Resistance") => (&mut res, 1.),
            ("%", "all Elemental Resistances") => (&mut res, 3.),
            ("%", "Fire and Cold Resistances" | "Fire and Lightning Resistances" | "Cold and Lightning Resistances") => (&mut res, 2.),
            ("%", "Chaos Resistance") => (&mut chaos, 1.),
            ("", "Strength" | "Dexterity" | "Intelligence") => (&mut attr, 1.), ("", "all Attributes") => (&mut attr, 3.),
            _ => continue,
        };
        *to += v * times;
    }
    [("life", "Life", life), ("mana", "Mana", mana), ("res", "Elemental resistance", res), ("chaos", "Chaos resistance", chaos), ("attr", "Attributes", attr)].into_iter().filter(|x| x.2 != 0.).map(|(key, label, value)| Total { key, label, value }).collect()
}
