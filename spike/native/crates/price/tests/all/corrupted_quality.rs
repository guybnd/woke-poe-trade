//! PoE 2's trade site counts a corrupted item at its own quality, PoE 1's at 20% like any other.
use crate::world::*;
use woke_core::parse;
use woke_price::actions::runes::lines_on;
use woke_price::actions::runes_in::{offer, used};
use woke_price::look::divine::of_defence;
use woke_price::look::dps::weapon_dps;
use woke_price::look::tooltip::{Words, tooltip};
use woke_price::*;

const ROBE: &str = "Item Class: Body Armours\nRarity: Rare\nTorment Mantle\nFeathered Raiment\n--------\nQuality: +10% (augmented)\nEnergy Shield: 498 (augmented)\n--------\nRequires: Level 65, 121 Int\n--------\nSockets: S S \n--------\nItem Level: 80\n--------\n{ Prefix Modifier \"Unfaltering\" (Tier: 1) \u{2014} Energy Shield }\n108(101-110)% increased Energy Shield\n{ Prefix Modifier \"Divine\" (Tier: 1) \u{2014} Energy Shield }\n+28(26-30) to maximum Energy Shield\n42(39-42)% increased Energy Shield\n";
const LAMELLAR: &str = "Item Class: Body Armours\nRarity: Rare\nDoom Shell\nTriumphant Lamellar\n--------\nQuality: +5% (augmented)\nArmour: 718 (augmented)\nEvasion Rating: 901 (augmented)\n--------\nItem Level: 84\n--------\n{ Prefix Modifier \"Hummingbird's\" (Tier: 3) \u{2014} Armour, Evasion }\n74(68-79)% increased Armour and Evasion\n";

fn corrupt(text: &str) -> String { format!("{text}--------\nCorrupted\n") }
/// The number its row searches from, before any slack, and what its line adds to the item's own.
fn row(w: &World, text: &str, id: &str, key: &str) -> (f64, Option<String>) {
    let item = parse(&w.data, text).unwrap();
    let made = create_presets(&w.data, &w.tables, &item, &Options::new("Standard")).unwrap();
    let stats = made.presets.into_iter().find(|p| p.id == made.active).unwrap().stats;
    let value = stats.iter().map(FilterOrGroup::head).find(|f| f.trade_id.first().is_some_and(|t| t == id)).unwrap().roll.as_ref().unwrap().value;
    let said = tooltip(&w.data, &item, &stats, &[], false, false).lines().into_iter().find_map(|l| match &l.words { Words::Prop { key: k, dps, .. } if *k == key => Some(dps.clone()), _ => None });
    (value.round(), said.unwrap())
}

#[test]
fn a_corrupted_poe_2_item_is_searched_as_it_is() {
    let es = |text: &str| row(&TWO, text, "item.energy_shield", "es");
    assert_eq!(es(ROBE), (543., Some("543 at 20%".into())));
    assert_eq!(es(&corrupt(ROBE)), (498., None));
    // None at all is none, and more than 20% stays what it is.
    let (none, more) = (ROBE.replace("Quality: +10% (augmented)\n", "").replace("498", "453"), ROBE.replace("+10%", "+30%").replace("498", "588"));
    assert_eq!((es(&none).0, es(&corrupt(&none))), (543., (453., None)));
    assert_eq!((es(&more).0, es(&corrupt(&more)).0), (588., 588.));
}

/// The roll percentage and the number with runes stand beside that number, so they go by it too.
#[test]
fn what_stands_beside_it_goes_along() {
    let item = parse(&TWO.data, &corrupt(ROBE)).unwrap();
    let d = of_defence(&TWO.data, &item, "es").unwrap();
    assert_eq!((d.now, d.below_20, d.quality), (498., false, None));
    let runes = offer(&TWO.data, &TWO.tables, &item, used(&lines_on(&TWO.data, &item).0, &item), 0, &[]).unwrap();
    let with = runes.put_in(&TWO.data, &item, 2);
    assert!(with.armour_es.unwrap() > 498.);
    let made = create_presets(&TWO.data, &TWO.tables, &with, &Options::new("Standard")).unwrap();
    let roll = made.presets[0].stats.iter().map(FilterOrGroup::head).find(|f| f.trade_id.first().is_some_and(|t| t == "item.energy_shield")).unwrap().roll.as_ref().unwrap().value;
    assert!((roll - with.armour_es.unwrap()).abs() < 1., "{roll} {:?}", with.armour_es);
}

#[test]
fn a_corrupted_poe_2_weapon_too() {
    let bow = "Item Class: Bows\nRarity: Rare\nDoom Song\nGemini Bow\n--------\nQuality: +10% (augmented)\nPhysical Damage: 110-220 (augmented)\nCritical Hit Chance: 5.00%\nAttacks per Second: 1.00\n--------\nItem Level: 80\n--------\n{ Prefix Modifier \"Merciless\" (Tier: 1) \u{2014} Damage, Physical, Attack }\n100(90-110)% increased Physical Damage\n";
    let phys = |text: &str| weapon_dps(&TWO.data, &parse(&TWO.data, text).unwrap()).unwrap().phys.value.round();
    assert_eq!((phys(bow), phys(&corrupt(bow))), (180., 165.));
}

/// A listing with these numbers says 821 and 1029 on the site.
#[test]
fn poe_1_counts_20_for_a_corrupted_item() {
    for text in [LAMELLAR.to_owned(), corrupt(LAMELLAR)] {
        let (armour, evasion) = (row(&ONE, &text, "item.armour", "armour"), row(&ONE, &text, "item.evasion_rating", "evasion"));
        assert!((armour.0 - 821.).abs() <= 1. && (evasion.0 - 1029.).abs() <= 1., "{armour:?} {evasion:?}");
        assert!(armour.1.unwrap().ends_with("at 20%"));
    }
}
