//! What a Vaal Orb gave: every line of it reads as a corruption mod the trade site can be asked for, in both games.
use crate::world::*;
use serde_json::{Value, json};
use woke_core::parse;
use woke_core::parser::modifiers::{ModifierMechanic, ModifierType};
use woke_price::*;

fn headhunter(stealing: &str) -> String {
    format!("Item Class: Belts\nRarity: Unique\nHeadhunter\nHeavy Belt\n--------\nRequires: Level 50\n--------\nItem Level: 82\n--------\n{{ Corruption Enhancement }}\n{stealing}\n--------\n{{ Implicit Modifier }}\nHas 2(1-2) Charm Slots\n{{ Implicit Modifier }}\n29(20-30)% increased Stun Threshold\n--------\n{{ Unique Modifier \u{2014} Life }}\n+55(40-60) to maximum Life\n{{ Unique Modifier \u{2014} Attribute }}\n+15(10-20) to Strength\n{{ Unique Modifier \u{2014} Attribute }}\n+10(10-20) to Dexterity\n{{ Unique Modifier }}\nWhen you kill a Rare monster, you gain its Modifiers for 60 seconds\n--------\nCorrupted\n")
}

/// The filters its ticked "When stealing" line sends.
fn asked(stealing: &str) -> Value {
    let item = parse(&TWO.data, &headhunter(stealing)).unwrap();
    assert!(item.unknown_modifiers.is_empty(), "{:?}", item.unknown_modifiers);
    let made = create_presets(&TWO.data, &TWO.tables, &item, &Options::new("Standard")).unwrap();
    let mut preset = made.presets.into_iter().find(|p| p.id == made.active).unwrap();
    let at = preset.stats.iter().position(|s| s.head().stat_ref.starts_with("When stealing")).expect("a row to tick");
    let FilterOrGroup::Row(row) = &mut preset.stats[at] else { panic!("one row") };
    assert_eq!((row.text.as_str(), row.hidden.is_none()), (stealing, true));
    assert_eq!(row.sources[0].modifier.info.mechanic, Some(ModifierMechanic::Corruption));
    // In a group of your own it says and asks the same.
    let own = woke_price::add_list::own_mod(row, 1).unwrap();
    assert_eq!((own.stat_ref.as_str(), own.kind, &own.trade_id), (stealing, AddedModKind::Enchant, &row.trade_id));
    row.disabled = false;
    let mut body = woke_price::trade::search_body(&TWO.data, &preset.filters, &preset.stats).unwrap();
    let groups = body["query"]["stats"].take();
    let ours = |f: &&Value| f["disabled"] != true && f["id"].as_str().unwrap().starts_with("enchant.");
    let found: Vec<Value> = groups.as_array().unwrap().iter().flat_map(|g| g["filters"].as_array().unwrap()).filter(ours).map(|f| json!([f["id"], f["value"]])).collect();
    found.into()
}

/// The site has one stat for all 73 names, searched by the name's number in the game's list (checked live, 1 Jan 2027).
#[test]
fn headhunter_s_stolen_modifier_is_searched_by_its_number() {
    let exactly = |n: f64| json!({ "min": n, "max": n });
    let same_as = |got: Value, want: Value| assert!(same(&got, &want), "{got}");
    same_as(asked("When stealing Increased Area of Effect, instead gain a random Abyss Modifier for 20 seconds"), json!([["enchant.stat_3139889462", exactly(25.)]]));
    same_as(asked("When stealing Prevents Recovery Above 50%, instead become possessed by a random Azmerian Spirit for 20 seconds"), json!([["enchant.stat_4029996157", exactly(45.)]]));
    // The game has two modifiers of this name, and a copy doesn't say which.
    let id = "enchant.stat_1263439668";
    same_as(asked("When stealing Shroud Walker, instead gain a random Shrine buff for 20 seconds"), json!([[id, exactly(52.)], [id, exactly(69.)]]));
    let names: Vec<usize> = TWO.data.stats("When stealing", &[]).map(|s| s.matchers.len()).collect();
    assert_eq!(names, [73; 5]);
}

