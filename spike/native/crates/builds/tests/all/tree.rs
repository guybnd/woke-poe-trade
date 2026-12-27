//! The passive trees and what's in them, against today's (goldens/builds/tree.golden.ts).
use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use woke_builds::passives::*;
use woke_builds::totals::{Group, Total, matching, totals};
use woke_builds::{jewels, passives};
use woke_pob::parse::details;

fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..") }
fn golden(name: &str) -> Value { serde_json::from_reader(flate2::read::GzDecoder::new(std::fs::File::open(root().join("spike/native/goldens/builds").join(name)).unwrap())).unwrap() }
fn kind(k: Kind) -> String { format!("{k:?}").to_lowercase() }
/// Whole numbers say no ".0", as in the goldens.
fn n(x: f64) -> Value { if x.fract() == 0. { json!(x as i64) } else { json!(x) } }
fn flat(v: &Arc<Node>) -> Value { json!([v.id, n(v.x), n(v.y), kind(v.kind), v.name, v.stats, v.out, v.icon, v.group, n(v.radius), n(v.angle), v.asc, v.placed]) }
fn view(v: &Value) -> View { View { zoom: v["zoom"].as_f64().unwrap(), ox: v["ox"].as_f64().unwrap(), oy: v["oy"].as_f64().unwrap() } }
/// The groups with rows, in order.
fn grouped(all: &[Total]) -> Vec<(&'static str, Vec<&Total>)> { Group::ALL.iter().map(|(g, name)| (*name, all.iter().filter(|t| t.group == *g).collect::<Vec<_>>())).filter(|g| !g.1.is_empty()).collect() }
fn sums(all: Vec<Total>, lit: impl Fn(&str) -> Vec<u64>, q: &str) -> Value {
    let low = q.trim().to_lowercase();
    json!({
        "all": grouped(&all).into_iter().map(|(g, rows)| json!([g, rows.iter().map(|t| json!([t.amount, t.text, t.search, t.ids])).collect::<Vec<_>>()])).collect::<Vec<_>>(),
        "q": q, "left": grouped(&all.iter().filter(|t| t.fits(&low)).cloned().collect::<Vec<_>>()).iter().map(|g| g.1.len()).collect::<Vec<_>>(), "lit": lit(q),
    })
}
/// Equal, but for the last digits of a sum.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => { let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap()); (x - y).abs() <= 1e-9 * x.abs().max(1.) }
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(x, y)| same(x, y)),
        (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(k, x)| y.get(k).is_some_and(|y| same(x, y))),
        _ => a == b,
    }
}
fn check(wrong: &mut Vec<String>, i: usize, ours: Value, today: &Value) {
    for (k, v) in ours.as_object().unwrap() { if !same(v, &today[k]) { let s = |v: &Value| v.to_string().chars().take(1500).collect::<String>(); wrong.push(format!("{i} {k}\n  ours  {}\n  today {}", s(v), s(&today[k]))) } }
}
fn done(wrong: Vec<String>) { assert!(wrong.is_empty(), "{} differ\n{}", wrong.len(), wrong[..wrong.len().min(5)].join("\n")) }

#[test]
fn poe1() {
    let all = golden("tree-poe1.json.gz");
    let p = Passives::load(&root().join("renderer/public"), false).unwrap();
    assert_eq!(json!(p.jewel_slots), all["slots"]);
    let (none, mut wrong) = (Owner::default(), vec![]);
    for (i, c) in all["cases"].as_array().unwrap().iter().enumerate() {
        let d = details(c["xml"].as_str().unwrap());
        let (from, to) = (&d.trees[0], &d.trees[1]);
        let (was, ids): (Vec<u64>, Vec<u64>) = (from.ids().collect(), to.ids().collect());
        let taken: HashSet<u64> = ids.iter().copied().collect();
        // Said twice, the last one's in it.
        let grown = p.clusters.as_ref().unwrap().grow(&p.nodes, &|id| to.sockets.iter().rev().find(|s| s.node as u64 == id).map(|s| s.item.clone()), p.art.groups.len());
        let mut art = p.art.clone();
        art.groups.extend(grown.groups.iter().cloned());
        let placed = place_ascendancies(&p.nodes, &taken, &art, false);
        let mut nodes = p.nodes.clone();
        for n in grown.nodes.iter().chain(&placed.nodes) { nodes.insert(n.id, n.clone()); }
        let js: Vec<_> = jewels::socketed(&to.sockets).into_iter().filter(|j| taken.contains(&j.node)).collect();
        let of = |n: &Arc<Node>| match js.iter().find(|j| j.node == n.id) { Some(j) => Arc::new(Node { stats: jewels::stats(&j.item), ..(**n).clone() }), None => p.with_mastery(n, &to.masteries) };
        let groups = |g: &[(f64, f64, String, i64)]| g.iter().map(|g| json!([n(g.0), n(g.1), g.2, g.3])).collect::<Vec<_>>();
        let df = diff(Some(&nodes), &was, &ids, &none);
        let area = fit_box(ids.iter().chain(&was).filter_map(|id| nodes.get(id)), 900.).unwrap();
        let read: Vec<_> = ids.iter().filter_map(|id| nodes.get(id)).map(of).collect();
        let every: Vec<_> = nodes.values().map(of).collect();
        check(&mut wrong, i, json!({
            "grown": [grown.nodes.iter().map(flat).collect::<Vec<_>>(), groups(&grown.groups)],
            "placed": [placed.nodes.iter().map(flat).collect::<Vec<_>>(), groups(&placed.groups), placed.bubbles.iter().map(|b| (b.x, b.y, b.r)).collect::<Vec<_>>()],
            "inTree": place_ascendancies(&p.nodes, &taken, &p.art, true).bubbles.len(),
            "diff": [json!(df.added), json!(df.removed), json!(df.added_asc), json!(df.added_names.iter().map(|n| n.id).collect::<Vec<_>>()), json!(df.removed_names.iter().map(|n| n.id).collect::<Vec<_>>())],
            "first": diff(Some(&nodes), &[], &ids, &none).added,
            "jewels": js.iter().map(|j| json!([j.node, j.radius, j.changes, jewels::in_ring(&nodes, j).map(|n| n.id).collect::<Vec<_>>()])).collect::<Vec<_>>(),
            "ask": jewels::timeless_ask(&nodes, &js).1,
            "changed": nodes.values().filter(|n| n.id % 7 == 0).filter_map(|n| jewels::changed_by(&nodes, &js, n)).map(|j| j.node).collect::<Vec<_>>(),
            "totals": sums(totals(read.iter()), |q| matching(every.iter(), q), c["totals"]["q"].as_str().unwrap()),
            "fit": [area.x, area.y, area.w, area.h],
            "at": c["at"].as_array().unwrap().iter().map(|a| { let (x, y) = (a[0].as_f64().unwrap(), a[1].as_f64().unwrap()); json!([a[0], a[1], node_at(nodes.values(), x, y, view(&c["view"]), 14., |n| n.radius(false)).map_or(0, |n| n.id)]) }).collect::<Vec<_>>(),
        }), c);
    }
    done(wrong);
}

