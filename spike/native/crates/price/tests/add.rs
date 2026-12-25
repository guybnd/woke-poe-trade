//! "Add a mod" against today's app: the lists, the counts and what a pick adds.
use woke_price as price;
#[allow(dead_code)]
mod saved;

use price::actions::runes::Pools;
use price::add::{Gear, Hit, Index, KINDS};
use price::*;
use serde_json::{Value, json};
use std::path::Path;
use woke_core::parser::meta::ItemCategory;
use woke_core::{Game, GameData, ParsedItem};

fn seen(ix: &Index, data: &GameData, item: &ParsedItem, gear: &Gear, hits: &[Hit]) -> Value {
    hits.iter().map(|h| {
        let mut f = ItemFilters::new(TradeOptions { offline: false, online_in_league: false, merchant_only: true, listed: None, currency: None, league: "Standard".into(), collapse_listings: Collapse::Api, collapse_merchant: false });
        let at = ix.add(data, item, gear, h, &mut f, 0);
        let rune = h.rune.as_ref().map(|r| json!([r.rune, r.line, r.value]));
        json!([ix.entry(h).stat_ref, format!("{:?}", h.kind).to_lowercase(), rune, h.unusual, f.added_mods[at].trade_id])
    }).collect()
}

/// 9 and 9.0 are one number.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
        _ => a == b,
    }
}

fn compare(game: Game, name: &str) {
    let native = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("goldens").is_dir()).expect("spike folder").to_path_buf();
    let public = native.join("../../renderer/public");
    let data = GameData::load(&public, game).expect("game data");
    let pools = data.is_poe2().then(|| Pools::load(&public.join("data")).expect("pools"));
    // Today's lists were kept before the choices of a stat ("Legacy of Ruby") and the Bloodvials' mods were in them.
    let (mut lists, mut wrong) = (0, 0);
    let whole = [false, true].map(|map| Index::of(data.stats("", &[]), map));
    for g in saved::lines(&native.join(format!("goldens/price/{name}.ndjson.gz"))) {
        let item = saved::read(&data, &g).expect("item");
        let map = item.category == Some(ItemCategory::Map);
        assert_eq!(json!(map), g["map"]);
        let ix = &whole[map as usize];
        let gear = if data.is_poe2() && !map { Gear::new(&data, &item, pools.as_ref(), None) } else { Gear::default() };
        for a in g["asked"].as_array().unwrap() {
            let q = a["q"].as_str().unwrap();
            let mut check = |what: &str, mine: Value, today: &Value| {
                lists += 1;
                if same(&mine, today) { return }
                wrong += 1;
                if wrong <= 6 { println!("{} {q:?} {what}\n  mine  {mine}\n  today {today}", g["id"]) }
            };
            let counts = ix.counts(q, &gear);
            check("counts", json!([counts, counts.iter().sum::<usize>()]), &json!([a["counts"], a["total"]]));
            check("all", seen(ix, &data, &item, &gear, &ix.search(q, None, &gear, &[])), &a["all"]);
            if let Some(k) = a["kind"].as_str() {
                let kind = KINDS.iter().map(|k| k.0).find(|x| format!("{x:?}").to_lowercase() == k).unwrap();
                check(k, seen(ix, &data, &item, &gear, &ix.search(q, Some(kind), &gear, &[])), &a["one"]);
            }
        }
    }
    println!("{name}: {lists} compared, {wrong} differ");
    assert!(wrong == 0 && lists > 500);
}

#[test]
fn poe1() { compare(Game::Poe1, "add-poe1") }
#[test]
fn poe2() { compare(Game::Poe2, "add-poe2") }
