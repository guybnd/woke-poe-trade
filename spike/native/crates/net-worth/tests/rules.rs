//! What is kept and shown after a read, against today's app (goldens/net-worth/rules.golden.ts).
mod common;
use common::*;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};
use woke_net_worth::baseline::Diff;
use woke_net_worth::history::{Cats, History};
use woke_net_worth::inflation;
use woke_net_worth::item::Uniques;
use woke_net_worth::ledger::{self, Drawn, Filter, Goal, Group, Ledger, Point, Ran, Range};
use woke_net_worth::marks::Where;
use woke_net_worth::poe2::{self, Sync, Unit};
use woke_net_worth::price::Category;
use woke_net_worth::rates::{self, Rate, Rates};
use woke_net_worth::sale::{self, Column, Sale, Sort, Totals};
use woke_net_worth::value::{Line, Off, Worth};
use woke_play::areas::{Rules, Table};
use woke_sessions::rates::RateTime;

fn of(kind: &str) -> Vec<Value> {
    // Before any thread asks for the time.
    unsafe { std::env::set_var("TZ", "Australia/Melbourne") };
    static ALL: LazyLock<Vec<Value>> = LazyLock::new(|| lines("rules"));
    let all: Vec<Value> = ALL.iter().filter(|v| v["k"] == kind).cloned().collect();
    assert!(all.len() > 20);
    all
}
fn f(v: &Value) -> Option<f64> { v.as_f64() }
/// Without what is said by leaving it out.
fn bare(v: &Value) -> Value {
    match v {
        Value::Object(m) => Value::Object(m.iter().filter(|(_, v)| !v.is_null()).map(|(k, v)| (k.clone(), bare(v))).collect()),
        Value::Array(l) => l.iter().map(bare).collect(),
        v => v.clone(),
    }
}
fn alike(what: &str, got: Value, want: &Value) { same(what, bare(&got), &bare(want)) }
fn drawn(d: &Drawn) -> Value {
    let div = |n: Option<f64>| n.filter(|n| *n != 0.);
    json!({ "at": d.at, "div": d.div, "byCategory": Cats(d.by), "netDiv": d.net, "top": d.top, "daily": d.daily, "spentDiv": div(d.spent), "listedDiv": div(d.listed) })
}
fn group(g: &Group) -> Value { json!([g.key, g.title, g.net, g.rows.iter().map(|c| json!([c.key, c.name, c.count, c.chaos])).collect::<Vec<_>>(), g.reads]) }
fn group_today(g: &Value) -> Value { json!([g["key"], g["title"], g["netChaos"], g["lines"].as_array().unwrap().iter().map(|c| { let s = if c["dir"] == "remove" { -1. } else { 1. }; json!([c["key"], c["name"], s * f(&c["count"]).unwrap(), s * f(&c["chaos"]).unwrap()]) }).collect::<Vec<_>>(), g["reads"]]) }

