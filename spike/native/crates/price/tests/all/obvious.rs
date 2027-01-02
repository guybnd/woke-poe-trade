//! How a rare starts: only what its gear is bought for, on items corrupted or not.
use crate::world::*;
use woke_price::actions::Edits;
use woke_price::filters::wanted::{Fractured, Kind, Obvious, Start};
use woke_price::*;

fn open(w: &'static World, file: &str, start: Start) -> Open { with(w, file, Options { start, fractured: Fractured::Good, ..Options::new("Standard") }) }
fn with(w: &'static World, file: &str, o: Options) -> Open {
    let item = woke_core::parse(&w.data, &text(file)).unwrap();
    let made = create_presets(&w.data, &w.tables, &item, &Options { like_mine: false, ..o }).unwrap();
    let preset = made.presets.into_iter().find(|p| p.id == made.active).unwrap();
    Open { w, item, preset, edits: Edits::default() }
}
fn on(o: &Open) -> Vec<&str> { o.ticked().into_iter().map(|i| o.row(i).stat_ref.as_str()).collect() }

#[test]
fn a_rare_starts_with_its_obvious_mods() {
    let res = "+#% total Elemental Resistance";
    let (res2, life) = ("#% total Elemental Resistance", "+# total maximum Life");
    for (w, file, wants) in [
        // Flat damage on a ring isn't obvious.
        (&*ONE, "items/rare-ring.txt", vec![res, life]),
        // Life of tier 4 isn't.
        (&*ONE, "items/rare-belt-catalysed.txt", vec![res]),
        (&*ONE, "items/rare-body-armour-es.txt", vec!["Energy Shield: #", res, "+#% total to Chaos Resistance", life]),
        // A weapon by its DPS and a high critical chance, never its resistance.
        (&*ONE, "items/rare-sword-ele-chaos.txt", vec!["Total DPS: #", "Critical Strike Chance: #%"]),
        (&*ONE, "items/rare-ring-fractured.txt", vec![res, life]),
        (&*TWO, "poe2/RareRingResLife.txt", vec![res2, life]),
        (&*TWO, "poe2/RareFocus.txt", vec![res2, "#% increased Spell Damage"]),
        (&*TWO, "poe2/RareSpear.txt", vec!["Physical DPS: #", "Critical Hit Chance: #%"]),
        (&*TWO, "poe2/RareStaffSanctified.txt", vec!["Gain #% of Damage as Extra Fire Damage", "#% increased Spell Damage", "# to Level of all Fire Spell Skills"]),
        // Its three prefixes and sockets say nothing.
        (&*TWO, "poe2/RareGoldenTarge.txt", vec![]),
    ] {
        assert_eq!(on(&open(w, file, Start::Obvious)), wants, "{file}");
        assert!(on(&open(w, file, Start::Nothing)).is_empty(), "{file}: none is none");
    }
}

/// Deflection and armour that applies to elemental damage: PoE 2 only, each by its own switch and its tier.
#[test]
fn deflection_and_armour_as_ele_are_kinds() {
    let (deflect, armour) = ("Gain Deflection Rating equal to #% of Evasion Rating", "#% of Armour also applies to Elemental Damage");
    let own = text("poe2/RareBodyDeflectionArmourAsEle.txt");
    let ticks = |w: &'static World, t: &str, obvious| {
        let item = woke_core::parse(&w.data, t).unwrap();
        let made = create_presets(&w.data, &w.tables, &item, &Options { start: Start::Obvious, obvious, ..Options::new("Standard") }).unwrap();
        let preset = made.presets.into_iter().find(|p| p.id == made.active).unwrap();
        on(&Open { w, item, preset, edits: Edits::default() }).into_iter().filter(|r| [deflect, armour].contains(r)).map(str::to_owned).collect::<Vec<_>>()
    };
    assert_eq!(ticks(&TWO, &own, Obvious::default()), [deflect, armour]);
    for (kind, left) in [(Kind::Deflection, armour), (Kind::ArmourAsEle, deflect)] {
        let mut o = Obvious::default();
        o.set(kind, false);
        assert_eq!(ticks(&TWO, &own, o), [left], "without {kind:?}");
        assert!(kind.is_in(true) && !kind.is_in(false));
    }
    let low = own.replace("(Tier: 2)", "(Tier: 4)").replace("(Tier: 1)", "(Tier: 4)");
    assert!(ticks(&TWO, &low, Obvious::default()).is_empty(), "tier 4");
    // On boots too, which sell on little else, and a shield.
    for (class, base) in [("Body Armours", "Lizardscale Coat"), ("Boots", "Steeltoe Boots"), ("Shields", "Bulwark Tower Shield"), ("Helmets", "Brimmed Helm")] {
        assert_eq!(ticks(&TWO, &own.replace("Body Armours", class).replace("Lizardscale Coat", base), Obvious::default()), [deflect, armour], "{base}");
    }
}