/// Added by hand it goes by its name too: nobody knows the number.
#[test]
fn a_stolen_modifier_can_be_added() {
    let index = woke_price::add::Index::new(&TWO.data, false);
    let o = Open::of(&TWO, "poe2/RareRingResLife.txt");
    let gear = woke_price::add::Gear::new(&TWO.data, &o.item, None, None);
    let mut filters = o.preset.filters.clone();
    for words in ["stealing area of effect abyss", "stealing shroud walker shrine"] {
        let hits = index.search(words, None, &gear, &[]);
        assert_eq!(hits.len(), 1, "{words}");
        index.add(&TWO.data, &o.item, &gear, &hits[0], &mut filters, 0);
    }
    let text = woke_price::trade::search_body(&TWO.data, &filters, &o.preset.stats).unwrap().to_string();
    for (id, n) in [("3139889462", "25"), ("1263439668", "52"), ("1263439668", "69")] {
        assert!([n.to_string(), format!("{n}.0")].iter().any(|n| text.contains(&format!(r#""id":"enchant.stat_{id}","value":{{"min":{n},"max":{n}}}"#))), "{id} {n}: {text}");
    }
}

/// "(10-15)% x" as a copy without ranges has it.
fn rolled(line: &str) -> String { regex::Regex::new(r"\((-?[\d.]+)-(-?[\d.]+)\)").unwrap().replace_all(line, "$2").replace("+-", "-") }

#[test]
fn every_corruption_line_is_read() {
    let file = |f: &str| -> Value { serde_json::from_slice(&std::fs::read(root().join("renderer/public/data").join(f)).unwrap()).unwrap() };
    let list = |v: &Value| -> Vec<String> { v.as_array().unwrap().iter().map(|e| e["text"].as_str().or(e.as_str()).unwrap().to_owned()).collect() };
    let special = file("poe2/corruption-special.json");
    let mut two = list(&file("poe2/corruption.json")["enchants"]);
    // The others are in the game's files but go on no item, and the site lists them as no enchantment.
    let on_gear = special["upgrades"].as_array().unwrap().iter().filter(|u| !u["on"].as_array().unwrap().is_empty()).cloned().collect();
    two.extend(list(&Value::Array(on_gear)));
    // A copy names the keystone.
    let cultivated: Vec<String> = special["cultivation"].as_object().unwrap().values().flat_map(list).map(|l| l.replace("Random 1 Keystone Passive Skill [1,38]", "Oasis")).collect();
    let mut lost = vec![];
    let mut read = |w: &'static World, head: &str, kind: ModifierType, bases: &[&str], lines: &[String]| for line in lines {
        let one = |base: &&str| {
            let text = format!("Item Class: Unique\nRarity: Rare\nSweep Thing\n{base}\n--------\nItem Level: 80\n--------\n{{ {head} }}\n{}\n--------\nCorrupted", rolled(line));
            parse(&w.data, &text).unwrap().new_mods.iter().any(|m| m.info.kind == kind && !m.stats.is_empty())
        };
        if !bases.iter().any(one) { lost.push(format!("{head}: {line}")) }
    };
    read(&TWO, "Corruption Enhancement", ModifierType::Enchant, crate::unique_lines::POE2, &two);
    read(&TWO, "Vaal Unique Modifier", ModifierType::Explicit, crate::unique_lines::POE2, &cultivated);
    read(&ONE, "Corruption Implicit Modifier", ModifierType::Implicit, crate::unique_lines::POE1, &list(&file("corrupted-implicits.json")["texts"]));
    assert!(lost.is_empty(), "{lost:#?}");
}

/// Omen of Putrefaction makes every mod a desecrated one and corrupts the item: all of them say so. On any other item only the one does.
#[test]
fn each_desecrated_mod_says_so() {
    let gloves = |plain: &str| format!("Item Class: Gloves\nRarity: Rare\nFate Talons\nMassive Mitts\n--------\nQuality: +20% (augmented)\nArmour: 599 (augmented)\n--------\nRequires: Level 80, 101 Str\n--------\nItem Level: 82\n--------\n{{ {plain}Prefix Modifier \"Studded\" (Tier: 6) \u{2014} Defences, Armour }}\n+53(28-56) to Armour\n{{ {plain}Suffix Modifier \"of the Titan\" (Tier: 1) \u{2014} Attribute }}\n+32(31-33) to Strength\n{{ Desecrated Suffix Modifier \"of Haast\" (Tier: 1) \u{2014} Elemental, Cold, Resistance }}\n+45(41-45)% to Cold Resistance\n--------\nCorrupted\n");
    for (plain, all) in [("Desecrated ", 3), ("", 1)] {
        let item = parse(&TWO.data, &gloves(plain)).unwrap();
        let origins: Vec<bool> = item.new_mods.iter().map(|m| m.info.origin.is_some()).collect();
        assert_eq!((origins.len(), origins.iter().filter(|o| **o).count(), origins[2]), (3, all, true), "{plain}");
        // Its rows, whatever totals stand beside them.
        let made = create_presets(&TWO.data, &TWO.tables, &item, &Options::new("Standard")).unwrap();
        for p in &made.presets {
            for row in p.stats.iter().filter_map(|s| match s { FilterOrGroup::Row(r) if r.is_kind(ModifierType::Explicit) => Some(r), _ => None }) {
                let own = row.sources.iter().all(|s| s.modifier.info.origin.is_some());
                assert_eq!(row.origin.is_some(), own && !row.sources.is_empty(), "{}", row.text);
            }
        }
    }
}
