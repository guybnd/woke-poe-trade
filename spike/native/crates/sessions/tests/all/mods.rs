//! A map's mods, against today's app (goldens/sessions/mods.golden.ts).
use crate::common;
use common::{golden, same};
use serde_json::json;
use std::path::Path;
use woke_core::{Game, GameData};
use woke_price::maps::poe2::WaystoneMods;
use woke_price::maps::settings::{MapMods, Rating, Ratings};
use woke_sessions::death_mods::of_run;
use woke_sessions::deaths::{Mod, Run, clean};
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
    assert!(copied >= 12 && read > 30, "{copied} {read}");
}

/// As today's own tests have it (renderer/test/woke/poe2-death-recap.test.ts).
#[test]
fn waystone_ratings() {
    let public = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public");
    let data = GameData::load(&public, Game::Poe2).unwrap();
    let all = WaystoneMods::read(&std::fs::read(public.join("data/poe2/waystone-mods.json")).unwrap()).unwrap();
    let kept = |mods: &[(&str, f64)], unknown: &[&str]| Run { mods: mods.iter().map(|(m, r)| Mod { matcher: m.to_string(), roll: Some(*r) }).collect(), unknown: unknown.iter().map(|u| u.to_string()).collect(), ..Run::default() };
    let of = |run: &Run, all: Option<&WaystoneMods>, now: Ratings| { let mut set = MapMods::default(); set.poe2.waystone.ratings = now; of_run(Some(run), true, Some(&set), Some(&data), all).rated };

    let mut now = MapMods::default().poe2.waystone.ratings;
    now.0.retain(|r| r.0 != "#% more Monster Life");
    now.0.push(("#% more Monster Life".into(), Rating::Deadly));
    let r = of(&kept(&[("Players have #% less Recovery Rate of Life and Energy Shield", 40.), ("#% more Monster Life", 22.)], &["+26% to Monster Critical Damage Bonus", "Something new"]), Some(&all), now);
    assert_eq!(r.iter().map(|r| (&*r.text, r.rating)).collect::<Vec<_>>(), [
        ("22% more Monster Life", Rating::Deadly), ("Players have 40% less Recovery Rate of Life and Energy Shield", Rating::Warn), ("+26% to Monster Critical Damage Bonus", Rating::Ok), ("Something new", Rating::Ok),
    ]);
    assert!(r[2].key.is_some() && r[3].key.is_none());

    let r = of(&kept(&[("Map contains # additional Abysses", 2.)], &[]), Some(&all), Ratings::of([("Area contains # additional Abysses", Rating::Good)]));
    assert_eq!((&*r[0].text, r[0].key.as_ref().map(|k| &*k.0), r[0].rating), ("Area contains 2 additional Abysses", Some("Area contains # additional Abysses"), Rating::Good));

    let r = of(&kept(&[("#% increased Monster Damage", 28.), ("Rare Monsters have # additional Modifier", 1.), ("#% increased number of Rare Monsters", 25.), ("#% increased Waystones found in Area", 10.)], &[]), Some(&all), Ratings::of([("Rare Monsters have # additional Modifier", Rating::Deadly)]));
    assert_eq!(r.iter().map(|r| &*r.text).collect::<Vec<_>>(), ["Rare Monsters have 1 additional Modifier\n25% increased number of Rare Monsters\n10% increased Waystones found in Area", "28% increased Monster Damage"]);
    assert_eq!(r[0].rating, Rating::Deadly);

    let r = of(&kept(&[("#% more Monster Life", 22.)], &[]), None, Ratings::of([("#% more Monster Life", Rating::Deadly)]));
    assert!(r[0].key.is_none() && r[0].rating == Rating::Ok);
}
