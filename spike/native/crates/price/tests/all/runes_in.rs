//! PoE 2: an item as if its empty sockets held iron runes.
use crate::world::*;
use woke_core::{ParsedItem, parse};
use woke_price::actions::Edits;
use woke_price::actions::runes::lines_on;
use woke_price::actions::runes_in::{ByHand, Pick, RunesIn, choices, follow, offer, raises, used};
use woke_price::look::dps::weapon_dps;
use woke_price::*;

const MANTLE: &str = "Item Class: Body Armours\nRarity: Rare\nTorment Mantle\nFeathered Raiment\n--------\nEnergy Shield: 453 (augmented)\n--------\nRequires: Level 65, 121 Int\n--------\nSockets: S S S S \n--------\nItem Level: 80\n--------\n{ Prefix Modifier \"Unfaltering\" (Tier: 1) \u{2014} Energy Shield }\n108(101-110)% increased Energy Shield\n{ Prefix Modifier \"Divine\" (Tier: 1) \u{2014} Energy Shield }\n+28(26-30) to maximum Energy Shield\n42(39-42)% increased Energy Shield\n";
fn bow(phys: &str, more: &str, mods: &str) -> String {
    format!("Item Class: Bows\nRarity: Rare\nDoom Song\nWarmonger Bow\n--------\nPhysical Damage: {phys}\n{more}Critical Hit Chance: 5.00%\nAttacks per Second: 1.20\n--------\nRequires: Level 77, 163 Dex\n--------\nSockets: S S \n--------\nItem Level: 82\n--------\n{mods}")
}
fn read(text: &str) -> ParsedItem { parse(&TWO.data, text).unwrap() }
fn offered(item: &ParsedItem) -> Option<RunesIn> { offer(&TWO.data, &TWO.tables, item, used(&lines_on(&TWO.data, item).0, item), 0, &[]) }
fn numbers(r: &RunesIn, item: &ParsedItem, n: u32) -> Vec<(String, i64)> {
    r.numbers(&TWO.data, &TWO.tables, item, n, 10.).iter().map(|f| (f.trade_id[0].clone(), f.roll.as_ref().unwrap().value.trunc() as i64)).collect()
}

/// Guy's own item, and what the trade site says such an item has.
#[test]
fn a_defence_with_runes_in_it() {
    let item = read(MANTLE);
    let r = offered(&item).unwrap();
    assert_eq!((r.rune.as_str(), r.most()), ("Greater Iron Rune", 4));
    let es = |n| numbers(&r, &item, n)[0].1;
    assert_eq!([es(0), es(1), es(2), es(3), es(4)], [543, 582, 621, 661, 700]);
    let with = r.put_in(&TWO.data, &item, 2);
    assert!(with.raw_text.contains("\nEnergy Shield: 518 (augmented)\n"), "{}", with.raw_text);
    assert_eq!(with.rune_mods.unwrap(), ["36% increased Armour, Evasion and Energy Shield"]);
    // One the game really wrote with its runes: taking two out of its sum and putting them back is the same item.
    let full = read(&MANTLE.replace("453", &format!("{}", with.armour_es.unwrap())).replace("--------\n{ Prefix Modifier \"Unf", "--------\n36% increased Armour, Evasion and Energy Shield (rune)\n--------\n{ Prefix Modifier \"Unf"));
    let left = offered(&full).unwrap();
    assert_eq!((left.most(), numbers(&left, &full, 2)[0].1), (2, 699), "the game writes whole numbers");
}

