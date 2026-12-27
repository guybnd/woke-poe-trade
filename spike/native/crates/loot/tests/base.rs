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

