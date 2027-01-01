//! How good the rolls behind a DPS or a defence are, and what a Divine Orb could still add.
use crate::world::*;
use woke_core::{ParsedItem, parse};
use woke_price::look::divine::{Divine, of_defence, of_weapon};
use woke_price::look::dps::weapon_dps;
use woke_price::look::tooltip::{Words, tooltip};
use woke_price::*;

const SWORD: &str = r#"Item Class: Two Hand Swords
Rarity: Rare
Dragon Edge
Greatsword
--------
Quality: +20% (augmented)
Physical Damage: 553-1,157 (augmented)
Critical Hit Chance: 7.50%
Attacks per Second: 1.26 (augmented)
--------
Requires: Level 78, 157 Str
--------
Sockets: S S S 
--------
Item Level: 82
--------
60% increased Physical Damage (rune)
--------
{ Implicit Modifier }
26(25)% increased Melee Strike Range with this weapon
--------
{ Prefix Modifier "Flaring" (Tier: 1) — Damage, Physical, Attack }
Adds 40(34-51) to 63(58-86) Physical Damage
{ Prefix Modifier "Tyrannical" (Tier: 2) — Damage, Physical, Attack }
160(138-165)% increased Physical Damage
{ Prefix Modifier "Conqueror's" (Tier: 3) — Damage, Physical, Attack }
61(55-64)% increased Physical Damage
+165(124-149) to Accuracy Rating
{ Suffix Modifier "of Combat" (Tier: 1) }
+5 to Level of all Melee Skills
{ Suffix Modifier "of the Gods" (Tier: 1) — Attribute }
+30(31-33) to Strength
{ Suffix Modifier "of Celebration" (Tier: 1) — Attack, Speed }
26(26-28)% increased Attack Speed
--------
Sanctified"#;
const ROBE: &str = r#"Item Class: Body Armours
Rarity: Rare
Vengeance Guardian
Vile Robe
--------
Quality: +20% (augmented)
Energy Shield: 968 (augmented)
--------
Requires: Level 65, 121 Int
--------
Sockets: S S 
--------
Item Level: 80
--------
40% increased Armour, Evasion and Energy Shield (rune)
--------
{ Prefix Modifier "Unfaltering" (Tier: 1) — Energy Shield }
104(101-110)% increased Energy Shield
{ Prefix Modifier "Incandescent" (Tier: 2) — Energy Shield }
+86(81-90) to maximum Energy Shield
{ Prefix Modifier "Divine" (Tier: 1) — Energy Shield }
+28(26-30) to maximum Energy Shield
39(39-42)% increased Energy Shield
{ Suffix Modifier "of the Yeti" (Tier: 5) — Elemental, Cold, Resistance }
+23(21-25)% to Cold Resistance
{ Suffix Modifier "of the Volcano" (Tier: 3) — Elemental, Fire, Resistance }
+33(31-35)% to Fire Resistance"#;
const THREE: &str = r#"Item Class: Thrusting One Hand Swords
Rarity: Rare
Doom Edge
Jewelled Foil
--------
Thrusting One Hand Sword
Quality: +20% (augmented)
Physical Damage: 99-186 (augmented)
Elemental Damage: 14-218 (augmented)
Chaos Damage: 85-153 (augmented)
Critical Strike Chance: 5.50%
Attacks per Second: 2.00 (augmented)
Weapon Range: 1.4 metres
--------
Requirements:
Level: 68
Dex: 212
--------
Sockets: G-G-B
--------
Item Level: 84
--------
{ Implicit Modifier — Damage, Critical }
+25% to Global Critical Strike Multiplier
--------
{ Prefix Modifier "Tyrannical" (Tier: 2) — Damage, Physical, Attack }
158(155-169)% increased Physical Damage
{ Prefix Modifier "Electrocuting" (Tier: 3) — Damage, Elemental, Lightning, Attack }
Adds 14(10-18) to 218(200-230) Lightning Damage
{ Prefix Modifier "Malicious" (Tier: 1) — Damage, Chaos, Attack }
Adds 85(80-90) to 153(145-160) Chaos Damage
{ Suffix Modifier "of Infamy" (Tier: 2) — Attack, Speed }
25(23-25)% increased Attack Speed
{ Suffix Modifier "of the Magma" (Tier: 1) — Elemental, Fire, Resistance }
+34(31-35)% to Fire Resistance"#;
const ARMOUR: &str = r#"Item Class: Body Armours
Rarity: Rare
Golem Hide
Triumphant Lamellar
--------
Armour: 1031 (augmented)
Evasion Rating: 1021 (augmented)
--------
Requirements:
Level: 69
Str: 95
Dex: 116
--------
Sockets: R-G-G
--------
Item Level: 84
--------
{ Prefix Modifier "Sentinel's" (Tier: 1) — Defences, Armour, Evasion }
+92(81-100) to Armour
+85(73-87) to Evasion Rating
{ Prefix Modifier "Unfaltering" (Tier: 1) — Defences, Armour, Evasion }
105(101-110)% increased Armour and Evasion
{ Prefix Modifier "Fecund" (Tier: 1) — Life }
+115(110-129) to maximum Life
{ Suffix Modifier "of the Ice" (Tier: 1) — Elemental, Cold, Resistance }
+44(42-45)% to Cold Resistance"#;

