use crate::common::*;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use woke_loot::build_rules::BuildInput;
use woke_loot::compose::{self, Config, HoldInput, Input, Mods, Snapshot};
use woke_loot::step_hold::StepHold;
use woke_loot::tables::GameTables;
use woke_loot::{Str, doc, dust, id_mods, tuning::*};

#[derive(Deserialize)]
struct In {
    config: Value,
    set: String,
    level: usize,
    start: Option<usize>,
    build: Option<Build>,
    shake: Option<Vec<f64>>,
    now: Option<f64>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Build {
    build_name: Str,
    gems: Vec<Str>,
    link_colours: Vec<Str>,
    unique_bases: Vec<Str>,
    rare_bases: Vec<Str>,
    weapon_classes: Vec<Str>,
}
type Statuses = BTreeMap<String, (bool, usize, Option<String>)>;
#[derive(Deserialize)]
struct Extra {
    statuses: Statuses,
    fresh: Value,
    hold: Value,
    review: Value,
    moved: Value,
    soon: Value,
    rows: usize,
}
/// 1 and 1.0 are the same number.
fn plain(v: &mut Value) {
    match v {
        Value::Number(n) => *v = json!(n.as_f64()),
        Value::Array(a) => a.iter_mut().for_each(plain),
        Value::Object(o) => o.values_mut().for_each(plain),
        _ => {}
    }
}
fn same(what: &str, got: impl serde::Serialize, want: &Value) -> Option<String> {
    let (mut got, mut want) = (serde_json::to_value(got).unwrap(), want.clone());
    plain(&mut got);
    plain(&mut want);
    if got == want {
        return None;
    }
    let (g, w) = (got.to_string(), want.to_string());
    let at = g.bytes().zip(w.bytes()).position(|(a, b)| a != b).unwrap_or(g.len().min(w.len())).saturating_sub(80);
    let cut = |s: &str| String::from_utf8_lossy(&s.as_bytes()[at.min(s.len())..(at + 300).min(s.len())]).into_owned();
    Some(format!("{what}:\n got {}\nwant {}", cut(&g), cut(&w)))
}

/// The app's rows carry the whole item along; the key names it here.
fn without_item(v: &Value) -> Value {
    let mut v = v.clone();
    for row in v.as_array_mut().into_iter().flatten().filter_map(Value::as_object_mut) {
        row.remove("item");
    }
    v
}

/// Four at a time: one after the other they took as long as all the other tests here together.
fn run(game: Game, name: &str) {
    let t = tables(game);
    let affixes: id_mods::AffixTable = woke_loot::ranks::json(&renderer().join("public/data/affix-tiers.json")).unwrap();
    let dust = dust::Table::load(&renderer().join("public")).unwrap();
    // Parsed one by one: all of them at once take half a GB.
    let extras: Vec<Box<serde_json::value::RawValue>> = golden(&format!("compose-extras-{name}"));
    let file = format!("compose-{name}");
    let mut all = each(&file);
    // Those of a "hold" follow on from each other, so they stay together.
    let mut groups = Vec::new();
    for e in extras {
        let c = all.next().expect("a text for every extra");
        if !c.id.starts_with("hold") || c.id.ends_with(" 0") {
            groups.push(Vec::new());
        }
        groups.last_mut().expect("a hold starts at 0").push((c, e));
    }
    assert!(all.next().is_none(), "more texts than extras");
    let n: usize = groups.iter().map(Vec::len).sum();
    // The longest first.
    groups.sort_by_key(|g| std::cmp::Reverse(g.len()));
    let groups = std::sync::Mutex::new(groups.into_iter());
    let next = || groups.lock().unwrap().next();
    let work = || {
        let mut bad = Vec::new();
        while let Some(group) = next() {
            bad.extend(wrong(game, &t, &affixes, &dust, group));
        }
        bad
    };
    let bad: Vec<(String, String)> = std::thread::scope(|s| {
        let threads: Vec<_> = (0..4).map(|_| s.spawn(work)).collect();
        threads.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    let failed: Vec<&str> = bad.iter().map(|b| b.0.as_str()).collect();
    let shown: Vec<&str> = bad.iter().take(8).map(|b| b.1.as_str()).collect();
    assert!(failed.is_empty(), "{name}: {} of {n} differ: {}\n{}", failed.len(), failed.join(", "), shown.join("\n"));
}
/// Those of a group that differ, and in what.
fn wrong(game: Game, t: &GameTables, affixes: &id_mods::AffixTable, dust: &dust::Table, group: Vec<(Text, Box<serde_json::value::RawValue>)>) -> Vec<(String, String)> {
    let poe2 = game == Game::Poe2;
    let mut hold: Option<StepHold> = None;
    let mut failed = Vec::new();
    for (c, e) in group {
        let e: Extra = serde_json::from_str(e.get()).unwrap();
        let i: In = serde_json::from_value(c.input).unwrap();
        let mut raw = i.config;
        raw["neversink"] = json!({ "level": i.level });
        let cfg = Config::read(&raw, game).own(game);
        let set = match i.set.as_str() {
            "none" => prices::none(),
            "day1" => prices::day1(),
            _ => prices::shaken(i.shake.as_deref().unwrap_or(&[1.0])),
        };
        let divine = (i.set != "none").then(|| if poe2 { prices::divine2() } else { 174.0 });
        let snap = if poe2 {
            Snapshot { divine, two: set.two, ..Snapshot::default() }
        } else {
            Snapshot { divine, items: set.items, clusters: set.clusters, ..Snapshot::default() }
        };
        let build = i.build.map(|b| BuildInput {
            build_name: b.build_name,
            gems: b.gems,
            link_colours: b.link_colours,
            unique_bases: b.unique_bases,
            rare_bases: b.rare_bases,
            weapon_classes: b.weapon_classes,
        });
        let x = Input {
            prices: Some(&snap),
            build: build.as_ref(),
            mods: Some(Mods { table: affixes, seed: None }),
            hold: i.now.map(|now| HoldInput { hold: hold.as_ref(), league: "Test", now, doubt: None }),
            start: i.start,
            dust: Some(dust),
        };
        let out = compose::build(t, &cfg, &x);
        let mut bad: Vec<String> = diff(&doc::serialize(&out.doc, &[]), &c.text).into_iter().collect();
        let statuses: Statuses = out.statuses.iter().map(|s| (s.id.to_string(), (s.ok, s.blocks, s.message.as_ref().map(|m| m.to_string())))).collect();
        bad.extend(same("statuses", &statuses, &json!(e.statuses)));
        bad.extend(same("fresh", &out.net_fresh, &e.fresh));
        if out.rows.len() != e.rows {
            bad.push(format!("rows: {} want {}", out.rows.len(), e.rows));
        }
        if i.now.is_some() {
            bad.extend(same("hold", &out.hold, &e.hold));
            bad.extend(same("review", &out.review, &without_item(&e.review)));
            bad.extend(same("moved", &out.moved, &without_item(&e.moved)));
            bad.extend(same("soon", &out.soon, &without_item(&e.soon)));
            // From today's own answer, so one wrong step doesn't fail the rest.
            hold = StepHold::read(&e.hold);
        }
        if !bad.is_empty() {
            let what = format!("== {}\n{}", c.id, bad.join("\n"));
            failed.push((c.id, what));
        }
    }
    failed
}
#[test]
fn poe1() {
    run(Game::Poe1, "poe1");
}
#[test]
fn poe2() {
    run(Game::Poe2, "poe2");
}
