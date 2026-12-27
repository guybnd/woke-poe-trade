//! What the card says of every Loot row, against today's own answers (goldens/loot/answers.golden.ts).
#[path = "../../loot/tests/common/mod.rs"]
mod common;
use common::*;
use serde::Deserialize;
use serde_json::Value;
use woke_filter_ui::answer::{Drag, answer};
use woke_filter_ui::price::{PriceUnit, Rates};
use woke_loot::currency::{Currency, Eff};
use woke_loot::economy::{Drops, Index, Lookup, Market2, NoPrices};
use woke_loot::rows::{Extra, gem_lines};
use woke_loot::tuning::{Game, TuningId};
use woke_loot::{doc, loot, own_base};

const HEADS: [&str; 7] = ["0-SOFT", "1-REGULAR", "2-SEMI-STRICT", "3-STRICT", "4-VERY-STRICT", "5-UBER-STRICT", "6-UBER-PLUS-STRICT"];
#[derive(Deserialize)]
struct Case {
    tuning: TuningId,
    raw: Value,
    level: usize,
    set: String,
    start: Option<usize>,
    rows: Vec<(String, f64, String, String, String)>,
}

fn run(game: Game, name: &str) {
    let t = tables(game);
    let poe2 = game == Game::Poe2;
    let rates = Rates { poe2, divine: Some(200.), exalt: poe2.then_some(0.5), pick: PriceUnit::Chaos };
    let (live, none) = (prices::live(), prices::none());
    let (mut n, mut bad) = (0, vec![]);
    for (k, c) in golden::<Vec<Case>>(&format!("answers-{name}")).into_iter().enumerate() {
        let cx = t.ctx(c.tuning);
        let cur = Currency::read(&c.raw, game);
        let on = c.set != "none";
        let set = if on { &live } else { &none };
        let index = Index::new(&set.items);
        let one = Drops::new(&index, &t, &cur.not_avg, &cur.boss_in);
        let two = Market2 { prices: &set.two, t: &t, not_avg: &cur.not_avg, boss_in: &cur.boss_in, loot: true };
        let look: &dyn Lookup = if !on { &NoPrices } else if poe2 { &two } else { &one };
        let gems = gem_lines(if poe2 { &[] } else { &set.items });
        let clusters = if poe2 { &none.clusters } else { &set.clusters };
        let mut d = doc::parse(&own_base::text(&cx, Some(HEADS[c.level]), None, 1.0));
        let rows = loot::apply(&cx, &mut d, &cur, &cur.items, c.start, &loot::Prices { look, extra: Extra { gems: &gems, clusters } }, &mut |r, _| r);
        let eff = Eff::new(cx, &cur, &cur.items, c.level, c.start);
        for (who, pile, verdict, why, decides) in &c.rows {
            let Some(r) = rows.iter().find(|r| *r.name == **who) else { bad.push(format!("{k}: no row {who}")); continue };
            let a = answer(&eff, &rates, r, *pile, Drag::default());
            n += 1;
            if (&a.verdict, &a.why, &a.decides) != (verdict, why, decides) { bad.push(format!("{k}: {who} x{pile}\n  got  {} | {} | {}\n  want {verdict} | {why} | {decides}", a.verdict, a.why, a.decides)) }
        }
    }
    assert!(bad.is_empty(), "{name}: {} of {n} differ\n{}", bad.len(), bad.iter().step_by((bad.len() / 25).max(1)).cloned().collect::<Vec<_>>().join("\n"));
    assert!(n > 5000, "only {n}");
}
#[test]
fn poe1() { run(Game::Poe1, "poe1") }
#[test]
fn poe2() { run(Game::Poe2, "poe2") }
