//! Stacked decks: every number and sentence against today's window
//! (goldens/market/decks.golden.ts), and what happens to a session with no
//! window open. PoE 1's tool: in PoE 2 it does nothing.
mod common;
use common::*;
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;
use woke_base::time::now_ms;
use woke_feature::{Features, Handle, Played, Sound, log::Opened};
use woke_market::deck_tool::{Decks, Do, Files, KIND, Place, Shown, View};
use woke_market::decks::{self, Filter, Prices, Record, Summary, signed};
use woke_net::prices::units::Rates;

const AT: f64 = 1_796_000_000_000.;

fn summed(s: &Summary, rates: &Rates, live: &Rates, f: Filter) -> Value {
    let t = &s.totals;
    let row = |r: &decks::Row| { let hint = s.hints.get(&r.name); json!([r.name, r.qty, r.each, r.total, r.mine, r.out, hint.map(|h| &h.0), hint.is_some_and(|h| h.1)]) };
    let (money, gain) = (|c: f64| rates.price(c), |c: f64| signed(c, |c| rates.price(c)));
    json!({
        "decks": t.decks, "spent": t.spent, "got": t.got, "result": t.result, "withoutTop": t.without_top, "top": t.top.as_ref().map(|t| &t.name), "unpriced": t.unpriced,
        "texts": [t.spent.map(money), money(t.got), t.result.map(gain), t.without_top.map(gain), money(t.cheap_chaos)],
        "rows": t.rows.iter().map(row).collect::<Vec<_>>(), "cheap": t.cheap.iter().map(row).collect::<Vec<_>>(), "chart": s.chart, "unlisted": s.unlisted, "held": s.held,
        "fold": (!t.cheap.is_empty()).then(|| f.line(t, live)), "foldTitle": f.title(),
        "luck": s.luck.map(|l| { let (rank, lucky) = l.rank().unwrap(); json!([l.expected, l.got, l.below, l.scale, l.own_decks, rank, lucky, l.text(), l.how()]) }),
    })
}
fn parts(what: &str, got: Value, want: &Value) {
    let (Some(g), Some(w)) = (got.as_object(), want.as_object()) else { return same(what, got, want) };
    assert_eq!(g.keys().collect::<Vec<_>>(), w.keys().collect::<Vec<_>>());
    for (k, v) in g { same(&format!("{what} {k}"), v.clone(), &w[k]) }
}

#[test]
fn as_today() {
    for (n, c) in lines("decks-poe1").iter().enumerate() {
        let mut tool = c["tool"].clone();
        tool["seenUntil"] = json!(now_ms());
        if tool["session"].is_object() { tool["session"]["lastAt"] = json!(now_ms()) }
        let records = c["records"].clone();
        let app = Fake::new(tool, json!({ "priceUnit": { "poe1": c["unit"] } }), move |_, op, _| { assert_eq!(op, "deck-sessions-list"); Ok(records.to_string()) });
        let all = Features::new(app.clone(), Played::new(game(false), "L"));
        let h = all.add(Decks::default);
        all.settings(&on(KIND));
        let book = c["text"].as_str().map(|t| book(t, "L", false, AT));
        if let Some(b) = &book { all.prices(b.clone()) }
        h.act(Do::Look(true));
        let is = |part: &str, got: Value, want: &Value| parts(&format!("case {n} {part}"), got, want);
        let seen = |f: &dyn Fn(&Shown) -> bool| until("shown", || h.state().filter(|s| s.files == Files::Read && f(s)));
        let s = seen(&|s| book.is_none() || s.at.is_some());
        is("now", s.now.as_ref().map(|w| summed(w.summary.as_ref().unwrap(), &w.rates, &s.rates, s.filter)).into(), &c["now"]);
        h.act(Do::Past(true));
        let s = seen(&|s| s.past.is_some());
        let past = |p: &decks::Past| json!({ "rows": p.rows.iter().map(|r| json!([r.id, r.decks, r.best, r.text, (r.bar > 0.).then(|| format!("{}%", r.bar))])).collect::<Vec<_>>(), "decks": p.decks, "result": p.text });
        is("past", past(s.past.as_ref().unwrap()), &c["past"]["chaos"]);
        is("own", s.own.map(|o| json!([o.decks, o.each, o.trimmed, s.rates.price(o.each), o.how()])).into(), &c["own"]);
        let l: Vec<Record> = decks::records(&c["records"].to_string()).unwrap();
        let prices = book.as_ref().map(Prices::new).unwrap_or_default();
        is("past in divines", past(&decks::past(l.iter(), &prices, s.filter, &s.rates, true)), &c["past"]["div"]);
        for (r, want) in l.iter().zip(c["past"]["open"].as_array().unwrap()) {
            h.act(Do::Open(Place::Window, Some(r.id.as_str().into())));
            let s = seen(&|s| s.open.as_ref().is_some_and(|o| *o.id == *r.id));
            let o = s.open.as_ref().unwrap();
            is(&r.id, summed(&o.summary, &o.rates, &s.rates, s.filter), want);
        }
        end(&all, &app);
    }
}

