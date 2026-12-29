//! Every hour's prices of the last week, as a small job of ours saves them for everybody
//! (examples/price_hours.rs): an app that was closed then saved none itself.
use crate::http::Request;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, SystemTime};

const HOUR: f64 = 3_600_000.;
/// How far back they go.
const KEPT: f64 = 7. * 24. * HOUR;
/// Prices the app saved itself this near an hour's stand for it.
const BESIDE: f64 = HOUR / 3.;
const HOST: &str = "raw.githubusercontent.com";
/// A branch with nothing else in it, its one commit replaced every hour.
const ROOT: &str = "/guybnd/woke-poe-trade/price-hours";
const MOST: usize = 16 * 1024 * 1024;

/// One league's. `items`: a price for each of `times`, by "type\tname\tvariant".
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Hours { pub league: String, pub times: Vec<f64>, pub items: BTreeMap<String, Vec<Option<f32>>> }

/// Four digits say all a graph shows, and pack to half the size.
fn short(chaos: f64) -> Option<f32> { format!("{chaos:.3e}").parse().ok().filter(|c: &f32| c.is_finite() && *c > 0.) }

impl Hours {
    /// The prices of `ts`; what is over a week old goes, and all of another league's.
    /// False: it has some of just before.
    pub fn add<'a>(&mut self, league: &str, ts: f64, prices: impl Iterator<Item = (super::list::Key<'a>, f64)>) -> bool {
        if self.league != league { *self = Hours { league: league.into(), ..Default::default() } }
        if self.times.last().is_some_and(|t| ts - t < HOUR / 2.) { return false }
        let old = self.times.iter().take_while(|t| **t < ts - KEPT - HOUR / 2.).count();
        self.times.drain(..old);
        let had = self.times.len();
        self.items.values_mut().for_each(|l| { l.drain(..old); l.push(None) });
        self.times.push(ts);
        for ((kind, name, variant), chaos) in prices {
            self.items.entry(format!("{kind}\t{name}\t{variant}")).or_insert_with(|| vec![None; had + 1])[had] = short(chaos);
        }
        self.items.retain(|_, l| l.iter().any(Option::is_some));
        true
    }
    /// Read from what was downloaded; none when it's not whole.
    pub fn read(text: &[u8]) -> Option<Hours> {
        let h: Hours = serde_json::from_slice(text).ok()?;
        (!h.league.is_empty() && h.items.values().all(|l| l.len() == h.times.len())).then_some(h)
    }
    /// What the app saved itself ("market-series"), and these where it saved nothing.
    pub fn fill(&self, own: Value, kind: &str, names: Option<&[&str]>, from: f64, to: f64) -> Value {
        let mine: Vec<f64> = own["times"].as_array().into_iter().flatten().filter_map(Value::as_f64).collect();
        let more = self.times.iter().enumerate().filter(|(_, t)| (from..=to).contains(*t) && !mine.iter().any(|m| (m - **t).abs() < BESIDE));
        // Each time, and where its price is: in the app's own row, or in ours.
        let mut at: Vec<(f64, Result<usize, usize>)> = mine.iter().enumerate().map(|(i, t)| (*t, Ok(i))).chain(more.map(|(i, t)| (*t, Err(i)))).collect();
        if at.len() == mine.len() { return own }
        at.sort_by(|a, b| a.0.total_cmp(&b.0));
        let start = format!("{kind}\t");
        let ours: HashMap<String, &Vec<Option<f32>>> = self.items.range(start.clone()..).take_while(|(k, _)| k.starts_with(&start)).filter_map(|(k, l)| {
            let (name, variant) = k[start.len()..].split_once('\t')?;
            names.is_none_or(|n| n.contains(&name)).then(|| (format!("{name}\0{variant}"), l))
        }).collect();
        let keys: BTreeSet<&String> = own["rows"].as_object().into_iter().flat_map(|r| r.keys()).chain(ours.keys()).collect();
        let rows: serde_json::Map<String, Value> = keys.into_iter().map(|k| {
            let line = at.iter().map(|(_, w)| match w {
                Ok(i) => own["rows"][k][*i].clone(),
                Err(i) => ours.get(k).and_then(|l| l[*i]).map_or(Value::Null, |c| json!(f64::from(c))),
            });
            (k.clone(), line.collect())
        }).collect();
        json!({ "times": at.iter().map(|a| a.0 as i64).collect::<Vec<_>>(), "rows": rows })
    }
}

fn file(kept: &Path, poe2: bool) -> PathBuf { kept.join("price-hours").join(if poe2 { "poe2.json" } else { "poe1.json" }) }