/// What gear nobody made a list for sells on isn't known: it starts with its best mods, and a cluster jewel with what makes it one.
#[test]
fn jewels_start_with_their_best_mods() {
    for (w, file) in [(&*ONE, "items/rare-cluster-large.txt"), (&*ONE, "items/rare-jewel-cobalt.txt"), (&*TWO, "poe2/RareRubyJewel.txt")] {
        let best = open(w, file, Start::Best);
        assert!(!on(&best).is_empty(), "{file}");
        assert_eq!(on(&open(w, file, Start::Obvious)), on(&best), "{file}");
        assert!(on(&open(w, file, Start::Nothing)).is_empty(), "{file}");
    }
}

/// A sceptre whose mods raised its Spirit: by its own switch, and off with "None".
#[test]
fn raised_spirit_is_a_kind_too() {
    let file = "poe2/SpectreIncSpirit.txt";
    let has = |o: &Open| on(o).contains(&"Spirit: #");
    assert!(has(&open(&TWO, file, Start::Obvious)) && !has(&open(&TWO, file, Start::Nothing)));
    let item = woke_core::parse(&TWO.data, &text(file)).unwrap();
    let mut obvious = Obvious::default();
    obvious.set(Kind::Spirit, false);
    let made = create_presets(&TWO.data, &TWO.tables, &item, &Options { start: Start::Obvious, obvious, ..Options::new("Standard") }).unwrap();
    let preset = made.presets.into_iter().find(|p| p.id == made.active).unwrap();
    assert!(!has(&Open { w: &TWO, item, preset, edits: Edits::default() }));
}

/// Other numbers from the settings: not on a row set by hand, and a mod left out has none until it is back.
#[test]
fn another_range_leaves_numbers_set_by_hand() {
    for (w, file) in [(&*ONE, "items/rare-sword-ele-chaos.txt"), (&*TWO, "poe2/RareFocus.txt")] {
        let made = |range: f64| {
            let item = woke_core::parse(&w.data, &text(file)).unwrap();
            let made = create_presets(&w.data, &w.tables, &item, &Options { search_stat_range: range, ..Options::new("Standard") }).unwrap();
            let preset = made.presets.into_iter().find(|p| p.id == made.active).unwrap();
            Open { w, item, preset, edits: Edits::default() }
        };
        let (was, new, mut o) = (made(10.), made(0.), made(10.));
        let differ: Vec<usize> = (0..o.preset.stats.len()).filter(|&i| matches!(o.preset.stats[i], FilterOrGroup::Row(_)) && was.min(i) != new.min(i)).collect();
        let left = *differ.iter().find(|&&i| woke_price::actions::can_exclude(o.row(i))).unwrap();
        let [hand, other] = *differ.iter().copied().filter(|&i| i != left).take(2).collect::<Vec<_>>() else { panic!("{file}") };
        if let FilterOrGroup::Row(r) = &mut o.preset.stats[hand] { r.roll.as_mut().unwrap().min = Some(7.) }
        let id = o.row(left).id;
        o.panel().toggle_exclude(id);
        o.panel().numbers_like(&was.preset, &new.preset);
        assert_eq!((o.min(hand), o.min(other), o.min(left)), (Some(7.), new.min(other), None), "{file}");
        o.panel().toggle_exclude(id);
        assert_eq!(o.min(left), new.min(left), "{file}");
    }
}

