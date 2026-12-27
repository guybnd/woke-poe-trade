//! The uniques an unidentified base can be, and which an influence leaves, against
//! today's app (goldens/price/price-frame-*.golden.ts).
#[allow(dead_code)]
mod saved;

use serde_json::json;
use std::path::Path;
use std::sync::Arc;
use woke_core::parser::item::{ItemInfluence, ItemRarity};
use woke_core::{Game, GameData, Namespace, ParsedItem};
use woke_price::unid::{RuledOut, resolve};

fn compare(game: Game, name: &str) {
    use ItemInfluence::*;
    let native = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("goldens").is_dir()).expect("spike folder").to_path_buf();
    let public = native.join("../../renderer/public");
    let data = GameData::load(&public, game).expect("game data");
    let out = data.is_poe2().then(|| RuledOut::read(&std::fs::read_to_string(public.join("data/poe2/uniques.json")).unwrap()).unwrap());
    for g in saved::lines(&native.join(format!("goldens/price/frame-{name}.ndjson.gz"))) {
        let base = [Namespace::Item, Namespace::Gem].into_iter().find_map(|s| data.items_by_ref(s, g["ask"]["base"].as_str().unwrap())?.first().cloned()).expect("base");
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
        assert_eq!(json!(lists), g["answer"], "{}", g["ask"]);
    }
}

#[test]
fn poe1() { compare(Game::Poe1, "poe1") }
#[test]
fn poe2() { compare(Game::Poe2, "poe2") }
