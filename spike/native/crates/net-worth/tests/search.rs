//! What Net worth answers in the Ctrl + Space search, against today's
//! (goldens/net-worth/search.golden.ts).
mod common;
use common::*;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use woke_core::{Game, GameData};
use woke_net::prices::book::PriceBook;
use woke_net::prices::units::{PriceUnit, Rates};
use woke_net_worth::feature::{Sales, State};
use woke_net_worth::offers::{Answer, Found};
use woke_net_worth::sale;
use woke_net::prices::tags::{POE1_TAGS, POE2_TAGS, is_listed};
use woke_search_rows::{Cx, Prices};
use woke_sessions::rates::RateTime;

/// Today's app says of a row that it isn't dim; ours only that one is.
fn lit(v: &Value) -> Value {
    match v {
        Value::Array(l) => l.iter().map(lit).collect(),
        Value::Object(o) => o.iter().filter(|(k, v)| *k != "dim" || **v != false).map(|(k, v)| (k.clone(), lit(v))).collect(),
        v => v.clone(),
    }
}
fn told(v: &Value) -> State {
    let poe2 = v["poe2"] == true;
    let some = |v: &Value| (!v.is_null()).then(|| v.clone());
    let price = |name: &str| v["prices"][name].as_f64();
    let mut of: HashMap<String, f64> = [("chaos".to_string(), 1.)].into();
    if let Some(d) = v["divine"].as_f64() { of.insert("divine".into(), d); }
    if poe2 { of.extend(POE2_TAGS.iter().filter_map(|(t, n)| Some((t.to_string(), price(n)?)))) } else { of.extend(POE1_TAGS.iter().filter(|t| is_listed(t.0, false)).filter_map(|(t, n)| Some((t.to_string(), price(n)?)))) }
    State {
        poe2, league: "L".into(), glance: some(&v["glance"]).map(|g| read(&g)), run: some(&v["run"]).map(|g| read(&g)),
        sales: Sales { list: Arc::new(read(&v["sales"])), known: true, ..Sales::default() }, rates: Arc::new(sale::Rates { of, days: vec![] }), out: Arc::new(read(&v["outs"])),
        found: Found { board: some(&v["board"]).map(|g| Arc::new(read(&g))), last: some(&v["last"]).map(|g| Arc::new(read(&g))), listed: some(&v["doc"]).map(|g| Arc::new(read(&g))), cheapest: some(&v["checks"]).map(|g| Arc::new(read(&g))) },
        time: match v["time"].as_str().unwrap() { "play" => RateTime::Play, "hub" => RateTime::Hub, _ => RateTime::All },
        set: Arc::new(json!({ "staleDays": v["staleDays"], "countListed": v["counted"] })), ..State::default()
    }
}
#[test]
fn as_today() {
    // Before any thread asks for the time.
    unsafe { std::env::set_var("TZ", "Australia/Melbourne") };
    let empty = Arc::new(GameData::load(&public(), Game::Poe1).unwrap());
    let mut wrong = vec![];
    let (mut found, mut mods) = ([0; 5], [0; 2]);
    for (n, v) in lines("search").iter().enumerate() {
        let s = told(v);
        let prices = Prices::new(Arc::new(PriceBook::empty("L", s.poe2)));
        let rates = Rates { divine: v["divine"].as_f64(), exalt: v["exalt"].as_f64(), pick: PriceUnit::default() };
        let root = public();
        let cx = Cx { poe2: s.poe2, league: "L", league_start: None, now: v["now"].as_f64().unwrap(), prices: &prices, rates, data: &empty, root: &root, on: &|_| true, unid: &|_| None, tool: &|_| None, ran: None };
        let by = |id: &Value| Answer::ALL.into_iter().find(|a| a.id() == id).unwrap();
        for x in v["said"].as_array().unwrap() {
            let a = by(&x[0]);
            let cards = a.say(&s, x[1].as_str().unwrap(), &cx);
            let own: Vec<Option<String>> = cards.iter().flat_map(|c| c.tip.iter().chain(c.sections.iter().flat_map(|s| s.rows.iter().filter_map(|r| r.item.as_ref())))).map(|t| t.whole.as_ref().map(|w| w.text.clone())).collect();
            mods[s.poe2 as usize] += own.iter().flatten().count();
            if js(&own) != x[3] { wrong.push(format!("{n} {} {}: own mods\n  ours  {own:?}\n  today {}", x[0], x[1], x[3])) }
            let ours = js(cards);
            found[a as usize] += 1;
            if even(&ours) != even(&lit(&x[2])) { wrong.push(format!("{n} {} {}\n  ours  {ours}\n  today {}", x[0], x[1], x[2])) }
        }
        for x in v["quiet"].as_array().unwrap() { for q in x[1].as_array().unwrap() { if !by(&x[0]).say(&s, q.as_str().unwrap(), &cx).is_empty() { wrong.push(format!("{n} {} {q}: today says nothing", x[0])) } } }
        // PoE 2 has sales only; another league or game nothing.
        for a in Answer::ALL {
            let other = Cx { league: "M", data: &empty, ..cx };
            assert!(!s.poe2 || a == Answer::Sales || a.say(&s, "sold", &cx).is_empty());
            assert!(a.say(&s, "sold", &other).is_empty() && a.say(&s, "sold", &Cx { poe2: !s.poe2, ..other }).is_empty());
        }
    }
    assert!(wrong.is_empty(), "{} differ\n{}", wrong.len(), wrong.iter().take(5).map(|w| w.chars().take(2500).collect::<String>()).collect::<Vec<_>>().join("\n"));
    assert!(found.iter().all(|n| *n > 20) && mods.iter().all(|n| *n > 50), "{found:?} {mods:?}");
}
