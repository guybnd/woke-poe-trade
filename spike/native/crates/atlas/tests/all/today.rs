//! The rules against today's app: goldens/atlas.
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};
use woke_atlas::loadout::{self, Thread};
use woke_atlas::model::{Model, overview};
use woke_atlas::plan::{Plan, inks, marks};
use woke_atlas::shots::{Look, read as read_shots};
use woke_atlas::strategies::{Library, Strategy};
use woke_atlas::{code, planner, tree};
use woke_net::prices::list::Item;

fn repo() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..") }
static ROWS: LazyLock<Vec<Value>> = LazyLock::new(|| {
    let file = std::fs::File::open(repo().join("spike/native/goldens/atlas/atlas.ndjson.gz")).unwrap();
    BufReader::new(flate2::read::GzDecoder::new(file)).lines().map(|l| serde_json::from_str(&l.unwrap()).unwrap()).collect()
});
fn rows(kind: &str) -> impl Iterator<Item = &'static Value> { let kind = kind.to_string(); ROWS.iter().filter(move |r| r["kind"] == kind.as_str()) }
fn model(file: &str) -> Arc<Model> {
    static ALL: LazyLock<HashMap<&str, Arc<Model>>> = LazyLock::new(|| ["renderer/public/spare-tree/data.json", "testing/fixtures/atlas-tree-export.json"].map(|f| (f, Arc::new(read(f, "")))).into());
    ALL[file].clone()
}
fn read(file: &str, url: &str) -> Model { Model::read(&serde_json::from_slice(&std::fs::read(repo().join(file)).unwrap()).unwrap(), url, Path::new("/none")).unwrap() }
fn of(r: &Value) -> Arc<Model> { model(r["file"].as_str().unwrap()) }
fn s(v: &Value) -> &str { v.as_str().unwrap() }
fn ids(v: &Value) -> Vec<u64> { v.as_array().unwrap().iter().map(|n| n.as_u64().unwrap()).collect() }
fn pairs(v: &Value) -> Vec<(u64, u64)> { v.as_array().unwrap().iter().map(|p| (p[0].as_u64().unwrap(), p[1].as_u64().unwrap())).collect() }
/// The lower number first.
fn ends(p: (u64, u64)) -> (u64, u64) { (p.0.min(p.1), p.0.max(p.1)) }
fn picks(v: &Value) -> BTreeMap<u64, u64> { v.as_object().unwrap().iter().map(|(k, v)| (k.parse().unwrap(), v.as_u64().unwrap())).collect() }
fn threads(v: &Value) -> Vec<Thread> { v.as_array().unwrap().iter().map(|t| Thread { kind: s(&t["type"]).into(), count: t["count"].as_u64().unwrap() as u32 }).collect() }
fn said(r: Result<String, String>) -> Value { r.map_or_else(|error| json!({ "error": error }), Value::from) }