#[test]
fn reads() {
    let (mut wrong, mut shifted, mut spent) = (0, 0, 0);
    for (n, v) in of("reads").iter().enumerate() {
        let (mut h, mut l, mut gains) = (History::default(), Ledger::default(), vec![]);
        for (k, s) in v["steps"].as_array().unwrap().iter().enumerate() {
            let at = |what: &str| format!("{n}/{k} {what}");
            let (when, rate, chaos) = (s["at"].as_i64().unwrap(), f(&s["rate"]), f(&s["v"]["chaos"]).unwrap());
            let cats: Cats = read(&s["v"]["byCategory"]);
            let (since, was, last) = (h.counted_read_at, h.last_divine(), h.today.points.last().map(|p| p.chaos));
            h.record(&Worth { chaos, by_category: cats.0, ..Worth::default() }, rate, when);
            let diff: Option<Diff> = read(&s["diff"]);
            if let Some(d) = &diff {
                h.last_diff = Some(d.clone());
                let g = ledger::gain_of(d, since, rate, rate.or(was));
                alike(&at("gain"), js(&g), &s["gain"]);
                ledger::add_gain(&mut gains, g);
            } else if k > 0 { shifted += 1; h.shift(last, chaos, rate, when) }
            l.add_point(Point { at: when, chaos, divine: rate, by_category: cats, net_chaos: diff.as_ref().map(|d| d.net_chaos), top: diff.as_ref().map_or(vec![], ledger::top_changes), listed: f(&s["listed"]), ..Point::default() });
            l.with_spends(&gains);
            if let Some(d) = &diff { l.add_diff(d) }
            let day = h.since_yesterday(chaos, rate, when);
            let from = h.since_day(when).map(|d| h.days[d].at);
            let today = [false, true].map(|with| { let t = inflation::today(day, &l.points, from, when, rate, with); json!({ "div": t.div, "split": t.split.map(|s| json!({ "lootDiv": s.loot, "inflationDiv": s.inflation })) }) });
            alike(&at("today"), json!([h.last_divine(), h.since_day(when), day, today]), &json!([s["lastDivine"], s["since"], s["day"], s["today"]]));
        }
        let at = |what: &str| format!("{n} {what}");
        // As it's saved, and as it's read again.
        for h in [&h, &read(&v["history"])] { alike(&at("history"), js(h), &v["history"]) }
        for l in [&l, &read(&json!({ "points": v["points"], "diffs": v["diffs"], "tabChaos": { "prev": {}, "last": {} } }))] { alike(&at("ledger"), json!([js(&l.points), js(&l.diffs)]), &json!([v["points"], v["diffs"]])) }
        alike(&at("gains"), js(&gains), &v["gains"]);
        let off: HashMap<i64, f64> = v["glitches"].as_array().unwrap().iter().map(|x| (x[0].as_i64().unwrap(), f(&x[1]).unwrap())).collect();
        wrong += off.len();
        spent += l.points.iter().filter(|p| p.spent.is_some()).count();
        assert_eq!(ledger::glitches(&l.points), off, "{n}");
        alike(&at("clean"), js(&*ledger::unglitched(&l.points)), &v["clean"]);
        let (now, divine) = (v["now"].as_i64().unwrap(), f(&v["divine"]));
        let series = Range::ALL.map(|r| ledger::series(&l.points, &h.days, r, now, divine));
        alike(&at("series"), series.iter().map(|s| s.iter().map(drawn).collect::<Vec<_>>()).collect(), &v["series"]);
        for g in v["goals"].as_array().unwrap() {
            let got = match ledger::goal(&series[3], f(&g[0]).unwrap()) { Goal::Reached => json!({ "reached": true, "days": 0 }), Goal::Days(d) => json!({ "reached": false, "days": d }), Goal::Unknown => json!({ "reached": false }) };
            alike(&at("goal"), got, &g[1]);
        }
        let moves: HashMap<i64, f64> = v["moves"].as_array().unwrap().iter().map(|x| (x[0].as_i64().unwrap(), f(&x[1]).unwrap())).collect();
        assert_eq!(inflation::by_read(&l.points), moves, "{n}");
        let runs: Vec<Ran> = v["runs"].as_array().unwrap().iter().map(|r| Ran { name: r["name"].as_str().unwrap().into(), entered_at: r["enteredAt"].as_i64().unwrap(), ms: r["mapMs"].as_i64().unwrap() }).collect();
        let groups = |v: &Value| v.as_array().unwrap().iter().map(group_today).collect::<Value>();
        same(&at("runs"), ledger::by_runs(&l.diffs, &runs, v["start"].as_i64().unwrap()).iter().map(group).collect(), &groups(&v["byRuns"]));
        same(&at("read"), ledger::by_read(&l.diffs, 4, now).iter().map(group).collect(), &groups(&v["byRead"]));
        let card = l.diffs.last().map(|d| ledger::card_changes(d, &["Divine Orb".to_string()].into_iter().collect()).into_iter().map(|(c, s)| json!([c.key, c.count * s, c.chaos * s])).collect::<Vec<_>>());
        same(&at("card"), js(card.unwrap_or_default()), &v["card"].as_array().unwrap().iter().map(|c| { let s = if c["dir"] == "remove" { -1. } else { 1. }; json!([c["key"], s * f(&c["count"]).unwrap(), s * f(&c["chaos"]).unwrap()]) }).collect());
    }
    println!("{wrong} wrong prices, {shifted} other tabs, {spent} purchases");
    assert!(wrong > 5 && shifted > 20 && spent > 20);
}

