//! Lab gems against today's app (goldens/craft/lab-gems.golden.ts).
use serde_json::{Value, json};
use std::io::Read as _;
use woke_craft::gems::*;
use woke_net::prices::list::Item;

/// Equal, but for the last digits of a number.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => { let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap()); (a - b).abs() <= 1e-11 * a.abs().max(1.) }
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
        (Value::Object(a), Value::Object(b)) => a.len() == b.len() && a.iter().all(|(k, a)| b.get(k).is_some_and(|b| same(a, b))),
        _ => a == b,
    }
}
fn letter(c: Colour) -> &'static str { ["r", "g", "b"][c as usize] }
fn gem(g: &Gem) -> Value { json!({ "name": g.name, "chaos": g.chaos }) }

#[test]
fn as_today() {
    let mut text = String::new();
    flate2::read::GzDecoder::new(&include_bytes!("../../../../goldens/craft/lab-gems.ndjson.gz")[..]).read_to_string(&mut text).unwrap();
    assert_eq!(text.lines().count(), 5);
    for line in text.lines() {
        let want: Value = serde_json::from_str(line).unwrap();
        let items: Vec<Item> = want["items"].as_array().unwrap().iter().map(|i| {
            let s = |n: usize| i[n].as_str().unwrap().into();
            Item { kind: s(0), name: s(1), variant: s(2), chaos: i[3].as_f64().unwrap(), gaps: i[4].as_u64().unwrap() as u32, ..Item::default() }
        }).collect();
        let items: Vec<(&Item, f64)> = items.iter().map(|i| (i, i.chaos)).collect();
        for made in want["made"].as_array().unwrap() {
            let (state, skip) = (made["state"].as_str().unwrap(), made["skip"] == true);
            let p = Prices::new(items.iter().copied(), state, skip);
            let picks = picks(&p);
            let by = |mode| picks.iter().map(|k| json!([k.value(mode), k.profit(mode), k.best_version(mode)])).collect::<Vec<_>>();
            let got = json!({
                "state": state, "skip": skip,
                "rolls": rolls(&p, 5).iter().map(|r| json!({ "color": letter(r.colour), "poolSize": r.pool, "listed": r.listed, "ev": r.ev, "chanceEach": r.each, "top": r.top.iter().map(gem).collect::<Vec<_>>() })).collect::<Vec<_>>(),
                "thin": Colour::ALL.map(|c| p.thin_in(c)),
                "picks": picks.iter().map(|k| json!({ "baseName": k.base, "color": letter(k.colour), "baseChaos": k.base_chaos, "variants": k.versions.iter().map(gem).collect::<Vec<_>>(), "best": k.best, "average": k.average })).collect::<Vec<_>>(),
                "choose": by(Mode::Choose), "random": by(Mode::Random),
            });
            for (k, v) in made.as_object().unwrap() { assert!(same(&got[k], v), "{state} skip {skip}: {k}\n got {}\nwant {v}", got[k]) }
        }
        for (n, skip) in [false, true].into_iter().enumerate() {
            let got = json!(states(&items, skip).map(|s| json!({ "state": s.state, "ev": { "r": s.ev[0], "g": s.ev[1], "b": s.ev[2] } })));
            assert!(same(&got, &want["states"][n]), "states, skip {skip}: {got}\nwant {}", want["states"][n]);
        }
    }
}

#[test]
fn a_run() {
    let mut run = Run { eternal: false, entry: 0., gem: 2., minutes: 6. };
    assert_eq!((run.profit(50.), run.an_hour(50.)), (48., Some(480.)));
    run = Run { eternal: true, entry: 30., gem: 2., minutes: 0. };
    assert_eq!((run.profit(50.), run.an_hour(50.)), (66., None));
    assert_eq!((state_text("1"), state_text("1/20")), ("1 / 0%".into(), "1 / 20%".into()));
}
