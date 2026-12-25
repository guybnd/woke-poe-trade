//! Disenchant against today's window (goldens/market/dust.golden.ts), with the
//! real uniques. PoE 1's tool: in PoE 2 it does nothing.
mod common;
use common::*;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use woke_feature::{Features, Handle, Played};
use woke_market::dust::{Data, Disenchant, Do, KIND, Limit, Rank, Shown, link};

const AT: f64 = 1_796_000_000_000.;
fn at(h: &Handle<Disenchant>, what: &str, f: impl Fn(&Shown) -> bool) -> Arc<Shown> { until(what, || h.state().filter(|s| f(s))) }

#[test]
fn as_today() {
    for (n, c) in lines("dust-poe1").iter().enumerate() {
        let pages = c["pages"].clone();
        let app = Fake::new(c["tool"].clone(), json!({}), move |_, op, a| { assert_eq!((op, &a["of"], &a["league"]), ("ninja-overview", &json!("stash"), &json!("L"))); Ok(json!({ "page": pages[a["type"].as_str().unwrap()] }).to_string()) });
        let all = Features::new(app.clone(), Played::new(game(false), "L"));
        let h = all.add(Disenchant::default);
        all.settings(&on(KIND));
        all.prices(book(c["text"].as_str().unwrap(), "L", false, AT));
        h.act(Do::Look(true));
        h.act(Do::Find(c["typed"].as_str().unwrap().into()));
        let s = at(&h, "read", |s| s.data == Data::There && s.at.is_some());
        let is = |part: &str, got: Value| same(&format!("case {n} {part}"), got, &c[part]);
        is("ranked", s.rows.iter().map(|r| json!([r.name, r.base, r.chaos, r.dust, r.quality, r.catalyse, r.cost, r.gold, r.cells, r.thin(), r.value])).collect());
        is("label", json!([s.filters.rank.label(), s.filters.rank.title()]));
        is("title", s.count_title().into());
        let mut ticked: Vec<_> = s.bought.iter().map(|b| json!(b)).collect();
        ticked.sort_by_key(|b| c["bought"].as_array().unwrap().iter().position(|w| w == b));
        is("bought", ticked.into());
        is("chips", json!([Limit::Dust, Limit::Chaos, Limit::Gold, Limit::Worth].map(|l| l.text(s.filters.of(l)))));
        is("link", s.rows.first().map(|r| link("L", r, c["tool"]["tradeIlvl"].as_f64().unwrap_or(84.))).into());
        is("first", s.recount_title().into());
        assert!(app.ops().is_empty(), "nothing is asked by itself");
        h.act(Do::Count);
        let s = at(&h, "counted", |s| s.counts.is_some());
        is("then", s.recount_title().into());
        is("counts", s.counts.as_ref().unwrap().of.iter().map(|(k, v)| (k.to_string(), json!(v))).collect::<serde_json::Map<_, _>>().into_iter().collect::<std::collections::BTreeMap<_, _>>().into_iter().collect::<serde_json::Map<_, _>>().into());
        end(&all, &app);
    }
}
#[test]
fn what_is_typed() { for c in lines("dust-typed") { let t = c[0].as_str().unwrap(); same(t, json!([Limit::Dust.read(t), Limit::Gold.read(t)]), &json!([c[1], c[2]])) } }

const TEXT: &str = r#"{"live":true,"overviews":[{"type":"UniqueArmour","lines":[{"name":"Kaom's Heart","chaos":5},{"name":"Tabula Rasa","chaos":10}]}]}"#;
#[test]
fn ticks_limits_and_counts() {
    let answer = Arc::new(Mutex::new(json!({ "wait": 90_000 })));
    let says = answer.clone();
    let app = Fake::new(json!({ "wmType": KIND, "bought": { "Old": ["X"] } }), json!({}), move |_, _, _| Ok(says.lock().unwrap().to_string()));
    let all = Features::new(app.clone(), Played::new(game(false), "L"));
    let h = all.add(Disenchant::default);
    all.settings(&on(KIND));
    all.prices(book(TEXT, "L", false, AT));
    std::thread::sleep(std::time::Duration::from_millis(20));
    let s = h.state().unwrap();
    assert!(s.rows.is_empty() && s.at.is_none(), "nothing is read with no window open");
    h.act(Do::Look(true));
    at(&h, "both", |s| s.rows.len() == 2);
    for n in ["Tabula Rasa", "Kaom's Heart", "Tabula Rasa"] { h.act(Do::Tick(n.into())) }
    at(&h, "one", |s| s.bought.len() == 1 && s.bought.contains("Kaom's Heart"));
    h.act(Do::Clear);
    at(&h, "none", |s| s.bought.is_empty());
    assert_eq!(app.tool()["bought"], json!({ "Old": ["X"] }));
    h.act(Do::Tick("Tabula Rasa".into()));
    h.act(Do::Back);
    at(&h, "both again", |s| s.bought.len() == 2);
    assert_eq!(app.tool()["bought"], json!({ "Old": ["X"], "L": ["Tabula Rasa", "Kaom's Heart"] }));
    h.act(Do::Limit(Limit::Chaos, Some(6.)));
    at(&h, "cheap ones", |s| s.rows.len() == 1);
    h.act(Do::Limit(Limit::Chaos, None));
    h.act(Do::Rank(Rank::Slot));
    at(&h, "by slot", |s| s.rows.len() == 2 && s.filters.rank == Rank::Slot);
    assert_eq!((&app.tool()["mode"], &app.tool()["maxChaos"]), (&json!("per-slot"), &Value::Null));
    h.act(Do::Count);
    let s = at(&h, "told to wait", |s| s.failed.is_some());
    assert_eq!((s.failed.as_deref(), s.counting), (Some("poe.ninja is busy. Try again in 2 minutes"), false));
    *answer.lock().unwrap() = json!({ "page": { "lines": [{ "name": "Tabula Rasa", "listingCount": 4 }] } });
    // The two answers still on their way belong to the one that failed.
    until("asked", || (app.ops().len() == 3).then_some(()));
    h.act(Do::Count);
    let s = at(&h, "counted", |s| s.counts.is_some());
    assert_eq!((s.counts.as_ref().unwrap().of["Tabula Rasa"], s.too_soon, &s.failed), (12., true, &None));
    // Too soon: nothing more is asked.
    h.act(Do::Count);
    // Another league: its own ticks, and no counts.
    all.played(Played::new(game(false), "Old"));
    let s = at(&h, "the other league", |s| &*s.league == "Old");
    assert_eq!((s.bought.len(), &s.counts, app.ops().iter().filter(|o| *o == "ninja-overview").count()), (1, &None, 6));
    end(&all, &app);
}
#[test]
fn nothing_in_poe2() {
    let app = Fake::new(json!({ "wmType": KIND }), json!({}), |_, op, _| panic!("asked for {op}"));
    let all = Features::new(app.clone(), Played::new(game(true), "L"));
    let h = all.add(Disenchant::default);
    all.settings(&on(KIND));
    all.prices(book(TEXT, "L", true, AT));
    for d in [Do::Look(true), Do::Count, Do::Trade("Tabula Rasa".into())] { h.act(d) }
    std::thread::sleep(std::time::Duration::from_millis(30));
    let s = h.state().unwrap();
    assert!(s.poe2 && s.rows.is_empty() && s.at.is_none() && !s.counting);
    end(&all, &app);
}
