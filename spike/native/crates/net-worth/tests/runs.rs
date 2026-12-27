//! Your listings, your runs and the dock's number, against today's app (goldens/net-worth/runs.golden.ts).
mod common;
use common::*;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::LazyLock;
use woke_net::trade::listing::{Listing, StashSpot};
use woke_net_worth::glance::{Glance, Shows, since};
use woke_net_worth::listed::{self, Check, Cheapest, Counted, Listed, Ninja, Read, Target, Totals, Trust};
use woke_net_worth::marks::Times;
use woke_net_worth::outside;
use woke_net_worth::runs::{self, By, Compared, Run, Runs};
use woke_net_worth::sale::{Rates, Sale};
use woke_net_worth::summary::{self, Came};
use woke_sessions::rates::{MIN_RUN, RateTime, per_hour};

fn of(kind: &str) -> Vec<Value> {
    // Before any thread asks for the time.
    unsafe { std::env::set_var("TZ", "Australia/Melbourne") };
    static ALL: LazyLock<Vec<Value>> = LazyLock::new(|| lines("runs"));
    let all: Vec<Value> = ALL.iter().filter(|v| v["k"] == kind).cloned().collect();
    assert!(!all.is_empty());
    all
}
fn f(v: &Value) -> Option<f64> { v.as_f64() }
/// Without what is said by leaving it out: nothing, no, an empty list.
fn bare(v: &Value) -> Value {
    match v {
        Value::Object(m) => Value::Object(m.iter().filter(|(_, v)| !v.is_null() && **v != json!(false) && **v != json!([]) && **v != json!({})).map(|(k, v)| (k.clone(), bare(v))).collect()),
        Value::Array(l) => l.iter().map(bare).collect(),
        v => v.clone(),
    }
}
/// Sums of the same numbers in another order.
fn near(v: &Value) -> Value {
    match v {
        Value::Number(n) => { let x = n.as_f64().unwrap(); if x.abs() < 1e-9 { json!(0.) } else { json!(format!("{x:.9e}").parse::<f64>().unwrap()) } }
        Value::Array(l) => l.iter().map(near).collect(),
        Value::Object(m) => Value::Object(m.iter().map(|(k, v)| (k.clone(), near(v))).collect()),
        v => v.clone(),
    }
}
fn alike(what: &str, got: Value, want: &Value) { same(what, near(&bare(&got)), &near(&bare(want))) }
fn time(v: &Value) -> RateTime { match v.as_str().unwrap() { "play" => RateTime::Play, "hub" => RateTime::Hub, _ => RateTime::All } }

