//! Every number and word of Market against today's window (goldens/market),
//! asked of the feature as its window will: both games.
use crate::common;
use common::*;
use serde_json::{Value, json};
use woke_feature::{Features, Played};
use woke_market::alerts::Side;
use woke_market::feature::{Do, Market, Tab, Why};
use woke_market::moves::{Corrupted, Measure};
use woke_net::prices::search::Names;
use woke_net::prices::typed;
use woke_net::prices::units::PriceUnit;

fn case(n: usize, c: &Value, poe2: bool) {
    let what = |part: &str| format!("case {n} {part}");
    let at = c["at"].as_f64().unwrap();
    let book = book(c["text"].as_str().unwrap(), "L", poe2, at);
    let list = book.list();
    same(&what("items"), json!(list.items), &c["items"]);
    same(&what("counted"), list.counted().map(|(i, c)| json!([i.kind, i.name, i.variant, c])).collect(), &c["counted"]);

    let (snaps, days) = (c["snaps"].clone(), c["days"].clone());
    let files = move |_: Option<woke_settings::Game>, op: &str, a: &Value| {
        let rows = |f: &dyn Fn(&Value) -> bool| Value::from(days.as_array().unwrap().iter().filter(|r| f(r)).cloned().collect::<Vec<_>>());
        assert_eq!(a["league"], "L");
        Ok(match op {
            "market-at" => { let mut l: Vec<&Value> = snaps.as_array().unwrap().iter().filter(|s| s["ts"].as_f64() <= a["ts"].as_f64()).collect(); l.sort_by(|a, b| b["ts"].as_f64().unwrap().total_cmp(&a["ts"].as_f64().unwrap())); l.first().map_or(Value::Null, |v| (*v).clone()) }
            "market-daily-date" => rows(&|r| r["date"] == a["date"]),
            "market-daily-item" => rows(&|r| r["type"] == a["type"] && r["name"] == a["name"] && r["variant"] == a["variant"]),
            _ => panic!("{op}"),
        }.to_string())
    };
    let app = Fake::new(c["tool"].clone(), json!({ "priceUnit": { "poe1": c["unit"], "poe2": c["unit"] } }), files);
    let all = Features::new(app.clone(), Played::new(game(poe2), "L"));
    let h = all.add(Market::default);
    all.settings(&on(MARKET));
    all.prices(book.clone());

    // The alerts, with no window.
    until(&what("prices heard"), || h.state().filter(|s| s.rates.divine == list.divine && (s.watched.is_empty() || app.told.lock().unwrap().len() >= c["told"].as_array().unwrap().len())));
    h.act(Do::Tab(Tab::Movers));
    until("tab", || h.state().filter(|s| s.picks.tab == Tab::Movers));
    same(&what("told"), json!(*app.told.lock().unwrap()), &c["told"]);
    let mut kept = app.tool();
    kept["view"] = c["after"]["view"].clone();
    let own = |t: &Value| if poe2 { t["poe2"]["watchlist"].clone() } else { t["watchlist"].clone() };
    // Which side a price is on is kept only where there's an alert; today's app writes null as well.
    let plain = |v: Value| -> Value { v.as_array().unwrap().iter().cloned().map(|mut w| { if w["alertState"].is_null() { w.as_object_mut().unwrap().remove("alertState"); } w }).collect() };
    same(&what("watchlist after"), plain(own(&kept)), &plain(own(&c["after"])));
    let s = h.state().unwrap();
    assert!(s.now.is_none() && s.movers.is_empty(), "nothing is held with no window");
    assert_eq!(s.unseen as u64, c["unseen"].as_u64().unwrap(), "{}", what("unseen"));

    // Movers.
    h.act(Do::Look(true));
    let s = until(&what("movers"), || h.state().filter(|s| s.then.is_some()));
    same(&what("movers"), s.movers.iter().map(|m| json!([m.item.kind, m.item.name, m.item.variant, m.item.chaos, m.then, m.change])).collect(), &c["movers"]);
    assert_eq!(match s.why { None => "", Some(Why::History) => "history", Some(Why::Filters) => "filters" }, c["note"], "{}", what("note"));
    same(&what("divine"), json!(s.divine_move), &c["divine"]);

    // The search: every price, whatever Movers' filters.
    h.act(Do::Search(true));
    let then = s.then.clone().unwrap();
    let m = Measure::new(&s.rates, &then);
    // Today a divine measured in divines never moves; here it moves in chaos, as its row on the Watchlist.
    let own_orb = |name: &str| s.rates.pick == PriceUnit::Divine && name == "Divine Orb";
    let found: Value = Names::of(&book).find(c["query"].as_str().unwrap(), 1000).iter().filter_map(|g| {
        let rows: Vec<Value> = g.prices.iter().filter(|(v, _)| s.picks.corrupted == Corrupted::Any || s.picks.corrupted.lets(list.find((&g.kind, &g.name, v.as_deref().unwrap_or(""))).unwrap()))
            .map(|(v, chaos)| { let was = then.price((&g.kind, &g.name, v.as_deref().unwrap_or(""))); json!([v.as_deref().unwrap_or(""), chaos, was, was.filter(|w| *w != 0.).map(|w| if own_orb(&g.name) { m.change(*chaos, w) } else { m.change_of(&g.kind, &g.name, *chaos, w) })]) }).collect();
        (!rows.is_empty()).then(|| json!([g.kind, g.name, rows]))
    }).collect();
    let found: Value = found.as_array().unwrap().iter().take(30).cloned().collect();
    same(&what("found"), found, &c["found"]);
    h.act(Do::Search(false));

    // The Watchlist.
    h.act(Do::Tab(Tab::Watchlist));
    let s = until(&what("lines"), || h.state().filter(|s| s.picks.tab == Tab::Watchlist && s.watched.iter().all(|w| w.line.is_some())));
    // The Exalted Orb's days come after the lines of the others.
    let s = if poe2 && !s.watched.is_empty() { h.act(Do::Seen); until("seen", || h.state().filter(|s| s.unseen == 0 && s.watched.iter().all(|w| w.line.is_some()))) } else { s };
    let watch = || -> Value { h.state().unwrap().watched.iter().map(|w| { let l = w.line.as_ref().unwrap(); json!([w.watched.name, w.now, l.change, l.values, l.times]) }).collect() };
    if even(&watch()) != even(&c["watch"]) { std::thread::sleep(std::time::Duration::from_millis(30)) }
    same(&what("watch"), watch(), &c["watch"]);
    let words = s.watched.iter().map(|w| {
        let (w, r) = (&w.watched, &s.rates);
        let levels: Vec<f64> = [Side::Above, Side::Below].iter().filter_map(|s| w.level(*s, r)).collect();
        json!([w.title(r), woke_market::alerts::unit(&w.name, r).suffix(), w.shown(Side::Above, r), w.shown(Side::Below, r), levels])
    }).collect();
    same(&what("words"), words, &c["words"]);
    if let Some(set) = c["set"].as_array() {
        let w = &s.watched[0].watched;
        h.act(Do::Alert((w.kind.clone(), w.name.clone(), w.variant.clone()), Side::Above, set[0].as_f64()));
        h.act(Do::Tab(Tab::Prices));
        let s = until("set", || h.state().filter(|s| s.picks.tab == Tab::Prices));
        same(&what("set"), json!([set[0], own(&app.tool())[0], s.watched[0].watched.title(&s.rates)]), &c["set"]);
    }
    end(&all, &app);
}

#[test]
fn poe1() {
    let all = lines("market-poe1");
    let (last, cases) = all.split_last().unwrap();
    for (n, c) in cases.iter().enumerate() { case(n, c, false) }
    same("text", last["text"].as_array().unwrap().iter().map(|t| { let v = t[0].as_f64().unwrap(); json!([v, typed::text(v), typed::number(v)]) }).collect(), &last["text"]);
}
#[test]
fn poe2() { for (n, c) in lines("market-poe2").iter().enumerate() { case(n, c, true) } }
