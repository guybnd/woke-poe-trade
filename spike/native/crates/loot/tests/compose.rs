mod common;
use common::*;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use woke_loot::build_rules::BuildInput;
use woke_loot::compose::{self, Config, HoldInput, Input, Mods, Snapshot};
use woke_loot::step_hold::StepHold;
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

fn run(game: Game, name: &str) {
    let t = tables(game);
    let poe2 = game == Game::Poe2;
    let affixes: id_mods::AffixTable = woke_loot::ranks::json(&renderer().join("public/data/affix-tiers.json")).unwrap();
    let dust = dust::Table::load(&renderer().join("public")).unwrap();
    let extras: Vec<Extra> = golden(&format!("compose-extras-{name}"));
    let all = texts(&format!("compose-{name}"));
    assert_eq!(all.len(), extras.len());
    let mut hold: Option<StepHold> = None;
    let mut wrong: Vec<String> = Vec::new();
    let mut results = Vec::new();
    for (c, e) in all.into_iter().zip(extras) {
        let i: In = serde_json::from_value(c.input).unwrap();
        let mut raw = i.config;
        raw["neversink"] = json!({ "level": i.level });
        let cfg = Config::read(&raw, game);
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
        if c.id.starts_with("hold") && c.id.ends_with(" 0") {
            hold = None;
        }
        let x = Input {
            prices: Some(&snap),
            build: build.as_ref(),
            mods: Some(Mods { table: &affixes, seed: None }),
            hold: i.now.map(|now| HoldInput { hold: hold.as_ref(), league: "Test", now, doubt: None }),
            start: i.start,
            dust: Some(&dust),
        };
        let out = compose::build(&t, &cfg, &x);
        let statuses: Statuses = out.statuses.iter().map(|s| (s.id.to_string(), (s.ok, s.blocks, s.message.as_ref().map(|m| m.to_string())))).collect();
        let mut bad: Vec<String> = Vec::new();
        bad.extend(same("statuses", &statuses, &json!(e.statuses)));
        bad.extend(same("fresh", &out.net_fresh, &e.fresh));
        if i.now.is_some() {
            bad.extend(same("hold", &out.hold, &e.hold));
            bad.extend(same("review", &out.review, &e.review));
            bad.extend(same("moved", &out.moved, &e.moved));
            bad.extend(same("soon", &out.soon, &e.soon));
            hold = StepHold::read(&serde_json::to_value(&out.hold).unwrap());
        }
        if out.rows.len() != e.rows {
            bad.push(format!("rows: {} want {}", out.rows.len(), e.rows));
        }
        wrong.extend(bad.into_iter().map(|b| format!("{}: {b}", c.id)));
        results.push((c.id, doc::serialize(&out.doc, &[]), c.text));
    }
    if !wrong.is_empty() {
        eprintln!("{} other answers differ, first:\n{}", wrong.len(), wrong.iter().take(6).cloned().collect::<Vec<_>>().join("\n"));
    }
    check(name, results);
    assert!(wrong.is_empty(), "{} other answers differ", wrong.len());
}
#[test]
fn poe1() {
    run(Game::Poe1, "poe1");
}
#[test]
fn poe2() {
    run(Game::Poe2, "poe2");
}