fn read(w: &World, text: &str) -> ParsedItem { parse(&w.data, text).unwrap() }
fn round(d: &Divine) -> [f64; 4] { [d.now.round(), d.least.round(), d.most.round(), d.percent()] }
fn mods(d: &Divine) -> Vec<(&str, f64)> { d.mods.iter().map(|m| (m.0.as_str(), m.1.round())).collect() }

#[test]
fn a_sanctified_sword_says_its_rolls_but_not_to_divine_it() {
    let d = of_weapon(&TWO.data, &read(&TWO, SWORD)).unwrap();
    assert_eq!(round(&d), [1077., 969., 1219., 43.]);
    assert_eq!(mods(&d), [("Adds 40(34-51) to 63(58-86) Physical Damage", 98.), ("221(193-229)% increased Physical Damage", 23.), ("26(26-28)% increased Attack Speed", 17.)]);
    assert_eq!((d.stuck, d.worth_it(), d.quality), (Some("Sanctified"), false, None));
    // The same sword that can still be changed.
    let d = of_weapon(&TWO.data, &read(&TWO, SWORD.trim_end_matches("Sanctified").trim_end().trim_end_matches("--------"))).unwrap();
    assert_eq!((d.stuck, d.worth_it(), d.quality.map(|q| q.map(f64::round))), (None, true, Some([1167., 1321.])));
}

#[test]
fn two_mods_of_one_stat_are_one_line_of_an_energy_shield() {
    let d = of_defence(&TWO.data, &read(&TWO, ROBE), "es").unwrap();
    assert_eq!((round(&d), d.quality.map(|q| q.map(f64::round))), ([968., 934., 1020., 39.], Some([1049., 1105.])));
    assert_eq!(mods(&d), [("143(140-152)% increased Energy Shield", 31.), ("+114(107-120) to maximum Energy Shield", 20.)]);
    assert_eq!(d.base, None);
}

#[test]
fn quality_raises_only_the_physical_part() {
    let d = of_weapon(&ONE.data, &read(&ONE, THREE)).unwrap();
    assert_eq!((round(&d), d.quality.map(|q| q.map(f64::round))), ([755., 705., 795., 55.], Some([779., 820.])));
    // A fractured mod is locked: it has no line, and its roll is no part of the range.
    let locked = THREE.replace("{ Prefix Modifier \"Malicious\"", "{ Fractured Prefix Modifier \"Malicious\"");
    let d = of_weapon(&ONE.data, &read(&ONE, &locked)).unwrap();
    assert!(d.most < 790. && d.now.round() == 755. && !d.mods.iter().any(|m| m.0.contains("Chaos")), "{d:?}");
}

