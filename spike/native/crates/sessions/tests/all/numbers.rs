//! What the window works out, against today's app (goldens/sessions/numbers.golden.ts).
use crate::common;
use common::{golden, same};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::collections::HashSet;
use woke_play::areas::Rules;
use woke_sessions::deaths::Death;
use woke_sessions::history::{self, Income, Item, Line, Tone};
use woke_sessions::maps::MapRun;
use woke_sessions::night::{self, Came, Night};
use woke_sessions::rates::RateTime;
use woke_sessions::sales::{self, Sold};
use woke_sessions::spend::{self, Gain};
use woke_sessions::totals::{self, Range, Session, Unit};

fn read<T: DeserializeOwned>(v: &Value) -> T { serde_json::from_value(v.clone()).unwrap() }
fn income(rows: &[Income]) -> Value {
    rows.iter().map(|i| {
        let mut v = json!({ "at": i.at, "since": i.since, "chaos": i.chaos, "rate": i.rate, "spent": i.spent, "purchase": i.purchase, "maps": i.maps, "perHour": i.per_hour });
        if let Some((n, un)) = i.sales { (v["sales"], v["unpriced"]) = (json!(n), json!(un)) }
        v
    }).collect()
}
fn kind(i: &Item) -> Value { json!({ "kind": match i { Item::Map(_) => "map", Item::Read(_) => "read", Item::Death(_) => "death" }, "at": i.at() }) }

