mod common;
use common::*;
use serde::Deserialize;
use woke_loot::{Str, doc, js, own_base, tuning::*};

#[derive(Deserialize)]
struct In {
    game: Game,
    tuning: TuningId,
    head: Option<String>,
    cap: Option<usize>,
    from: f64,
}

#[test]
fn skeletons() {
    let (t1, t2) = (tables(Game::Poe1), tables(Game::Poe2));
    check("base", texts("base").into_iter().map(|c| {
        let i: In = serde_json::from_value(c.input).unwrap();
        let t = if i.game == Game::Poe1 { &t1 } else { &t2 };
        let text = own_base::text(&t.ctx(i.tuning), i.head.as_deref(), i.cap, i.from);
        // Read and written back untouched, it's the same bytes.
        assert_eq!(doc::serialize(&doc::parse(&text), &[]), text);
        (c.id, text, c.text)
    }));
}

#[test]
fn changed_rules() {
    let (t1, t2) = (tables(Game::Poe1), tables(Game::Poe2));
    check("dirty", texts("dirty").into_iter().map(|c| {
        let t = if c.id.ends_with('1') { &t1 } else { &t2 };
        let cx = t.ctx(TuningId::Std);
        let got = if c.id.starts_with("special") {
            own_base::unique_specials(&cx).iter().map(|b| b.raw.iter().map(|l| l.to_string()).collect::<Vec<_>>().join("\n")).collect::<Vec<_>>().join("\n")
        } else {
            let mut d = doc::parse(&own_base::text(&cx, Some("2-SEMI-STRICT"), None, 1.0));
            d.blocks_mut().for_each(|b| b.dirty = true);
            doc::serialize(&d, &[])
        };
        (c.id, got, c.text)
    }));
}

#[derive(Deserialize)]
struct Js {
    sorted: Vec<Str>,
    nums: Vec<(f64, f64, f64, f64, f64, f64, f64, String)>,
    pow2: Vec<f64>,
    pow125: Vec<f64>,
}

#[test]
fn numbers_and_sorting() {
    let g: Js = golden("js");
    let mut mine = g.sorted.clone();
    mine.sort();
    js::sort_locale(&mut mine);
    for (a, b) in mine.iter().zip(&g.sorted) {
        assert_eq!(a, b);
    }
    for (n, round, f1, f2, p2, p3, log, text) in g.nums {
        assert_eq!((js::round(n), js::fixed(n, 1), js::fixed(n, 2), js::precision(n, 2), js::precision(n, 3)), (round, f1, f2, p2, p3), "{n}");
        assert_eq!(js::log2(n + 1.0).to_bits(), log.to_bits(), "log2 {n}");
        assert_eq!(js::num(n * 1.1), text);
    }
    for (i, want) in g.pow2.iter().enumerate() {
        assert_eq!(js::pow(2.0, (i as f64 - 300.0) / 10.0).to_bits(), want.to_bits(), "2^({i}-300)/10");
    }
    for (i, want) in g.pow125.iter().enumerate() {
        assert_eq!(js::round(js::pow(1.25, i as f64 - 4.0) * 20.0) / 20.0, *want, "1.25^{i}");
    }
}
