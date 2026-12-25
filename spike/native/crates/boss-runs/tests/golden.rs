//! Every number of Boss runs against today's app (goldens/boss-runs), both games.
use serde_json::{Value, json};
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::sync::Arc;
use woke_boss_runs::calc::{PriceFrom, Weighed, dearest, to_look_up, weigh};
use woke_boss_runs::luck::Bar;
use woke_boss_runs::notes::{Sign, notes, of_kill};
use woke_boss_runs::prefs::{Mode, Prefs};
use woke_boss_runs::prices::{Poe1, Poe2, Prices, Quote};
use woke_boss_runs::{nightmare, table, times};
use woke_net::prices::book::PriceBook;

fn lines(name: &str) -> Vec<Value> {
    let file = std::fs::File::open(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../goldens/boss-runs/{name}.ndjson.gz"))).expect("goldens");
    BufReader::new(flate2::read::GzDecoder::new(file)).lines().map(|l| serde_json::from_str(&l.unwrap()).unwrap()).collect()
}
/// 1 and 1.0 are the same to today's app.
fn even(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64().unwrap() + 0.),
        Value::Array(l) => l.iter().map(even).collect(),
        Value::Object(o) => o.iter().map(|(k, v)| (k.clone(), even(v))).collect(),
        v => v.clone(),
    }
}
fn same(what: &str, got: Value, want: &Value) {
    let (got, want) = (even(&got), even(want));
    if got == want { return }
    if let (Some(g), Some(w)) = (got.as_array(), want.as_array()) && g.len() == w.len() {
        for (i, (g, w)) in g.iter().zip(w).enumerate() { assert_eq!(g, w, "{what}[{i}]") }
    }
    panic!("{what}\n got {got}\nwant {want}")
}

fn game(poe2: bool) {
    let all = lines(if poe2 { "poe2" } else { "poe1" });
    let (last, cases) = all.split_last().unwrap();
    let uniques = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public/data/poe2/uniques.json")).unwrap();
    let two = table::poe2(&uniques).unwrap();
    for (n, c) in cases.iter().enumerate() {
        let book = PriceBook::read(c["text"].as_str().unwrap().into(), "Mirage", poe2, 1.).unwrap();
        let quotes: std::collections::HashMap<String, Quote> = c["quotes"].as_object().unwrap().iter().map(|(k, q)| (k.clone(), Quote { chaos: q["chaos"].as_f64().unwrap(), listings: q["listings"].as_f64().unwrap() })).collect();
        let px: Box<dyn Prices> = if poe2 { Box::new(Poe2(Arc::new(book))) } else { Box::new(Poe1::new(book.list()).quoted(move |n| quotes.get(n).copied())) };
        let mine = Prefs::read(&c["tool"], poe2);
        let bosses: Vec<_> = if poe2 { two.clone() } else { table::poe1().iter().cloned().chain(nightmare::bosses(nightmare::per_kill(&mine))).collect() };
        let want = c["bosses"].as_array().unwrap();
        assert_eq!(bosses.len(), want.len());
        for (b, want) in bosses.iter().zip(want) {
            let at = |part: &str| format!("case {n}, {} {part}", b.id);
            let Weighed { worth: w, luck } = Weighed::new(weigh(b, poe2, &mine, &*px), poe2);
            assert_eq!(want["id"], b.id.as_str());
            let mode = |m: Mode| match m { Mode::Unid => "unid", Mode::Min => "min", Mode::Median => "median", Mode::Custom => "custom" };
            let from = |f: PriceFrom| match f { PriceFrom::Trade => "trade", PriceFrom::Ninja => "ninja", PriceFrom::Typed => "custom", PriceFrom::Thin => "thin", PriceFrom::Varies => "varies" };
            let rows: Value = w.drops.iter().map(|d| json!([d.name, d.variant, d.chance, d.rate_from.words(), d.qty, d.price.chaos, d.value, d.included, d.too_rare, d.price.mode.map(mode), d.price.from.map(from), d.price.listings, d.price.spread.map(|s| (s.min, s.median, s.max, s.count))])).collect();
            same(&at("drops"), rows, &want["drops"]);
            for (key, got) in [("entry", json!(w.entry)), ("missing", json!(w.entry_missing)), ("loot", json!(w.loot)), ("profit", json!(w.profit)), ("perHour", json!(w.per_hour)), ("run", json!(w.run_seconds)),
                ("counts", json!([w.unpriced, w.unrated, w.estimated, w.excluded, w.kills])), ("varies", json!(w.varies)), ("ready", json!(w.ready)), ("myLoot", json!(w.my_loot)),
                ("luck", luck.map_or(Value::Null, |l| { let bar = Bar::new(l.top_share); json!([l.beat_entry, l.median_profit, l.top_share, l.top_name, l.runs_for_top, l.profit_without_top, bar.word(), bar.tip]) })),
                ("notes", notes(&w, poe2, mine.planned_runs).into_iter().map(|n| json!([n.key, match n.sign { Sign::Icon(i) | Sign::Letter(i) => i }, n.text, n.warn, n.tip, n.act.map(|a| a.1)])).collect()),
                ("dear", dearest(&w.drops, 8).iter().map(|d| d.name.clone()).collect())] { same(&at(key), got, &want[key]) }
            // PoE 2 looks nothing up.
            if !poe2 { same(&at("wanted"), json!(to_look_up(b, poe2, &mine, &*px)), &want["wanted"]) }
        }
        let logs = if poe2 { &c["tool"]["poe2"]["kills"] } else { &c["tool"]["kills"] };
        let icons: Value = logs.as_object().unwrap().keys().filter_map(|k| Some(json!(of_kill(mine.kills_of(k).first()?).iter().map(|d| json!([d.name, d.qty])).collect::<Vec<_>>()))).collect();
        for i in c["icons"].as_array().unwrap() { assert!(even(&icons).as_array().unwrap().contains(&even(i)), "case {n}: {i}") }
    }
    for h in last["here"].as_array().unwrap() {
        let (id, level) = (h[0].as_str().unwrap(), h[1].as_u64().map(|l| l as u32));
        let got: Vec<String> = if poe2 { table::poe2_here(id, level).iter().map(|s| s.to_string()).collect() } else {
            let can = woke_play::areas::arena_bosses(id, "").unwrap_or(&[]);
            table::at_level(table::poe1().iter().filter(|b| can.contains(&&*b.id)).cloned().collect(), level).iter().map(|b| b.id.clone()).collect()
        };
        assert_eq!(json!(got), h[2], "{id} {level:?}");
    }
    for c in last["clock"].as_array().unwrap() { assert_eq!(c[1], times::clock(c[0].as_f64().unwrap())) }
    for c in last["typed"].as_array().unwrap() { same("typed", json!([c[0], times::parse(c[0].as_str().unwrap())]), c) }
    for (key, f) in [("steps", times::step as fn(f64, bool) -> f64), ("frags", times::step_frags)] {
        for c in last[key].as_array().unwrap() { same(key, json!([c[0], c[1], f(c[0].as_f64().unwrap(), c[1] == 1)]), c) }
    }
}
#[test]
fn poe1() { game(false) }
#[test]
fn poe2() { game(true) }