const MIN: i64 = 60_000;
fn line(at: i64, name: &str) -> (String, Option<i64>) { (format!("{at} 1186a8a3 [INFO Client 4567] : Card drawn from the deck: <divination>{{{name}}}"), Some(at / 1000 * 1000)) }
/// Writes to the log now.
fn draw(all: &Features, l: &[(String, Option<i64>)]) { all.log_lines("log", &l.iter().map(|l| l.0.clone()).collect::<Vec<_>>(), |t| l.iter().find(|l| l.0 == t).and_then(|l| l.1), 0) }
fn open(all: &Features, id: u64) { all.log_opened(Opened { path: "log".into(), poe2: false, id, at: 1 }) }
fn tool(more: Value) -> Value { let mut t = json!({ "wmType": KIND, "session": null, "seenUntil": now_ms() - 600 * MIN, "seenLines": [], "ended": [], "hitDiv": 1, "hitPopup": true, "hitSound": true }); for (k, v) in more.as_object().unwrap() { t[k] = v.clone() } t }
fn priced() -> Arc<woke_net::prices::book::PriceBook> { book(&json!({ "live": true, "overviews": [{ "type": "Currency", "lines": [{ "name": "Divine Orb", "chaos": 100, "graph": [1, 2, 3, 4, 5, 6, 7] }, { "name": "Stacked Deck", "chaos": 3 }] }, { "type": "DivinationCard", "lines": [{ "name": "The Doctor", "chaos": 900 }, { "name": "The Nurse", "chaos": 300 }, { "name": "Rain of Chaos", "chaos": 0.5 }] }] }).to_string(), "L", false, AT) }
fn made(tool: Value, league: &str, files: impl Fn(&str, &Value) -> woke_feature::Asked + Send + Sync + 'static) -> (Arc<Fake>, Features, Handle<Decks>) {
    let app = Fake::new(tool, json!({}), move |g, op, a| { assert_eq!(g, Some(game(false))); files(op, a) });
    let all = Features::new(app.clone(), Played::new(game(false), league));
    let h = all.add(Decks::default);
    (app, all, h)
}
fn fine(op: &str, _: &Value) -> woke_feature::Asked { Ok(if op == "deck-sessions-list" { "[]" } else { "true" }.into()) }
fn saved(app: &Fake) -> Vec<Value> { app.asked.lock().unwrap().iter().filter(|a| a.1 == "deck-sessions-save").map(|a| a.2["session"].clone()).collect() }
fn at(h: &Handle<Decks>, what: &str, f: impl Fn(&Shown) -> bool) -> Arc<Shown> { until(what, || h.state().filter(|s| f(s))) }

