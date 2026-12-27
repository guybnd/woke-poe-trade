//! League mechanics against today's app (goldens/mechanics), both games.
use serde_json::{Value, json};
use std::io::{BufRead, BufReader};
use std::path::Path;
use woke_feature::log::Line;
use woke_mechanics::betrayal::{self, Advice};
use woke_mechanics::rows::{Price, Rank, Row, Shown, prices, rows, scarabs};
use woke_mechanics::table::{Of, beast, table};
use woke_mechanics::zone::Zone;
use woke_net::prices::book::PriceBook;

fn lines(name: &str) -> Vec<Value> {
    let file = std::fs::File::open(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../goldens/mechanics/{name}.ndjson.gz"))).expect("goldens");
    BufReader::new(flate2::read::GzDecoder::new(file)).lines().map(|l| serde_json::from_str(&l.unwrap()).unwrap()).collect()
}
/// 1 and 1.0 are the same to today's app.
fn even(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64().unwrap() + 0.),
        Value::Array(l) => l.iter().map(even).collect(),
        Value::Object(o) => o.iter().map(|(k, v)| (k.clone(), even(v))).collect(),
        v => v.clone(),
    }
}
fn same(what: &str, got: Value, want: &Value) {
    let (got, want) = (even(&got), even(want));
    if got == want { return }
    if let (Some(g), Some(w)) = (got.as_array(), want.as_array()) { for (i, (g, w)) in g.iter().zip(w).enumerate() { assert_eq!(g, w, "{what}[{i}]") } }
    panic!("{what}\n got {got}\nwant {want}")
}
fn texts(v: &Value) -> Vec<String> { v.as_array().unwrap().iter().map(|s| s.as_str().unwrap().into()).collect() }

