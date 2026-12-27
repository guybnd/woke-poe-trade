//! Copies without "{ Prefix Modifier ... }" lines.
use std::path::{Path, PathBuf};
use woke_core::{Game, GameData, parse};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("testing/fixtures").is_dir()).unwrap().into()
}

/// Which of these saved copies lost their mods.
fn lost(game: Game, folder: &str, names: &[&'static str]) -> Vec<&'static str> {
    let data = GameData::load(&root().join("renderer/public"), game).unwrap();
    let text = |name: &str| std::fs::read_to_string(root().join("testing/fixtures").join(folder).join(format!("{name}.txt"))).unwrap();
    names.iter().copied().filter(|name| parse(&data, &text(name)).unwrap().mods_lost).collect()
}

#[test]
fn poe1() {
    // Not in it: the ring that kept them, unidentified gloves, a plate with no mods, currency.
    let some = ["map-rare-t16-330", "rare-onyx-amulet-anointed", "unique-headhunter", "rare-ring", "rare-unid-gloves", "normal-glorious-plate", "currency-divine"];
    assert_eq!(lost(Game::Poe1, "items", &some), some[..3]);
}

#[test]
fn poe2() {
    let some = ["RareGoldenTarge", "SvalinnTowerShield", "RareRingResLife", "UnidentifiedUnique"];
    assert_eq!(lost(Game::Poe2, "poe2", &some), some[..2]);
}

/// A white ring's only mod is its implicit.
#[test]
fn a_normal_items_implicit() {
    let data = GameData::load(&root().join("renderer/public"), Game::Poe1).unwrap();
    let ring = |implicit: &str| format!("Item Class: Rings\nRarity: Normal\nRuby Ring\n--------\nItem Level: 84\n--------\n{implicit}");
    assert!(parse(&data, &ring("+25% to Fire Resistance (implicit)")).unwrap().mods_lost);
    assert!(!parse(&data, &ring("{ Implicit Modifier \u{2014} Elemental, Fire, Resistance }\n+25(20-30)% to Fire Resistance (implicit)")).unwrap().mods_lost);
}