#[test]
fn poe2() {
    let all = golden("tree-poe2.json.gz");
    let p = Passives::load(&root().join("renderer/public"), true).unwrap();
    assert_eq!(json!(p.jewel_slots), all["slots"]);
    let witch = Owner { class: Some("Witch".into()), ascendancy: Some("Witch3b".into()) };
    let sorted = |v: &Value| { let mut v = v.clone(); v[5].as_array_mut().unwrap().sort_by_key(|x| x.as_u64()); v };
    for (v, today) in p.nodes.values().zip(all["nodes"].as_array().unwrap()) {
        let ours = json!([v.id, n(v.x), n(v.y), kind(v.kind), v.name, v.out, v.group, v.asc, v.option, v.read_by(&witch).name]);
        assert!(same(&sorted(&ours), &sorted(today)), "\n{ours}\n{today}");
    }
    let mut wrong = vec![];
    for (i, c) in all["cases"].as_array().unwrap().iter().enumerate() {
        let d = details(c["xml"].as_str().unwrap());
        let (from, to) = (&d.trees[0], &d.trees[1]);
        let (was, ids): (Vec<u64>, Vec<u64>) = (from.ids().collect(), to.ids().collect());
        let class = c["cls"].as_str().unwrap();
        let asc = p.ascendancy_of(to);
        let (nodes, scale) = p.placed2(asc.as_deref(), Some(class));
        let df = diff(Some(&nodes), &was, &ids, &Owner::default());
        let d2 = diff(Some(&p.nodes), &was, &ids, &Owner { class: Some(class.into()), ascendancy: asc.clone() });
        let names = |v: &[Arc<Node>]| v.iter().map(|n| n.name.clone()).collect::<Vec<_>>();
        let sets = passives::weapon_sets(to);
        let held = held_ids(to, sets.first().copied());
        let read: Vec<_> = held.iter().filter_map(|id| nodes.get(id)).map(|n| with_attribute(n, &to.attributes)).collect();
        let every: Vec<_> = nodes.values().map(|n| with_attribute(n, &to.attributes)).collect();
        check(&mut wrong, i, json!({
            "asc": asc, "scale": scale, "old": [p.old_note(from), p.old_note(to)],
            "placed": nodes.values().filter(|n| n.placed || !n.reads.is_empty()).map(|v| json!([v.id, n(v.x), n(v.y), v.name, v.stats, v.icon, v.placed])).collect::<Vec<_>>(),
            "diff": [json!(df.added), json!(df.removed), json!(df.added_asc), json!(names(&df.added_names)), json!(names(&df.removed_names))],
            "names": [names(&d2.added_names), names(&d2.removed_names)],
            "sets": [json!(sets), json!(held), json!(weapon_adds(to, &was, "+"))],
            "totals": sums(totals(read.iter()), |q| matching(every.iter(), q), c["totals"]["q"].as_str().unwrap()),
            "at": c["at"].as_array().unwrap().iter().map(|a| { let (x, y) = (a[0].as_f64().unwrap(), a[1].as_f64().unwrap()); json!([a[0], a[1], node_at(nodes.values(), x, y, view(&c["view"]), 14., |n| n.radius(true)).map_or(0, |n| n.id)]) }).collect::<Vec<_>>(),
        }), c);
    }
    done(wrong);
}
