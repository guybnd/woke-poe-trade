//! Copies without "{ Prefix Modifier ... }" lines: every saved item of both games.
use std::path::{Path, PathBuf};
use woke_core::{Game, GameData, parse};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("testing/fixtures").is_dir()).unwrap().into()
}

/// The saved copies that lost their mods, by name.
fn lost(game: Game, folder: &str) -> Vec<String> {
    let data = GameData::load(&root().join("renderer/public"), game).unwrap();
    let mut names = vec![];
    for file in std::fs::read_dir(root().join("testing/fixtures").join(folder)).unwrap() {
        let path = file.unwrap().path();
        if path.extension().is_none_or(|e| e != "txt") { continue }
        let text = std::fs::read_to_string(&path).unwrap();
        if parse(&data, &text).is_ok_and(|item| item.mods_lost) {
            names.push(path.file_stem().unwrap().to_string_lossy().into_owned());
        }
    }
    names.sort();
    names
}

#[test]
fn poe1() {
    // Not in it: the unidentified gloves, the plate with no mods, scarabs, cards, gems, currency.
    assert_eq!(lost(Game::Poe1, "items"), [
        "map-nightmare-330", "map-originator-more", "map-rare-t16-330", "rare-onyx-amulet-anointed", "unique-dawnbreaker",
        "unique-hale-negator", "unique-headhunter", "unique-prismweave", "unique-three-step-assault", "unique-will-of-uul-netol",
    ]);
}

#[test]
fn poe2() {
    assert_eq!(lost(Game::Poe2, "poe2"), ["RareBlazonCrestShield", "RareGoldenTarge", "RareGraspingMail", "SvalinnTowerShield"]);
}

/// A white ring's only mod is its implicit.
#[test]
fn a_normal_items_implicit() {
    let data = GameData::load(&root().join("renderer/public"), Game::Poe1).unwrap();
    let ring = |implicit: &str| format!("Item Class: Rings\nRarity: Normal\nRuby Ring\n--------\nItem Level: 84\n--------\n{implicit}");
    assert!(parse(&data, &ring("+25% to Fire Resistance (implicit)")).unwrap().mods_lost);
    assert!(!parse(&data, &ring("{ Implicit Modifier \u{2014} Elemental, Fire, Resistance }\n+25(20-30)% to Fire Resistance (implicit)")).unwrap().mods_lost);
}
