//! What a build costs and your character beside one, against today's
//! (goldens/builds/character.golden.ts). The prices are made up from the names.
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use woke_builds::character::*;
use woke_builds::costs::{Cost, Price, stages};
use woke_builds::defences::{self, Defences, Needs, Side};
use woke_builds::live;
use woke_builds::passives::{Owner, Passives};
use woke_pob::in_use::{Progress, Reader};
use woke_pob::item::Item;
use woke_pob::parse::{Details, Slot, Socket, Tree, details};

fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..") }
fn golden(name: &str) -> Value { serde_json::from_reader(flate2::read::GzDecoder::new(std::fs::File::open(root().join("spike/native/goldens").join(name)).unwrap())).unwrap() }
fn n(x: f64) -> Value { if x.fract() == 0. { json!(x as i64) } else { json!(x) } }
fn ns(x: &[f64]) -> Value { x.iter().map(|x| n(*x)).collect() }
fn price(item: &Item) -> Option<Price> {
    let k = item.name.bytes().fold(7u64, |n, c| (n * 31 + u64::from(c)) % 100_003);
    let low = (k % 997) as f64;
    (k % 5 != 0).then(|| Price { low, high: (k % 3 == 0).then_some(low + 10.) })
}
fn said(p: Option<Price>) -> Value { p.map_or(Value::Null, |p| json!([n(p.low), p.high.map(n)])) }
fn costs(d: &Details) -> Value {
    let row = |all: &[Cost]| all.iter().map(|c| json!([c.slot, c.item.name, said(c.price)])).collect::<Vec<_>>();
    stages(d, price).iter().map(|s| json!([s.title, row(&s.uniques), row(&s.unpriced), row(&s.rares), n(s.chaos), s.at_least])).collect()
}
fn fit(f: Fit) -> String { format!("{f:?}").to_lowercase() }
fn told(c: &Compared) -> Value {
    let name = |i: &Option<Arc<Item>>| i.as_ref().map(|i| i.name.clone());
    json!({
        "gear": c.gear.iter().map(|r| json!([r.slot, name(&r.build), name(&r.worn), fit(r.fit)])).collect::<Vec<_>>(), "off": c.gear_off(),
        "gems": c.gems.iter().map(|g| json!([g.slot, g.label, g.gems, g.extra])).collect::<Vec<_>>(), "missing": c.gems_missing(),
        "tree": c.tree.as_ref().map(|t| json!([t.added, t.removed, t.added_asc, t.added_names.iter().map(|n| &n.name).collect::<Vec<_>>(), t.removed_names.iter().map(|n| &n.name).collect::<Vec<_>>()])), "title": c.tree_title,
        "jewels": c.jewels.iter().map(|j| json!([j.node, j.socket, name(&j.build), name(&j.worn), fit(j.fit)])).collect::<Vec<_>>(),
    })
}
fn next(c: &Compared) -> Value { let u = upgrades(&c.gear, price); json!([u.rows.iter().map(|r| json!([r.slot, r.item.name, said(r.price)])).collect::<Vec<_>>(), n(u.chaos), u.at_least]) }
/// Where the first difference is.
fn first(a: &Value, b: &Value, at: String) -> Option<String> {
    match (a, b) {
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => x.iter().zip(y).enumerate().find_map(|(i, (x, y))| first(x, y, format!("{at}[{i}]"))),
        (Value::Object(x), Value::Object(y)) => x.iter().find_map(|(k, x)| first(x, y.get(k).unwrap_or(&Value::Null), format!("{at}.{k}"))),
        _ => { let s = |v: &Value| v.to_string().chars().take(500).collect::<String>(); (a != b).then(|| format!("{at}\n  ours  {}\n  today {}", s(a), s(b))) }
    }
}
fn check(wrong: &mut Vec<String>, i: usize, ours: Value, today: &Value) {
    wrong.extend(ours.as_object().unwrap().iter().filter_map(|(k, v)| first(v, &today[k], format!("{i} {k}"))))
}
fn done(wrong: Vec<String>) { assert!(wrong.is_empty(), "{} differ\n{}", wrong.len(), wrong[..wrong.len().min(6)].join("\n")) }
fn item(v: &Value) -> Arc<Item> { Arc::new(Item::of(v)) }