#[test]
fn empty_sockets_first_then_all_of_them() {
    let runes = |lines: &str| MANTLE.replace("--------\n{ Prefix Modifier \"Unf", &format!("--------\n{lines}\n--------\n{{ Prefix Modifier \"Unf"));
    let left = |lines: &str| { let item = read(&runes(lines)); assert!(item.rune_mods.is_some(), "{lines}"); offered(&item).map(|r| r.steps) };
    assert_eq!(left("18% increased Armour, Evasion and Energy Shield (rune)"), Some(vec![1, 2, 3]));
    assert_eq!(left("54% increased Armour, Evasion and Energy Shield (rune)"), Some(vec![1]));
    assert_eq!(left("72% increased Armour, Evasion and Energy Shield (rune)"), None);
    // 12% is what a rune gave before a patch.
    assert_eq!(left("18% increased Armour, Evasion and Energy Shield (rune)\n+12% to Fire Resistance (rune)"), Some(vec![1, 2, 4]), "the last takes the other rune out");
    // Two Lesser Body Runes say what one Body Rune says: both sockets may be full.
    assert_eq!(left("+60 to maximum Life (rune)"), Some(vec![1, 2, 4]));
    assert_eq!(left("56% increased Armour, Evasion and Energy Shield (rune)"), Some(vec![4]), "full, of weaker ones");
    assert_eq!(left("60% increased Armour, Evasion and Energy Shield (rune)"), Some(vec![1]), "three perfect ones");
    // Nobody knows how many sockets this takes: all of them or none.
    assert_eq!(left("A line from a later patch (rune)"), Some(vec![4]));
    assert!(offered(&read(&MANTLE.replace("S S S S ", ""))).is_none());
    // A mirrored item can't be changed any more, a corrupted one can take runes.
    assert!(offered(&read(&format!("{MANTLE}--------\nMirrored\n"))).is_none());
    assert_eq!(offered(&read(&format!("{MANTLE}--------\nCorrupted\n"))).unwrap().most(), 4);
}

#[test]
fn a_weapon_takes_the_rune_that_gives_more() {
    let dps = |item: &ParsedItem| weapon_dps(&TWO.data, item).unwrap().total.value;
    let phys = read(&bow("150-250 (augmented)", "", "{ Prefix Modifier \"Tyrannical\" (Tier: 2) \u{2014} Damage, Physical, Attack }\n150(135-154)% increased Physical Damage\n"));
    let r = offered(&phys).unwrap();
    assert_eq!((r.rune.as_str(), r.most()), ("Greater Iron Rune", 2));
    // 200 on average, at 20% quality, 1.2 times a second: from 250% to 286%.
    assert!((dps(&r.put_in(&TWO.data, &phys, 2)) - 200. * 1.2 * 1.2 * 2.86 / 2.5).abs() < 0.01);
    let ele = read(&bow("30-50", "Lightning Damage: 10-290 (augmented)\n", "{ Prefix Modifier \"Electrocuting\" (Tier: 1) \u{2014} Damage, Elemental, Lightning, Attack }\nAdds 10(10-18) to 290(200-300) Lightning Damage\n"));
    let r = offered(&ele).unwrap();
    assert_eq!(r.rune, "Greater Storm Rune");
    let more = dps(&r.put_in(&TWO.data, &ele, 2)) - dps(&ele);
    assert!((more - 2. * 15.5 * 1.2).abs() < 0.01, "{more}");
    // Two runes here: one gives both lines, the other more of the first.
    let mace = "Item Class: Two Hand Maces\nRarity: Rare\nDoom Bane\nAberrant Sledge\n--------\nPhysical Damage: 50-90\nFire Damage: 17-22 (augmented)\nCritical Hit Chance: 5.00%\nAttacks per Second: 1.05\n--------\nSockets: S S S\n--------\nItem Level: 82\n--------\nAdds 17 to 22 Fire Damage (rune)\n15% of Skill Mana Costs Converted to Life Costs (rune)\n--------\n{ Prefix Modifier \"Vigorous\" (Tier: 2) }\n+90(85-99) to maximum Life";
    assert_eq!(offered(&read(mace)).map(|r| r.steps), Some(vec![1, 3]));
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
    for file in ["items/map-rare-t16.txt"] { assert!(offer(&ONE.data, &ONE.tables, &parse(&ONE.data, &text(file)).unwrap(), Some(0), 0, &[]).is_none()) }
    let item = parse(&ONE.data, "Item Class: Body Armours\nRarity: Rare\nGolem Hide\nTriumphant Lamellar\n--------\nArmour: 1031 (augmented)\n--------\nRequirements:\nLevel: 69\n--------\nSockets: R-G-G\n--------\nItem Level: 84\n").unwrap();
    assert!(offer(&ONE.data, &ONE.tables, &item, Some(0), 0, &[]).is_none());
}

