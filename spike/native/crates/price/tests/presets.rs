//! Every preset createPresets makes, and every body it is searched with,
//! against today's app.
#![recursion_limit = "256"]
mod bend;
mod print;
#[allow(dead_code)]
mod saved;

use std::path::{Path, PathBuf};
use woke_core::{Game, GameData};
use serde_json::Value;
use print::Tally;
use woke_price::tables::Tables;
use woke_price::trade::{bulk, exchange_body, map_exchange, search_body};
use woke_price::*;

fn native() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("goldens").is_dir()).expect("spike folder").to_path_buf()
}

fn body(data: &GameData, filters: &ItemFilters, stats: &[FilterOrGroup], today: &Value) -> Vec<(String, String)> {
    let mut found = Vec::new();
    match search_body(data, filters, stats) {
        Ok(mine) => { print::differ("body", &mine, today, &mut found); print::order("body", &mine, today, &mut found) }
        Err(_) if today["throws"] == true => {}
        Err(e) => found.push(("throws".into(), e.to_string())),
    }
    found
}

fn bulk_body(t: &mut Tally, at: &str, data: &GameData, item: &woke_core::ParsedItem, mine: &Presets, today: &Value) {
    let poe2 = data.is_poe2();
    let map = map_exchange(item, poe2);
    let Some(tag) = map.as_ref().map(|m| &m.tag).or(item.info.trade_tag.as_ref()) else {
        if !today.is_null() { t.check(at, vec![("missing".into(), today.to_string())]) }
        return;
    };
    let mut found = Vec::new();
    let map_seen = map.as_ref().map_or(Value::Null, |m| serde_json::json!([m.tag, m.label]));
    print::differ("map", &map_seen, &today["map"], &mut found);
    let have = bulk::have(&item.info.ref_name, poe2);
    print::differ("body", &exchange_body(&mine.presets[0].filters, tag, &have), &today["body"], &mut found);
    t.check(at, found);
}

fn compare(game: Game, name: &str, leagues: &[&str], least: usize) {
    let native = native();
    let public = native.join("../../renderer/public");
    let data = GameData::load(&public, game).expect("game data");
    let tables = Tables::load(&public.join("data"), game).expect("tables");
    let only = std::env::var("WOKE_ONLY").ok();
    let (mut items, mut presets) = (Tally::default(), Tally::default());
    let (mut bodies, mut bulks, mut bent) = (Tally::default(), Tally::default(), Tally::default());
    for g in saved::lines(&native.join(format!("goldens/price/{name}.ndjson.gz"))) {
        let id = g["id"].as_str().unwrap_or("?");
        if only.as_ref().is_some_and(|o| !id.contains(o.as_str())) { continue }
        let item = saved::read(&data, &g).expect("today's app reads this item");
        let mut item_wrong = Vec::new();
        for (league, golden) in leagues.iter().copied().zip(g["leagues"].as_array().expect("leagues")) {
            let mine = create_presets(&data, &tables, &item, &Options::new(league));
            let (mine, today) = match (mine, golden["presets"].as_array()) {
                (Ok(mine), Some(today_presets)) => (mine, (today_presets, &golden["active"])),
                (Err(_), None) => continue,
                (mine, today) => {
                    item_wrong.push(("throws".into(), format!("mine  {:?}\n      today {}", mine.err(), today.is_none())));
                    continue;
                }
            };
            let ids = |a: Vec<&str>, active: &str| format!("{} opens {active}", a.join(" "));
            let mine_ids = ids(mine.presets.iter().map(|p| p.id).collect(), mine.active);
            let today_ids = ids(today.0.iter().filter_map(|p| p["id"].as_str()).collect(), today.1.as_str().unwrap_or("?"));
            if mine_ids != today_ids {
                item_wrong.push(("presets".into(), format!("mine  {mine_ids}\n      today {today_ids}")));
            }
            bulk_body(&mut bulks, &format!("{id} {league}"), &data, &item, &mine, &golden["bulk"]);
            for t in today.0 {
                let mut found = Vec::new();
                match mine.presets.iter().find(|p| p.id == t["id"]) {
                    None => found.push(("missing preset".into(), t["id"].to_string())),
                    Some(p) => {
                        print::differ("filters", &print::filters(&p.filters), &t["filters"], &mut found);
                        print::differ("stats", &print::rows(&p.stats), &t["stats"], &mut found);
                    }
                }
                if let Some(p) = mine.presets.iter().find(|p| p.id == t["id"]) {
                    bodies.check(&format!("{id} {league} {}", t["id"]), body(&data, &p.filters, &p.stats, &t["body"]));
                }
                presets.check(&format!("{id} {league} {}", t["id"]), found);
            }
        }
        items.check(id, item_wrong);
        for (how, t) in g["bent"].as_array().into_iter().flatten().enumerate() {
            let made = create_presets(&data, &tables, &item, &Options::new("Mirage")).expect("presets");
            let mut p = made.presets.into_iter().last().expect("a preset");
            bend::bend(&mut p.filters, &mut p.stats, how + 1);
            bent.check(&format!("{id} bent {}", how + 1), body(&data, &p.filters, &p.stats, t));
        }
    }
    items.show(&format!("{name} items' preset lists"));
    presets.show(&format!("{name} presets"));
    bodies.show(&format!("{name} search bodies"));
    bent.show(&format!("{name} bent search bodies"));
    bulks.show(&format!("{name} exchange bodies"));
    let all = [&items, &presets, &bodies, &bent, &bulks];
    assert!(all.iter().all(|t| t.not == 0), "{name} differs from today's app");
    assert!(only.is_some() || presets.equal >= least, "too few presets compared");
}

