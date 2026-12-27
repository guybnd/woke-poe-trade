//! The item pickers' lists and what their Add box finds, against today's app
//! (goldens/price/pick-golden.ts).
use flate2::read::GzDecoder;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader};
use std::path::Path;
use woke_core::{Game, GameData, parse};
use woke_price::PickerKind;
use woke_price::filters::pick_list::{matches, pick_list};

fn kind(name: &str) -> PickerKind {
    use PickerKind::*;
    match name {
        "ring" => Ring, "radius" => Radius, "keystone" => Keystone, "forbidden" => Forbidden, "megalo" => Megalo, "cluster" => Cluster, "pale" => Pale,
        "grip" => Grip, "lich" => Lich, "cane" => Cane, "prism" => Prism, "auls" => Auls, "split" => Split, "imbued" => Imbued,
        other => panic!("{other}"),
    }
}

fn run(game: Game, name: &str) {
    let native = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("goldens").is_dir()).expect("spike folder");
    let public = native.join("../../renderer/public");
    let data = GameData::load(&public, game).expect("game data");
    let read = |file: &str| std::fs::read_to_string(public.join("data").join(file)).ok();
    let file = std::fs::File::open(native.join("goldens/price").join(name)).expect("the goldens");
    let (mut lists, mut options, mut asked, mut wrong) = (0, 0, 0, Vec::new());
    for line in BufReader::new(GzDecoder::new(file)).lines() {
        let g: Value = serde_json::from_str(&line.expect("a line")).expect("json");
        let id = format!("{} {}", g["id"].as_str().unwrap(), g["kind"].as_str().unwrap());
        let item = parse(&data, g["text"].as_str().unwrap()).expect("the item reads");
        let list = match pick_list(kind(g["kind"].as_str().unwrap()), &item, &data, &read) {
            Ok(l) => l,
            Err(e) => { if g["fails"].is_null() { wrong.push(format!("{id}: {e}")) } continue }
        };
        lists += 1;
        let today = g["options"].as_array().expect("options");
        if today.len() != list.options.len() { wrong.push(format!("{id}: {} options, today {}", list.options.len(), today.len())) }
        for (i, (o, t)) in list.options.iter().zip(today).enumerate() {
            options += 1;
            let mut mine = json!({ "key": o.key, "label": o.label });
            if let Some(g) = &o.group { mine["group"] = json!(g) }
            // Today's list has no lines where the tree has none, or an empty list: neither shows anything.
            if !o.lines.is_empty() { mine["lines"] = json!(o.lines) }
            if let Some(c) = o.class { mine["cls"] = json!(c) }
            if let Some(p) = &o.passive { mine["icon"] = json!(p) }
            if let Some(t) = &o.tag { mine["tag"] = json!(t) }
            if let Some(g) = &o.gem { mine["gem"] = json!(g) }
            let mut t = t.clone();
            if t["lines"].as_array().is_some_and(|l| l.is_empty()) { t.as_object_mut().unwrap().remove("lines"); }
            if mine != t { wrong.push(format!("{id} #{i}\n  mine  {mine}\n  today {t}")) }
        }
        if json!(list.class) != g["set"] || (!list.classes.is_empty() && json!(list.classes) != g["sets"]) { wrong.push(format!("{id}: class {:?}, today {}", list.class, g["set"])) }
        if json!(list.unknown) != g["unknown"] { wrong.push(format!("{id}: {} unknown, today {}", list.unknown, g["unknown"])) }
        for q in g["asked"].as_array().unwrap() {
            asked += 1;
            let query = q[0].as_str().unwrap();
            let mine: Vec<Value> = matches(list.options.iter(), query).into_iter().map(|(o, line)| {
                let at = list.options.iter().position(|x| std::ptr::eq(x, o)).unwrap();
                match line { Some(l) => json!([at, l]), None => json!(at) }
            }).collect();
            if json!(mine) != q[1] { wrong.push(format!("{id} \"{query}\"\n  mine  {}\n  today {}", json!(mine), q[1])) }
        }
    }
    println!("{game:?}: {lists} lists, {options} options, {asked} typed queries, {} different", wrong.len());
    for w in wrong.iter().take(25) { println!("{}", w.chars().take(700).collect::<String>()) }
    assert!(wrong.is_empty());
    assert!(options > 1000);
}

#[test]
fn poe1() { run(Game::Poe1, "picks-poe1.ndjson.gz") }
#[test]
fn poe2() { run(Game::Poe2, "picks-poe2.ndjson.gz") }
