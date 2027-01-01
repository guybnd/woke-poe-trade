//! The window's small rules, against today's app (goldens/net-worth/window.golden.ts).
use crate::common;
use common::*;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;
use woke_net_worth::basket::{self, Basket, Mover};
use woke_net_worth::guard::Why;
use woke_net_worth::marks::Times;
use woke_net_worth::rates::Rate;
use woke_net_worth::tabs::{self, Kind, Pick, Tabs};
use woke_net_worth::value::Line;
use woke_net_worth::words::{self, Hide, Layout, Limit, Money};

fn of(kind: &str) -> Vec<Value> {
    // Before any thread asks for the time.
    unsafe { std::env::set_var("TZ", "Australia/Melbourne") };
    static ALL: LazyLock<Vec<Value>> = LazyLock::new(|| lines("window"));
    let all: Vec<Value> = ALL.iter().filter(|v| v["k"] == kind).cloned().collect();
    assert!(!all.is_empty());
    all
}
fn f(v: &Value) -> Option<f64> { v.as_f64() }
/// Sums of the same numbers in another order.
fn near(v: &Value) -> Value {
    match v {
        Value::Number(n) => { let x = n.as_f64().unwrap(); if x.abs() < 1e-9 { json!(0.) } else { json!(format!("{x:.9e}").parse::<f64>().unwrap()) } }
        Value::Array(l) => l.iter().map(near).collect(),
        v => v.clone(),
    }
}
fn alike(what: &str, got: Value, want: &Value) { same(what, near(&got), &near(want)) }

