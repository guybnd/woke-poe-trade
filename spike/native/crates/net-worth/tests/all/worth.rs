//! Every price, row, total and change against today's app (goldens/net-worth/worth.golden.ts).
use crate::common;
use common::*;
use serde_json::{Value, json};
use woke_net::prices::book::PriceBook;
use woke_net_worth::baseline::{Baseline, diff};
use woke_net_worth::guard::Guard;
use woke_net_worth::item::{Item, Uniques};
use woke_net_worth::kinds;
use woke_net_worth::prefs::Prefs;
use woke_net_worth::price::{FRESH_DAYS, Prices, Saved};
use woke_net_worth::value::{Stash, Tab, worth};

struct Market { book: PriceBook, saved: Saved, unids: Value }
fn market(v: &Value, poe2: bool) -> Market {
    let now = v["now"].as_f64().unwrap();
    Market { book: PriceBook::read(if poe2 { one_base_each(v["text"].as_str().unwrap()) } else { v["text"].as_str().unwrap().into() }, "L", poe2, now).unwrap(), saved: Saved::read(&v["days"], &woke_base::time::utc_date(now - FRESH_DAYS as f64 * 86_400_000.)), unids: v["unids"].clone() }
}

#[test]
fn prices_and_names() {
    for poe2 in [false, true] {
        let uniques = Uniques::read(&data(poe2));
        for (n, v) in lines(if poe2 { "prices-poe2" } else { "prices-poe1" }).iter().enumerate() {
            let m = market(v, poe2);
            let unid = |n: &str| m.unids[n].as_f64();
            let mut prices = Prices::new(&m.book, &uniques, &m.saved, &unid);
            for row in v["items"].as_array().unwrap() {
                let i: Item = read(&row[0]);
                let (key, label) = (i.key(poe2), i.label(poe2));
                let p = prices.of(&i).map(|p| json!([p.chaos, p.category, p.graph.as_deref(), p.variant, p.thin, p.one_day, p.cap, p.saved.as_deref()]));
                same(&format!("poe2 {poe2} {n} {}", row[0]), json!([key, label, i.known_as(), uniques.identify(&i), kinds::kindless(&key), kinds::without(&label), p]), &Value::from(row.as_array().unwrap()[1..].to_vec()));
            }
        }
    }
}

#[test]
fn stashes() {
    let uniques = Uniques::read(&data(false));
    let mut seen = [0; 6];
    for (n, reads) in lines("worth-poe1").iter().enumerate() {
        for (k, v) in reads.as_array().unwrap().iter().enumerate() {
            let at = |what: &str| format!("{n}/{k} {what}");
            let m = market(v, false);
            let stash = Stash { tabs: read::<Vec<Tab>>(&v["tabs"]).into(), ..Stash::default() };
            let items = stash.items();
            let mut prefs: Prefs = if v["prefs"].is_null() { Prefs::default() } else { read(&v["prefs"]) };
            prefs.move_old(&items, &uniques, false);
            same(&at("prefs"), js(&prefs), &v["own"]);
            let before: Option<Baseline> = read(&v["before"]);
            if let Some(b) = &before { same(&at("kept"), js(b), &v["before"]) }
            let held = before.as_ref().map(|b| b.with_kinds(&items, false));
            let unid = |n: &str| m.unids[n].as_f64();
            let now = v["now"].as_i64().unwrap();
            let w = worth(&stash, &mut Prices::new(&m.book, &uniques, &m.saved, &unid), &prefs, Guard { before: held.as_deref(), now }, false);
            for (what, got) in [("lines", &w.lines), ("none", &w.unpriced_lines), ("left", &w.ignored_lines)] { same(&at(what), got.iter().map(line).collect(), &v[what]) }
            same(&at("sums"), json!([w.chaos, w.by_category, w.unpriced, w.tabs]), &json!([v["chaos"], v["cats"], v["unpriced"], v["tabChaos"]]));
            same(&at("base"), js(Baseline::of(&w)), &v["base"]);
            if let Some(b) = &before { same(&at("diff"), js(diff(b, &w, &prefs, now)), &v["diff"]) }
            for l in &w.lines { if let Some((_, why)) = l.held { seen[why as usize] += 1 } if l.released.is_some() { seen[4] += 1 } if l.mine { seen[5] += 1 } }
        }
    }
    println!("held: jump, one day, spike, drop rate; let go; yours: {seen:?}");
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
}