#[test]
fn rows() {
    let (mut sells, mut moved) = (0, 0);
    for (n, v) in of("lines").iter().enumerate() {
        let tab = |t: &Value| t.as_str().unwrap()[1..].parse::<u32>().unwrap();
        let rows: Vec<Line> = v["lines"].as_array().unwrap().iter().map(|l| Line {
            key: l["key"].as_str().unwrap().into(), name: l["name"].as_str().unwrap().into(), icon: "".into(), category: read(&l["category"]), count: 1., unit: 0., chaos: f(&l["chaos"]).unwrap(), tabs: l["tabIds"].as_array().unwrap().iter().map(tab).collect(),
            frame: 0, tip: "".into(), variant: None, graph: read::<Option<Vec<Option<f64>>>>(&l["graph"]).map(Arc::from), mine: l["mine"] == true, ninja: None, off: None, held: l["heldSince"].as_i64().map(|s| (s, woke_net_worth::guard::Why::Spike)), solid: None, released: None,
        }).collect();
        let g = |l: &Line| l.graph.clone().unwrap_or_else(|| Arc::from(vec![]));
        same(&format!("{n} days"), json!([rows.iter().map(|l| ledger::change_1d(&g(l))).collect::<Vec<_>>(), rows.iter().map(|l| ledger::change_7d(&g(l))).collect::<Vec<_>>()]), &json!([v["d1"], v["d7"]]));
        let mut m = ledger::moves(&rows, |l| ledger::change_1d(&g(l)));
        // Today's app hands its boxes three of them.
        m.truncate(3);
        let s = ledger::worth_selling(&rows, ledger::sell_from(f(&v["divine"])));
        (sells, moved) = (sells + s.len(), moved + m.len());
        same(&format!("{n} moves"), m.iter().map(|m| json!([rows[m.at].key, m.change, m.chaos])).collect(), &v["moves"]);
        same(&format!("{n} sell"), s.iter().map(|s| json!([rows[s.at].key, s.d1, s.d7, s.lost])).collect(), &v["sell"]);
        let q = &v["f"];
        let filter = Filter { category: serde_json::from_value::<Category>(q["cat"].clone()).ok(), tabs: q["tabs"].as_array().unwrap().iter().map(tab).collect(), query: q["query"].as_str().unwrap().into(), least: f(&q["minChaos"]).unwrap() };
        same(&format!("{n} kept"), rows.iter().filter(|l| filter.keeps(l)).map(|l| json!(l.key)).collect(), &v["kept"]);
        assert_eq!(ledger::refresh_wait(v["s"]["lastReadAt"].as_i64(), v["s"]["error"]["retryAt"].as_i64(), v["now"].as_i64().unwrap()), v["wait"].as_i64().unwrap(), "{n}");
    }
    assert!(sells > 20 && moved > 100, "{sells} {moved}");
}

