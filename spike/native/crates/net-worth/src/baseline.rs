//! What a read held, kept small, and what came and went since it. Moving
//! between tabs isn't a change, nor is a price that moved. Ported from
//! net-worth/valuation.ts (baselineOf, kindBaseline, diffStash).
use crate::guard::Why;
use crate::item::{Item, names_map};
use crate::kinds::{is_wombgift, kindless};
use crate::prefs::{Prefs, kinds_held};
use crate::price::Category;
use crate::value::{Line, Worth};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize, Serializer};
use std::borrow::Cow;
use std::collections::HashMap;
use woke_sessions::saved::{num, num_or, rows, soft, whole, whole_or};

/// As JavaScript writes it: 5, not 5.0.
pub(crate) struct Num(pub f64);
impl Serialize for Num { fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> { num(&self.0, s) } }

/// One thing of the read. Older ones lack what came later.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Was {
    #[serde(deserialize_with = "soft")]
    pub name: String,
    #[serde(deserialize_with = "soft")]
    pub icon: String,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub count: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub unit_chaos: f64,
    #[serde(rename = "cat", deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub category: Option<Category>,
    /// The price is held since then.
    #[serde(deserialize_with = "whole_or", skip_serializing_if = "Option::is_none")]
    pub held_since: Option<i64>,
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub held_kind: Option<Why>,
    /// Your own price, so it says nothing of poe.ninja's.
    #[serde(deserialize_with = "soft", skip_serializing_if = "std::ops::Not::not")]
    pub mine: bool,
    /// poe.ninja's last price to be trusted.
    #[serde(rename = "ref", deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub solid: Option<f64>,
    /// A gear spike's hold ran out: when it began.
    #[serde(deserialize_with = "whole_or", skip_serializing_if = "Option::is_none")]
    pub released: Option<i64>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Baseline(pub IndexMap<String, Was>);

/// Which keys a read was kept with: unpriced and ignored items too; rolled maps
/// by their base; unidentified uniques by their name; 3.30's maps by base or boss.
const ALL: &str = "\0v2";
const MAPS: &str = "\0v3";
const UNIDS: &str = "\0v4";
const TIER_MAPS: &str = "\0v5";
const MARKS: [&str; 4] = [ALL, MAPS, UNIDS, TIER_MAPS];

/// "M:" or "R:" gone, and the tier at its end.
fn rolled(key: &str) -> Option<&str> {
    let k = key.strip_prefix("M:").or_else(|| key.strip_prefix("R:"))?;
    Some(k.rsplit_once("|T").filter(|(_, t)| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit())).map_or(k, |x| x.0))
}
/// How maps went by their own names: "R:Foul Trap, Strand Map|T16".
fn is_map_key(key: &str) -> bool { rolled(key).is_some_and(|k| !k.contains('|') && k.ends_with("Map") && names_map(k)) }
/// The same of 3.30's, "Map (Tier 16)".
fn is_tier_map_key(key: &str) -> bool { rolled(key).is_some_and(|k| k.ends_with(')') && names_map(k)) }

impl Baseline {
    pub fn of(w: &Worth) -> Baseline {
        let mut out: IndexMap<String, Was> = MARKS.iter().map(|m| (m.to_string(), Was::default())).collect();
        for l in w.lines.iter().chain(&w.unpriced_lines).chain(&w.ignored_lines) {
            let was = out.entry(l.key.to_string()).or_default();
            let had = std::mem::take(was);
            *was = Was {
                name: l.name.to_string(), icon: l.icon.to_string(), count: had.count + l.count, unit_chaos: had.unit_chaos.max(l.unit), category: Some(l.category),
                held_since: l.held.map(|h| h.0).or(had.held_since), held_kind: l.held.map(|h| h.1).or(had.held_kind), mine: l.mine || had.mine, solid: l.solid.or(had.solid), released: l.released.or(had.released),
            };
        }
        Baseline(out)
    }
    fn marked(&self, mark: &str) -> bool { self.0.contains_key(mark) }
    fn count(&self, key: &str) -> f64 { self.0.get(key).map_or(0., |w| w.count) }