/// Only "like mine" asks for the item's own state. A gem and what a corruption gave stay as they were.
#[test]
fn corrupted_and_sanctified_start_off() {
    for (w, file) in [(&*ONE, "items/rare-ring.txt"), (&*TWO, "poe2/RareRingResLife.txt"), (&*TWO, "poe2/RareStaffSanctified.txt")] {
        let q = open(w, file, Start::Obvious).query();
        let misc = &q["filters"]["misc_filters"]["filters"];
        assert!(misc["corrupted"].is_null() && misc["sanctified"].is_null(), "{file}: {misc}");
    }
    let own = Open::of(&TWO, "poe2/RareStaffSanctified.txt").query();
    assert_eq!(own["filters"]["misc_filters"]["filters"]["sanctified"]["option"], "true");
}

/// The menu puts another start on an open check, and a number typed stays.
#[test]
fn another_start_goes_on_an_open_check() {
    for (w, file) in [(&*ONE, "items/rare-ring.txt"), (&*TWO, "poe2/RareFocus.txt")] {
        let best = open(w, file, Start::Best);
        let mut o = open(w, file, Start::Obvious);
        let at = o.ticked()[0];
        if let FilterOrGroup::Row(r) = &mut o.preset.stats[at] { r.roll.as_mut().unwrap().min = Some(7.) }
        let to = o.panel().ticks_like(&best.preset);
        o.panel().tick_only(&to);
        assert_eq!((on(&o), o.min(at)), (on(&best), Some(7.)), "{file}");
        assert!(o.panel().clear_all() && on(&o).is_empty());
        // The box brings those back; "Every mod" is all of them.
        o.panel().toggle_all();
        assert_eq!(on(&o), on(&best), "{file}");
        o.panel().tick_every();
        assert!(best.ticked().iter().all(|i| o.ticked().contains(i)), "{file}");
    }
}