#[test]
fn hours() {
    let table = || Table::read(&std::fs::read(public().join("data/poe2/areas.json")).unwrap()).unwrap();
    let (mut mapped, mut fought) = (0, 0);
    for (n, v) in of("hours").iter().enumerate() {
        let at = |what: &str| format!("{n} {what}");
        let rules = if v["poe2"] == true { Rules::poe2(Some(table())) } else { Rules::poe1() };
        let mut w = Where::new(v["from"].as_i64().unwrap());
        for text in v["log"].as_array().unwrap() {
            let text = text.as_str().unwrap();
            w.hear(&rules, &woke_feature::Line::new(text, 0, woke_clock::line_time(text), rules.in_poe2()));
        }
        let now = v["now"].as_i64().unwrap();
        let marks = w.until(now);
        let shown = |m: &[(i64, woke_play::stretch::State)]| m.iter().map(|m| json!({ "at": m.0, "s": format!("{:?}", m.1).to_lowercase() })).collect::<Value>();
        // Only runs of a kit ask for the fights, and PoE 2 has none.
        let fights = |w: &Where| if rules.in_poe2() { vec![] } else { w.fights.clone() };
        same(&at("marks"), json!([shown(&marks), w.maps, fights(&w)]), &json!([v["marks"], v["maps"], v["fights"]]));
        (mapped, fought) = (mapped + w.maps.len(), fought + fights(&w).len());
        let reads: Vec<rates::Read> = v["reads"].as_array().unwrap().iter().map(|r| (r["at"].as_i64().unwrap(), f(&r["netChaos"]))).collect();
        let from_log = v["fromLog"] == true;
        for r in v["rates"].as_array().unwrap() {
            let t = match r["t"].as_str().unwrap() { "play" => RateTime::Play, "hub" => RateTime::Hub, _ => RateTime::All };
            let got = Rates::of(&reads, &marks, now, from_log, t, &w.maps);
            for (i, key) in rates::WINDOWS.iter().enumerate() {
                let x = &r["x"][*key];
                let Rate { per_hour, chaos, rate_chaos, rate_ms, hub_chaos, hub_only_ms, hub_only, times, maps, median_map } = &got.each[i];
                same(&at(key), json!([per_hour, chaos, rate_chaos, rate_ms, hub_chaos, hub_only_ms, hub_only, times.map, times.play, times.hub, times.off, maps, median_map]),
                    &json!([x["perHour"], x["chaos"], x["rateChaos"], x["rateMs"], x["hubChaos"], x["hubOnlyMs"], x["hubOnly"], x["mapMs"], x["otherMs"], x["hubMs"], x["offMs"], x["maps"], x["medianMapMs"]]));
                assert_eq!(rates::tip(i, &got.each[i], got.from_log, t, |c| woke_net::js::num(woke_net::js::round(c))), r["tips"][i].as_str().unwrap(), "{n} {key}");
            }
            same(&at("share"), reads.windows(2).map(|w| json!(rates::share(&marks, true, t, w[0].0, w[1].0))).collect(), &r["share"]);
        }
        assert_eq!(rates::log_from(now, reads.iter().map(|r| r.0)), v["logFrom"].as_i64().unwrap(), "{n}");
        let ms = f(&v["spans"]).unwrap();
        same(&at("words"), json!([rates::short_span(ms), rates::span(ms), rates::short_span(ms / 100.)]), &v["short"]);
        w.trim(v["cut"].as_i64().unwrap());
        same(&at("trimmed"), json!([shown(&w.marks), w.maps, fights(&w)]), &v["trimmed"]);
    }
    assert!(mapped > 50 && fought > 5, "{mapped} {fought}");
}

#[test]
fn sales() {
    let uniques = Uniques::read(&data(false));
    for (n, v) in of("sales").iter().enumerate() {
        let at = |what: &str| format!("{n} {what}");
        let now = v["now"].as_i64().unwrap();
        let list: Vec<Sale> = read(&v["list"]);
        same(&at("saved"), js(&list), &v["list"]);
        let rates = sale::Rates { of: read(&v["plain"]), days: v["days"].as_array().unwrap().iter().filter_map(|d| Some((d["at"].as_i64()?, f(&d["divine"]).filter(|d| *d > 0.)?))).collect() };
        let market = |s: &Sale| sale::versus(rates.chaos(&s.price), f(&v["ninja"][&s.id]), s.stack);
        for (s, w) in list.iter().zip(v["words"].as_array().unwrap()) {
            same(&at(&s.id), json!([s.kind().id(), s.label(), s.base_label(), s.fact(), s.mods(), s.key(&uniques, false), rates.sold(s), rates.chaos(&s.price), market(s), sale::versus_words(market(s))]), w);
        }
        let range = sale::Range::read(v["range"].as_str().unwrap()).unwrap();
        let kept: Vec<&Sale> = list.iter().filter(|s| range.keeps(s.at, now)).collect();
        let ids = |l: &[&Sale]| l.iter().map(|s| json!(s.id)).collect::<Value>();
        let sum = |t: Totals| json!({ "chaos": t.chaos, "count": t.count, "unpriced": t.unpriced });
        same(&at("kept"), json!([ids(&kept), sum(Totals::of(kept.iter().copied(), &rates))]), &json!([v["kept"], v["totals"]]));
        same(&at("kinds"), sale::by_kind(&kept, &rates).iter().map(|k| json!([k.kind.id(), k.kind.label(), k.sum.chaos, k.sum.count, k.sum.unpriced, k.share, k.best.map(|b| &kept[b].id), k.best_chaos])).collect(), &v["kinds"]);
        for s in v["sorts"].as_array().unwrap() {
            let sort = Sort::read(&json!({ "key": s[0], "dir": s[1] }));
            let mut all: Vec<&Sale> = list.iter().collect();
            sort.order(&mut all, &rates, market);
            same(&at(&format!("by {} {}", s[0], s[1])), ids(&all), &s[2]);
        }
        let by = Column::ALL.into_iter().find(|c| v["next"]["key"] == c.id()).unwrap();
        same(&at("next"), Sort { by: Column::Item, up: true }.next(by).saved(), &v["next"]);
        same(&at("days"), sale::per_day(&kept, &rates, range.start(now), now).iter().map(|d| json!({ "day": d.day, "chaos": d.chaos, "count": d.count })).collect(), &v["days2"]);
        let sold: Vec<&Sale> = sale::between(&list, v["w"][0].as_i64(), v["w"][1].as_i64().unwrap()).collect();
        same(&at("between"), ids(&sold), &v["between"]);
        // What came is above 0, what went below.
        let rows: Vec<(String, f64, f64)> = v["read"].as_array().unwrap().iter().map(|r| { let s = if r["dir"] == "remove" { -1. } else { 1. }; (r["key"].as_str().unwrap().into(), s * f(&r["count"]).unwrap(), s * f(&r["chaos"]).unwrap()) }).collect();
        let left = sale::without_sold(&rows, &list.iter().collect::<Vec<_>>(), &uniques, false, |r| (&r.0, r.1), |r, part| (r.0.clone(), r.1 * part, r.2 * part));
        for ((key, count, chaos), w) in left.iter().zip(v["left"].as_array().unwrap()) {
            let near = |a: f64, b: &Value| (a.abs() - f(b).unwrap()).abs() < 1e-9 * a.abs().max(1.);
            assert!(*key == w["key"] && near(*count, &w["count"]) && near(*chaos, &w["chaos"]), "{n} {key} {count} {chaos} {w}");
        }
        assert_eq!(left.len(), v["left"].as_array().unwrap().len(), "{n}");
    }
}

