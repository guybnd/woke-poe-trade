//! A map's mods, against today's app (goldens/sessions/mods.golden.ts).
mod common;
use common::{golden, same};
use serde_json::json;
use std::path::Path;
use woke_core::{Game, GameData};
use woke_sessions::deaths::clean;
use woke_sessions::modlist::{ModList, of_item, wordings};

#[test]
fn as_today() {
    let public = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public");
    let data = [Game::Poe1, Game::Poe2].map(|g| GameData::load(&public, g).unwrap());
    let mut list = ModList::new(wordings(&data[0]));
    let (mut copied, mut read) = (0, 0);
    for (n, l) in golden("mods").iter().enumerate() {
        if let Some(text) = l["text"].as_str() {
            let poe2 = l["game"] == "poe2";
            let mut c = of_item(&data[usize::from(poe2)], text, 5, None);
            if poe2 && let Some(c) = &mut c { for u in &mut c.unknown { *u = clean(u) } }
            copied += usize::from(c.is_some());
            same("copied", n, json!([c.map(|c| json!({ "at": c.at, "name": c.name, "tier": c.tier, "mods": c.mods, "unknown": c.unknown }))]), &json!([l["check"]]));
        } else if l["all"].is_array() {
            let mut all: Vec<String> = serde_json::from_value(l["all"].clone()).unwrap();
            let mut own = wordings(&data[0]);
            all.sort();
            own.sort();
            assert_eq!(own, all);
        } else {
            let lines: Vec<String> = serde_json::from_value(l["lines"].clone()).unwrap();
            let (mods, weak) = list.parse(&lines);
            read += mods.len();
            same("read", n, json!({ "mods": mods, "weak": weak }), &l["read"]);
        }
    }
    assert!(copied >= 12 && read > 1500, "{copied} {read}");
}