    /// For the guards: one from before each kind had its own key stands for the
    /// kind you hold, when that's only one.
    pub fn with_kinds(&self, items: &[&Item], poe2: bool) -> Cow<'_, Baseline> {
        if !self.0.keys().any(|k| kindless(k) == Some(k)) { return Cow::Borrowed(self) }
        let mut out = Cow::Borrowed(self);
        for (from, kinds) in kinds_held(items, poe2) {
            // A Wombgift's was the cheapest level's, not the one held.
            let (Some(key), true) = (kinds.first().filter(|k| kinds.len() == 1 && !self.0.contains_key(*k)), !is_wombgift(&from)) else { continue };
            if let Some(w) = self.0.get(&from) { out.to_mut().0.insert(key.clone(), w.clone()); }
        }
        out
    }
}

/// One thing that came or went.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Change {
    #[serde(deserialize_with = "soft")]
    pub key: String,
    #[serde(deserialize_with = "soft")]
    pub name: String,
    #[serde(deserialize_with = "soft")]
    pub icon: String,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub count: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub chaos: f64,
    #[serde(rename = "cat", deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub category: Option<Category>,
    /// The name its tooltip goes by, when it's another.
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub tip: Option<String>,
}
/// Between two reads, at the second one's prices.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Diff {
    #[serde(deserialize_with = "whole")]
    pub at: i64,
    #[serde(deserialize_with = "woke_sessions::saved::each")]
    pub added: Vec<Change>,
    #[serde(deserialize_with = "woke_sessions::saved::each")]
    pub removed: Vec<Change>,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub net_chaos: f64,
    /// The currency in it. Older ones lack it.
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub cash_chaos: Option<f64>,
    /// With no price, at most 80 of each: what a crafting run made and used.
    #[serde(deserialize_with = "some", skip_serializing_if = "Option::is_none")]
    pub unpriced_in: Option<Vec<Change>>,
    #[serde(deserialize_with = "some", skip_serializing_if = "Option::is_none")]
    pub unpriced_out: Option<Vec<Change>>,
}
fn some<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Vec<Change>>, D::Error> { let v = serde_json::Value::deserialize(d)?; Ok(v.is_array().then(|| rows(v))) }
const MOST_UNPRICED: usize = 80;

/// What each side of the keys that changed name between the two reads has: as
/// many as were there before aren't new under the new one, nor gone under the old.
fn renamed<'a>(before: &'a Baseline, w: &'a Worth, now: &HashMap<&str, &'a Line>) -> [HashMap<&'a str, f64>; 2] {
    let (mut gone, mut came): (HashMap<&str, f64>, HashMap<&str, f64>) = Default::default();
    let of = |m: &HashMap<&str, f64>, k: &str| m.get(k).copied().unwrap_or(0.);
    if !before.marked(UNIDS) {
        for m in &w.moved {
            let n = m.count.min(before.count(&m.from) - of(&gone, &m.from));
            if n <= 0. { continue }
            *gone.entry(&m.from).or_default() += n;
            *came.entry(&m.to).or_default() += n;
        }
    }
    // Kinds of a unique priced by a mod, kept without theirs when unidentified
    // or from an older read: the one nearest in price is taken for it.
    for (key, b) in before.0.iter().filter(|(k, _)| kindless(k) == Some(k)) {
        let mut left = b.count - of(&gone, key) - now.get(key.as_str()).map_or(0., |l| l.count);
        if left <= 0. { continue }
        let mut kinds: Vec<&Line> = w.lines.iter().chain(&w.unpriced_lines).chain(&w.ignored_lines).filter(|l| *l.key != **key && kindless(&l.key) == Some(key)).collect();
        kinds.sort_by(|x, y| (x.unit - b.unit_chaos).abs().total_cmp(&(y.unit - b.unit_chaos).abs()));
        for l in kinds {
            let n = left.min(l.count - before.count(&l.key) - of(&came, &l.key));
            if n <= 0. { continue }
            left -= n;
            *gone.entry(key).or_default() += n;
            *came.entry(&l.key).or_default() += n;
        }
    }
    [gone, came]
}