#[test]
fn listings() {
    let (mut sold, mut merged) = (0, 0);
    for (n, v) in of("listed").iter().enumerate() {
        let at = |what: &str| format!("{n} {what}");
        let now = v["now"].as_i64().unwrap();
        let rates = Rates { of: read(&v["plain"]), days: vec![read(&v["days"])] };
        let sales: Vec<Sale> = read(&v["sales"]);
        let mut doc = Listed::default();
        for r in v["reads"].as_array().unwrap() {
            doc = doc.merge("L", read::<Read>(&r["read"]));
            merged += doc.more as usize;
            alike(&at("merged"), js(&doc), &r["doc"]);
            assert_eq!(read::<Listed>(&r["doc"]), doc, "{n}");
        }
        assert!(doc.known() && !doc.clone().of("X").known());
        let ninja = |l: &Sale| { let p = &v["ninja"][&l.id]; Some(Ninja { chaos: f(&p["chaos"])?, thin: p["thin"] == true, ..Ninja::default() }) };
        let mut rows = listed::rows(&doc, &sales, &rates, ninja, now, f(&v["stale"]).unwrap());
        sold += doc.listings.len() - rows.len();
        alike(&at("rows"), rows.iter().map(|r| json!([doc.listings[r.at].id, r.first, r.age, r.stale, r.chaos, r.ninja, r.versus, r.trust.map(|t| if t == Trust::Sure { "sure" } else { "rough" }), r.thin, r.worth(), listed::age(r.age)])).collect(), &v["rows"]);
        let t = Totals::of(&rows);
        alike(&at("totals"), json!({ "count": t.count, "askChaos": t.asks, "worthChaos": t.worth, "stale": t.stale, "staleChaos": t.stale_chaos, "unpriced": t.unpriced }), &v["totals"]);
        listed::sort(&mut rows);
        same(&at("sorted"), rows.iter().map(|r| json!(doc.listings[r.at].id)).collect(), &v["sorted"]);
        alike(&at("at"), json!(doc.at_times(&sales, &rates, |l| l.stack * 3., &read::<Vec<i64>>(&v["times"]))), &v["at"]);
        let g: listed::Glance = read(&v["glance"]);
        same(&at("glance as saved"), js(&g), &v["glance"]);
        if g.items.first().is_some_and(|i| i.price.is_some()) { assert_eq!(listed::Glance::of(&doc), g, "{n}") }
        let (worth, out): (Counted, HashSet<String>) = (read(&v["worth"]), read(&v["outIds"]));
        alike(&at("total"), json!([g.stale(&sales, now, f(&v["stale"]).unwrap(), &out), g.total(&worth, &sales, Some(190.), &out)]), &json!([v["staleN"], v["total"]]));
        for c in v["checks"].as_array().unwrap() {
            let l: Sale = read(&c["l"]);
            let gem = c["gem"]["option"].as_str().zip(c["gem"]["discriminator"].as_str());
            alike(&at("query"), json!([listed::can_check(&l), listed::is_rough(&l), listed::cheapest_query(&l, gem)]), &json!([c["can"], c["rough"], c["q"]]));
            let check: Check = read(&c["c"]);
            alike(&at("check as saved"), js(&check), &c["c"]);
            assert_eq!(check.words(), c["text"].as_str().unwrap());
            // Ranked with the total it came to: the same again.
            let asked: Vec<listed::Asked> = c["asked"].as_array().unwrap().iter().map(|a| (f(&a["chaosEach"]), a["mine"] == true)).collect();
            let own = asked.iter().filter(|a| a.1).count() as f64;
            for all in [false, true] {
                let got = listed::rank(&l, f(&c["mine"]).unwrap(), &asked, check.total + own, all, check.at);
                assert_eq!((got.cheaper, &got.asks, got.total, got.rough, &got.price), (check.cheaper, &check.asks, check.total, check.rough, &check.price), "{n}");
                if got.more == check.more { assert_eq!(got, check) }
            }
        }
        if v["ch"].is_null() { continue }
        let ch: Cheapest = read(&v["ch"]);
        alike(&at("checks"), js(&ch), &v["ch"]);
    }
    assert!(sold > 30 && merged > 100, "{sold} {merged}");
    // The newest three hundred.
    let mut c = Cheapest::default();
    for i in 0..310 { c.keep("L", &format!("{i}"), Check { at: i, ..Check::default() }); c.set("L", &format!("{i}"), Some(Target { at: i, ..Target::default() })) }
    assert!(c.checks.len() == 300 && c.targets.len() == 300 && !c.checks.contains_key("9") && c.targets.contains_key("10"));
    c.set("L", "10", None);
    assert_eq!(c.targets.len(), 299);
    c.keep("X", "1", Check::default());
    assert!(c.checks.len() == 1 && c.targets.is_empty());
}

#[test]
fn what_the_site_sends() {
    let v = &of("words")[0];
    for (i, w) in v["ordinals"].as_array().unwrap().iter().enumerate() { assert_eq!(listed::ordinal(i), w.as_str().unwrap()) }
    same("own", listed::own_query("A#1"), &v["own"]);
    for (n, x) in v["sent"].as_array().unwrap().iter().enumerate() {
        let r = &x["f"];
        let l = Listing {
            id: "listing".into(), indexed_at: r["indexedAt"].as_str().map(Into::into), has_fee: r["hasFee"] == true, price_amount: f(&r["priceAmount"]).unwrap(), price_currency: r["priceCurrency"].as_str().unwrap().into(), stack_size: f(&r["stackSize"]),
            stash: r["stash"]["name"].as_str().map(|n| StashSpot { name: n.into(), x: f(&r["stash"]["x"]), y: f(&r["stash"]["y"]) }), listed_item: r["listedItem"].clone().into(), ..Listing::default()
        };
        alike(&format!("{n}"), js(listed::listing(&l)), &x["l"]);
    }
}

fn compared(c: &Compared) -> Value {
    json!({ "id": c.id, "name": c.name, "count": c.count, "craft": c.craft, "startAt": c.start_at, "ms": c.ms, "maps": c.maps, "fights": c.fights, "runs": c.runs(), "profitChaos": c.profit, "perMapChaos": c.per_map, "perHourChaos": c.per_hour, "costPerMapChaos": c.cost_per_map,
        "top": c.top, "perMapNoTopChaos": c.without_top, "sample": c.small.map(|s| json!({ "few": s.few, "share": s.share })) })
}

