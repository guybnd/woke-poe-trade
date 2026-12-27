mod common;
use common::*;
use serde::Deserialize;
use serde_json::Value;
use woke_loot::currency::{Currency, Eff};
use woke_loot::economy::{Drops, Index, Lookup, Market2, NoPrices};
use woke_loot::rows::{Extra, Row, gem_lines};
use woke_loot::tuning::*;
use woke_loot::{Ctx, GameTables, doc, look, loot, own_base};

#[derive(Deserialize)]
struct In {
    #[serde(default)]
    tuning: TuningId,
    raw: Value,
    level: usize,
    set: String,
    start: Option<usize>,
}
const HEADS: [&str; 7] = ["0-SOFT", "1-REGULAR", "2-SEMI-STRICT", "3-STRICT", "4-VERY-STRICT", "5-UBER-STRICT", "6-UBER-PLUS-STRICT"];

fn build(t: &GameTables, i: &In, live: &prices::Set) -> (String, Vec<Row>, Currency) {
    let cx: Ctx = t.ctx(i.tuning);
    let c = Currency::read(&i.raw, t.game);
    let none = prices::none();
    let on = i.set != "none";
    let set = if on { live } else { &none };
    let index = Index::new(&set.items);
    let one = Drops::new(&index, t, &c.not_avg, &c.boss_in);
    let two = Market2 { prices: &set.two, t, not_avg: &c.not_avg, boss_in: &c.boss_in, loot: true };
    let look: &dyn Lookup = if !on { &NoPrices } else if cx.poe2() { &two } else { &one };
    let gems = gem_lines(if cx.poe2() { &[] } else { &set.items });
    let clusters = if cx.poe2() { &none.clusters } else { &set.clusters };
    let mut d = doc::parse(&own_base::text(&cx, Some(HEADS[i.level]), None, 1.0));
    let rows = loot::apply(&cx, &mut d, &c, &c.items, i.start, &loot::Prices { look, extra: Extra { gems: &gems, clusters } }, &mut |r, _| r);
    (doc::serialize(&d, &[]), rows, c)
}

#[derive(Deserialize)]
struct RowsCase {
    set: String,
    raw: Value,
    stacks: Vec<([Option<f64>; 5], Vec<u8>, u8)>,
    looks: Vec<Value>,
    rows: Vec<Value>,
}
/// Numbers as JSON has them: 1 and 1.0 are the same.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
        (Value::Object(a), Value::Object(b)) => a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| same(v, w))),
        _ => a == b,
    }
}

fn run(game: Game, name: &str) {
    let t = tables(game);
    let live = prices::live();
    let settings: Vec<(Value, Value)> = golden(&format!("currency-settings-{name}"));
    for (i, (raw, want)) in settings.into_iter().enumerate() {
        let got = serde_json::to_value(Currency::read(&raw, game)).unwrap();
        for (k, v) in want.as_object().unwrap() {
            assert!(same(&got[k], v), "{name} settings {i}: {k} is {}, not {v}, from {}", got[k], raw[k]);
        }
    }
    let cases: Vec<RowsCase> = golden(&format!("currency-rows-{name}"));
    for (n, c) in cases.into_iter().enumerate() {
        let i = In { tuning: TuningId::default(), raw: c.raw, level: 3, set: c.set, start: None };
        let (_, rows, cur) = build(&t, &i, &live);
        let names: Vec<&str> = c.rows.iter().map(|r| r["name"].as_str().unwrap()).collect();
        if let Some(k) = (0..names.len().max(rows.len())).find(|k| names.get(*k).copied() != rows.get(*k).map(|r| r.name.as_str())) {
            panic!("{name} rows {n}: row {k} of {} (want {}) is {:?}, not {:?}", rows.len(), names.len(), rows.get(k).map(|r| &r.name), names.get(k));
        }
        for (r, want) in rows.iter().zip(&c.rows) {
            let got = serde_json::to_value(r).unwrap();
            for (k, v) in want.as_object().unwrap().iter().filter(|(k, _)| *k != "note") {
                assert!(same(&got[k], v), "{name} rows {n}: {} {k} is {}, not {v}", r.name, got[k]);
            }
        }
        let eff = Eff::new(t.ctx(i.tuning), &cur, &cur.items, 3, None);
        for (r, (stacks, off, one)) in rows.iter().zip(c.stacks) {
            assert_eq!((eff.stacks(r), eff.off_steps(r), eff.step_of(r, 1.0)), (stacks, off, one), "{name} rows {n}: {r:?}");
        }
        for (k, (r, want)) in rows.iter().step_by(37).zip(&c.looks).enumerate() {
            let got = serde_json::to_value(look::full((k % 6) as u8, r.cat, &cur, r.conds.as_deref(), Some(&r.name), false)).unwrap();
            assert!(same(&got, want), "{name} rows {n}: look {} of {}: {got} not {want}", k % 6, r.name);
        }
    }
    check(name, texts(&format!("currency-{name}")).into_iter().map(|c| {
        let i: In = serde_json::from_value(c.input).unwrap();
        (c.id, build(&t, &i, &live).0, c.text)
    }));
}
#[test]
fn poe1() {
    run(Game::Poe1, "poe1");
}
#[test]
fn poe2() {
    run(Game::Poe2, "poe2");
}
