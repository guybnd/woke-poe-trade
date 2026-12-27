mod common;
use common::*;
use woke_loot::{doc, own_base, tuning::*};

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
