//! PoE 2: an item as if its empty sockets held iron runes.
use crate::world::*;
use woke_core::{ParsedItem, parse};
use woke_price::actions::Edits;
use woke_price::actions::runes::lines_on;
use woke_price::actions::runes_in::{ByHand, RunesIn, follow, offer, raises, used};
use woke_price::look::dps::weapon_dps;
use woke_price::*;

const MANTLE: &str = "Item Class: Body Armours\nRarity: Rare\nTorment Mantle\nFeathered Raiment\n--------\nEnergy Shield: 453 (augmented)\n--------\nRequires: Level 65, 121 Int\n--------\nSockets: S S S S \n--------\nItem Level: 80\n--------\n{ Prefix Modifier \"Unfaltering\" (Tier: 1) \u{2014} Energy Shield }\n108(101-110)% increased Energy Shield\n{ Prefix Modifier \"Divine\" (Tier: 1) \u{2014} Energy Shield }\n+28(26-30) to maximum Energy Shield\n42(39-42)% increased Energy Shield\n";
fn bow(phys: &str, more: &str, mods: &str) -> String {
    format!("Item Class: Bows\nRarity: Rare\nDoom Song\nWarmonger Bow\n--------\nPhysical Damage: {phys}\n{more}Critical Hit Chance: 5.00%\nAttacks per Second: 1.20\n--------\nRequires: Level 77, 163 Dex\n--------\nSockets: S S \n--------\nItem Level: 82\n--------\n{mods}")
}
fn read(text: &str) -> ParsedItem { parse(&TWO.data, text).unwrap() }
fn offered(item: &ParsedItem) -> Option<RunesIn> { offer(&TWO.data, item, used(&lines_on(&TWO.data, item).0, item)?) }
fn numbers(r: &RunesIn, item: &ParsedItem, n: u32) -> Vec<(String, i64)> {
    r.numbers(&TWO.data, &TWO.tables, item, n, 10.).iter().map(|f| (f.trade_id[0].clone(), f.roll.as_ref().unwrap().value.trunc() as i64)).collect()
}

/// Guy's own item, and what the trade site says such an item has.
#[test]
fn a_defence_with_runes_in_it() {
    let item = read(MANTLE);
    let r = offered(&item).unwrap();
    assert_eq!((r.rune.as_str(), r.most), ("Greater Iron Rune", 4));
    let es = |n| numbers(&r, &item, n)[0].1;
    assert_eq!([es(0), es(1), es(2), es(3), es(4)], [543, 582, 621, 661, 700]);
    let with = r.put_in(&TWO.data, &item, 2);
    assert!(with.raw_text.contains("\nEnergy Shield: 518 (augmented)\n"), "{}", with.raw_text);
    assert_eq!(with.rune_mods.unwrap(), ["36% increased Armour, Evasion and Energy Shield"]);
    // One the game really wrote with its runes: taking two out of its sum and putting them back is the same item.
    let full = read(&MANTLE.replace("453", &format!("{}", with.armour_es.unwrap())).replace("--------\n{ Prefix Modifier \"Unf", "--------\n36% increased Armour, Evasion and Energy Shield (rune)\n--------\n{ Prefix Modifier \"Unf"));
    let left = offered(&full).unwrap();
    assert_eq!((left.most, numbers(&left, &full, 2)[0].1), (2, 699), "the game writes whole numbers");
}

#[test]
fn only_empty_sockets_are_filled() {
    let runes = |lines: &str| MANTLE.replace("--------\n{ Prefix Modifier \"Unf", &format!("--------\n{lines}\n--------\n{{ Prefix Modifier \"Unf"));
    let left = |lines: &str| { let item = read(&runes(lines)); assert!(item.rune_mods.is_some(), "{lines}"); offered(&item).map(|r| r.most) };
    assert_eq!(left("18% increased Armour, Evasion and Energy Shield (rune)"), Some(3));
    assert_eq!(left("54% increased Armour, Evasion and Energy Shield (rune)"), Some(1));
    assert_eq!(left("72% increased Armour, Evasion and Energy Shield (rune)"), None);
    // 12% is what a rune gave before a patch.
    assert_eq!(left("18% increased Armour, Evasion and Energy Shield (rune)\n+12% to Fire Resistance (rune)"), Some(2));
    // Two Lesser Body Runes say what one Body Rune says: both sockets may be full.
    assert_eq!(left("+60 to maximum Life (rune)"), Some(2));
    assert_eq!(left("56% increased Armour, Evasion and Energy Shield (rune)"), None);
    assert_eq!(left("60% increased Armour, Evasion and Energy Shield (rune)"), Some(1), "three perfect ones");
    // Nobody knows how many sockets this takes: nothing is made up.
    assert_eq!(left("A line from a later patch (rune)"), None);
    assert!(offered(&read(&MANTLE.replace("S S S S ", ""))).is_none());
    // A mirrored item can't be changed any more, a corrupted one can take runes.
    assert!(offered(&read(&format!("{MANTLE}--------\nMirrored\n"))).is_none());
    assert_eq!(offered(&read(&format!("{MANTLE}--------\nCorrupted\n"))).unwrap().most, 4);
}