#[test]
fn money() {
    for v in of("money") {
        let (m, c) = (Money { divine: f(&v["divine"]), exalt: f(&v["exalt"]) }, f(&v["chaos"]).unwrap());
        alike(&v.to_string(), json!([m.of(c), m.text(c), m.unit(), m.signed(c), m.raw(c)]), &v["said"]);
    }
}
#[test]
fn an_items_words() {
    // Shorter since 2.0.9: the same numbers and rules, without the guess at why a price jumped.
    let shorter = |said: &str| [
        (", so likely fake listings. Counts again once that price comes down", "\nCounts again once that price comes down"),
        (" in a thin market, which one fake listing can cause", ""), (" if it holds, sooner if it falls back", " if it holds"),
        (" (10c or more, with no earlier price to check it against)", ", with no earlier price"), (", so it may be fake. ", ". "),
        (", which a few fake listings can cause. A step this big counts only once it has been the price for about 2 weeks", "\nCounts once it has held about 2 weeks"),
        (", which a few fake listings can cause. ", "\n"), (". Right-click to set", "\n[[Right-click]] to set"),
    ].iter().fold(said.to_string(), |s, (was, now)| s.replace(was, now));
    for v in of("held") {
        let l = &v["l"];
        let why = match l["heldKind"].as_str() { None => Why::Jump, Some("one-day") => Why::OneDay, Some("spike") => Why::Spike, _ => Why::DropRate };
        let line = Line { key: "".into(), name: "".into(), icon: "".into(), category: Default::default(), count: 1., unit: f(&l["unitChaos"]).unwrap(), chaos: 0., tabs: vec![], frame: 0, tip: "".into(), variant: None, graph: None, mine: false, ninja: f(&l["ninjaChaos"]), off: None, held: Some((l["heldSince"].as_i64().unwrap(), why)), solid: None, released: None };
        same("held", json!(words::held_note(&line, |c| format!("{} c", woke_net::js::to_fixed(c, 2)))), &json!(shorter(v["said"].as_str().unwrap())));
    }
    for v in of("plain") { assert_eq!(v["said"], words::plain_name(v["s"].as_str().unwrap()), "{v}") }
    for v in of("top") { let (n, name) = words::parse_top(v["s"].as_str().unwrap()); same("top", json!([n, name]), &v["said"]) }
}
#[test]
fn what_is_hidden_and_how_it_is_cut_up() {
    for v in of("hide") {
        let (n, c) = (f(&v["v"]).unwrap(), v["c"] == true);
        same("nudge", json!([words::nudge(n, true, c), words::nudge(n, false, c)]), &v["said"]);
        let (least, by) = Hide::of(&v["set"]).floor(f(&v["d"]));
        same("floor", json!([least, by.map(|b| if b == Limit::Div { "div" } else { "chaos" })]), &v["floor"]);
    }
    for v in of("layout") {
        let set = json!({ "layout": v["layout"] });
        let l = Layout::of(&set);
        same("layout", json!([l.half, l.cols, l.chart, l.middle]), &v["said"]);
        same("folded", json!(words::FOLDS.iter().filter(|x| words::folded(&set, x)).collect::<Vec<_>>()), &v["folded"]);
        alike("dragged", json!(words::drag_cols(l.cols, f(&v["dx"]).unwrap(), 600.)), &v["drag"]);
    }
}
#[test]
fn hideout_time() {
    for v in of("split") {
        let parts: Vec<(String, f64)> = read(&v["parts"]);
        same("split", json!(words::split_labels(&parts.iter().map(|p| (&*p.0, p.1)).collect::<Vec<_>>(), f(&v["wide"]).unwrap())), &v["said"]);
    }
    for v in of("hub") {
        let r = &v["rate"];
        let n = |k: &str| f(&r[k]).unwrap();
        let rate = Rate { chaos: n("chaos"), rate_chaos: n("rateChaos"), rate_ms: n("playMs"), hub_chaos: n("hubChaos"), hub_only_ms: n("hubOnlyMs"), times: Times { map: n("mapMs"), play: n("otherMs"), hub: n("hubMs"), off: n("offMs") }, ..Rate::default() };
        let (log, hub, off) = (v["log"] == true, v["hub"] == true, v["off"] == true);
        let t = words::hub(&rate, log, hub || off);
        same("hub", json!([t.tip, t.chaos, t.stash_tip, words::played_tip(&rate, log, hub, off), words::net_tip(&rate, f(&v["infl"]), f(&v["sold"]).unwrap(), |c| format!("{}c", woke_net::js::to_fixed(c, 1)))]), &v["said"]);
    }
}
#[test]
fn the_basket() {
    let mut none = 0;
    for v in of("basket") {
        let (before, after): (HashMap<String, f64>, HashMap<String, f64>) = (read(&v["before"]), read(&v["after"]));
        let b = Basket::of(&before, &after, v["gap"].as_i64().unwrap());
        none += b.is_none() as usize;
        alike("basket", json!(b.map(|b| json!([b.items, b.chaos, b.divines, b.divine, match b.mover { Mover::Divine => "divine", Mover::Chaos => "chaos", Mover::Both => "both", Mover::Neither => "neither" }, b.sentence(), b.line(), basket::percent(b.chaos), basket::size(b.divines)]))), &v["said"]);
    }
    assert!(none > 0);
}
#[test]
fn which_tabs_are_read() {
    let sorted = |s: &HashSet<String>| { let mut l: Vec<_> = s.iter().cloned().collect(); l.sort(); l };
    let pick = |v: &Value| match v["kind"].as_str().unwrap() { "template" => Pick::Template(v["template"].as_str().unwrap().into()), "set" => Pick::Set(v["name"].as_str().unwrap().into()), _ => Pick::Mine };
    for v in of("tabs") {
        let list: Tabs = read(&v["list"]);
        let (p, ticked) = list.start();
        assert_eq!((p, sorted(&ticked)), (pick(&v["start"][0]), read(&v["start"][1])), "{v}");
        let p = pick(&v["pick"]);
        let ticked = list.ticks(&p, &ticked);
        assert_eq!(sorted(&ticked), read::<Vec<String>>(&v["ticked"]), "{v}");
        same("choice", js(list.choice_of(&p, &ticked)), &v["choice"]);
        same("shown", json!(Kind::ALL.map(|k| list.shown(v["q"].as_str().unwrap(), k.0, &ticked).iter().map(|t| t.id.clone()).collect::<Vec<_>>())), &v["shown"]);
    }
    for v in of("kind") { assert_eq!(v["said"], tabs::kind_label(v["t"].as_str().unwrap())) }
}