/// Full of other runes: theirs go out of the numbers and the search, and come back.
#[test]
fn runes_in_place_of_others() {
    let options = Options::new("Standard");
    let dps = |item: &ParsedItem| weapon_dps(&TWO.data, item).unwrap();
    // 1 to 10, and 5% attack speed, in an item that has lightning damage of its own.
    let mods = "{ Prefix Modifier \"Electrocuting\" (Tier: 1) \u{2014} Damage, Elemental, Lightning, Attack }\nAdds 10(10-18) to 290(200-300) Lightning Damage\n{ Prefix Modifier \"Tyrannical\" (Tier: 2) \u{2014} Damage, Physical, Attack }\n150(135-154)% increased Physical Damage\n";
    let plain = read(&bow("150-250 (augmented)", "Lightning Damage: 10-290 (augmented)\n", mods));
    let full = bow("150-250 (augmented)", "Lightning Damage: 11-300 (augmented)\n", mods).replace("Attacks per Second: 1.20", "Attacks per Second: 1.26 (augmented)").replace("Item Level: 82\n--------\n", "Item Level: 82\n--------\nAdds 1 to 10 Lightning Damage (rune)\n5% increased Attack Speed (rune)\n--------\n");
    let full = read(&full);
    let r = offered(&full).unwrap();
    assert_eq!((r.steps.as_slice(), r.replaces(2)), (&[2][..], true));
    let (new, want) = (dps(&r.put_in(&TWO.data, &full, 2)), dps(&offered(&plain).unwrap().put_in(&TWO.data, &plain, 2)));
    assert!((new.total.value - want.total.value).abs() < 0.01 && (new.aps.value - 1.2).abs() < 1e-9, "{new:?} {want:?}");
    // The row that was searched for the old rune is off, and on again after.
    let mut presets = create_presets(&TWO.data, &TWO.tables, &full, &options).unwrap();
    for f in presets.presets.iter_mut().flat_map(|p| &mut p.stats).filter_map(|s| match s { FilterOrGroup::Row(f) => Some(f), _ => None }) { if f.origin == Some(Origin::Rune) { f.disabled = false } }
    let was = presets.clone();
    let rows = |p: &Presets| p.presets.iter().flat_map(|p| &p.stats).map(|s| s.head()).filter(|f| f.origin == Some(Origin::Rune)).map(|f| !f.disabled && !f.out).collect::<Vec<_>>();
    assert!(!rows(&was).is_empty());
    let (mut edits, mut hand) = (Edits::default(), ByHand::default());
    let of = |n| r.numbers(&TWO.data, &TWO.tables, &full, n, options.search_stat_range);
    follow(&mut presets, &mut edits, &mut hand, &of(0), &of(2));
    assert!(rows(&presets).iter().all(|on| !on));
    follow(&mut presets, &mut edits, &mut hand, &of(2), &of(0));
    assert_eq!(rows(&presets), rows(&was));
}

/// A rune that never leaves its socket stays, and so does what it gives.
#[test]
fn a_bound_rune_stays() {
    let rune = TWO.tables.bound_augments.iter().filter_map(|n| {
        let lines = lines_on(&TWO.data, &read(MANTLE)).0;
        lines.iter().find(|l| l.rune == *n && l.value.is_some() && !l.line.contains('\n')).map(|l| l.line.clone())
    }).min().unwrap();
    let item = read(&MANTLE.replace("S S S S ", "S S ").replace("--------\n{ Prefix Modifier \"Unf", &format!("--------\n{rune} (rune)\n+12% to Fire Resistance (rune)\n--------\n{{ Prefix Modifier \"Unf")));
    let r = offered(&item).unwrap();
    assert_eq!((r.rings(1), r.most()), (&[2][..], 1), "{rune}");
    assert_eq!(r.put_in(&TWO.data, &item, 1).rune_mods.unwrap(), [rune, "18% increased Armour, Evasion and Energy Shield".into()]);
}

