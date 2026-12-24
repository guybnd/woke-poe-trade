//! Each log of goldens/sessions/log.golden.ts read here, against what today's app made of it.
use serde_json::{Value, json};
use std::io::Read;
use woke_sessions::deaths::{self, Check, Deaths, Event, Mod};
use woke_sessions::maps::{self, MapLog, MapRun};
use woke_sessions::night::{self, Draft};
use woke_play::areas::{Rules, Table};
use woke_play::clock::line_time;
use woke_play::line;

pub fn golden(name: &str) -> Vec<Value> {
    // Before any thread asks for the time.
    unsafe { std::env::set_var("TZ", "Australia/Melbourne") };
    let mut text = String::new();
    let file = format!("{}/../../goldens/sessions/{name}.ndjson.gz", env!("CARGO_MANIFEST_DIR"));
    flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap()).read_to_string(&mut text).unwrap();
    text.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}
fn rules(l: &Value) -> Rules {
    let table = || Table::read(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../renderer/public/data/poe2/areas.json")).unwrap()).unwrap();
    let mut r = if l["poe2"] == true { Rules::poe2(Some(table())) } else { Rules::poe1() };
    let skip: Option<Vec<String>> = serde_json::from_value(l["skip"].clone()).unwrap();
    r.skip(skip.as_deref());
    r
}
/// Without what is said by leaving it out.
fn bare(v: &Value) -> Value {
    match v {
        Value::Object(m) => Value::Object(m.iter().filter(|(_, v)| !v.is_null() && **v != json!(false)).map(|(k, v)| (k.clone(), bare(v))).collect()),
        Value::Array(l) => l.iter().map(bare).collect(),
        Value::Number(n) => json!(n.as_f64()),
        v => v.clone(),
    }
}
#[track_caller]
fn same(what: &str, n: usize, got: Value, want: &Value) {
    let (got, want) = (bare(&got), bare(want));
    if got == want { return }
    let (g, w) = (serde_json::to_string_pretty(&got).unwrap(), serde_json::to_string_pretty(&want).unwrap());
    let at = g.lines().zip(w.lines()).position(|(a, b)| a != b).unwrap_or(0);
    let near = |s: &str| s.lines().skip(at.saturating_sub(12)).take(20).collect::<Vec<_>>().join("\n");
    panic!("log {n}, {what}, line {at}:\n--- here\n{}\n--- today\n{}", near(&g), near(&w));
}

#[test]
fn as_today() {
    let (mut nights_seen, mut maps_seen, mut deaths_seen, mut matched) = (0, 0, 0, 0);
    for (n, l) in golden("log").iter().enumerate() {
        let r = rules(l);
        let lines: Vec<&str> = l["lines"].as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect();
        let (mut nights, mut runs, mut died) = (night::Tracker::default(), MapLog::default(), deaths::Tracker::default());
        let (mut over, mut done, mut events): (Vec<Value>, Vec<MapRun>, Vec<Value>) = (vec![], vec![], vec![]);
        let mut kept_nights = vec![];
        for (i, text) in lines.iter().enumerate() {
            if l["cut"] == json!(i) {
                // What is saved is read again as it was.
                let saved: Option<Draft> = serde_json::from_value(json!(nights.draft())).unwrap();
                nights = night::Tracker::default();
                nights.resume(saved);
            }
            let at = line_time(text).unwrap_or(1_790_000_000_000);
            let said = line::read(text, r.in_poe2());
            match died.feed(&r, text, at, said.as_ref()) {
                Some(Event::Map(m)) => events.push(json!({ "map": { "key": m.key, "name": m.name, "level": m.level, "at": m.at, "returned": m.returned } })),
                Some(Event::Death(d)) => { let mut d = json!(d); d.as_object_mut().unwrap().remove("nth"); events.push(json!({ "death": d })) }
                None => {}
            }
            if let Some(d) = nights.feed(&r, text, at, said.as_ref()) {
                let sum = night::summarize(&r, &d, d.last_at);
                over.push(json!({ "draft": d, "night": sum }));
                kept_nights = night::keep(kept_nights, sum);
                done.extend(runs.finish(d.last_at));
            }
            done.extend(runs.feed(&r, text, at, said.as_ref()));
        }
        same("nights", n, json!(over), &l["drafts"]);
        same("the open one", n, json!(nights.draft()), &l["open"]);
        same("tonight", n, json!(nights.draft().filter(|d| d.has_play(&r)).map(|d| night::summarize(&r, d, d.last_at))), &l["live"]);
        same("the map", n, json!(runs.current), &l["current"]);
        done.extend(runs.finish(nights.draft().map_or(0, |d| d.last_at)));
        same("maps", n, json!(done), &l["runs"]);
        let kept = done.iter().cloned().fold(vec![], maps::keep);
        same("kept maps", n, json!(kept), &l["kept"]);
        same("kept nights", n, json!(kept_nights), &l["nights"]);
        same("deaths", n, json!(events), &l["events"]);
        same("usual", n, json!([maps::usual(&r, kept.iter())]), &json!([l["usual"]]));
        same("usual for", n, json!(kept.iter().map(|m| maps::usual_for(&r, m, &kept)).collect::<Vec<_>>()), &l["usualFor"]);
        // Read back from their files they are what they were.
        same("read again", n, json!(serde_json::from_value::<Vec<MapRun>>(l["kept"].clone()).unwrap()), &l["kept"]);
        same("nights again", n, json!(serde_json::from_value::<Vec<night::Night>>(l["nights"].clone()).unwrap()), &l["nights"]);
        for m in l["matched"].as_array().unwrap() {
            let mut d = Deaths::default();
            for c in m["checks"].as_array().unwrap() {
                d.check(Check { at: c["at"].as_i64().unwrap(), name: c["name"].as_str().unwrap().into(), tier: c["tier"].as_i64(), mods: serde_json::from_value::<Vec<Mod>>(c["mods"].clone()).unwrap(), unknown: vec![], position: None });
            }
            let e = &m["map"];
            let entry = deaths::Entry { key: e["key"].as_str().unwrap().into(), name: e["name"].as_str().unwrap().into(), level: e["level"].as_i64().unwrap(), at: e["at"].as_i64().unwrap(), returned: false };
            d.entered(&r, &entry);
            matched += d.runs.len();
            same("checked", n, json!(d.runs.first()), &m["run"]);
        }
        (nights_seen, maps_seen, deaths_seen) = (nights_seen + over.len(), maps_seen + done.len(), deaths_seen + events.iter().filter(|e| e["death"].is_object()).count());
    }
    println!("{nights_seen} nights, {maps_seen} maps, {deaths_seen} deaths, {matched} checked maps");
    assert!(nights_seen > 200 && maps_seen > 1000 && deaths_seen > 1000 && matched > 200);
}
