//! The window's small rules, against today's app (goldens/net-worth/window.golden.ts).
use crate::common;
use common::*;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;
use woke_net_worth::basket::{self, Basket, Mover};
use woke_net_worth::guard::Why;
use woke_net_worth::line_marks::{self, Map, Sold};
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
