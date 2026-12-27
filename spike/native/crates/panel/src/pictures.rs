//! The price check's pictures, one a line in ../pictures.txt: `node tools/check.mjs` draws them (crates/pictures).
use crate::testing::game_data;
use crate::{Kit, Panel};
use core::prelude::v1::test;
use gpui::*;
use std::sync::Arc;
use woke_core::Game;
use woke_pictures::{Places, Shot};
use woke_price::actions::Tiers;
use woke_price::filters::{Check, create_presets};
use woke_price::tables::Tables;

const LEAGUE: &str = "Standard";

fn kit(at: &Places, game: Game) -> Arc<Kit> {
    let files = at.public.join("data");
    let kit = Kit::new(game_data(game), Tables::load(&files, game).unwrap(), &files, &at.kept.join(if game == Game::Poe2 { "poe2" } else { "poe1" }));
    let _ = kit.tiers.set(Tiers::load(&files, game).unwrap());
    kit.read_unid_rules();
    Arc::new(kit)
}
/// The item as the app opens it, with nothing of the player's own.
fn check(kit: &Kit, at: &Places, item: &str) -> Check {
    let item = Arc::new(match item.strip_prefix("name:") {
        Some(name) => crate::by_name::asked(&kit.data, "VIRTUAL_ITEM", &serde_json::json!({ "info": { "refName": name, "namespace": "ITEM" } })).unwrap(),
        None => woke_core::parse(&kit.data, &std::fs::read_to_string(at.fixtures.join(format!("{item}.txt"))).unwrap().replace("\r\n", "\n")).unwrap(),
    });
    let mut presets = create_presets(&kit.data, &kit.tables, &item, &kit.choices.count_in(kit.player().options(LEAGUE, None))).unwrap();
    for p in presets.presets.iter_mut().filter(|p| p.id != "filters.preset_bulk") { kit.choices.apply(&mut p.stats) }
    Check { item, presets }
}

#[test]
#[ignore = "draws pictures: node tools/check.mjs"]
fn draw() {
    let at = woke_pictures::places();
    crate::item_tip::set_data_root(at.public.clone());
    let wanted: Vec<Vec<&str>> = include_str!("../pictures.txt").lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| l.split(" | ").collect()).filter(|l: &Vec<&str>| at.wants(l[0])).collect();
    let kits = std::thread::scope(|s| [Game::Poe1, Game::Poe2].map(|g| { let at = &at; s.spawn(move || kit(at, g)) }).map(|t| t.join().unwrap()));
    let shots = wanted.into_iter().map(|l| {
        let (kit, steps) = (kits[(l[1] == "poe2") as usize].clone(), l[4..].to_vec());
        let check = check(&kit, &at, l[2]);
        Shot { name: l[0].into(), size: (crate::WIDTH, l[3].parse().unwrap()), open: Box::new(move |_, cx| {
            let panel = cx.new(|cx| { let mut p = Panel::new(kit, check, LEAGUE.into(), cx); p.picks_now(); p });
            (panel.clone().into(), Box::new(move |w, cx| for s in steps { panel.update(cx, |p, cx| p.show(s, w, cx)) }))
        }) }
    }).collect();
    woke_pictures::draw(at, shots);
}
