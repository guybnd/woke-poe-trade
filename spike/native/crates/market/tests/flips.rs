//! Flips against today's window (goldens/market/flips.golden.ts), and what it
//! asks poe.ninja for, and when. PoE 1's tool: in PoE 2 it does nothing.
mod common;
use common::*;
use serde_json::{Value, json};
use std::sync::Arc;
use woke_feature::{Features, Played};
use woke_market::flip_tool::{Do, Flips, KIND, Shown, weights};
use woke_market::flips::{self, Family, Flip, How, Row, Source};

const AT: f64 = 1_796_000_000_000.;
fn source(s: Source) -> &'static str { match s { Source::Sample => "sample", Source::Guess => "estimate", Source::Yours => "yours" } }
fn row(r: &Row) -> Value { json!({ "name": r.name, "item": r.item, "into": r.into, "chaos": r.chaos, "share": r.share, "source": source(r.source), "traded": r.traded, "supply": r.supply, "profit": r.profit, "each": r.each, "day": r.a_day, "rare": r.rare, "cheap": r.rare_cheap }) }

fn case(n: usize, c: &Value) {
    let pages = c["pages"].clone();
    let app = Fake::new(c["tool"].clone(), json!({ "priceUnit": { "poe1": c["unit"] } }), move |_, op, a| {
        assert_eq!((op, &a["of"], &a["league"]), ("ninja-overview", &json!("exchange"), &json!("L")));
        match &pages[a["type"].as_str().unwrap()] { Value::Null => Err("no".into()), p => Ok(json!({ "page": p }).to_string()) }
    });
    let all = Features::new(app.clone(), Played::new(game(false), "L"));
    let h = all.add(Flips::default);
    all.settings(&on(KIND));
    all.prices(book(c["text"].as_str().unwrap(), "L", false, AT));
    h.act(Do::Card(true));
    h.act(Do::Look(true));
    let kinds = flips::FAMILIES.iter().map(|f| f.kind).collect::<std::collections::HashSet<_>>().len();
    until("asked", || (app.ops().len() == kinds).then_some(()));
    until("answered", || h.state().filter(|_| app.ops().len() == kinds));
    // The last answer may still be on its way in.
    let s = settled(|| h.state().unwrap());
    let is = |part: &str, got: Value| same(&format!("case {n} {} {} {part}", s.family.id, s.method.id()), got, &c[part]);
    let t = s.table.as_deref();
    let flip = t.map(|t| &t.flip);
    is("families", s.families.iter().map(|f| f.id).collect());
    is("family", s.family.id.into());
    is("method", s.method.id().into());
    is("kind", flip.map(|f| match f { Flip::Pool(_) => "pool", Flip::Range(_) => "range", Flip::Upgrade(_) => "upgrade", Flip::Tribes(_) => "tribes", Flip::NoCost => "no-cost", Flip::NoPool => "no-pool" }).into());
    is("view", s.view.id().into());
    is("views", s.views().iter().map(|v| json!({ "value": v.id(), "label": s.view_name(*v) })).collect());
    is("sort", json!({ "key": s.sort.by.id(), "dir": if s.sort.desc { "desc" } else { "asc" } }));
    is("rows", match flip { Some(f @ (Flip::Pool(_) | Flip::Upgrade(_))) => f.rows().iter().map(row).collect(), _ => Value::Null });
    is("pool", match flip { Some(Flip::Pool(m)) => json!([m.value, m.typical_rare, m.cost, m.unpriced, m.unrated]), _ => Value::Null });
    is("range", match flip { Some(Flip::Range(l)) => l.iter().map(|r| json!([r.name, r.chaos, r.cost, r.low.0, r.low.1, r.high.0, r.high.1, r.traded, s.span(r.low.1, r.high.1)])).collect(), _ => Value::Null });
    let tattoo = |t: &flips::Tattoo| json!([t.name, t.chaos, t.share, t.traded, t.unpriced]);
    is("tribes", match flip { Some(Flip::Tribes(l)) => l.iter().map(|t| json!([t.tribe, t.average, t.tattoos.iter().map(tattoo).collect::<Vec<_>>(), t.cheapest.as_ref().map(tattoo), t.each, t.supply, t.unpriced, t.tattoos.iter().map(|x| s.signed(t.each_of(x.chaos))).collect::<Vec<_>>()])).collect(), _ => Value::Null });
    is("bestTribe", s.best_tribe().map(|t| t.tribe).into());
    is("buy", t.map_or(json!([]), |t| t.buy.iter().map(|r| r.name.to_string()).collect()));
    is("short", t.map_or(json!([]), |t| t.buy.iter().map(|r| flips::short(&r.name)).collect()));
    is("rare", t.map_or(json!([]), |t| t.rare.iter().map(|r| r.name.to_string()).collect()));
    is("odds", t.and_then(|t| t.odds.as_ref()).map(|o| json!({ "buckets": o.buckets.iter().map(|b| json!({ "label": b.label, "chance": b.chance, "valueShare": b.value })).collect::<Vec<_>>(), "saleValue": o.sale, "medianResult": o.median, "sources": o.sources.iter().map(|(n, c, v)| json!({ "name": n, "chaos": c, "valueShare": v })).collect::<Vec<_>>(), "jackpotOneIn": o.jackpot, "withoutJackpot": o.without_jackpot })).into());
    is("volume", flip.is_some_and(Flip::has_volume).into());
    is("best", s.best.as_ref().map(|b| json!([b.family.id, b.method.id(), b.row.name, b.row.item, b.row.each, b.row.a_day])).into());
    is("strip", s.strip().map(|r| json!({ "inItem": r.item, "inCount": r.count, "outItem": r.into, "avg": r.average })).into());
    is("verdict", s.verdict().into());
    if s.strip().is_some() { is("line", s.verdict_line().into()) }
    is("notes", s.notes().iter().map(|n| json!([n.item, n.label, n.title, n.warn])).collect());
    is("cells", s.cells().iter().map(|c| json!([c.label, c.value, c.title, c.gold])).collect());
    is("columns", s.columns().iter().map(|(by, l, t)| json!([by.id(), l, t])).collect());
    is("source", s.source().into());
    is("title", s.source_title().into());
    let names: Vec<Arc<str>> = c["names"].as_array().unwrap().iter().map(|n| n.as_str().unwrap().into()).collect();
    let own = weights(&c["tool"], s.family);
    is("weights", flips::weights(s.family, &names, &own).iter().map(|w| json!([w.name, w.percent, w.source.map(source)])).collect());
    if let Some(w) = c["weigh"].as_array() { is("weigh", json!([w[0], w[1], flips::weight_for(s.family, &names, &own, w[0].as_str().unwrap(), 12.5)])) }
    end(&all, &app);
}
#[test]
fn as_todays_window() { for (n, c) in lines("flips-poe1").iter().enumerate() { case(n, c) } }