/// "Fractured mods": only what its gear is bought for, all of them, or none. The item's own fractured filter and its base go the same way.
#[test]
fn fractured_mods_start_as_the_player_says() {
    let asks = |o: &Open| { let q = o.query().to_string(); q.contains("\"fractured.") && q.contains("\"disabled\":false") && on_fractured(o) > 0 };
    for (w, file, good) in [
        (&*ONE, "items/rare-fractured.txt", 1), (&*TWO, "poe2/RareRubyInstilled.txt", 1),
        // Two resistances in one mod.
        (&*ONE, "items/rare-shield-fractured-res.txt", 1),
        // Nobody buys a body armour for no Corrupted Blood, and the resistance is of tier 5.
        (&*TWO, "poe2/RareBodySanctified.txt", 0),
    ] {
        let made = |fractured, start| with(w, file, Options { start, fractured, ..Options::new("Standard") });
        for start in [Start::Obvious, Start::Best] {
            let o = made(Fractured::Good, start);
            assert_eq!(on_fractured(&o), good, "{file} {start:?}");
            assert!(good == 0 || on(&o).len() == good, "{file}: bought for that alone");
            assert!(on_fractured(&made(Fractured::Always, start)) > 0 && asks(&made(Fractured::Always, start)), "{file}: always");
            let never = made(Fractured::Never, start);
            assert!(on_fractured(&never) == 0 && never.query()["filters"]["misc_filters"]["filters"]["fractured_item"].is_null(), "{file}: never");
            // Over 20% quality is searched by its base in any case.
            assert!(file.contains("Sanctified") || never.preset.filters.search_relaxed.as_ref().is_none_or(|r| !r.disabled), "{file}: not by its base then");
        }
        assert_eq!(on(&made(Fractured::Good, Start::Nothing)).len(), 0, "{file}: none is none");
        assert!(on_fractured(&made(Fractured::Always, Start::Nothing)) > 0, "{file}: always is always");
    }
    // By the same switches and tier as the obvious mods.
    let file = "items/rare-shield-fractured-res.txt";
    let mut obvious = Obvious::default();
    obvious.set(Kind::Resistances, false);
    assert_eq!(on_fractured(&with(&ONE, file, Options { start: Start::Obvious, obvious, fractured: Fractured::Good, ..Options::new("Standard") })), 0);
    let mut strict = Obvious::default();
    strict.tier = 1.;
    let third = woke_core::parse(&ONE.data, &text(file).replace("\"of the Order\" (Tier: 1)", "\"of the Order\" (Tier: 3)")).unwrap();
    for (obvious, want) in [(strict, 0), (Obvious::default(), 1)] {
        let made = create_presets(&ONE.data, &ONE.tables, &third, &Options { start: Start::Obvious, obvious, fractured: Fractured::Good, ..Options::new("Standard") }).unwrap();
        assert_eq!(made.presets[0].stats.iter().filter(|s| s.head().frac_lead && !s.head().disabled).count(), want, "tier 3");
    }
    // The player's own word for a mod goes before the rule, both ways, and its base goes with it.
    for (w, file, fractured, yes) in [(&*ONE, file, Fractured::Good, false), (&*ONE, file, Fractured::Never, true), (&*TWO, "poe2/RareRubyInstilled.txt", Fractured::Never, true)] {
        let o = with(w, file, Options { start: Start::Obvious, fractured, ..Options::new("Standard") });
        let row = o.preset.stats.iter().map(|s| s.head()).find(|r| r.frac_lead).unwrap();
        let ticks = [(woke_price::filters::wanted::tick_key(row.tag.as_str(), row), yes)].into();
        let own = with(w, file, Options { start: Start::Obvious, fractured, ticks, ..Options::new("Standard") });
        assert_eq!(on_fractured(&own), yes as usize, "{file}");
    }
    // No tier said, as in a listing: what the mod is decides.
    let bare = text("items/rare-fractured.txt").replace("{ Fractured Prefix Modifier \"Merciless\" (Tier: 1)", "{ Fractured Modifier");
    let item = woke_core::parse(&ONE.data, &bare).unwrap();
    let made = create_presets(&ONE.data, &ONE.tables, &item, &Options { start: Start::Obvious, fractured: Fractured::Good, ..Options::new("Standard") }).unwrap();
    assert!(made.presets[0].stats.iter().any(|s| s.head().frac_lead && !s.head().disabled));
    // A copy that marks no mod is asked for as a fractured item only with Always.
    for (to, want) in [(Fractured::Good, None), (Fractured::Always, Some(true)), (Fractured::Never, None)] {
        assert_eq!(with(&TWO, "poe2/FracturedItemNoModMarked.txt", Options { start: Start::Obvious, fractured: to, ..Options::new("Standard") }).preset.filters.fractured, want, "{to:?}");
    }
}
fn on_fractured(o: &Open) -> usize { o.ticked().into_iter().filter(|i| o.row(*i).frac_lead).count() }

