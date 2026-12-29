//! The Map tab against today's (goldens/market/map.golden.ts), both games, and
//! what it asks poe.ninja for, and when.
use crate::common;
use common::*;
use serde_json::{Value, json};
use std::sync::Arc;
use woke_feature::{Features, Played};
use woke_market::feature::{Do, Market};
use woke_market::map::{self, Rect, Sizes, View, What};
use woke_market::pages::Reply;

fn case(n: usize, c: &Value, poe2: bool) {
    let what = |part: &str| format!("case {n} {part}");
    let pages = c["pages"].clone();
    let app = Fake::new(json!({ "wmId": 1, "wmType": MARKET, "view": "map", "mapView": c["view"] }), json!({}), move |_, op, a| {
        assert_eq!(op, "ninja-overview");
        let p = &pages[a["type"].as_str().unwrap()];
        assert_eq!(p["of"], a["of"], "{a}");
        match p["status"].as_u64().unwrap() { 200 => Ok(json!({ "page": p["body"] }).to_string()), 404 => Ok(json!({ "none": true }).to_string()), 429 => Ok(json!({ "wait": 60_000 }).to_string()), s => Err(s.to_string()) }
    });
    let league = c["league"].as_str().unwrap();
    let all = Features::new(app.clone(), Played::new(game(poe2), league));
    let h = all.add(Market::default);
    all.settings(&on(MARKET));
    all.prices(book(c["text"].as_str().unwrap(), league, poe2, c["at"].as_f64().unwrap()));
    h.act(Do::Look(true));
    let m = until(&what("map"), || h.state()?.map.clone().filter(|m| !m.reading));
    assert_eq!(app.ops().len(), c["pages"].as_object().unwrap().len(), "{}", what("asked"));
    let ground = |c: Option<f64>| match map::colour(c) { (_, m) if c.is_none_or(|c| c == 0.) => { assert_eq!(m, 0.); "var(--w-panel-3)".to_string() }, (up, m) => format!("color-mix(in srgb, var(--w-{}) {}%, var(--w-panel-3))", if up { "up" } else { "down" }, (m * 100.).round()) };
    same(&what("tiles"), m.tiles.iter().map(|t| match &t.what {
        What::Item(i) => json!(["item", i.name, i.variant, t.worth, t.change, i.chaos, ground(t.change)]),
        What::Rest(_, label, n) => json!(["category", label, n, t.worth, t.change, 0, ground(t.change)]),
        What::Other(n) => json!(["other", "Other", n, t.worth, t.change, 0, ground(t.change)]),
    }).collect(), &c["tiles"]);
    let worth: Vec<f64> = m.tiles.iter().map(|t| t.worth).collect();
    let b = |k: &str| c["box"][k].as_f64().unwrap();
    same(&what("laid"), map::squares(&worth, Rect { x: 0., y: 0., w: b("w"), h: b("h") }).iter().map(|r| json!([r.x, r.y, r.w, r.h])).collect(), &c["laid"]);
    let gaps = m.gaps.as_ref();
    assert_eq!((gaps.map_or("", |g| &g.names), gaps.is_some_and(|g| g.wait.is_some()), gaps.is_some_and(|g| g.all)), (c["missing"].as_str().unwrap(), c["limited"] == true, c["none"] == true), "{}", what("gaps"));
    end(&all, &app);
}
#[test]
fn poe1() { for (n, c) in lines("map-poe1").iter().enumerate() { case(n, c, false) } }
#[test]
fn poe2() { for (n, c) in lines("map-poe2").iter().enumerate() { case(n, c, true); assert!(c["pages"].as_object().unwrap().is_empty()) } }

const MIN: f64 = 60_000.;
fn page() -> Reply { Reply::Page(json!({ "core": { "primary": "chaos" }, "items": [{ "id": "a", "name": "Divine Orb" }], "lines": [{ "id": "a", "volumePrimaryValue": 5 }] })) }
fn all(mut s: Sizes, now: f64, reply: impl Fn(&str) -> Reply) -> (Sizes, usize) { let mut n = 0; while let Some(k) = s.asks() { n += 1; s.answer(reply(k), now) } (s, n) }