#[test]
fn poe1_presets_as_today() { compare(Game::Poe1, "price-poe1", &["Standard", "Mirage"], 500) }
#[test]
fn poe2_presets_as_today() { compare(Game::Poe2, "price-poe2", &["Standard", "Mirage"], 500) }
/// The three items the live check on Windows searched, byte for byte
/// (tests-items/live-24-dec): every tick, number and body.
#[test]
fn live_check_items_search_as_today() { compare(Game::Poe1, "live-poe1", &["Covens"], 3) }

/// "Next price checks, tick this mod": a mod you always want takes one of the four places, and one you never want takes none.
#[test]
fn your_own_choices_count_among_the_four() {
    use woke_price::filters::wanted::tick_key;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|p| p.join("renderer/public")).find(|p| p.is_dir()).unwrap();
    for (game, class, base, mods) in [
        (woke_core::Game::Poe1, "Rings", "Ruby Ring", ["{ Prefix Modifier \"Rotund\" (Tier: 1) \u{2014} Life }\n+75(70-79) to maximum Life", "{ Suffix Modifier \"of the Magma\" (Tier: 1) \u{2014} Elemental, Fire, Resistance }\n+47(46-48)% to Fire Resistance",
            "{ Suffix Modifier \"of the Ice\" (Tier: 1) \u{2014} Elemental, Cold, Resistance }\n+47(46-48)% to Cold Resistance", "{ Suffix Modifier \"of Bameth\" (Tier: 1) \u{2014} Chaos, Resistance }\n+34(31-35)% to Chaos Resistance"]),
        (woke_core::Game::Poe2, "Rings", "Ruby Ring", ["{ Prefix Modifier \"Rotund\" (Tier: 1) \u{2014} Life }\n+115(100-119) to maximum Life", "{ Suffix Modifier \"of the Magma\" (Tier: 1) \u{2014} Elemental, Fire, Resistance }\n+43(41-45)% to Fire Resistance",
            "{ Suffix Modifier \"of the Ice\" (Tier: 1) \u{2014} Elemental, Cold, Resistance }\n+43(41-45)% to Cold Resistance", "{ Suffix Modifier \"of Bameth\" (Tier: 1) \u{2014} Chaos, Resistance }\n+25(24-27)% to Chaos Resistance"]),
    ] {
        let data = woke_core::GameData::load(&root, game).unwrap();
        let tables = woke_price::tables::Tables::load(&root.join("data"), game).unwrap();
        let item = woke_core::parse(&data, &format!("Item Class: {class}\nRarity: Rare\nDoom Hold\n{base}\n--------\nItem Level: 84\n--------\n{}\n", mods.join("\n"))).unwrap();
        let rows = |opts: &woke_price::Options| -> Vec<(String, bool)> {
            let p = woke_price::create_presets(&data, &tables, &item, opts).unwrap();
            woke_price::actions::rows(&p.presets[0].stats).filter(|f| f.hidden.is_none() && f.tag != woke_price::filters::FilterTag::Property).map(|f| (tick_key(f.tag.as_str(), f), !f.disabled)).collect()
        };
        let mut opts = woke_price::Options::new("Standard");
        let plain = rows(&opts);
        let ticked: Vec<&String> = plain.iter().filter(|r| r.1).map(|r| &r.0).collect();
        assert!(!ticked.is_empty() && ticked.len() <= 4, "{game:?}: {plain:?}");
        // Always for one that starts off: with it there are still four at most.
        for (key, _) in plain.iter().filter(|r| !r.1) {
            opts.ticks = [(key.clone(), true)].into();
            let now = rows(&opts).iter().filter(|r| r.1 && r.0 != *key).count();
            assert!(now + 1 <= 4, "{game:?}: {key} makes {}", now + 1);
        }
        // Never for one that starts on: its place goes to the next.
        opts.ticks = [(ticked[0].clone(), false)].into();
        let others = rows(&opts).iter().filter(|r| r.1 && r.0 != *ticked[0]).count();
        assert!(others >= ticked.len() - 1, "{game:?}: {others}");
    }
}