pub fn diff(before: &Baseline, w: &Worth, prefs: &Prefs, at: i64) -> Diff {
    let now: HashMap<&str, &Line> = w.unpriced_lines.iter().chain(&w.lines).map(|l| (&*l.key, l)).collect();
    let [gone, came] = renamed(before, w, &now);
    let of = |m: &HashMap<&str, f64>, k: &str| m.get(k).copied().unwrap_or(0.);
    let (all, maps, tiers) = (before.marked(ALL), before.marked(MAPS), before.marked(TIER_MAPS));
    let known = |l: &Line| before.0.contains_key(&*l.key);
    // Not in that read by this key, so nobody can tell whether it's new.
    let unsure = |l: &Line| !known(l) && (!maps && is_map_key(&l.key) || !tiers && is_tier_map_key(&l.key));
    let new = |l: &Line| Some(l.count - (before.count(&l.key) + of(&came, &l.key))).filter(|n| *n > 0.);
    let mut out = Diff { at, ..Diff::default() };
    let mut cash = 0.;
    for l in &w.lines {
        if !all && l.mine && !known(l) || unsure(l) { continue }
        let Some(n) = new(l).filter(|_| l.unit > 0.) else { continue };
        let chaos = n * l.unit;
        if l.category == Category::Currency { cash += chaos }
        out.added.push(Change { key: l.key.to_string(), name: l.name.to_string(), icon: l.icon.to_string(), count: n, chaos, category: Some(l.category), tip: (!l.tip.is_empty() && l.tip != l.name).then(|| l.tip.to_string()) });
    }
    let (mut made, mut used) = (vec![], vec![]);
    for l in w.unpriced_lines.iter().filter(|l| all && !prefs.ignored.contains(&*l.key) && !unsure(l)) {
        if let Some(count) = new(l) { made.push(Change { key: l.key.to_string(), name: l.name.to_string(), icon: l.icon.to_string(), count, category: Some(l.category), ..Change::default() }) }
    }
    for (key, b) in &before.0 {
        let left = now.get(key.as_str());
        if MARKS.contains(&key.as_str()) || prefs.ignored.contains(key) || left.is_none() && !tiers && is_tier_map_key(key) { continue }
        let n = b.count - (left.map_or(0., |l| l.count) + of(&gone, key));
        if n <= 0. { continue }
        // One you priced is worth that, also when none is left.
        let unit = left.map_or_else(|| prefs.prices.get(key).copied().unwrap_or(b.unit_chaos), |l| l.unit);
        let category = left.map(|l| l.category).or(b.category);
        let c = Change { key: key.clone(), name: b.name.clone(), icon: b.icon.clone(), count: n, chaos: if unit > 0. { n * unit } else { 0. }, category, tip: None };
        if unit > 0. {
            if category == Some(Category::Currency) { cash -= c.chaos }
            out.removed.push(c);
        } else { used.push(Change { category: b.category, ..c }) }
    }
    for l in [&mut out.added, &mut out.removed] { l.sort_by(|a, b| b.chaos.total_cmp(&a.chaos)) }
    let sum = |l: &[Change]| l.iter().map(|c| c.chaos).sum::<f64>();
    (out.net_chaos, out.cash_chaos) = (sum(&out.added) - sum(&out.removed), Some(cash));
    [out.unpriced_in, out.unpriced_out] = [made, used].map(|mut l| { l.truncate(MOST_UNPRICED); (!l.is_empty()).then_some(l) });
    out
}