#[test]
fn as_today() {
    let r = Rules::poe1();
    let mut n = 0;
    for l in golden("numbers") {
        let own: Vec<MapRun> = read(&l["maps"]);
        let maps: Vec<&MapRun> = own.iter().collect();
        let gains: Vec<Gain> = read(&l["gains"]);
        let deaths: Vec<Death> = read(&l["deaths"]);
        let reads = history::income(&gains, &maps);
        same("income", n, income(&reads), &l["income"]);
        let items = history::interleave(&maps, &reads, &deaths.iter().collect::<Vec<_>>());
        let some: Vec<Item> = read::<Vec<usize>>(&l["some"]).into_iter().map(|i| items[i].clone()).collect();
        let folded: HashSet<i64> = read(&l["folded"]);
        let (lines, more) = history::with_days(&r, &some, read(&l["shown"]), &folded, &items);
        let lines: Vec<Value> = lines.iter().map(|l| match l {
            Line::Day(d) => json!({ "kind": "day", "key": format!("day:{}", d.at), "at": d.at, "maps": d.maps, "avgMs": d.avg_ms, "chaos": d.chaos, "reads": d.reads, "rate": d.rate, "div": d.div }),
            Line::Char { name, class, level, .. } => json!({ "kind": "char", "char": name, "className": class, "level": level }),
            Line::Item(i) => kind(i),
        }).collect();
        same("days", n, json!({ "lines": lines, "more": more }), &l["days"]);
        if let Some(find) = l["find"].as_u64() {
            let at = history::open_index(&some, &folded, |i| *i == some[find as usize]).map_or(-1, |i| i as i64);
            same("found", n, json!([at]), &json!([l["foundAt"]]));
        }
        let [from, to]: [i64; 2] = read(&l["between"]);
        let sum = spend::between(&gains, from, to);
        let want = &l["sum"];
        same("sum", n, json!([sum.chaos, sum.divine, sum.spent, sum.reads]), &json!([want["chaos"], want["divine"], want["spent"], want["reads"]]));
        for g in &gains {
            let rate = g.net_divine.filter(|d| *d != 0.).map(|d| g.net_chaos / d);
            assert_eq!(spend::is_spend(g.net_chaos, g.cash_chaos, rate), g.auto.is_some(), "{n} {g:?}");
        }

        let night: Night = read(&l["night"]);
        let time = match l["time"].as_str() { Some("hub") => RateTime::Hub, Some("all") => RateTime::All, _ => RateTime::Play };
        let tiles: Vec<Value> = night::tiles(&night, l["profit"].as_f64(), night.rate_ms(time) as f64).iter().map(|t| json!({ "key": t.key, "label": t.label, "value": t.value, "kind": t.shows.name() })).collect();
        same("tiles", n, json!(tiles), &l["tiles"]);
        same("out of maps", n, night::out_of_maps(&night).iter().map(|(label, ms)| json!({ "label": label, "ms": ms })).collect(), &l["outs"]);
        let farmed: Vec<(i64, f64)> = l["farmed"].as_array().unwrap().iter().map(|f| (f["startedAt"].as_i64().unwrap(), f["profit"].as_f64().unwrap())).collect();
        let next = l["next"].as_i64();
        same("farmed", n, json!([night::farming_profit(&night, next, &farmed).map(|f| json!({ "chaos": f.0, "sessions": f.1 }))]), &json!([l["farming"]]));
        let diffs: Vec<Came> = read(&l["diffs"]);
        same("best", n, json!([night::best_drop(&diffs, night.started_at, night.ended_at)]), &json!([l["best"]]));

        let sold: Vec<Sold> = l["sold"].as_array().unwrap().iter().map(|s| Sold { at: s["at"].as_i64().unwrap(), chaos: s["chaos"].as_f64() }).collect();
        let window = sales::window(&night, next, l["live"] == true);
        assert_eq!(json!([window.0, window.1]), l["window"]);
        same("sales", n, json!([sales::profit(&sold, window).map(|p| json!({ "chaos": p.chaos, "sessions": p.sales, "unpriced": p.unpriced, "from": p.words(), "perMap": true }))]), &json!([l["sales"]]));
        same("sales rows", n, income(&sales::rows(&sold, &maps)), &l["rows"]);
        same("a league's", n, income(&sales::rows(&sold, &sales::of_league(&maps, Some("A")))), &l["leagueRows"]);
        let paces: Vec<Value> = maps.iter().map(|m| history::pace(m.map_ms, Some(300_000.)).map_or(Value::Null, |p| json!({ "usualMs": p.usual_ms, "diffMs": p.diff_ms, "left": p.left, "width": p.width, "tone": match p.tone { Tone::Fast => "fast", Tone::Slow => "slow", Tone::Even => "even" } }))).collect();
        same("pace", n, json!(paces), &l["pace"]);

        let sessions: Vec<Session> = read(&l["sessions"]);
        same("sessions again", n, json!(sessions), &l["sessions"]);
        let unit = if l["unit"] == "div" { Unit::Divine(l["now"].as_f64()) } else { Unit::Small(1.) };
        same("totals", n, sessions.iter().map(|s| s.totals()).map(|t| json!({ "loot": t.loot, "cost": t.cost, "profit": t.profit })).collect(), &l["totals"]);
        same("per hour", n, json!(sessions.iter().map(|s| s.per_hour(unit, time)).collect::<Vec<_>>()), &l["rates"]);
        same("by map", n, totals::by_map(sessions.iter(), unit, time).iter().map(|t| json!({ "name": t.name, "runs": t.runs, "perMap": t.per_map, "typical": t.typical, "minutes": t.minutes, "best": t.best })).collect(), &l["tileRows"]);
        same("big drops", n, sessions.iter().map(|s| json!((0..s.runs.len()).map(|i| s.is_big_drop(i)).collect::<Vec<_>>())).collect(), &l["big"]);
        let view: Vec<Value> = [Range::Week, Range::League, Range::All].iter().map(|g| sessions.iter().filter(|s| totals::in_view(s, *g, "A", l["at"].as_i64().unwrap())).map(|s| json!(s.id)).collect()).collect();
        same("view", n, json!(view), &l["view"]);
        same("csv", n, json!(totals::csv_rows(sessions.iter().collect())), &l["csv"]);
        let mut priced = sessions;
        for u in priced.iter_mut().flat_map(|s| &mut s.runs) { if let Some(x) = u.loot.first_mut() { x.set_price(Some(33.)); x.set_price(l["price"].as_f64()) } }
        same("priced", n, json!(priced), &l["priced"]);
        n += 1;
    }
    assert!(n > 10);
}