/// A rare weapon starts with one DPS row, and never with an attribute or life on kill, whatever their tier.
#[test]
fn a_weapon_starts_with_one_dps_row_and_no_filler() {
    let root = native().join("../../renderer/public");
    let on = |game: Game, text: &str| -> Vec<String> {
        let data = GameData::load(&root, game).unwrap();
        let tables = Tables::load(&root.join("data"), game).unwrap();
        let item = woke_core::parse(&data, text).unwrap();
        let p = create_presets(&data, &tables, &item, &Options::new("Standard")).unwrap();
        woke_price::actions::rows(&p.presets[0].stats).filter(|f| !f.disabled).map(|f| f.stat_ref.clone()).collect()
    };
    let trap = std::fs::read_to_string(native().join("../../testing/fixtures/pictures/poe2-trap.txt")).unwrap().replace("\r\n", "\n");
    assert_eq!(on(Game::Poe2, &trap), ["Elemental DPS: #"]);
    // As much of one as of the other: the total.
    let even = trap.replace("Physical Damage: 46-88", "Physical Damage: 246-288");
    assert_eq!(on(Game::Poe2, &even), ["Total DPS: #"]);
    let sword = "Item Class: One Hand Swords\nRarity: Rare\nDoom Edge\nJewelled Foil\n--------\nOne Handed Sword\nPhysical Damage: 120-220 (augmented)\nElemental Damage: 5-10 (augmented)\nCritical Strike Chance: 5.50%\nAttacks per Second: 1.60\n--------\nItem Level: 84\n--------\n{ Prefix Modifier \"Flaring\" (Tier: 1) \u{2014} Damage, Physical, Attack }\nAdds 22(20-25) to 45(41-46) Physical Damage\n{ Suffix Modifier \"of the Gods\" (Tier: 1) \u{2014} Attribute }\n+52(51-55) to Strength\n{ Suffix Modifier \"of the Vampire\" (Tier: 1) \u{2014} Life, Attack }\nGrants 5(4-5) Life per Enemy Hit\n{ Suffix Modifier \"of the Magma\" (Tier: 1) \u{2014} Elemental, Fire, Resistance }\n+47(46-48)% to Fire Resistance\n";
    assert_eq!(on(Game::Poe1, sword), ["Physical DPS: #"]);
}