type Read = (SystemTime, Option<Arc<Hours>>);
/// The last download of a game, read once. `kept`: where the app keeps its things.
pub fn kept(kept: &Path, poe2: bool) -> Option<Arc<Hours>> {
    static READ: LazyLock<Mutex<HashMap<PathBuf, Read>>> = LazyLock::new(Mutex::default);
    let file = file(kept, poe2);
    let made = std::fs::metadata(&file).ok()?.modified().ok()?;
    let mut read = crate::job::lock(&READ);
    if let Some((_, h)) = read.get(&file).filter(|r| r.0 == made) { return h.clone() }
    let h = std::fs::read(&file).ok().and_then(|b| Hours::read(&b)).map(Arc::new);
    // The game played last is enough.
    read.clear();
    read.insert(file, (made, h.clone()));
    h
}

/// Downloads them when there can be newer ones. Without an answer the last ones stay, and the
/// graphs have what the app saved itself.
pub fn refresh(dir: &Path, league: &str, poe2: bool, send: impl FnOnce(&Request) -> Result<crate::http::Response, String>) {
    let file = file(dir, poe2);
    let age = std::fs::metadata(&file).ok().and_then(|m| m.modified().ok()?.elapsed().ok());
    // They are of the newest league only: who plays another seldom looks.
    let wait = Duration::from_secs(if kept(dir, poe2).is_some_and(|h| h.league == league) { 50 } else { 6 * 60 } * 60);
    if age.is_some_and(|a| a < wait) { return }
    let Ok(got) = send(&Request::get(HOST, format!("{ROOT}/{}", if poe2 { "poe2.json" } else { "poe1.json" }))) else { return };
    if !got.ok() || got.body.len() > MOST || Hours::read(&got.body).is_none() { return }
    let new = file.with_extension("new");
    if file.parent().is_some_and(|d| std::fs::create_dir_all(d).is_ok()) && std::fs::write(&new, &got.body).is_ok() { let _ = std::fs::rename(new, file); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::Response;

    #[test]
    fn a_week_of_hours_is_kept_and_fills_what_the_app_missed() {
        let mut h = Hours::default();
        let row = |c: f64| [(("Currency", "Divine Orb", ""), c), (("Runes", "Divine Orb", "x"), 1.)].into_iter();
        for i in 0..200 { assert!(h.add("L", f64::from(i) * HOUR, row(f64::from(i) + 0.12345))) }
        assert!(!h.add("L", 199.2 * HOUR, row(1.)), "twice in an hour");
        assert_eq!((h.times.len(), h.times[0]), (169, 31. * HOUR));
        assert_eq!(h.items["Currency\tDivine Orb\t"].last(), Some(&Some(199.1)));
        assert_eq!(Hours::read(&serde_json::to_vec(&h).unwrap()).as_ref(), Some(&h));

        // It saved one itself ten minutes after 198, and none at 199.
        let mine = 198.17 * HOUR;
        let own = json!({ "times": [mine], "rows": { "Divine Orb\0": [7] } });
        let got = h.fill(own.clone(), "Currency", Some(&["Divine Orb"]), 197. * HOUR, 199. * HOUR);
        assert_eq!(got["rows"].as_object().unwrap().len(), 1);
        assert_eq!(got["times"], json!([197. * HOUR, mine, 199. * HOUR].map(|t| t as i64)));
        let line: Vec<f64> = got["rows"]["Divine Orb\0"].as_array().unwrap().iter().map(|v| (v.as_f64().unwrap() * 10.).round()).collect();
        assert_eq!(line, [1971., 70., 1991.]);
        assert_eq!(h.fill(own.clone(), "Currency", None, 300. * HOUR, 301. * HOUR), own);

        // A new league starts anew.
        assert!(h.add("M", 200. * HOUR, row(1.)) && h.times.len() == 1);
    }

    #[test]
    fn a_download_that_fails_leaves_the_last_one() {
        let dir = std::env::temp_dir().join(format!("woke-hours-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut h = Hours::default();
        h.add("L", HOUR, [(("Currency", "a", ""), 2.)].into_iter());
        let says = |status: u16, body: Vec<u8>| move |r: &Request| { assert_eq!((&*r.host, &*r.path), (HOST, "/guybnd/woke-poe-trade/price-hours/poe2.json")); Ok(Response { status, body, ..Default::default() }) };
        refresh(&dir, "L", true, says(404, vec![]));
        refresh(&dir, "L", true, says(200, b"{\"league\":\"L\",\"times\":[1],\"items\":{\"a\":[]}}".to_vec()));
        assert_eq!(kept(&dir, true), None);
        refresh(&dir, "L", true, says(200, serde_json::to_vec(&h).unwrap()));
        assert_eq!(kept(&dir, true).as_deref(), Some(&h));
        refresh(&dir, "L", true, |_| panic!("asked again within the hour"));
        let _ = std::fs::remove_dir_all(dir);
    }
}
