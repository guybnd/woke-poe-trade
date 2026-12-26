//! Every mod line of every unique in the game's files, read as a price check reads it: the only ones left
//! without a filter are those the trade site has no stat for (renderer/test/woke/unique-mod-sweep.test.ts).
use regex::Regex;
use serde::Deserialize;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use woke_core::{Game, GameData, parse};
use woke_price::look::unknown::no_trade_key;

#[derive(Deserialize)]
struct Mod { lines: Vec<String> }
#[derive(Deserialize)]
struct NoTrade { lines: BTreeSet<String> }

/// A stat of one kind of item ("Adds # to # Fire Damage" on a weapon) reads only on that kind.
const POE2: &[&str] = &["Leather Vest", "Crystal Focus", "Stellar Amulet", "Amethyst Ring", "Fine Belt", "Broadsword", "Adherent Bow", "Ashen Staff",
    "Emerald", "Amethyst Charm", "Colossal Life Flask", "Aegis Buckler", "Blunt Quiver", "Acrid Wand", "Aegis Quarterstaff",
    "Alloy Crossbow", "Akoyan Spear", "Alpha Talisman", "Aged Tower Shield", "Adorned Gloves", "Ancient Visor", "Ancient Leggings"];
const POE1: &[&str] = &["Vaal Regalia", "Onyx Amulet", "Iron Ring", "Leather Belt", "Rusted Sword", "Short Bow", "Gnarled Branch", "Cobalt Jewel",
    "Large Cluster Jewel", "Divine Life Flask", "Granite Flask", "Splintered Tower Shield", "Serrated Arrow Quiver", "Driftwood Wand",
    "Iron Hat", "Iron Gauntlets", "Iron Greaves", "Murderous Eye Jewel", "Driftwood Sceptre", "Glass Shank", "Rusted Hatchet",
    "Driftwood Club", "Crude Bow", "Stone Axe", "Corroded Blade", "Nailed Fist"];

fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("testing/fixtures").is_dir()).unwrap().into() }
fn json<T: for<'a> Deserialize<'a>>(file: &str) -> T { serde_json::from_slice(&std::fs::read(root().join(file)).unwrap()).unwrap() }

/// "(15-30)% x" as an advanced copy has it: "23(15-30)% x".
fn as_copied(range: &Regex, line: &str) -> String {
    range.replace_all(line, |m: &regex::Captures| {
        let (sign, a, b) = (&m[1], &m[2], &m[3]);
        let mid = (a.parse::<f64>().unwrap() + b.parse::<f64>().unwrap()) / 2.;
        let v = if a.contains('.') || b.contains('.') { (mid * 10. + 0.5).floor() / 10. } else { (mid + 0.5).floor() };
        format!("{}{v}({a}-{b})", if v >= 0. { sign } else { "" })
    }).into_owned()
}

fn sweep(game: Game, lines: &str, no_trade: &str, bases: &[&str]) {
    let data = GameData::load(&root().join("renderer/public"), game).unwrap();
    let range = Regex::new(r"(\+?)\((-?[\d.]+)-(-?[\d.]+)\)").unwrap();
    let mods: Vec<Mod> = json(lines);
    let mut unread = BTreeSet::new();
    for m in &mods {
        let copied = m.lines.iter().map(|l| as_copied(&range, l)).collect::<Vec<_>>().join("\n");
        let mut best: Option<Vec<String>> = None;
        for base in bases {
            let text = format!("Item Class: Unique\nRarity: Rare\nSweep Thing\n{base}\n--------\nItem Level: 80\n--------\n{{ Unique Modifier }}\n{copied}");
            let left: Vec<String> = parse(&data, &text).unwrap_or_else(|e| panic!("{base}: {e:?}\n{copied}")).unknown_modifiers.into_iter().map(|u| u.text).collect();
            if best.as_ref().is_none_or(|b| left.len() < b.len()) { best = Some(left) }
            if best.as_ref().is_some_and(Vec::is_empty) { break }
        }
        unread.extend(best.unwrap().iter().map(|l| no_trade_key(l)));
    }
    let known = json::<NoTrade>(no_trade).lines;
    assert!(mods.len() > 500, "{}", mods.len());
    let (more, less): (Vec<_>, Vec<_>) = (unread.difference(&known).collect(), known.difference(&unread).collect());
    assert!(more.is_empty() && less.is_empty(), "today's app reads these, native doesn't: {more:#?}\nand the other way round: {less:#?}");
}

#[test]
fn poe1() { sweep(Game::Poe1, "testing/fixtures/unique-mod-lines/poe1.json", "renderer/public/data/unique-no-trade.json", POE1) }
#[test]
fn poe2() { sweep(Game::Poe2, "testing/fixtures/unique-mod-lines/poe2.json", "renderer/public/data/poe2/unique-no-trade.json", POE2) }

/// Siegebreaker's timer: its minus stands outside the number, and the search asks for the number alone.
#[test]
fn a_minus_outside_the_number() {
    let data = GameData::load(&root().join("renderer/public"), Game::Poe2).unwrap();
    let text = "Item Class: Unique\nRarity: Rare\nSweep Thing\nFine Belt\n--------\nItem Level: 80\n--------\n{ Unique Modifier }\n-3(-4--2) seconds to Minion Revival timer when you cast Bunkerbuster";
    let item = parse(&data, text).unwrap();
    assert!(item.unknown_modifiers.is_empty(), "{:?}", item.unknown_modifiers);
    let roll = item.new_mods.iter().flat_map(|m| &m.stats).find_map(|s| s.roll.as_ref()).unwrap();
    assert_eq!((roll.value, roll.min, roll.max), (3., 2., 4.));
}
