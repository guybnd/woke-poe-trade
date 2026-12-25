//! The Prices tab against today's window (goldens/market/prices.golden.ts), both games.
mod common;
use common::*;
use serde_json::{Value, json};
use woke_feature::{Features, Played};
use woke_market::browse::{self, Main, Only, Range};
use woke_market::feature::{Do, Market};

fn case(n: usize, c: &Value, poe2: bool) {
    let what = |part: &str| format!("case {n} {part}");
    let series = c["series"].clone();
    let app = Fake::new(c["tool"].clone(), json!({ "priceUnit": { "poe1": c["unit"], "poe2": c["unit"] } }), move |_, op, _| { assert_eq!(op, "market-series"); Ok(series.to_string()) });
    let all = Features::new(app.clone(), Played::new(game(poe2), "L"));
    let h = all.add(Market::default);
    all.settings(&on(MARKET));
    let book = book(c["text"].as_str().unwrap(), "L", poe2, c["at"].as_f64().unwrap());
    all.prices(book.clone());
    h.act(Do::Look(true));
    let s = until(&what("shelf"), || h.state().filter(|s| s.shelf.as_ref().is_some_and(|s| !s.reading)));
    let shelf = s.shelf.as_ref().unwrap();
    // Today's names some items in a category's sample twice; the art is the same.
    same(&what("groups"), shelf.groups.iter().map(|g| json!([g.label, g.all.iter().map(|c| json!([c.kind, c.label, c.count])).collect::<Vec<_>>()])).collect(),
        &c["groups"].as_array().unwrap().iter().map(|g| json!([g[0], g[1].as_array().unwrap().iter().map(|c| json!([c[0], c[1], c[2]])).collect::<Vec<_>>()])).collect());
    for (g, w) in shelf.groups.iter().zip(c["groups"].as_array().unwrap()) {
        for (c, w) in g.all.iter().zip(w[1].as_array().unwrap()) { let w: Vec<&str> = w[3].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect(); assert!(c.art.iter().map(|a| &**a).collect::<Vec<_>>().ends_with(&w), "{} {:?} {w:?}", what("art"), c.art) }
    }
    assert_eq!(c["kind"], *shelf.kind, "{}", what("kind"));
    assert_eq!(c["range"], s.picks.range.id());
    let unit = |m: Main| match m { Main::Small => "chaos", Main::Divine => "div", Main::Bulk => "auto" };
    same(&what("rows"), shelf.rows.iter().map(|r| {
        let units = r.chaos.filter(|_| !r.est).map(|c| { let (main, sub) = browse::units(&r.name, c, &s.rates); json!([unit(main), sub.map(unit)]) });
        json!([r.name, r.variant, r.chaos, r.est, r.line, r.times, r.change, browse::note(r, s.picks.range), browse::two_lines(&shelf.kind, &r.variant, poe2), units])
    }).collect(), &c["rows"]);
    same(&what("unpriced"), json!({ "est": shelf.rows.iter().filter(|r| r.est).count(), "none": shelf.rows.iter().filter(|r| r.chaos.is_none()).count() }), &c["unpriced"]);
    let typed = c["query"].as_str().unwrap();
    let found = browse::filter(&shelf.rows, &shelf.kind, Only { typed, sure: s.picks.sure, corrupted: s.picks.gems }, poe2);
    same(&what("found"), found.iter().map(|i| json!([shelf.rows[*i].name, shelf.rows[*i].variant])).collect(), &c["found"]);
    same(&what("also"), json!(browse::also_in(&shelf.groups, &book.list(), &shelf.extras, typed, &shelf.kind)), &c["also"]);
    let _ = Range::ALL;
    end(&all, &app);
}
#[test]
fn poe1() { for (n, c) in lines("prices-poe1").iter().enumerate() { case(n, c, false) } }
#[test]
fn poe2() { for (n, c) in lines("prices-poe2").iter().enumerate() { case(n, c, true) } }