#[test]
fn only_what_failed_is_asked_for_again() {
    let (s, n) = all(Sizes::begin(View::Traded, "L", 0.), 0., |k| if k == "Oil" { Reply::Failed("no".into()) } else { page() });
    assert_eq!((n, s.failed.clone(), s.again), (15, vec!["Oil"], 2. * MIN));
    assert!(s.next("L", MIN, false).is_none());
    let (s, n) = all(s.next("L", 2. * MIN, false).unwrap(), 2. * MIN, |_| Reply::Failed("no".into()));
    // Twice is enough: it waits for Retry, or for the next whole reading.
    assert_eq!((n, s.failed.len(), s.dropped.clone(), s.again), (1, 0, vec!["Oil"], 20. * MIN));
    assert!(s.next("L", 19. * MIN, false).is_none());
    assert_eq!(all(s.next("L", 3. * MIN, true).unwrap(), 3. * MIN, |_| page()).1, 15);
    assert_eq!(all(s.next("L", 20. * MIN, false).unwrap(), 20. * MIN, |_| page()).1, 15);
    assert_eq!(all(Sizes::begin(View::Traded, "Standard", 0.), 0., |_| Reply::Nothing).1, 16);
}
#[test]
fn a_pause_stops_the_reading_and_retry_waits_for_it_too() {
    let (s, n) = all(Sizes::begin(View::Uniques, "L", 0.), 0., |k| if k == "UniqueAccessory" { Reply::Wait(MIN) } else { Reply::Page(json!({ "lines": [] })) });
    assert_eq!((n, s.failed.clone(), s.limited, s.again), (3, vec!["UniqueAccessory", "UniqueFlask", "UniqueJewel", "UniqueMap", "UniqueTincture"], true, MIN));
    assert!(s.next("L", MIN - 1., true).is_none());
    let (s, n) = all(s.next("L", MIN, false).unwrap(), MIN, |_| Reply::Page(json!({ "lines": [] })));
    assert_eq!((n, s.failed.len(), s.limited, s.again), (5, 0, false, 20. * MIN));
}

#[test]
fn a_picked_tile_shows_its_days_and_nothing_is_asked_out_of_sight() {
    for poe2 in [false, true] {
        let app = Fake::new(json!({ "wmId": 1, "wmType": MARKET, "view": "map" }), json!({}), |_, op, _| Ok(match op {
            "market-daily-item" => json!([{ "date": "2026-12-01", "ts": 1_796_083_200_000f64, "chaos": 100 }, { "date": "2026-12-02", "ts": 1_796_169_600_000f64, "chaos": 120 }]).to_string(),
            _ => json!({ "page": { "core": { "primary": "chaos" }, "items": [{ "id": "a", "name": "Divine Orb" }], "lines": [{ "id": "a", "volumePrimaryValue": 5 }] } }).to_string(),
        }));
        let all = Features::new(app.clone(), Played::new(game(poe2), "L"));
        let h = all.add(Market::default);
        all.settings(&on(MARKET));
        let text = json!([{ "type": "Currency", "lines": [{ "name": "Divine Orb", "chaos": 150, "vol": 3, "graph": [0, 1, 2, 3, 4, 5, 6] }] }]).to_string();
        all.prices(book(&text, "L", poe2, 1_796_256_000_000.));
        until("priced", || h.state().filter(|s| s.rates.divine.is_some()));
        assert!(app.ops().is_empty(), "no map in sight, nothing asked");
        h.act(Do::Look(true));
        until("map", || h.state()?.map.clone().filter(|m| m.tiles.len() == 1));
        h.act(Do::Pick(Some(("Currency".into(), "Divine Orb".into(), String::new()))));
        let p = until("days", || h.state()?.map.clone()?.picked.filter(|p| p.league.is_some()));
        assert_eq!((p.week.len(), p.league.unwrap().iter().map(|p| p.chaos).collect::<Vec<_>>()), (7, vec![100., 120., 150.]));
        let n = app.ops().len();
        assert_eq!(n, if poe2 { 1 } else { 16 });
        h.act(Do::Look(false));
        until("shut", || h.state().filter(|s| s.map.is_none()));
        h.act(Do::Look(true));
        until("again", || h.state()?.map.clone().filter(|m| !m.reading && m.picked.is_none()));
        assert_eq!(app.ops().len(), n, "sizes are good for 20 minutes");
        end(&all, &app);
    }
    let _ = Arc::new(());
}