fn prices() -> String { json!([{ "type": "Currency", "lines": [{ "name": "Divine Orb", "chaos": 100 }] }, { "type": "Oil", "lines": [{ "name": "Clear Oil", "chaos": 1 }, { "name": "Sepia Oil", "chaos": 9 }] }, { "type": "Tattoo", "lines": [] }]).to_string() }
fn log(all: &Features, area: &str, at: u64) { all.log_lines("log", &[format!("2026/12/25 10:00:00 1 abc [DEBUG Client 1] Generating level 83 area \"{area}\" with seed 5")], |_| None, at) }

#[test]
fn asked_in_town_or_in_sight_only() {
    let app = Fake::new(json!({ "wmId": 1, "wmType": KIND }), json!({}), |_, _, a| if a["type"] == "Oil" { Ok(json!({ "page": { "core": { "primary": "chaos" }, "items": [{ "id": "a", "name": "Clear Oil" }, { "id": "b", "name": "Sepia Oil" }], "lines": [{ "id": "a", "primaryValue": 1, "volumePrimaryValue": 60 }, { "id": "b", "primaryValue": 9, "volumePrimaryValue": 90 }] } }).to_string()) } else { Err("no".into()) });
    let all = Features::new(app.clone(), Played::new(game(false), "L"));
    let h = all.add(Flips::default);
    all.settings(&on(KIND));
    all.log_opened(woke_feature::log::Opened { path: "log".into(), poe2: false, id: 1, at: 0 });
    all.prices(book(&prices(), "L", false, AT));
    log(&all, "MapWorldsBeach", 10);
    std::thread::sleep(std::time::Duration::from_millis(40));
    assert!(app.ops().is_empty(), "nothing in a map");
    log(&all, "HideoutCoastal", 20);
    let best = until("best", || h.state()?.best.clone().filter(|b| b.row.a_day.is_some()));
    // 60 clear oils a day are 20 recipes, 10 sepia oils are sold.
    assert_eq!((best.family.id, &*best.row.item, best.row.each, best.row.a_day), ("oils", "Clear Oil", 2., Some(60.)));
    assert_eq!(h.state().unwrap().best_line().unwrap(), "Oils, vendor up a tier, +2 c each, up to 60 c a day");
    until("all", || (app.ops().len() == 8).then_some(()));
    log(&all, "MapWorldsBeach", 30);
    until("gone", || h.state().filter(|s| s.best.is_none()));
    h.act(Do::Look(true));
    until("open", || h.state().filter(|s| s.table.is_some()));
    assert_eq!(app.ops().len(), 8, "good for 20 minutes, a failure for 5");
    h.act(Do::Show("tattoos"));
    let s = until("shown", || h.state().filter(|s| s.family.id == "tattoos"));
    assert!(s.table.is_none() && s.families.len() == 2);
    h.act(Do::Family("oils"));
    until("oils", || h.state().filter(|s| s.family.id == "oils"));
    h.act(Do::Weights);
    until("weights", || (!app.shown.lock().unwrap().is_empty()).then_some(()));
    assert_eq!(*app.shown.lock().unwrap(), [json!(["open", "settings", { "page": "market", "find": "Drop weights: Oils" }])]);
    h.act(Do::Method(How::Upgrade));
    h.act(Do::Sort(flips::By::Profit));
    until("sorted", || h.state().filter(|s: &Arc<Shown>| !s.sort.desc && s.family.id == "oils"));
    assert_eq!((app.tool()["sort"].clone(), app.tool()["methods"].clone()), (json!({ "key": "profit", "dir": "asc" }), json!({ "oils": "upgrade" })));
    // Another league: none of this one's pages.
    all.played(Played::new(game(false), "M"));
    until("league", || h.state().filter(|s| *s.league == *"M" && s.table.is_none()));
    end(&all, &app);
}
#[test]
fn the_last_saved_prices_until_poe_ninja_answers_and_nothing_in_poe2() {
    let saved = json!([{ "league": "L", "ts": 5, "divine": 100, "items": [{ "type": "Oil", "name": "Clear Oil", "variant": "", "chaos": 1 }, { "type": "Oil", "name": "Sepia Oil", "variant": "", "chaos": 9 }] }]).to_string();
    for poe2 in [false, true] {
        let saved = saved.clone();
        let app = Fake::new(json!({ "wmId": 1, "wmType": KIND, "family": "oils" }), json!({}), move |_, op, _| if op == "market-latest" { Ok(saved.clone()) } else { Ok(json!({ "none": true }).to_string()) });
        let all = Features::new(app.clone(), Played::new(game(poe2), "L"));
        let h = all.add(Flips::default);
        all.settings(&on(KIND));
        h.act(Do::Look(true));
        h.act(Do::Card(true));
        if poe2 {
            all.prices(book(&prices(), "L", true, AT));
            std::thread::sleep(std::time::Duration::from_millis(40));
            assert!(app.ops().is_empty() && h.state().is_some_and(|s| s.table.is_none() && s.at.is_none()));
        } else {
            let s = until("saved", || h.state().filter(|s| s.table.is_some()));
            assert_eq!((s.at, s.table.as_ref().unwrap().buy.len()), (Some(5.), 1));
            all.prices(book(&prices(), "L", false, AT));
            until("live", || h.state().filter(|s| s.at == Some(AT) && s.table.is_some()));
        }
        end(&all, &app);
    }
}
#[test]
fn the_names_of_a_family() {
    let f = |id| Family::of(id).unwrap();
    assert!(f("threads").has("Legion Thread") && !f("threads").has("Frayed Thread") && !f("delirium").has("Skittering Delirium Orb") && !f("catalysts").has("Tainted Catalyst"));
    assert_eq!((flips::short("Runegraft of the Warp"), flips::short("Deafening Essence of Woe"), flips::short("Tattoo of the Kitava Rebel")), ("Warp".into(), "Deafening Woe".into(), "Kitava Rebel".into()));
}