#[test]
fn strategy_runs() {
    let (mut done, mut tips, mut carried): (Vec<Run>, usize, usize) = (vec![], 0, 0);
    for (n, v) in of("run").iter().enumerate() {
        let at = |what: &str| format!("{n} {what}");
        let run: Run = read(&v["run"]);
        alike(&at("saved"), js(&run), &v["run"]);
        // Built again from its reads.
        let mut again: Run = read(&v["empty"]);
        assert_eq!(js(&Run { kind: again.kind.clone(), ..Run::new(again.id.clone(), "L", &again.name, again.start_at) }), js(&again));
        let diffs: Vec<woke_net_worth::baseline::Diff> = read(&v["diffs"]);
        again.take_all(&diffs);
        if again.tally_at == run.tally_at { alike(&at("tally"), json!([again.tally, again.arrivals, again.tally_partial]), &json!([v["run"]["tally"], v["run"].get("arrivals").cloned().unwrap_or(json!([])), v["run"]["tallyPartial"]])) }
        let now = v["now"].as_i64().unwrap();
        let points: Vec<woke_net_worth::ledger::Point> = read(&v["points"]);
        let sales: Vec<Sale> = read(&v["sales"]);
        let rates = Rates { of: read(&v["plain"]), days: vec![] };
        let kit = |_: Option<&str>, name: &str| f(&v["kit"][name]);
        let mut live = run.clone();
        live.relive(&kit);
        alike(&at("live"), js(&live.costs), &v["relived"]);
        let o = outside::of(&run, &sales, &rates);
        let row = |r: &outside::Row| json!([r.item.id, r.chaos, r.before, r.collected, r.out, r.edited]);
        carried += o.held.iter().filter(|h| h.carried).count();
        alike(&at("outside"), json!({ "listed": o.listed.iter().map(row).collect::<Vec<_>>(), "sold": o.sold.iter().map(row).collect::<Vec<_>>(), "held": o.held.iter().map(|h| json!([h.item.id, h.left, h.read, h.chaos, h.carried, h.out, h.edited])).collect::<Vec<_>>(),
            "sums": [o.held_chaos, o.listed_chaos, o.waiting_chaos, o.before_chaos, o.left_out, o.left_out_collected, o.unpriced as f64, o.faustus()] }), &v["outside"]);
        alike(&at("before"), o.before_by_key().iter().map(|(k, x)| json!([k, x.0, x.1])).collect(), &v["byKey"]);
        let also: Vec<&str> = v["also"].as_array().unwrap().iter().map(|a| a.as_str().unwrap()).collect();
        let (maps, fights) = (f(&v["maps"]).unwrap(), f(&v["fights"]).unwrap());
        let t = run.totals(&points, maps, fights, now, &also, o.sums());
        alike(&at("totals"), json!({ "stashChaos": t.stash, "costChaos": t.cost, "takenOverChaos": t.taken_over, "onceChaos": t.once, "beforeChaos": t.before, "profitChaos": t.profit, "faustusChaos": t.faustus, "totalChaos": t.total(), "leftOutChaos": t.left_out, "editChaos": t.edits, "manualChaos": t.manual,
            "maps": t.maps, "fights": t.fights, "runs": t.runs(), "perMapChaos": t.per_map, "costPerMapChaos": t.cost_per_map, "ms": t.ms, "perHourChaos": t.per_hour }), &v["totals"]);
        alike(&at("stash"), json!(run.stash(&points[points.len() - v["old"].as_u64().unwrap() as usize..])), &v["stash"]);
        alike(&at("top"), js(run.top_drop()), &v["top"]);
        let rows = run.rows();
        let few = |l: &[(&str, &runs::Tally)]| l.iter().map(|(k, t)| json!([k, t.chaos(), t.net()])).collect::<Vec<_>>();
        alike(&at("rows"), json!({ "used": few(&rows.used), "came": few(&rows.came), "made": few(&rows.made) }), &v["rows"]);
        alike(&at("worth"), run.tally.iter().map(|(k, t)| json!(t.worth(run.edits.get(&outside::of_tally(k))))).collect(), &v["worth"]);
        alike(&at("left"), run.costs.iter().map(|c| json!(c.left(maps + fights))).collect(), &v["left"]);
        let listings = run.faustus.as_ref().map_or(vec![], |f| f.listings.clone());
        same(&at("start"), json!(outside::at_start(&listings, &read(&v["seen"]), run.start_at)), &v["startIds"]);
        let (held, waiting) = outside::left_over(&run, &sales, &rates);
        alike(&at("over"), json!([held, waiting]), &json!([v["over"].get("carried").cloned().unwrap_or(json!([])), v["over"].get("carriedSales").cloned().unwrap_or(json!([]))]));
        alike(&at("gap"), js(run.with_gap(&diffs, points.last().unwrap().at)), &v["gap"]);
        let (split, rt): (Option<Times>, _) = (read(&v["time"]), time(&v["rateTime"]));
        alike(&at("rated"), json!(per_hour(t.profit, runs::rated_ms(split, t.ms, rt, run.craft()), MIN_RUN)), &v["rated"]);
        assert_eq!(json!(run.counts(Some((5., 1.)))), even(&v["shown"]), "{n}");
        assert_eq!(done.len(), v["doneN"].as_u64().unwrap() as usize);
        let came = Came { profit: t.profit, per_map: t.per_map, per_hour: t.per_hour, cost_per_map: t.cost_per_map, runs: t.runs(), time: split };
        let s = summary::summarize(&run, &done, read(&v["mapRuns"]), &came, rt, &also, &|c| format!("{}c", woke_net::js::num(woke_net::js::round(c))));
        tips += s.tips.len();
        let drops: Vec<Value> = s.drops.iter().map(|d| json!({ "key": d.key, "name": d.name, "icon": d.icon, "count": d.count, "chaos": d.chaos, "out": d.out, "edited": d.edited, "manualId": d.manual })).collect();
        let said: Vec<Value> = s.tips.iter().map(|t| json!({ "id": t.id, "lead": t.lead, "text": t.text })).collect();
        alike(&at("summary"), json!({ "usual": s.usual.as_ref().map(compared), "drops": drops, "avg": s.average, "med": s.median, "deaths": s.deaths, "spent": s.spent, "ret": s.returned, "on": s.spent_on, "tips": said }), &v["summary"]);
        if run.stopped_at.is_some() { done.insert(0, run) }
    }
    assert!(tips > 100 && carried > 10, "{tips} {carried}");
    let v = &of("past")[0];
    assert_eq!(done, read::<Vec<Run>>(&v["done"]));
    for c in v["cmp"].as_array().unwrap() {
        let rows = runs::compare(&done, time(&c["t"]), c["by"] == true, &[]);
        alike("past", rows.iter().map(compared).collect(), &c["rows"]);
        for (by, want) in By::ALL.into_iter().zip(c["sorts"].as_array().unwrap()) {
            let mut rows = rows.clone();
            by.sort(&mut rows);
            same(by.id(), rows.iter().map(|r| json!(r.id)).collect(), want);
        }
    }
    let doc: Runs = read(&json!({ "live": { "id": 1 }, "done": v["done"] }));
    assert!(doc.live.is_none() && doc.done.len() == v["clean"].as_u64().unwrap() as usize);
    for x in v["special"].as_array().unwrap() { let name = x[0].as_str().unwrap(); assert_eq!(json!([name, runs::is_special_map(name), runs::is_map_cost(name, None)]), *x) }
    for x in v["labels"].as_array().unwrap() { let (m, k) = (f(&x[0]).unwrap(), f(&x[1]).unwrap()); assert_eq!(json!([runs::count_label(m, k), runs::unit_of(m, k)]), json!([x[2], x[3]])) }
}

#[test]
fn the_dock() {
    for (n, v) in of("dock").iter().enumerate() {
        let g: Glance = read(&v["g"]);
        alike(&format!("{n} saved"), js(&g), &v["g"]);
        let now = v["now"].as_i64().unwrap();
        let (label, tip) = since(g.today_from.as_deref(), g.at);
        same(&format!("{n} since"), json!({ "label": label, "tip": tip }), &v["since"]);
        for (s, w) in Shows::ALL.into_iter().zip(v["shown"].as_array().unwrap()) {
            let text = g.words(s, now).map(|(text, up)| json!({ "text": text, "tone": up.map(|u| if u { "up" } else { "down" }) }));
            same(&format!("{n} {}", s.id()), json!([text, g.label(s, now), s.next(true).id(), s.next(false).id()]), w);
        }
    }
}