#[test]
fn syncs() {
    unsafe { std::env::set_var("TZ", "Australia/Melbourne") };
    let (mut gains, mut off) = (0, 0);
    for (n, v) in of("poe2").iter().enumerate() {
        let mut points: Vec<poe2::Point> = vec![];
        for (k, s) in v["steps"].as_array().unwrap().iter().enumerate() {
            let at = |what: &str| format!("{n}/{k} {what}");
            let when = s["at"].as_i64().unwrap();
            let sync = Sync::read(s["status"].clone()).unwrap();
            let sent = s["status"]["items"].as_array().unwrap();
            assert_eq!(sync.items.len(), sent.len(), "{n}/{k}");
            let price = |i: &woke_net_worth::item::Item| { let p = &s["price"][&i.type_line]; Some((f(&p["chaos"])?, read::<Option<Vec<Option<f64>>>>(&p["graph"]).map(Arc::from))) };
            let r = poe2::value(&sync.items, price, &read(&s["mine"]), &read(&s["ignored"]));
            same(&at("lines"), r.lines.iter().map(|l| json!([l.key, l.name, l.icon, l.category, l.count, l.unit, l.chaos, l.tabs.iter().map(|t| &r.tabs[*t as usize].name).collect::<Vec<_>>(), l.frame, l.graph.as_deref(), l.mine, l.ninja, l.off.map(|o| if o == Off::Ignored { "ignored" } else { "unpriced" })])).collect(), &s["lines"]);
            same(&at("sums"), json!([r.first, [json!(r.chaos), json!(r.unpriced), json!(r.ignored), js(&r.by_kind)]]), &json!([s["first"], s["sums"]]));
            same(&at("kinds"), r.kinds.iter().map(|k| json!([k.kind, k.chaos, k.icon])).collect(), &s["kinds"]);
            same(&at("tabs"), r.tabs_by_worth().iter().map(|t| { let t = &r.tabs[*t]; json!([t.name, t.count, t.chaos]) }).collect(), &s["tabs"]);
            let (rate, divine, exalt) = (f(&s["rate"]), f(&s["divine"]), f(&s["exalt"]));
            let p = poe2::Point::of(when, &r, rate, sync.scope(), f(&s["ex"])).since(&points);
            same(&at("point"), js(&p), &s["point"]);
            let now = poe2::Point::of(when + 5, &r, None, sync.scope(), None);
            let today = poe2::gain_today(&points, &now, s["start"].as_i64().unwrap());
            gains += today.is_some() as usize;
            same(&at("today"), json!(today), &s["today"]);
            points = read(&s["points"]);
            same(&at("kept"), js(&points), &s["points"]);
            alike(&at("series"), poe2::series(&points, divine).iter().map(drawn).collect(), &s["series"]);
            let read_of = |l: Vec<rates::Read>| l.iter().map(|r| json!({ "at": r.0, "netChaos": r.1 })).collect::<Value>();
            same(&at("reads"), read_of(poe2::reads(&points)), &s["reads"]);
            same(&at("moves"), [(Unit::Divine, divine), (Unit::Exalt, exalt), (Unit::Chaos, None)].map(|(u, n)| read_of(poe2::moves(&points, u, n))).into_iter().collect(), &s["moves"]);
            let since = poe2::since_last(&points, &r, Some(when)).map(|s| json!({ "chaos": s.chaos, "changes": s.changes.iter().map(|c| json!([r.lines[c.line].key, c.count, c.chaos])).collect::<Vec<_>>() }));
            let want = if s["since"].is_null() { Value::Null } else { json!({ "chaos": s["since"]["chaos"], "changes": s["since"]["changes"].as_array().unwrap().iter().map(|c| json!([c["key"], c["delta"], c["chaos"]])).collect::<Vec<_>>() }) };
            same(&at("since"), js(since), &want);
            let st = &sync.status;
            same(&at("words"), json!([st.words(), st.resumes(when).unwrap_or_default(), st.rest(sync.items.len()), st.button(when), st.left_out(|k| if k == "gem" { "Gems".into() } else { k.into() })]), &s["words"]);
            let listed = poe2::listed(&sync);
            assert_eq!(listed.is_some(), !s["listed"].is_null(), "{n}/{k}");
            if let Some((_, l)) = listed {
                let few = |v: &Value| json!([v["id"], v["at"], v["typeLine"], v["stack"], v["price"], v["tab"]]);
                same(&at("listed"), l.iter().map(|s| few(&js(s))).collect(), &s["listed"]["listings"].as_array().unwrap().iter().map(few).collect());
            }
            off += r.ignored;
        }
    }
    assert!(gains > 40 && off > 20, "{gains} {off}");
}
/// The answer read straight from its text has what the general way has: every item of a sale's fields, old files' gaps, and what isn't an item at all.
#[test]
fn a_sync_read_from_its_text() {
    let (mut n, mut whole) = (0, 0);
    let same = |v: &Value| { let (a, b) = (Sync::of(&v.to_string()), Sync::read(v.clone())); if a.is_some() { assert_eq!(a, b, "{v}") } (a.is_some(), b) };
    for v in of("poe2") {
        for s in v["steps"].as_array().unwrap() {
            let (fast, sync) = same(&s["status"]);
            assert!(fast);
            for (h, sent) in sync.unwrap().items.iter().zip(s["status"]["items"].as_array().unwrap()) {
                let sale: sale::Sale = read(sent);
                assert_eq!(sale::Sale { at: h.sale.at, price: h.sale.price.clone(), tab: h.sale.tab.clone(), ..sale }, h.sale);
                n += 1;
            }
        }
    }
    assert!(n > 200, "{n}");
    let full = json!({ "id": "1", "name": "A", "typeLine": "B", "baseType": "C", "frameType": 3, "icon": "i", "stack": 2, "ilvl": 80, "corrupted": true, "gemLevel": 20, "quality": 19.5, "mapTier": 3, "links": 6, "tip": { "z": [1, 0.1] }, "tab": "T", "x": 1, "y": 2, "ask": { "amount": 0.3, "currency": "divine" }, "indexed": 5, "readAt": 6, "category": "gem", "later": { "a": 1 } });
    let reply = |items: Value| json!({ "league": "L", "readAt": 7, "items": items });
    let (fast, s) = same(&reply(json!([full, {}, { "id": 5, "stack": null, "tab": null, "ask": "x", "x": "y", "frameType": 5.0 }])));
    let h = &s.as_ref().unwrap().items[0];
    assert_eq!({ let sale: sale::Sale = read(&full); sale::Sale { at: 5, price: sale::Price::new(0.3, "divine"), tab: h.sale.tab.clone(), ..sale } }, h.sale);
    whole += fast as usize;
    // The general way skips those; the quick one leaves it all to that.
    for odd in [json!([full, 7]), json!([null, full]), json!({}), json!(null)] { let (fast, s) = same(&reply(odd.clone())); assert!(!fast, "{odd}"); assert_eq!(s.map(|s| s.items.len()), odd.as_array().map(|_| 1), "{odd}") }
    for v in [json!({ "off": true }), json!({ "league": "L", "statusOnly": true, "running": true }), json!(null), json!({ "league": null, "items": [] })] { assert!(!same(&v).0, "{v}") }
    assert_eq!(whole, 1);
}