/// A Divine Orb leaves a PoE 1 armour's own roll alone, so that is told apart from the mods.
#[test]
fn an_armours_own_roll_is_for_a_sacred_orb() {
    let d = of_defence(&ONE.data, &read(&ONE, ARMOUR), "armour").unwrap();
    assert_eq!((round(&d), d.below_20), ([1237., 1187., 1288., 50.], true));
    assert_eq!(mods(&d), [("105(101-110)% increased Armour and Evasion", 30.), ("+92(81-100) to Armour", 20.)]);
    let b = d.base.unwrap();
    assert_eq!([b.now.round(), b.least, b.most, b.percent(), b.adds.round()], [411., 380., 437., 54., 64.]);
}

/// A search for the base alone has no DPS to say it of, and a soul core's chaos is no part of it.
#[test]
fn only_a_dps_line_says_it() {
    let lines = |w: &World, text: &str, preset: &str| {
        let item = read(w, text);
        let made = create_presets(&w.data, &w.tables, &item, &Options::new("Standard")).unwrap();
        let p = made.presets.iter().find(|p| preset.is_empty() || p.id == preset).expect("the preset");
        tooltip(&w.data, &item, &p.stats, &[], false, false).lines().filter_map(|l| match &l.words { Words::Prop { label, key, .. } if matches!(*key, "dps" | "phys" | "ele" | "chaos") => Some((label.clone(), l.divine.is_some())), _ => None }).collect::<Vec<_>>()
    };
    let base = lines(&ONE, &THREE.replace("Quality: +20%", "Quality: +19%"), "filters.preset_base_item");
    assert!(!base.is_empty() && base.iter().all(|l| l.0.ends_with("Damage") && !l.1), "{base:?}");
    let core = SWORD.replace("Critical Hit Chance", "Chaos Damage: 19-29 (augmented)\nCritical Hit Chance").replace("(rune)\n", "(rune)\nAdds 19 to 29 Chaos damage (rune)\n");
    assert_eq!(lines(&TWO, &core, ""), [("Physical DPS".to_owned(), true), ("Chaos Damage".to_owned(), false)]);
}

/// What it says now is what the search asks for, on every item of both games, and each one's words have no gap.
#[test]
fn it_says_the_number_that_is_searched() {
    let mut seen = [0, 0];
    for (k, w, folder) in [(0, &*ONE, "items"), (1, &*TWO, "poe2")] {
        for file in std::fs::read_dir(root().join("testing/fixtures").join(folder)).unwrap().filter_map(|f| f.ok()?.file_name().into_string().ok()).filter(|f| f.ends_with(".txt")) {
            let Ok(item) = parse(&w.data, &text(&format!("{folder}/{file}"))) else { continue };
            let Ok(made) = create_presets(&w.data, &w.tables, &item, &Options::new("Standard")) else { continue };
            for l in tooltip(&w.data, &item, &made.presets[0].stats, &[], false, false).lines() {
                let (Some(d), Words::Prop { key, .. }) = (&l.divine, &l.words) else { continue };
                seen[k] += 1;
                let asked = match *key { "dps" | "phys" | "ele" | "chaos" => weapon_dps(&w.data, &item).unwrap().total.value, _ => made.presets[0].stats[l.row.unwrap()].head().roll.as_ref().unwrap().value };
                assert!((d.now - asked).abs() <= 1., "{file} {key}: {} and {asked}", d.now);
                assert!(d.least <= d.most && !d.mods.is_empty() && d.mods.iter().all(|m| !m.0.contains('#') && m.1 > -0.01), "{file}: {d:?}");
                if let Some(b) = &d.base { assert!(b.now > b.least - 1.5 && b.now < b.most + 1.5, "{file}: {b:?}") }
            }
        }
    }
    assert!(seen[0] > 5 && seen[1] > 5, "{seen:?}");
}