#[test]
fn a_weapon_takes_the_rune_that_gives_more() {
    let dps = |item: &ParsedItem| weapon_dps(&TWO.data, item).unwrap().total.value;
    let phys = read(&bow("150-250 (augmented)", "", "{ Prefix Modifier \"Tyrannical\" (Tier: 2) \u{2014} Damage, Physical, Attack }\n150(135-154)% increased Physical Damage\n"));
    let r = offered(&phys).unwrap();
    assert_eq!((r.rune.as_str(), r.most), ("Greater Iron Rune", 2));
    // 200 on average, at 20% quality, 1.2 times a second: from 250% to 286%.
    assert!((dps(&r.put_in(&TWO.data, &phys, 2)) - 200. * 1.2 * 1.2 * 2.86 / 2.5).abs() < 0.01);
    let ele = read(&bow("30-50", "Lightning Damage: 10-290 (augmented)\n", "{ Prefix Modifier \"Electrocuting\" (Tier: 1) \u{2014} Damage, Elemental, Lightning, Attack }\nAdds 10(10-18) to 290(200-300) Lightning Damage\n"));
    let r = offered(&ele).unwrap();
    assert_eq!(r.rune, "Greater Storm Rune");
    let more = dps(&r.put_in(&TWO.data, &ele, 2)) - dps(&ele);
    assert!((more - 2. * 15.5 * 1.2).abs() < 0.01, "{more}");
    // Two runes here: one gives both lines, the other more of the first.
    let mace = "Item Class: Two Hand Maces\nRarity: Rare\nDoom Bane\nSledgehammer\n--------\nPhysical Damage: 50-90\nFire Damage: 17-22 (augmented)\nCritical Hit Chance: 5.00%\nAttacks per Second: 1.05\n--------\nSockets: S S S\n--------\nItem Level: 82\n--------\nAdds 17 to 22 Fire Damage (rune)\n15% of Skill Mana Costs Converted to Life Costs (rune)\n--------\n{ Prefix Modifier \"Vigorous\" (Tier: 2) }\n+90(85-99) to maximum Life";
    assert_eq!(offered(&read(mace)).map(|r| r.most), Some(1));
    // A wand's iron rune gives spell damage.
    let wand = "Item Class: Wands\nRarity: Rare\nDoom Song\nAttuned Wand\n--------\nRequires: Level 2\n--------\nSockets: S S \n--------\nItem Level: 82\n--------\n{ Prefix Modifier \"Apprentice's\" (Tier: 7) \u{2014} Damage, Caster }\n30(25-34)% increased Spell Damage\n";
    assert!(offered(&read(wand)).is_none());
}

/// What the search asks goes up with them, and back down.
#[test]
fn the_search_follows() {
    let item = read(MANTLE);
    let options = Options::new("Standard");
    let mut presets = create_presets(&TWO.data, &TWO.tables, &item, &options).unwrap();
    let r = offered(&item).unwrap();
    let of = |n| r.numbers(&TWO.data, &TWO.tables, &item, n, options.search_stat_range);
    let (none, two) = (of(0), of(2));
    let at = |p: &Presets| p.presets.iter().flat_map(|p| &p.stats).filter_map(|s| match s { FilterOrGroup::Row(f) if raises(f) => f.roll.clone().map(|r| (r.value, r.min, r.max)), _ => None }).collect::<Vec<_>>();
    let was = at(&presets);
    assert!(!was.is_empty());
    let (mut edits, mut hand) = (Edits::default(), ByHand::default());
    follow(&mut presets, &mut edits, &mut hand, &none, &two);
    let up = at(&presets);
    assert!(up.iter().all(|r| r.0.trunc() == 621. && r.1.unwrap() > was[0].1.unwrap() * 1.1), "{was:?} {up:?}");
    follow(&mut presets, &mut edits, &mut hand, &two, &none);
    assert_eq!(at(&presets), was, "just as it was");
    // A number typed by hand goes up as much.
    let set = |p: &mut Presets, v| for s in p.presets.iter_mut().flat_map(|p| &mut p.stats) { if let FilterOrGroup::Row(f) = s && raises(f) { f.roll.as_mut().unwrap().min = v } };
    set(&mut presets, Some(500.));
    follow(&mut presets, &mut edits, &mut hand, &none, &two);
    assert_eq!(at(&presets)[0].1, Some((500. * two[0].roll.as_ref().unwrap().value / none[0].roll.as_ref().unwrap().value).round()));
    follow(&mut presets, &mut edits, &mut hand, &two, &none);
    assert_eq!(at(&presets)[0].1, Some(500.));
    // By any steps, and wherever it was typed.
    let all: Vec<_> = (0..=4).map(of).collect();
    for typed in 300..700 {
        for start in [0, 4] {
            set(&mut presets, Some(f64::from(typed)));
            let way: Vec<usize> = if start == 0 { vec![0, 4, 3, 2, 1, 0] } else { vec![4, 0, 2, 4] };
            for w in way.windows(2) { follow(&mut presets, &mut edits, &mut hand, &all[w[0]], &all[w[1]]) }
            assert_eq!(at(&presets)[0].1, Some(f64::from(typed)), "from {start}");
        }
    }
}

#[test]
fn poe_1_has_no_runes() {
    for file in ["items/map-rare-t16.txt"] { assert!(offer(&ONE.data, &parse(&ONE.data, &text(file)).unwrap(), 0).is_none()) }
    let item = parse(&ONE.data, "Item Class: Body Armours\nRarity: Rare\nGolem Hide\nTriumphant Lamellar\n--------\nArmour: 1031 (augmented)\n--------\nRequirements:\nLevel: 69\n--------\nSockets: R-G-G\n--------\nItem Level: 84\n").unwrap();
    assert!(offer(&ONE.data, &item, 0).is_none());
}