/// Before there is anything to show, it says what to do, or why nothing came and when it can try again.
#[test]
fn the_first_read_says_where_it_stands() {
    use woke_net_worth::poe2::{Start, Sync};
    let now = 1_000_000_000_000_i64;
    let at = |more: Value| {
        let mut v = json!({ "league": "Test", "readAt": null, "running": false, "phase": null, "progress": null, "waiting": 0, "unseen": 0, "error": null, "excluded": [], "nextSyncAt": null, "resumeAt": null, "readOnce": [], "items": [], "tabChoice": null });
        for (k, x) in more.as_object().unwrap() { v[k] = x.clone() }
        Sync::read(v).unwrap()
    };
    let said = |s: &Sync, signed: Option<bool>| { let (lead, more) = s.start(signed).words(&s.status, now); format!("{lead}|{}", more.join("|")) };
    assert_eq!(at(json!({})).start(Some(true)), Start::Never);
    // Not known yet whether you are signed in: it doesn't say you aren't.
    assert_eq!(at(json!({})).start(None), Start::Never);
    assert_eq!(at(json!({})).start(Some(false)), Start::SignIn);
    assert_eq!(at(json!({ "error": { "kind": "signed-out", "message": "x", "retryAt": null } })).start(None), Start::SignIn);
    // Signed in since: it can be read.
    assert_eq!(at(json!({ "error": { "kind": "signed-out", "message": "x", "retryAt": null } })).start(Some(true)), Start::Never);
    assert_eq!(at(json!({ "running": true })).start(Some(true)), Start::Reading);
    let none = at(json!({ "readAt": now - 60_000, "nextSyncAt": now + 14 * 60_000, "excluded": ["nonunique"] }));
    assert_eq!(none.start(Some(true)), Start::Nothing);
    let words = said(&none, Some(true));
    for has in ["public", "a while to be listed", "Rare and magic gear", "in 14 min"] { assert!(words.contains(has), "{has}: {words}") }
    // Known only while the app runs: after a start the site's own count tells what is missing.
    let item = json!({ "id": "1", "typeLine": "Divine Orb", "frameType": 5, "category": "currency", "stack": 1, "tab": "a" });
    let some = at(json!({ "readAt": now, "listed": 31, "readOnce": [], "items": [item] }));
    assert_eq!((some.status.unseen, some.status.rest(1)), (30, "30 items not seen (too many alike to list)".into()));
    assert_eq!(at(json!({ "readAt": now, "listed": 31, "readOnce": [], "excluded": ["gem"], "items": [item] })).status.unseen, 0, "listed with other kinds than now");
    let slow = at(json!({ "error": { "kind": "rate-limited", "message": "slow", "retryAt": now + 9 * 60_000 } }));
    assert!(said(&slow, Some(true)).contains("in 9 min"));
    let broke = at(json!({ "error": { "kind": "failed", "message": "It didn't answer.", "retryAt": null } }));
    assert!(said(&broke, Some(true)).starts_with("It didn't answer|"));
}

#[test]
fn dump_tabs_start_out() {
    use woke_net_worth::poe2::is_dump;
    for t in ["Dump", "dump 2", "My Dumps", "maps-dump", "~b/o 14 exalted", "~price 1 divine"] { assert!(is_dump(t), "{t}") }
    for t in ["Money", "Trumpdumbs", "", "Sump", "~pricey"] { assert!(!is_dump(t), "{t}") }
}
