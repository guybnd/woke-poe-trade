//! What surrounds a check, against today's app. The saved answers are made by
//! goldens/price/price-frame-*.golden.ts; a game without them is passed over.
#[allow(dead_code)]
mod saved;

use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;
use woke_core::parser::item::{ItemInfluence, ItemRarity};
use woke_core::{Game, GameData, Namespace, ParsedItem};
use woke_price::frame::{Position, Screen, Start, clamp_drag, floating, moved, resized};
use woke_price::odd::{NewItem, QuestTable, quest_name, quest_sections};
use woke_price::unid::{RuledOut, resolve};

fn n(v: &Value) -> f64 { v.as_f64().unwrap() }
/// Numbers to a millionth, and an absent part is a null one.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => (a.as_f64().unwrap() - b.as_f64().unwrap()).abs() < 1e-6,
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
        (Value::Object(x), Value::Object(y)) => x.keys().chain(y.keys()).all(|k| same(&a[k.as_str()], &b[k.as_str()])),
        _ => a == b,
    }
}

fn compare(game: Game, name: &str) {
    let native = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("goldens").is_dir()).expect("spike folder").to_path_buf();
    let file = native.join(format!("goldens/price/frame-{name}.ndjson.gz"));
    if !file.exists() { return println!("{name}: no saved answers, nothing compared") }
    let public = native.join("../../renderer/public");
    let data = GameData::load(&public, game).expect("game data");
    let own = public.join(if data.is_poe2() { "data/poe2" } else { "data" });
    let quests = QuestTable::read(&std::fs::read_to_string(own.join("quest-items.json")).unwrap()).unwrap();
    let out = data.is_poe2().then(|| RuledOut::read(&std::fs::read_to_string(own.join("uniques.json")).unwrap()).unwrap());
    let known = |g: &str| data.items_by_ref(Namespace::Gem, g).is_some_and(|l| !l.is_empty());
    let (mut all, mut wrong) = (0, 0);
    for g in saved::lines(&file) {
        let ask = &g["ask"];
        let screen = || Screen { w: n(&ask["screen"]["w"]), h: n(&ask["screen"]["h"]) };
        let pos = || serde_json::from_value::<Position>(ask["pos"].clone()).unwrap();
        let start = || { let s = &ask["start"]; Start { left: n(&s["left"]), top: n(&s["top"]), width: n(&s["width"]), height: n(&s["height"]) } };
        let mine = match g["kind"].as_str().unwrap() {
            "stand" => { let f = floating(&pos(), screen(), 460.); json!([f.left, f.top, f.width, f.height, f.right]) }
            "move" => {
                let (dx, dy) = clamp_drag(start(), n(&ask["dx"]), n(&ask["dy"]), screen());
                json!([dx, dy, moved(pos(), start(), dx, dy, screen())])
            }
            "size" => json!(resized(pos(), start(), ask["dw"].as_f64(), ask["dh"].as_f64(), screen())),
            "quest" => quest_sections(quests.find(ask.as_str().unwrap()).unwrap()).iter().map(|s| json!({ "label": s.label, "rows": s.rows, "text": s.text })).collect(),
            "text" => {
                let text = ask.as_str().unwrap();
                json!({ "id": g["answer"]["id"], "quest": quest_name(text), "item": NewItem::read(text, known).map(|q| json!([q.note(), q.note_short(), q.body()])) })
            }
            "unid" => {
                use ItemInfluence::*;
                let base = [Namespace::Item, Namespace::Gem].into_iter().find_map(|s| data.items_by_ref(s, ask["base"].as_str().unwrap())?.first().cloned()).expect("base");
                let mut item = ParsedItem::from_info(base);
                (item.rarity, item.is_unidentified) = (Some(ItemRarity::Unique), true);
                let names = |l: &[Arc<woke_core::BaseType>]| l.iter().map(|b| b.ref_name.clone()).collect::<Vec<_>>();
                let mut lists = vec![];
                for has in [vec![], vec![Shaper], vec![Elder], vec![Shaper, Elder], vec![Hunter]] {
                    item.influences = has;
                    let u = resolve(&data, &Arc::new(item.clone()), out.as_ref()).unwrap();
                    if lists.is_empty() { lists.push(names(&u.on_base)) }
                    lists.push(names(&u.fits));
                }
                json!(lists)
            }
            other => panic!("{other}?"),
        };
        all += 1;
        if same(&mine, &g["answer"]) { continue }
        wrong += 1;
        if wrong <= 8 { println!("{} {ask}\n  mine  {mine}\n  today {}", g["kind"], g["answer"]) }
    }
    println!("{name}: {all} compared, {wrong} differ");
    assert!(wrong == 0 && all > 300);
}

#[test]
fn poe1() { compare(Game::Poe1, "poe1") }
#[test]
fn poe2() { compare(Game::Poe2, "poe2") }