#[test]
fn poe1() {
    let (all, xmls) = (golden("builds/character-poe1.json.gz"), golden("loot/build-poe1.json.gz"));
    let public = root().join("renderer/public");
    let (p, needs) = (Passives::load(&public, false).unwrap(), Needs::load(&public).unwrap());
    let data = woke_core::GameData::load(&public, woke_core::Game::Poe1).unwrap();
    let mut wrong = vec![];
    for (i, c) in all["cases"].as_array().unwrap().iter().enumerate() {
        let mut d = details(xmls["xmls"][c["x"].as_u64().unwrap() as usize].as_str().unwrap());
        for (set, slots) in d.item_sets.iter_mut().zip(c["sets"].as_array().unwrap()) { set.slots = slots.as_array().unwrap().iter().map(|s| Slot { slot: s["slot"].as_str().unwrap().into(), item: item(&s["item"]) }).collect() }
        for (t, v) in d.trees.iter_mut().zip(c["trees"].as_array().unwrap()) {
            let ids: Vec<u64> = v[0].as_array().unwrap().iter().map(|n| n.as_u64().unwrap()).collect();
            let was = t.clone();
            *t = Tree::made(&was.title, &ids, was.masteries);
            (t.is_active, t.divider) = (was.is_active, was.divider);
            t.sockets = v[1].as_array().unwrap().iter().map(|s| Socket { node: s["node"].as_f64().unwrap(), item: item(&s["item"]) }).collect();
            t.jewels = t.sockets.iter().map(|s| s.item.clone()).collect();
        }
        let read = Read::of(&c["s"]).unwrap();
        let mine = Mine::of_read(&read, &p.jewel_slots);
        let now = Progress { level: Some(90), act: c["act"].as_i64(), ..Progress::default() };
        let l = Reader { poe2: false, now: &now, live: None }.loadout(&d);
        let diff = compare(&mine, &d, &l, Some(&p.nodes), &Owner::default());
        let v = defences::poe1(&read, &mine, Some(&l), now.act, &p, &needs, &data);
        let nums = |d: &Defences| json!([ns(&d.res), ns(&d.max), ns(&d.attr)]);
        let have = Socketed::of(&read.gems);
        check(&mut wrong, i, json!({
            "diff": told(&diff), "next": next(&diff),
            "defences": [nums(&v.now), json!(v.with_build.as_ref().map(nums)), v.needs.iter().map(|n| json!([if n.slot.is_some() { "item" } else { "gem" }, n.what, n.short])).collect::<Value>()],
            "have": c["have"].as_array().unwrap().iter().map(|g| { let h = have.have(g[0].as_str().unwrap(), g[1].as_f64(), g[2].as_f64()); json!([g[0], g[1], g[2], h.map(|h| [h.behind, h.yours, h.short])]) }).collect::<Vec<_>>(),
            "path": woke_pob::live_path(&read.name), "xml": live::xml(&read, &p.jewel_slots, 1_790_500_000_000), "costs": costs(&d),
        }), c);
    }
    done(wrong);
}

#[test]
fn poe2() {
    let (all, xmls) = (golden("builds/character-poe2.json.gz"), golden("loot/build-poe2.json.gz"));
    let p = Passives::load(&root().join("renderer/public"), true).unwrap();
    let mut wrong = vec![];
    for (i, c) in all["cases"].as_array().unwrap().iter().enumerate() {
        let of = |k: &str| details(xmls["xmls"][c[k].as_u64().unwrap() as usize].as_str().unwrap());
        let (d, import) = (of("x"), of("y"));
        let text = |k: &str| c["pick"][k].as_str().map(Into::into);
        let now = Progress { skill_set: text("skillSet"), item_set: text("itemSet"), ..Progress::default() };
        let l = Reader { poe2: true, now: &now, live: None }.loadout(&d);
        let who = Owner { class: Some(d.summary.class_name.clone()), ascendancy: l.tree.or_else(|| d.trees.iter().find(|t| t.is_active)).and_then(|t| t.ascendancy.clone()) };
        let diff = compare(&Mine::of_import(&import), &d, &l, Some(&p.nodes), &who);
        let side = |s: &Side| json!([ns(&s.res), ns(&s.over), ns(&s.attr)]);
        let v = defences::poe2(&import.summary.stats, &d.summary.stats).map(|v| json!([side(&v.now), v.with_build.as_ref().map(side), v.needs.iter().map(|x| json!([x.0, n(x.1), n(x.2)])).collect::<Vec<_>>()]));
        check(&mut wrong, i, json!({ "diff": told(&diff), "next": next(&diff), "defences": v, "costs": costs(&d) }), c);
    }
    done(wrong);
    let builds: Vec<_> = all["entries"].as_array().unwrap().iter().map(|e| {
        let text = |k: &str| e[k].as_str().unwrap().to_string();
        woke_pob::Entry { rel_path: text("relPath"), name: text("name"), folder: text("folder"), mtime: e["mtime"].as_f64().unwrap(), summary: woke_pob::parse::Summary { import_hash: e["importHash"].as_str().map(Into::into), ..Default::default() } }
    }).collect();
    for c in all["picks"].as_array().unwrap() { assert_eq!(json!(imports(&builds, c[0].as_str().unwrap(), c[1].as_str()).iter().map(|b| &b.rel_path).collect::<Vec<_>>()), c[2]) }
}