#[test]
fn a_plan_and_what_it_adds_up_to() {
    let totals = |t: &[(String, Vec<loadout::Total>)]| json!(t.iter().map(|(k, rows)| json!([k, rows.iter().map(|r| json!([r.text, r.ids])).collect::<Vec<_>>()])).collect::<Vec<_>>());
    let theirs = |v: &Value| json!(v.as_array().unwrap().iter().map(|g| json!([g["mechanic"], g["rows"].as_array().unwrap().iter().map(|r| json!([r["text"], r["ids"]])).collect::<Vec<_>>()])).collect::<Vec<_>>());
    for r in rows("plan") {
        let (m, nodes, picked) = (of(r), ids(&r["nodes"]), picks(&r["picks"]));
        let u = |k: &str| r[k].as_u64().unwrap();
        assert_eq!((m.path_to(&nodes, u("want")), m.refund(&nodes, u("gone"))), (ids(&r["path"]), ids(&r["refund"])));
        let list: Vec<_> = picked.iter().map(|p| (*p.0, *p.1)).collect();
        assert_eq!(tree::encode(&nodes, &list), s(&r["link"]));
        // As worked on: read and written it's the same.
        let mut p = Plan::read(&m, s(&r["link"]));
        assert_eq!((&p.now.order, &p.now.picks, p.link().as_str(), &p.unreadable), (&nodes, &picked, s(&r["link"]), &None));
        if p.refund(&m, u("gone")) { assert!(!p.has(u("gone")) && p.undo() && p.link() == s(&r["link"]) && p.redo() && !p.can_redo()) }
        let t = threads(&r["threads"]);
        assert_eq!(json!(loadout::warnings(Some(&m), &nodes, &t)), r["warnings"]);
        assert_eq!(loadout::thread_counts(&t), threads(&r["counts"]));
        let sums = loadout::totals(&m, &nodes, &picked);
        assert_eq!(totals(&sums), theirs(&r["totals"]));
        for f in r["filters"].as_array().unwrap() { assert_eq!(totals(&loadout::filtered(&sums, s(&f[0]))), theirs(&f[1])) }
        assert_eq!(json!(inks(nodes.iter().map(|id| m.mechanic.get(id).map_or("", |k| k)))), r["colours"]);
        let all: Vec<_> = marks(&m, &nodes).iter().map(|k| json!([k.at, k.key, k.name])).collect();
        assert_eq!(json!(all), json!(r["marks"].as_array().unwrap().iter().map(|k| json!([k["at"], k["key"], k["name"]])).collect::<Vec<_>>()));
        let with: Vec<u64> = nodes.iter().copied().chain([1]).collect();
        let o = overview(&with, &m);
        assert_eq!(json!({ "total": o.total, "small": o.small, "unknown": o.unknown, "groups": o.groups.iter().map(|(k, l)| json!([k, l.iter().map(|n| n.id).collect::<Vec<_>>()])).collect::<Vec<_>>() }), r["overview"]);
    }
}
#[test]
fn links_of_every_site() {
    for r in rows("link") {
        let text = s(&r["text"]);
        assert_eq!(json!(tree::code_of(text)), r["code"], "{text}");
        let now = tree::decode(text).map_or_else(|error| json!({ "error": error }), |t| {
            let mut v = json!({ "version": t.version, "nodes": t.nodes, "masteries": t.picks.iter().map(|(n, e)| json!({ "node": n, "effect": e })).collect::<Vec<_>>() });
            if t.sorted { v["sorted"] = true.into() }
            v
        });
        // What a page says of letters that aren't base64.
        if r["now"]["error"] == "Invalid character" { assert!(now["error"].is_string()) } else { assert_eq!(now, r["now"], "{text}") }
    }
    for r in rows("sites") {
        assert_eq!(said(planner::rewrite(s(&r["text"]), Some(&of(r)))), r["now"], "{}", r["text"]);
        assert_eq!(said(planner::rewrite(s(&r["text"]), None)), r["none"], "{}", r["text"]);
    }
    assert!(rows("sites").filter(|r| r["now"].is_string()).count() > 60);
}
#[test]
fn what_a_map_takes() {
    let items: Vec<Item> = rows("items").next().unwrap()["items"].as_array().unwrap().iter().map(|i| Item { kind: s(&i["type"]).into(), name: s(&i["name"]).into(), variant: i["variant"].as_str().unwrap_or("").into(), chaos: i["chaos"].as_f64().unwrap(), ..Item::default() }).collect();
    for r in rows("costs") {
        let all = loadout::costs(s(&r["text"]));
        assert_eq!(json!(all.iter().map(|c| json!({ "qty": c.count, "name": c.name })).collect::<Vec<_>>()), r["lines"], "{}", r["text"]);
        let at: Vec<_> = loadout::priced(&all, &items).into_iter().map(|i| i.map(|i| items.iter().position(|o| std::ptr::eq(o, i)).unwrap())).collect();
        assert_eq!(json!(at), r["items"], "{}", r["text"]);
        match (loadout::map_cost(s(&r["text"]), &threads(&r["threads"]), &items), r["cost"].as_f64()) { (Some(a), Some(b)) => assert!((a - b).abs() < 1e-9), (a, b) => assert_eq!(a, b) }
    }
    for r in rows("guide") { assert_eq!(loadout::read_guide(s(&r["text"])).json(), r["now"], "{}", r["text"]) }
}
#[test]
fn codes_and_folders() {
    let now = |text: &str| code::read(text).map_or_else(|error| json!({ "error": error }), |all| json!(all.iter().map(|(s, r)| { let mut v = s.json(); v["regexes"] = json!(r.iter().map(|(name, text)| json!({ "name": name, "text": text })).collect::<Vec<_>>()); v }).collect::<Vec<_>>()));
    for r in rows("code") {
        let all: Vec<Strategy> = r["all"].as_array().unwrap().iter().map(Strategy::read).collect();
        let theirs = s(&r["code"]);
        assert_eq!(now(theirs), r["now"]);
        // Ours says the same, read by today's rules; the regexes with no text go.
        let back = code::read(theirs).unwrap();
        let mine: Vec<_> = all.iter().zip(back).map(|(s, b)| (s, b.1)).collect();
        assert_eq!(now(&code::write(&mine, s(&r["base"]))), r["now"]);
        let l = Library::read(&json!({ "strategies": r["was"], "folders": ["Z/Y"] }));
        assert_eq!(json!(l.all.iter().map(|s| &s.regexes).collect::<Vec<_>>()), r["claimed"], "{}", r["was"]);
        assert_eq!(json!(l.all_folders()), r["folders"]);
        for f in r["found"].as_array().unwrap() { assert_eq!(json!(all.iter().filter(|a| a.found(s(&f[0]))).map(|a| a.id).collect::<Vec<_>>()), f[1]) }
    }
    for r in rows("odd") { assert_eq!(now(s(&r["code"])), r["now"], "{}", r["code"]) }
}
#[test]
fn a_tree_out_of_screenshots() {
    let mut looks = HashMap::new();
    for r in rows("look") {
        let m = of(r);
        let look = Look::new(&m, Arc::new(woke_builds::drawn::whole(&m.p)));
        let near = |all: &[f64], v: &Value| all.iter().zip(v.as_array().unwrap()).all(|(a, b)| (a - b.as_f64().unwrap()).abs() < 0.02);
        let lines: HashMap<(u64, u64), &Value> = r["lines"].as_array().unwrap().iter().map(|l| (ends((l[0].as_u64().unwrap(), l[1].as_u64().unwrap())), l)).collect();
        assert_eq!(look.lines.len(), lines.len());
        for (l, probe) in look.lines.iter().zip(&look.line_probes) { // From its other end it's the same points backwards.
            let back: Vec<f64> = probe.chunks(2).rev().flatten().copied().collect();
            assert!(near(probe, &lines[l][2]) || near(&back, &lines[l][2]), "{l:?}") }
        let rings: HashMap<u64, &Value> = r["rings"].as_array().unwrap().iter().map(|l| (l[0].as_u64().unwrap(), &l[1])).collect();
        assert_eq!(look.rings.iter().copied().collect::<HashSet<_>>(), rings.keys().copied().collect());
        for (id, probe) in look.rings.iter().zip(&look.ring_probes) { assert!(near(probe, rings[id])) }
        looks.insert(s(&r["file"]), look);
    }
    for r in rows("shots") {
        let (m, look) = (of(r), &looks[s(&r["file"])]);
        let lit: Vec<Vec<bool>> = r["lit"].as_array().unwrap().iter().map(|l| { let on: HashSet<_> = pairs(l).into_iter().map(ends).collect(); look.lines.iter().map(|l| on.contains(l)).collect() }).collect();
        let rings: Vec<Vec<bool>> = r["rings"].as_array().unwrap().iter().map(|l| { let on: HashSet<_> = ids(l).into_iter().collect(); look.rings.iter().map(|l| on.contains(l)).collect() }).collect();
        let now = read_shots(&m, look, &lit, &rings);
        assert_eq!(json!(now.lines), r["now"]["lines"]);
        assert_eq!(json!(now.joined), r["now"]["joined"]);
        assert_eq!(now.nodes.iter().copied().collect::<HashSet<_>>(), ids(&r["now"]["nodes"]).into_iter().collect());
        // Each can be taken after those before it.
        let mut seen = HashSet::from([m.start]);
        for id in now.nodes { assert!(m.links[&id].iter().any(|n| seen.contains(n))); seen.insert(id); }
    }
}