/// As Guy's sceptre: a fractured mod nobody buys a caster weapon for.
#[test]
fn an_allies_regeneration_mod_is_not_a_good_one() {
    let text = "Item Class: Sceptres\r\nRarity: Rare\r\nDoom Song\r\nRattling Sceptre\r\n--------\r\nItem Level: 82\r\n--------\r\n{ Fractured Suffix Modifier \"of Nourishing\" (Tier: 2) \u{2014} Life }\r\nAllies in your Presence Regenerate 13.3(13.1-18) Life per second\r\n--------\r\nFractured Item";
    let item = woke_core::parse(&TWO.data, text).unwrap();
    let count = |fractured| {
        let made = create_presets(&TWO.data, &TWO.tables, &item, &Options { start: Start::Obvious, fractured, ..Options::new("Standard") }).unwrap();
        made.presets[0].stats.iter().filter(|s| s.head().frac_lead && !s.head().disabled).count()
    };
    assert_eq!((count(Fractured::Good), count(Fractured::Always)), (0, 1));
}

/// Guy's rule: a fractured item starts with its base while it can be crafted on (4 mods at most, not corrupted or sanctified) or is magic.
/// A finished one starts as the same rare without a fractured mod.
#[test]
fn a_finished_fractured_item_starts_as_any_rare() {
    let base = |o: &Open| o.preset.filters.search_relaxed.as_ref().unwrap().disabled;
    let at = |w: &'static World, text: &str, fractured, start| {
        let item = woke_core::parse(&w.data, text).unwrap();
        let made = create_presets(&w.data, &w.tables, &item, &Options { start, fractured, like_mine: false, ..Options::new("Standard") }).unwrap();
        let preset = made.presets.into_iter().find(|p| p.id == made.active).unwrap();
        Open { w, item, preset, edits: Edits::default() }
    };
    // "Fractured Item" stands alone on its line; the mod's own header says it too.
    let corrupted = |t: &str| format!("{}\r\n--------\r\nCorrupted", t.trim_end());
    let sanctified = |t: &str| format!("{}\r\n--------\r\nSanctified", t.trim_end());
    let plain = |t: &str| t.trim_end().trim_end_matches("Fractured Item").trim_end().trim_end_matches("--------").replace("{ Fractured ", "{ ");
    for (w, file, crafted_on) in [
        (&*ONE, "items/rare-fractured.txt", true), (&*ONE, "items/rare-shield-fractured-res.txt", true),
        (&*ONE, "items/rare-ring-fractured.txt", false), (&*ONE, "items/rare-body-fractured-fire-res.txt", false),
        (&*TWO, "poe2/RareRubyInstilled.txt", true), (&*TWO, "poe2/FracturedFireResBody.txt", false), (&*TWO, "poe2/FracturedCraftedDagger.txt", false),
        (&*TWO, "poe2/FracturedCorruptedQuarterstaff.txt", false),
    ] {
        let own = text(file);
        for start in [Start::Obvious, Start::Best] {
            for fractured in [Fractured::Good, Fractured::Always, Fractured::Never] {
                assert_eq!(base(&at(w, &own, fractured, start)), crafted_on && fractured != Fractured::Never, "{file} {start:?} {fractured:?}");
                assert!(!base(&at(w, &corrupted(&own), fractured, start)), "{file} {start:?} {fractured:?}: corrupted");
                if w.data.is_poe2() { assert!(!base(&at(w, &sanctified(&own), fractured, start)), "{file} {start:?} {fractured:?}: sanctified") }
            }
            let good = at(w, &own, Fractured::Good, start);
            let always = at(w, &own, Fractured::Always, start);
            assert_eq!(on_fractured(&always), 1, "{file} {start:?}: always");
            if crafted_on { assert_eq!(on(&good).len(), 1, "{file} {start:?}: for that alone"); continue }
            assert!(on(&always).len() > 1, "{file} {start:?}: and the rest of it");
            // Twins differ only in the word: the flag and the mod's header.
            let twin = at(w, &plain(&own), Fractured::Good, start);
            let rows = |o: &Open| o.preset.stats.iter().map(|s| s.head()).filter(|r| r.hidden.is_none()).map(|r| (r.tag.as_str().to_owned(), r.stat_ref.clone(), r.trade_id.clone(), r.disabled, r.in_total, r.roll.as_ref().map(|r| (r.value, r.min)))).collect::<Vec<_>>();
            assert_eq!(rows(&good), rows(&twin), "{file} {start:?}");
            // Its totals open into the same rows too.
            let opened = |mut o: Open| {
                let ids: Vec<_> = o.preset.stats.iter().map(|s| s.head().id).collect();
                for id in ids { if o.panel().unfolded(id) == Some(false) { o.panel().toggle_unfold(id, 10.) } }
                assert!(!o.preset.stats.iter().any(|s| s.head().frac_lead));
                rows(&o)
            };
            assert_eq!(opened(good), opened(twin), "{file} {start:?}: opened");
        }
    }
    let staff = open(&TWO, "poe2/FracturedCorruptedQuarterstaff.txt", Start::Obvious);
    assert_eq!(on(&staff), ["Total DPS: #", "#% increased Critical Hit Chance"]);
    assert!(!staff.query().to_string().contains("Bolting Quarterstaff") && !staff.query().to_string().contains("\"fractured."));
    // Magic: by its base, corrupted or not.
    for (w, text) in [
        (&*ONE, "Item Class: Two Hand Swords\r\nRarity: Magic\r\nMerciless Exquisite Blade\r\n--------\r\nItem Level: 84\r\n--------\r\n{ Fractured Prefix Modifier \"Merciless\" (Tier: 1) \u{2014} Damage, Physical, Attack }\r\n175(170-179)% increased Physical Damage\r\n--------\r\nFractured Item"),
        (&*TWO, "Item Class: Quarterstaves\r\nRarity: Magic\r\nMerciless Bolting Quarterstaff\r\n--------\r\nItem Level: 82\r\n--------\r\n{ Fractured Prefix Modifier \"Merciless\" (Tier: 1) \u{2014} Damage, Physical, Attack }\r\n175(170-179)% increased Physical Damage\r\n--------\r\nFractured Item"),
    ] {
        for t in [text.to_owned(), corrupted(text)] {
            let o = at(w, &t, Fractured::Good, Start::Obvious);
            assert!(o.item.is_fractured && o.item.rarity == Some(woke_core::parser::item::ItemRarity::Magic));
            assert!(base(&o) && on_fractured(&o) == 1, "{:?} {:?}", on(&o), base(&o));
        }
    }
    // One stat from two mods, one of them fractured, is one line of both.
    for (w, class, base, rarity) in [(&*ONE, "Rings", "Ruby Ring", "Magpie's"), (&*TWO, "Rings", "Ruby Ring", "Magpie's")] {
        let t = format!("Item Class: {class}\r\nRarity: Rare\r\nDoom Loop\r\n{base}\r\n--------\r\nItem Level: 84\r\n--------\r\n{{ Fractured Prefix Modifier \"{rarity}\" (Tier: 1) }}\r\n19(15-19)% increased Rarity of Items found\r\n{{ Prefix Modifier \"Virile\" (Tier: 3) \u{2014} Life }}\r\n+65(60-69) to maximum Life\r\n{{ Prefix Modifier \"Blue\" (Tier: 5) \u{2014} Mana }}\r\n+45(40-49) to maximum Mana\r\n{{ Suffix Modifier \"of Raiding\" (Tier: 1) }}\r\n18(15-18)% increased Rarity of Items found\r\n{{ Suffix Modifier \"of the Seal\" (Tier: 4) \u{2014} Elemental, Cold, Resistance }}\r\n+30(26-30)% to Cold Resistance\r\n--------\r\nFractured Item");
        let o = at(w, &t, Fractured::Good, Start::Best);
        let rolls: Vec<_> = o.preset.stats.iter().map(|s| s.head()).filter(|r| r.stat_ref.contains("Rarity of Items") && r.hidden.is_none()).map(|r| r.roll.as_ref().unwrap().value).collect();
        assert_eq!(rolls, [37.]);
    }
}
