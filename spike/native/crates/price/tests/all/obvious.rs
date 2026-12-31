//! How a rare starts: only what its gear is bought for, on items corrupted or not.
use crate::world::*;
use woke_price::actions::Edits;
use woke_price::filters::wanted::Start;
use woke_price::*;

fn open(w: &'static World, file: &str, start: Start) -> Open {
    let item = woke_core::parse(&w.data, &text(file)).unwrap();
    let made = create_presets(&w.data, &w.tables, &item, &Options { start, like_mine: false, ..Options::new("Standard") }).unwrap();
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
        (&*ONE, "items/rare-ring-fractured.txt", vec!["Adds # to # Physical Damage to Attacks"]),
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