#[test]
fn what_is_read() {
    let l = "2026/11/08 18:04:11 1 a [INFO Client 1] ";
    for (t, want) in [(": Card drawn from the deck: <divination>{The Wolven King's Bite}", Some("The Wolven King's Bite")), (": Card drawn from the deck: The Doctor \r", Some("The Doctor")), (": You have entered Strand.", None), ("@From Someone: Card drawn from the deck: <divination>{The Doctor}", None), (": Card drawn from the deck: <divination>{}", None)] { assert_eq!(decks::card(&format!("{l}{t}")), want, "{t}") }
    // One that another version wrote oddly costs only itself; what it doesn't know stays.
    let l = decks::records(r#"[{"id":"a"},{"id":"b","league":"L","startedAt":1.5,"endedAt":2,"decks":1,"cards":[{"name":"A","qty":1,"chaos":null}],"draws":["A"],"edits":null,"later":7}]"#).unwrap();
    assert_eq!(l.len(), 1);
    assert_eq!(json!(l[0])["later"], 7);
}
#[test]
fn counted_once_with_no_window() {
    let t = now_ms();
    let (app, all, h) = made(tool(json!({})), "L", fine);
    // Two sessions while the app was closed, a quarter of an hour apart, and one too long ago.
    *app.old.lock().unwrap() = vec![line(t - 13 * 60 * MIN, "The Doctor"), line(t - 60 * MIN, "The Doctor"), line(t - 59 * MIN, "Rain of Chaos"), line(t - 5 * MIN, "Rain of Chaos"), line(t - 5 * MIN + 1, "The Nurse")];
    all.settings(&on(KIND));
    all.prices(priced());
    open(&all, 1);
    let s = at(&h, "read back", |s| s.saved == 1);
    assert_eq!((s.now.as_ref().unwrap().decks, s.now.as_ref().unwrap().glow, &s.hit), (2, false, &None));
    let r = until("saved", || saved(&app).pop());
    assert_eq!((&r["decks"], &r["league"], &r["deckChaos"], &r["divine"], &r["draws"]), (&json!(2), &json!("L"), &json!(3.), &json!(100.), &json!(["The Doctor", "Rain of Chaos"])));
    assert_eq!(r["cards"], json!([{ "name": "The Doctor", "qty": 1, "chaos": 900. }, { "name": "Rain of Chaos", "qty": 1, "chaos": 0.5 }]));
    let new = line(t, "Rain of Chaos");
    draw(&all, std::slice::from_ref(&new));
    let s = at(&h, "a third", |s| s.now.as_ref().is_some_and(|n| n.decks == 3));
    assert!(s.now.as_ref().unwrap().glow && s.now.as_ref().unwrap().summary.is_none());
    // Not at every card, but as the app ends.
    assert_eq!(app.tool()["session"], Value::Null);
    end(&all, &app);
    assert_eq!(app.tool()["session"]["draws"], json!(["Rain of Chaos", "The Nurse", "Rain of Chaos"]));
    assert_eq!(app.tool()["ended"], json!([]));
    assert!(app.sounds.lock().unwrap().is_empty(), "old cards are no news");

    // The next start reads the same lines again, and one written meanwhile in the same second.
    let (next, all, h) = made(app.tool(), "L", fine);
    let mut old = app.old.lock().unwrap().clone();
    old.extend([new, (line(t, "The Nurse").0, Some(t / 1000 * 1000))]);
    *next.old.lock().unwrap() = old;
    all.settings(&on(KIND));
    open(&all, 1);
    let s = at(&h, "one more", |s| s.now.as_ref().is_some_and(|n| n.decks == 4));
    h.act(Do::Card(true));
    assert_eq!(at(&h, "its card", |s| s.now.as_ref().unwrap().summary.is_some()).now.as_ref().unwrap().summary.as_ref().unwrap().totals.decks, 4);
    assert_eq!(s.saved, 0);
    open(&all, 1);
    std::thread::sleep(Duration::from_millis(30));
    assert_eq!(h.state().unwrap().now.as_ref().unwrap().decks, 4);
    // Written a moment after the last card.
    until("kept", || (next.tool()["session"]["draws"].as_array()?.len() == 4).then_some(()));
    end(&all, &next);
}
/// The log is read back from the last card's second on: those of the second before aren't new.
#[test]
fn cards_a_second_apart_are_counted_once() {
    let t = now_ms() / 1000 * 1000;
    for ago in [MIN, 60 * MIN] {
        let drawn = vec![line(t - ago - 1000, "The Doctor"), line(t - ago - 1000 + 1, "The Nurse"), line(t - ago, "Rain of Chaos")];
        let (mut tool, mut starts) = (tool(json!({})), vec![]);
        for _ in 0..3 {
            let (app, all, h) = made(tool, "L", fine);
            *app.old.lock().unwrap() = drawn.clone();
            all.settings(&on(KIND));
            all.prices(priced());
            open(&all, 1);
            at(&h, "read back", |_| true);
            std::thread::sleep(Duration::from_millis(60));
            starts.push((h.state().unwrap().now.as_ref().map_or(0, |n| n.decks), saved(&app).len()));
            end(&all, &app);
            tool = app.tool();
        }
        assert_eq!(starts, if ago == MIN { [(3, 0); 3] } else { [(0, 1), (0, 0), (0, 0)] });
    }
}
#[test]
fn an_old_one_waits_for_the_log_and_for_prices() {
    let t = now_ms();
    let session = json!({ "id": "s", "league": "", "startedAt": t - 30 * MIN, "lastAt": t - 20 * MIN, "draws": ["The Doctor"], "deckChaos": null, "divine": null, "edits": { "The Doctor": { "each": 5 } } });
    let (app, all, h) = made(tool(json!({ "session": session, "seenUntil": t - 20 * MIN })), "L", fine);
    // Drawn while the app was closed: still the same session until 9 minutes ago.
    *app.old.lock().unwrap() = vec![line(t - 9 * MIN, "Rain of Chaos")];
    all.settings(&on(KIND));
    std::thread::sleep(Duration::from_millis(30));
    assert_eq!(h.state().unwrap().now.as_ref().unwrap().decks, 1);
    open(&all, 1);
    // 11 minutes after its last: the quarter of an hour isn't over.
    at(&h, "goes on", |s| s.now.as_ref().is_some_and(|n| n.decks == 2));
    h.act(Do::New);
    at(&h, "ended", |s| s.now.is_none());
    assert_eq!((saved(&app).len(), app.tool()["ended"].as_array().unwrap().len()), (0, 1));
    all.prices(priced());
    let r = until("saved", || saved(&app).pop());
    assert_eq!((&r["league"], &r["deckChaos"], &r["edits"], &r["endedAt"]), (&json!("L"), &json!(3.), &json!({ "The Doctor": { "each": 5. } }), &json!((t - 9 * MIN) / 1000 * 1000)));
    end(&all, &app);
}
#[test]
fn a_file_that_fails_is_kept_and_told_once() {
    let t = now_ms();
    let session = json!({ "id": "s", "league": "L", "startedAt": t - 30 * MIN, "lastAt": t - 20 * MIN, "draws": ["The Doctor"], "deckChaos": 2, "divine": 90 });
    let (app, all, h) = made(tool(json!({ "session": session })), "L", |op, _| if op == "deck-sessions-save" { Err("disk full".into()) } else { fine(op, &Value::Null) });
    all.settings(&on(KIND));
    all.prices(priced());
    open(&all, 1);
    let s = at(&h, "told", |s| s.note.is_some());
    assert_eq!((s.note.as_ref().unwrap().1.as_str(), s.saved), ("Couldn't save the deck session: disk full", 1));
    end(&all, &app);
    assert_eq!(app.tool()["ended"][0]["id"], "s");
}
#[test]
fn a_big_card() {
    let (app, all, h) = made(tool(json!({ "hitDiv": 2 })), "L", fine);
    all.settings(&on(KIND));
    open(&all, 1);
    // Before there are prices: it waits for them.
    let t = now_ms();
    draw(&all, &[line(t, "The Nurse"), line(t, "The Doctor"), line(t, "Rain of Chaos")]);
    at(&h, "drawn", |s| s.now.as_ref().is_some_and(|n| n.decks == 3));
    assert!(h.state().unwrap().hit.is_none());
    all.prices(priced());
    let hit = at(&h, "a hit", |s| s.hit.is_some()).hit.clone().unwrap();
    assert_eq!((&*hit.name, hit.deck, &*hit.price, &*hit.result, hit.sample), ("The Doctor", 2, "9 div", "+12 div", false));
    assert_eq!(*app.sounds.lock().unwrap(), [Sound::BigCard]);
    draw(&all, &[line(t, "The Nurse 2"), line(t + 1, "The Nurse")]);
    let next = at(&h, "another", |s| s.hit.as_ref().is_some_and(|x| x.n != hit.n)).hit.clone().unwrap();
    assert_eq!((&*next.name, next.deck), ("The Nurse", 5));
    // The sample to place it by, and with the popup off only the sound.
    h.act(Do::Place(true));
    at(&h, "sample", |s| s.hit.as_ref().is_some_and(|h| h.sample && h.name == "The Doctor"));
    // It stays when the window shuts, and goes with the overlay.
    h.act(Do::Look(true));
    h.act(Do::Look(false));
    h.act(Do::Cheap(true));
    at(&h, "still there", |s| s.cheap && s.hit.as_ref().is_some_and(|h| h.sample));
    woke_feature::App::change(&*app, &mut |v| v["widgets"][0]["hitPopup"] = false.into());
    all.settings(&on(KIND));
    draw(&all, &[line(t + 2, "The Doctor")]);
    at(&h, "no popup", |s| s.hit.is_none());
    until("heard", || (app.sounds.lock().unwrap().len() == 3).then_some(()));
    let shown = app.shown.lock().unwrap().clone();
    assert_eq!(shown[0], json!({ "kind": "deck-hit", "hit": { "name": "The Doctor", "deck": 2, "chaosText": "9 div", "resultText": "+12 div", "sample": false } }));
    assert_eq!((shown.len(), &shown[1]["hit"]["name"], &shown[2]["hit"]["sample"], &shown[3]["hit"]), (4, &json!("The Nurse"), &json!(true), &Value::Null));
    end(&all, &app);
}
#[test]
fn changed_removed_and_back() {
    let (app, all, h) = made(tool(json!({})), "L", |op, a| Ok(if op == "deck-sessions-list" { json!([{ "id": "old", "league": "L", "startedAt": 1, "endedAt": 2, "decks": 2, "deckChaos": 3, "divine": 100, "cards": [{ "name": "The Doctor", "qty": 2, "chaos": 800 }], "draws": ["The Doctor", "The Doctor"], "later": 1 }]).to_string() } else { a.to_string() }));
    all.settings(&on(KIND));
    all.prices(priced());
    open(&all, 1);
    draw(&all, &[line(now_ms(), "The Doctor"), line(now_ms(), "The Nurse")]);
    h.act(Do::Look(true));
    let id = at(&h, "the list", |s| s.saved == 1 && s.now.is_some()).now.as_ref().unwrap().id.clone();
    let got = |s: &Shown| s.now.as_ref().and_then(|n| n.summary.as_ref()).map(|s| s.totals.got);
    h.act(Do::Price(id.clone(), "The Doctor".into(), Some(10.)));
    at(&h, "my price", |s| got(s) == Some(310.));
    h.act(Do::Out(id.clone(), "The Nurse".into(), true));
    at(&h, "left out", |s| got(s) == Some(10.));
    h.act(Do::Out(id.clone(), "The Nurse".into(), false));
    h.act(Do::Price(id, "The Doctor".into(), None));
    at(&h, "as it was", |s| got(s) == Some(1200.));
    h.act(Do::Past(true));
    h.act(Do::Open(Place::Window, Some("old".into())));
    h.act(Do::Price("old".into(), "The Doctor".into(), Some(1.)));
    at(&h, "a saved one", |s| s.open.as_ref().is_some_and(|o| o.summary.totals.got == 2.));
    // The files are written after it shows.
    let first = until("saved", || saved(&app).first().cloned());
    assert_eq!((&first["edits"], &first["later"]), (&json!({ "The Doctor": { "each": 1. } }), &json!(1)));
    h.act(Do::Remove("old".into()));
    at(&h, "removed", |s| s.saved == 0 && s.open.is_none() && s.past.is_some());
    h.act(Do::Back("old".into()));
    at(&h, "back", |s| s.saved == 1);
    until("written back", || app.ops().ends_with(&["deck-sessions-delete".into(), "deck-sessions-save".into()]).then_some(()));
    h.act(Do::Count(false));
    at(&h, "not counted", |s| !s.filter.count);
    assert_eq!(app.tool()["countCheap"], false);
    end(&all, &app);
}
/// Sessions' tab lists by its own range and unit, and opens one of its own, whatever the window shows.
#[test]
fn listed_in_sessions() {
    let t = now_ms();
    let one = |id: &str, league: &str, days: i64| json!({ "id": id, "league": league, "startedAt": t - days * 1440 * MIN - 1, "endedAt": t - days * 1440 * MIN, "decks": 1, "deckChaos": 100, "divine": 200, "cards": [{ "name": "The Doctor", "qty": 1, "chaos": 900 }], "draws": ["The Doctor"] });
    let all_of = json!([one("new", "L", 1), one("older", "L", 9), one("other", "M", 2)]).to_string();
    let (app, all, h) = made(tool(json!({})), "L", move |op, a| Ok(if op == "deck-sessions-list" { all_of.clone() } else { a.to_string() }));
    all.settings(&on(KIND));
    all.prices(priced());
    let ids = |s: &Shown| s.tab.past.as_ref().map(|p| p.rows.iter().map(|r| r.id.to_string()).collect::<Vec<_>>()).unwrap_or_default();
    let view = |league: Option<&str>, days, div| Do::Tab(Some(View { league: league.map(Into::into), days, div }));
    h.act(view(Some("L"), Some(7), true));
    let s = at(&h, "this week", |s| ids(s) == ["new"]);
    assert_eq!((s.tab.past.as_ref().unwrap().text.as_str(), &s.past, s.own.is_some()), ("+4 div", &None, true));
    h.act(view(Some("L"), None, false));
    let s = at(&h, "the league", |s| ids(s) == ["new", "older"]);
    assert_eq!(s.tab.past.as_ref().unwrap().result, Some(1600.));
    h.act(view(None, None, false));
    at(&h, "all", |s| ids(s) == ["new", "other", "older"]);
    // One is open there, and the window has its list.
    h.act(Do::Open(Place::Sessions, Some("other".into())));
    h.act(Do::Look(true));
    h.act(Do::Past(true));
    at(&h, "each its own", |s| s.tab.open.as_ref().is_some_and(|o| &*o.id == "other") && s.tab.past.is_none() && s.open.is_none() && s.past.as_ref().is_some_and(|p| p.rows.len() == 3));
    h.act(Do::Remove("other".into()));
    at(&h, "removed in both", |s| s.tab.open.is_none() && ids(s) == ["new", "older"] && s.past.as_ref().is_some_and(|p| p.rows.len() == 2));
    h.act(Do::Tab(None));
    at(&h, "nothing out of sight", |s| s.view.is_none() && s.tab == Default::default() && s.past.is_some());
    end(&all, &app);
}
#[test]
fn nothing_in_poe2() {
    let t = now_ms();
    let session = json!({ "id": "s", "league": "L", "startedAt": t - 30 * MIN, "lastAt": t - 20 * MIN, "draws": ["The Doctor"], "deckChaos": 2, "divine": 90 });
    let (app, all, h) = made(tool(json!({ "session": session })), "L", fine);
    all.played(Played::new(game(true), "Two"));
    all.settings(&on(KIND));
    h.act(Do::Look(true));
    all.log_opened(Opened { path: "log2".into(), poe2: true, id: 5, at: 1 });
    all.log_lines("log2", &[line(t, "The Doctor").0], |_| Some(t), 0);
    std::thread::sleep(Duration::from_millis(40));
    let s = h.state().unwrap();
    assert!(s.poe2 && s.now.is_none() && s.hit.is_none());
    assert_eq!((app.ops().len(), &app.tool()["session"]["id"]), (0, &json!("s")));
    // Back in PoE 1 it ends as it should, into PoE 1's files.
    all.played(Played::new(game(false), "L"));
    all.prices(priced());
    open(&all, 1);
    at(&h, "saved", |s| s.now.is_none() && s.saved == 1);
    end(&all, &app);
}
