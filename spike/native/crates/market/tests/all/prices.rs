//! The Prices tab against today's window (goldens/market/prices.golden.ts), both games.
use crate::common;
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
    // Where a price has less behind it than was asked for, this app says how many days there are, and which:
    // today's says "7 days" and "about N of every 7" (Guy, 25 December).
    let mut want = c["rows"].clone();
    // That moves some rows when they are sorted by it.
    let mut rows: Vec<_> = shelf.rows.iter().collect();
    if s.picks.sort == browse::Sort::Change {
        let key = |w: &Value| (w[0].as_str().unwrap().to_string(), w[1].as_str().unwrap().to_string());
        want.as_array_mut().unwrap().sort_by_key(key);
        rows.sort_by_key(|r| (r.name.to_string(), r.variant.to_string()));
    }
    for (w, r) in want.as_array_mut().unwrap().iter_mut().zip(&rows) {
        if r.short.is_some() || r.week.covers() < 6 && s.picks.range == Range::D7 { w[6] = json!(r.change) }
        let (note, theirs) = (browse::note(r, s.picks.range), w[7].as_str().unwrap().to_string());
        // Today's draws nothing of a line that is shorter than the range.
        if r.short.is_some() && w[4] == json!([]) { (w[4], w[5]) = (json!(r.line), json!(r.times)) }
        // A price that held all week in PoE 2 moved 0%: these are the app's own days, not poe.ninja's "not enough data".
        let held = poe2 && r.week.change == Some(0.);
        if held && w[6].is_null() { w[6] = json!(r.change) }
        let first = |t: &str| t.split([' ', '\n']).take(3).collect::<Vec<_>>().join(" ");
        assert_eq!(first(&note), first(&theirs), "{} {}", what("note"), r.name);
        if note.contains("Priced every day") { assert!(theirs.contains("Priced every day")) }
        if !held && r.short.is_none() && r.week.covers() == 6 && r.week.days.len() == 7 { assert_eq!(note, theirs, "{} {}", what("note"), r.name) }
        w[7] = json!(note);
    }
    same(&what("rows"), rows.iter().map(|r| {
        let units = r.chaos.filter(|_| !r.est).map(|c| { let (main, sub) = browse::units(&r.name, c, &s.rates); json!([unit(main), sub.map(unit)]) });
        json!([r.name, r.variant, r.chaos, r.est, r.line, r.times, r.change, browse::note(r, s.picks.range), browse::two_lines(&shelf.kind, &r.variant, poe2), units])
    }).collect(), &want);
    same(&what("unpriced"), json!({ "est": shelf.rows.iter().filter(|r| r.est).count(), "none": shelf.rows.iter().filter(|r| r.chaos.is_none()).count() }), &c["unpriced"]);
    let typed = c["query"].as_str().unwrap();
    let found = browse::filter(&shelf.rows, &shelf.kind, Only { typed, sure: s.picks.sure, corrupted: s.picks.gems }, poe2);
    let (mut got, mut names): (Vec<Value>, Vec<Value>) = (found.iter().map(|i| json!([shelf.rows[*i].name, shelf.rows[*i].variant])).collect(), c["found"].as_array().unwrap().clone());
    if s.picks.sort == browse::Sort::Change { got.sort_by_key(Value::to_string); names.sort_by_key(Value::to_string) }
    same(&what("found"), got.into(), &names.into());
    same(&what("also"), json!(browse::also_in(&shelf.groups, &book.list(), &shelf.extras, typed, &shelf.kind)), &c["also"]);
    let _ = Range::ALL;
    end(&all, &app);
}
#[test]
fn poe1() { for (n, c) in lines("prices-poe1").iter().enumerate() { case(n, c, false) } }
#[test]
fn poe2() { for (n, c) in lines("prices-poe2").iter().enumerate() { case(n, c, true) } }