fn betrayal_of(what: &str, b: &Value, all: &[Price]) {
    let stars = texts(&b["config"]["betrayalStars"]);
    let slots = betrayal::slots(all, &stars, |k| b["config"]["betrayalOverrides"][k].as_str().map(Into::into));
    let got = slots.iter().map(|s| { let w = s.worth.as_ref(); json!([s.key(), s.reward, betrayal::reward_first(&s.reward), s.chaos(), w.map(|w| &w.best), w.map(|w| w.most), w.map(|w| w.count), s.starred, s.hot]) }).collect();
    same(&format!("{what} slots"), got, &b["slots"]);
    same(&format!("{what} card"), betrayal::top(&slots).iter().map(|s| json!(s.key())).collect(), &b["glance"]);
    for d in 0..4 { same(&format!("{what} division {d}"), betrayal::of_division(&slots, d).iter().map(|s| json!(s.member)).collect(), &b["division"][d]) }
    let goals = betrayal::goals(&stars);
    let at = |m: &str| b["config"]["betrayalAt"][m].as_u64().map(|d| d as usize);
    let got = goals.iter().map(|g| { let now = at(&g.member); json!([g.member, g.division, now == Some(g.division), now.map_or("where now?".into(), |d| format!("now {}", betrayal::divisions()[d].0))]) }).collect();
    same(&format!("{what} goals"), got, &b["goals"]);
    let got = betrayal::members().map(|m| { let (a, text) = betrayal::advice(m, &goals, at); json!([match a { Advice::Move => "move", Advice::Keep => "keep", Advice::Any => "any" }, text]) }).collect();
    // Cut by the owner: what to do with one who stays, and with one who holds a wanted slot.
    let want = b["advice"].as_array().unwrap().iter().map(|a| match a[0].as_str() { Some("keep") => json!(["keep", ""]), Some("execute") => json!(["any", "Not part of a goal: Interrogate, or take whatever pays most now."]), _ => a.clone() }).collect();
    same(&format!("{what} advice"), got, &want);
}
fn game(poe2: bool) {
    let all = lines(if poe2 { "poe2" } else { "poe1" });
    let (last, cases) = all.split_last().unwrap();
    let t = table(poe2);
    let mut shown = 0;
    for (n, c) in cases.iter().enumerate() {
        let list = prices(&PriceBook::read(c["text"].as_str().unwrap().into(), "Here", poe2, 1.).unwrap());
        assert_eq!(c["mechs"].as_array().unwrap().len(), t.mechanics.len());
        for (m, want) in t.mechanics.iter().zip(c["mechs"].as_array().unwrap()) {
            let what = format!("case {n}, {}", m.id);
            assert_eq!(want["id"], m.id.as_str());
            let picked = want["picked"].as_str();
            let base = |r: &Row, kind: Option<&str>| vec![json!(&*r.of.name), json!(&*r.of.kind), json!(&*r.of.variant), json!(r.chaos), json!(r.tag), json!(kind), json!(r.short), json!(r.of.guess)];
            let got = m.groups.iter().map(|g| {
                let s = Shown::of(g, &list, c["skip"] == true, picked, poe2);
                shown += s.rows.len();
                let rows: Vec<Value> = s.rows.iter().enumerate().map(|(i, r)| {
                    let mut l = base(r, r.kind.map(|k| &*k.id));
                    l.push(json!(s.rank(i).map(|r| match r { Rank::Best => "best", Rank::Next => "next" })));
                    l.push(json!((s.bar(i) * 1000.).round()));
                    l.push(json!(r.of.thin(poe2).is_some()));
                    json!(l)
                }).collect();
                json!({ "thinOnly": s.only_thin, "rows": rows })
            }).collect();
            let mut groups = want["groups"].clone();
            for r in groups.as_array_mut().unwrap().iter_mut().flat_map(|g| g["rows"].as_array_mut().unwrap()) {
                let share: f32 = r[9].as_str().unwrap().trim_end_matches('%').parse().unwrap();
                r[9] = json!((share / 100. * 1000.).round());
            }
            same(&what, got, &groups);
            same(&format!("{what} scarabs"), scarabs(m, &list).iter().map(|r| json!(base(r, None))).collect(), &want["scarabs"]);
        }
        if !poe2 {
            let vendors = t.find("expedition").unwrap();
            same(&format!("case {n} weeks"), rows(&vendors.groups[0], &list, |_| false).iter().map(|r| json!([&*r.of.name, r.of.week()])).collect(), &c["expedition"]);
            betrayal_of(&format!("case {n}"), &c["betrayal"], &list);
        }
    }
    assert!(shown > 500, "{shown}");
    for (n, log) in last["logs"].as_array().unwrap().iter().enumerate() {
        let mut z = Zone::default();
        for (i, l) in log.as_array().unwrap().iter().enumerate() {
            let line = Line::new(l[0].as_str().unwrap(), 0, None, poe2);
            z.hear(t, &line.text, line.said.as_ref());
            assert_eq!(json!([z.mechanic, z.vendor]), json!([l[1], l[2]]), "log {n}, line {i}: {}", l[0]);
        }
    }
    for z in last["zones"].as_array().unwrap() { assert_eq!(json!(t.at(z[0].as_str().unwrap()).map(|m| &m.id)), z[1], "{}", z[0]) }
}
#[test]
fn poe1_as_today() { game(false) }
#[test]
fn poe2_as_today() { game(true) }

#[test]
fn every_table_is_whole() {
    for poe2 in [false, true] {
        let t = table(poe2);
        for m in &t.mechanics { assert!(m.tips.iter().all(|t| !t.is_empty()) && !m.guide.when.is_empty() && (m.icon.is_some() || !m.items.is_empty() || m.id == "covens"), "{}", m.id) }
        for id in t.speakers.values() { assert!(t.find(id).is_some(), "{id}") }
    }
    let kinds = &table(false).find("bestiary").unwrap().groups[0];
    assert_eq!((kinds.of, kinds.kinds.len()), (Some(Of::Beast), 4));
    assert_eq!(beast("Black Morrigan"), beast("Black Mórrigan"));
    assert_eq!((beast("Ursine"), beast("Woods Ursa")), (None, Some(("Ursa", "The Wilds"))));
    assert_eq!((table(false).members.len(), table(false).divisions.len()), (17, 4));
}