/// Attack speed is asked for as it is without the old runes, and a shield's block too.
#[test]
fn speed_and_block_follow() {
    let options = Options::new("Standard");
    let shield = "Item Class: Shields\nRarity: Rare\nDoom Ward\nSplintered Tower Shield\n--------\nBlock chance: 30% (augmented)\nArmour: 100\n--------\nSockets: S \n--------\nItem Level: 82\n--------\n15% increased Block chance (rune)\n--------\n{ Prefix Modifier \"Reinforced\" (Tier: 3) \u{2014} Defences }\n+20(16-25) to Armour\n";
    let bow = bow("150-250 (augmented)", "", "{ Prefix Modifier \"Tyrannical\" (Tier: 2) \u{2014} Damage, Physical, Attack }\n150(135-154)% increased Physical Damage\n").replace("Attacks per Second: 1.20", "Attacks per Second: 1.26 (augmented)").replace("Item Level: 82\n--------\n", "Item Level: 82\n--------\n5% increased Attack Speed (rune)\n12% increased Mana Regeneration Rate (rune)\n--------\n");
    for (text, id, was, now) in [(shield, "item.block", 30., 26.), (&bow, "item.aps", 1.26, 1.2)] {
        let item = read(text);
        let r = offered(&item).unwrap_or_else(|| panic!("{id}"));
        let mut presets = create_presets(&TWO.data, &TWO.tables, &item, &options).unwrap();
        let of = |n| r.numbers(&TWO.data, &TWO.tables, &item, n, options.search_stat_range);
        let at = |p: &Presets| p.presets.iter().flat_map(|p| &p.stats).map(|s| s.head()).find(|f| f.trade_id[0] == id).unwrap().roll.clone().unwrap();
        let first = at(&presets);
        assert!((first.value - was).abs() < 0.01);
        let (mut edits, mut hand) = (Edits::default(), ByHand::default());
        follow(&mut presets, &mut edits, &mut hand, &of(0), &of(r.most()));
        assert!((at(&presets).value - now).abs() < 0.01 && at(&presets).min < first.min, "{id} {:?}", at(&presets));
        follow(&mut presets, &mut edits, &mut hand, &of(r.most()), &of(0));
        assert_eq!(at(&presets), first);
    }
}

/// Asked for more sockets than it has, it is priced as if it had them, up to what the game gives one like it.
#[test]
fn as_many_as_the_sockets_asked_for() {
    let asked = |text: &str, asked: u32| { let item = read(text); offer(&TWO.data, &TWO.tables, &item, used(&lines_on(&TWO.data, &item).0, &item), asked, &[]).map(|r| r.steps) };
    let two = MANTLE.replace("S S S S ", "S S ");
    for (n, steps) in [(0, vec![1, 2]), (1, vec![1, 2]), (3, vec![1, 2, 3]), (4, vec![1, 2, 3, 4]), (6, vec![1, 2, 3, 4])] { assert_eq!(asked(&two, n), Some(steps), "{n}") }
    // Beside its own in the new one, or all of them in place of its own.
    let full = two.replace("--------\n{ Prefix Modifier \"Unf", "--------\n+12% to Fire Resistance (rune)\n+12% to Cold Resistance (rune)\n--------\n{ Prefix Modifier \"Unf");
    assert_eq!((asked(&full, 0), asked(&full, 3)), (Some(vec![2]), Some(vec![1, 3])));
    // None yet: nothing, until it is asked for.
    let none = MANTLE.replace("Sockets: S S S S \n--------\n", "");
    assert_eq!((asked(&none, 0), asked(&none, 2)), (None, Some(vec![1, 2])));
}

/// An item that makes runes stronger: 0.45% of life a second is 0.54%, not none.
#[test]
fn a_small_number_raised() {
    let item = read(&format!("{MANTLE}{{ Suffix Modifier \"of Runes\" (Tier: 1) }}\n20(10-20)% increased effect of Socketed Runes\n"));
    let all = choices(&TWO.data, &TWO.tables, &item);
    let says = |name: &str| all.iter().find(|c| c.rune == name).unwrap().words().map(String::from).collect::<Vec<_>>();
    assert_eq!((says("Greater Rebirth Rune"), says("Greater Iron Rune")), (vec!["Regenerate 0.54% of maximum Life per second".into()], vec!["21% increased Armour, Evasion and Energy Shield".into()]));
}

/// 60 Life is one strong rune or two weak ones: with another rune in one of the sockets none of it is sure to be left.
#[test]
fn what_can_not_be_told_goes() {
    let with = |line: &str| {
        let item = read(&MANTLE.replace("S S S S ", "S S ").replace("--------\n{ Prefix Modifier \"Unf", &format!("--------\n{line} (rune)\n--------\n{{ Prefix Modifier \"Unf")));
        let picks = [Pick { ring: 1, rune: "Greater Desert Rune".into() }];
        offer(&TWO.data, &TWO.tables, &item, used(&lines_on(&TWO.data, &item).0, &item), 0, &picks).unwrap().put_in(&TWO.data, &item, 0).rune_mods.unwrap()
    };
    assert_eq!(with("+60 to maximum Life").len(), 1);
    assert_eq!(with("+150 to maximum Life")[0], "+75 to maximum Life");
}
