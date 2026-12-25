//! Your own prices and the items you left out, for one league, by what an item
//! goes by (`Item::key`). Ported from net-worth/valuation.ts and store.ts.
use crate::item::{Item, Uniques};
use crate::kinds::{LEVELS, gift_level, is_wombgift, kindless};
use indexmap::{IndexMap, IndexSet};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Prefs {
    /// Chaos for one.
    #[serde(deserialize_with = "real", serialize_with = "numbers")]
    pub prices: IndexMap<String, f64>,
    #[serde(deserialize_with = "names")]
    pub ignored: IndexSet<String>,
    /// Those of unidentified uniques moved to the unique's own key.
    #[serde(deserialize_with = "yes", skip_serializing_if = "std::ops::Not::not")]
    pub unid_keys: bool,
    /// Wombgifts' moved to their level's.
    #[serde(deserialize_with = "yes", skip_serializing_if = "std::ops::Not::not")]
    pub gift_keys: bool,
    /// Uniques priced by a mod whose key, from before each kind had its own, no
    /// kind you hold has taken over. None: never looked at.
    #[serde(deserialize_with = "some_names", skip_serializing_if = "Option::is_none")]
    pub kinds_left: Option<Vec<String>>,
}
fn real<'de, D: Deserializer<'de>>(d: D) -> Result<IndexMap<String, f64>, D::Error> {
    Ok(match Value::deserialize(d)? { Value::Object(o) => o.into_iter().filter_map(|(k, v)| Some((k, v.as_f64().filter(|c| c.is_finite() && *c >= 0.)?))).collect(), _ => IndexMap::new() })
}
fn numbers<S: serde::Serializer>(m: &IndexMap<String, f64>, s: S) -> Result<S::Ok, S::Error> { s.collect_map(m.iter().map(|(k, v)| (k, crate::baseline::Num(*v)))) }
fn strings(v: Value) -> Option<Vec<String>> { match v { Value::Array(l) => Some(l.into_iter().filter_map(|v| match v { Value::String(s) => Some(s), _ => None }).collect()), _ => None } }
fn names<'de, D: Deserializer<'de>>(d: D) -> Result<IndexSet<String>, D::Error> { Ok(strings(Value::deserialize(d)?).unwrap_or_default().into_iter().collect()) }
fn some_names<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Vec<String>>, D::Error> { Ok(strings(Value::deserialize(d)?)) }
fn yes<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> { Ok(truth(&Value::deserialize(d)?)) }

/// As the stash counts it: an unidentified unique its picture tells goes by its own name.
pub fn named(i: &Item, uniques: &Uniques) -> Option<Item> { uniques.identify(i).map(|n| Item { name: n.into(), ..i.clone() }) }

impl Prefs {
    /// None: takes poe.ninja's again.
    pub fn price(&mut self, key: &str, chaos: Option<f64>) {
        self.prices.shift_remove(key);
        if let Some(c) = chaos.filter(|c| c.is_finite() && *c >= 0.) { self.prices.insert(key.into(), c); }
    }
    pub fn ignore(&mut self, key: &str, on: bool) {
        self.ignored.shift_remove(key);
        if on { self.ignored.insert(key.into()); }
    }

    /// What was typed under an older key moves to the one the item has now,
    /// once. False: nothing to change.
    pub fn move_old(&mut self, items: &[&Item], uniques: &Uniques, poe2: bool) -> bool {
        let unid = !self.unid_keys;
        if unid { self.from_bases(items, uniques, poe2) }
        self.to_kinds(items, uniques, poe2) || unid
    }

    /// An unidentified unique's went by its base ("Leather Belt" for a
    /// Headhunter). The base keeps it while other items still go by that.
    fn from_bases(&mut self, items: &[&Item], uniques: &Uniques, poe2: bool) {
        let mut moved: IndexMap<String, IndexSet<String>> = IndexMap::new();
        let mut stays = HashSet::new();
        for i in items {
            match named(i, uniques) { Some(n) => { moved.entry(i.key(poe2)).or_default().insert(n.key(poe2)); } None => { stays.insert(i.key(poe2)); } }
        }
        for (from, tos) in moved {
            let price = self.prices.get(&from).copied();
            for to in tos {
                if self.ignored.contains(&from) { self.ignored.insert(to.clone()); }
                if let Some(p) = price { self.prices.entry(to).or_insert(p); }
            }
            if !stays.contains(&from) { self.prices.shift_remove(&from); self.ignored.shift_remove(&from); }
        }
        self.unid_keys = true;
    }

    /// A unique priced by a mod had one key for every kind: the kinds you hold
    /// take it over, and with none held it waits for the first. The old key
    /// stays: one with its mod unread still goes by it, and so do older reads.
    fn to_kinds(&mut self, items: &[&Item], uniques: &Uniques, poe2: bool) -> bool {
        let saved: IndexSet<&String> = self.prices.keys().chain(&self.ignored).filter(|k| kindless(k) == Some(k)).collect();
        let gifts: Vec<String> = if self.gift_keys { vec![] } else { saved.iter().filter(|k| is_wombgift(k)).map(|k| k.to_string()).collect() };
        let waiting: IndexSet<String> = self.kinds_left.clone().unwrap_or_else(|| saved.iter().map(|k| k.to_string()).collect()).into_iter().chain(gifts.iter().cloned()).collect();
        let mut taken = HashSet::new();
        if !waiting.is_empty() {
            let keys: IndexSet<String> = items.iter().map(|i| named(i, uniques).as_ref().unwrap_or(i).key(poe2)).collect();
            for key in keys {
                let Some(from) = kindless(&key).filter(|f| *f != key && waiting.contains(*f)).map(String::from) else { continue };
                if let Some(p) = self.prices.get(&from).copied() { self.prices.entry(key.clone()).or_insert(p); }
                if self.ignored.contains(&from) {
                    // One left out by name is left out whatever its level.
                    if is_wombgift(&from) { self.ignored.extend(LEVELS.map(|l| gift_key(&from, l, poe2))) } else { self.ignored.insert(key); }
                }
                taken.insert(from);
            }
        }
        if self.kinds_left.is_some() && gifts.is_empty() && taken.is_empty() { return false }
        self.kinds_left = Some(waiting.into_iter().filter(|k| !taken.contains(k)).collect());
        self.gift_keys |= !gifts.is_empty();
        true
    }
}
fn gift_key(name: &str, level: f64, poe2: bool) -> String {
    let i = Item { type_line: name.into(), ilvl: Some(level), ..Item::default() };
    gift_level(&i, poe2).map_or_else(|| name.into(), |l| format!("{name}|Level {l}+"))
}

/// How many of each kind the items are, by the key without it.
pub(crate) fn kinds_held(items: &[&Item], poe2: bool) -> HashMap<String, IndexSet<String>> {
    let mut held: HashMap<String, IndexSet<String>> = HashMap::new();
    for i in items {
        let key = i.key(poe2);
        if let Some(from) = kindless(&key).filter(|f| *f != key) { held.entry(from.into()).or_default().insert(key); }
    }
    held
}
fn truth(v: &Value) -> bool { !matches!(v, Value::Null | Value::Bool(false)) && v.as_f64() != Some(0.) && v.as_str() != Some("") }
