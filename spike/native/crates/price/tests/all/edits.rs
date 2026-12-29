//! What a player's clicks do to the search.
use crate::world::*;
use serde_json::Value;
use woke_price::actions::cluster::{ClusterSize, cluster_types, own_type};
use woke_price::actions::rolls::{RollPreset, active, apply_all, apply_one, widen_all};
use woke_price::actions::worth::{DEFAULT_SEED, apply, apply_wanted, estimate};
use woke_price::filters::wanted::list_of;
use woke_price::*;

const RING: &str = "items/rare-ring.txt";
const RING2: &str = "poe2/RareRingResLife.txt";

#[test]
fn a_click_changes_the_search_and_a_second_takes_it_back() {
    // Only a single mod can be left out, not a total.
    for (w, file, stat) in [(&*ONE, RING, "explicit.stat_3032590688"), (&*TWO, "poe2/WandRareItem.txt", "explicit.stat_2505884597")] {
        let mut o = Open::of(w, file);
        let start = o.query();
        let out = (0..o.preset.stats.len()).find(|&i| o.row(i).trade_id[0] == stat).expect(file);
        let id = o.id(out);
        o.panel().toggle_exclude(id);
        assert!(o.row(out).not && !o.row(out).disabled, "{file}");
        let not = o.query();
        let left_out = not["stats"].as_array().unwrap().iter().find(|g| g["type"] == "not").expect("a group left out");
        assert!(left_out["filters"].to_string().contains(stat), "{left_out}");
        o.panel().toggle_exclude(id);
        assert_eq!(o.query(), start, "{file}: left out and back");
    }
    // Which rows open ticked; the third is life.
    for (w, file, ticked) in [(&*ONE, RING, vec![0, 2, 3]), (&*TWO, RING2, vec![0, 2])] {
        let mut o = Open::of(w, file);
        let start = o.query();
        assert_eq!(o.ticked(), ticked, "{file}");
        o.panel().toggle_all();
        assert!(o.ticked().is_empty(), "{file}");
        o.panel().toggle_all();
        assert_eq!(o.query(), start, "{file}: all off and back");

        let life = o.id(2);
        o.panel().search_only(life);
        assert_eq!(o.ticked(), [2], "{file}");
    }

    let mut o = Open::of(&ONE, RING);
    let start = o.query();
    o.panel().toggle_base();
    let q = o.query();
    assert!(o.ticked().is_empty());
    assert_eq!((&q["type"], q["filters"]["misc_filters"]["filters"]["ilvl"]["min"].as_f64()), (&Value::from("Two-Stone Ring"), Some(84.)));
    o.panel().toggle_base();
    assert_eq!(o.query(), start, "base and back");

    let id = o.id(3);
    o.panel().set_fractured_only(id, true);
    assert_eq!(o.row(3).trade_id, ["fractured.stat_3032590688"]);
    o.panel().set_fractured_only(id, false);
    assert_eq!(o.row(3).trade_id, ["explicit.stat_3032590688"]);
}

#[test]
fn any_near_and_top_ask_for_their_ranges() {
    for (w, file, at, want) in [
        (&*ONE, RING, 0, [(139., None), (143., Some(147.)), (153., None)]),
        (&*ONE, RING, 2, [(60., None), (63., Some(65.)), (67., None)]),
        (&*TWO, RING2, 0, [(98., None), (102., Some(106.)), (107., None)]),
        (&*TWO, RING2, 4, [(6., None), (11., Some(13.)), (13., None)]),
    ] {
        for (preset, (min, max)) in [RollPreset::Any, RollPreset::Near, RollPreset::Top].into_iter().zip(want) {
            let mut o = Open::of(w, file);
            let id = o.id(at);
            apply_one(o.panel().row_mut(id).unwrap(), preset);
            let r = o.row(at).roll.as_ref().unwrap();
            assert_eq!((r.min, r.max), (Some(min), max), "{file} row {at}, {}", o.row(at).text);
        }
    }
}

/// The Fractured chip goes round: this mod fractured, any copy, no fractured item. Leaving the mod out ends the last.
#[test]
fn a_fractured_mod_asks_for_it_either_or_not() {
    use woke_price::actions::Fracture::{Any, Not, Only};
    for (w, file) in [(&*ONE, "items/rare-body-fractured-fire-res.txt"), (&*TWO, "poe2/FracturedFireResBody.txt")] {
        let mut o = Open::of(w, file);
        let ids: Vec<_> = (0..o.preset.stats.len()).map(|i| o.id(i)).collect();
        let id = ids.into_iter().find(|&id| o.panel().fracture(id).is_some()).expect(file);
        for _ in 0..3 { if o.panel().fracture(id) != Some(Only) { o.panel().turn_fracture(id) } }
        let only = o.query();
        let asks = |o: &Open| o.query()["filters"]["misc_filters"]["filters"]["fractured_item"]["option"].as_str().map(String::from);
        for (at, want) in [(Any, None), (Not, Some("false")), (Only, None)] {
            o.panel().turn_fracture(id);
            assert_eq!((o.panel().fracture(id), asks(&o).as_deref()), (Some(at), want), "{file}");
            let row = o.panel().row(id).unwrap().trade_id[0].clone();
            assert_eq!(row.starts_with("fractured."), at == Only, "{file} {row}");
        }
        assert_eq!(o.query(), only, "{file}: round and back");
        o.panel().turn_fracture(id);
        o.panel().turn_fracture(id);
        o.panel().toggle_exclude(id);
        assert_eq!(asks(&o), None, "{file}: its chip is gone, so is what it asked");
    }
    // Uniques can't be fractured: no chip, and nothing asked behind it.
    for (w, file) in [(&*ONE, "items/unique-dawnbreaker.txt"), (&*TWO, "poe2/UniqueItem.txt")] {
        let mut o = Open::of(w, file);
        let ids: Vec<_> = (0..o.preset.stats.len()).map(|i| o.id(i)).collect();
        assert!(!ids.is_empty() && ids.into_iter().all(|id| o.panel().fracture(id).is_none()), "{file}");
        assert!(!o.query().to_string().contains("fractured"), "{file}");
    }
}

/// Wider goes both ways from the roll and past its tier, back is back, and it is still Near all along.
#[test]
fn near_widens_and_narrows() {
    for (w, file) in [(&*ONE, RING), (&*TWO, RING2)] {
        let mut o = Open::of(w, file);
        apply_all(&mut o.preset.stats, RollPreset::Top);
        let mut seen = vec![];
        for wider in [true, true, true, false, false, false] {
            let moved = widen_all(&mut o.preset.stats, wider);
            assert_eq!((moved, active(&o.preset.stats)), (seen.len() < 5, Some(RollPreset::Near)), "{file}");
            let r = o.row(0).roll.as_ref().unwrap();
            seen.push((r.min.unwrap(), r.max.unwrap()));
        }
        let tier = o.row(0).roll.as_ref().unwrap().bounds.unwrap();
        for k in [0, 1] { assert!(seen[k + 1].0 < seen[k].0 && seen[k + 1].1 > seen[k].1, "{file}: {seen:?}") }
        assert_eq!((seen[3], seen[4], seen[5]), (seen[1], seen[0], seen[0]), "{file}");
        for _ in 0..20 { widen_all(&mut o.preset.stats, true); }
        let r = o.row(0).roll.as_ref().unwrap();
        assert!(r.min.unwrap() > 0. && r.max.unwrap() > tier.max, "{file}: {:?}", (r.min, r.max));
    }
}

#[test]
fn another_cluster_type_is_another_search() {
    let mut o = Open::of(&ONE, "items/rare-cluster-large.txt");
    let start = o.query();
    let own = ClusterSize::of(&o.item).unwrap();
    let copied = own_type(&ONE.data, &o.edits, o.preset.id, &o.preset.stats, own).unwrap();
    let asks = |q: &Value, id: &str| q["stats"].to_string().contains(id);
    assert_eq!(start["type"], "Large Cluster Jewel");
    assert!(asks(&start, "enchant.stat_3948993189|13"), "{start}");
    let medium = ClusterSize::ALL.into_iter().find(|s| s.name() == "Medium").unwrap();
    let crit = cluster_types(&ONE.data, medium).into_iter().find(|t| t.name == "Critical Chance").unwrap();
    o.panel().pick_cluster(own, medium, &crit);
    let q = o.query();
    assert_eq!(q["type"], "Medium Cluster Jewel");
    assert!(asks(&q, "enchant.stat_3948993189|29") && !asks(&q, "enchant.stat_3948993189|13"), "{q}");
    o.panel().pick_cluster(own, own, &copied);
    assert_eq!(o.query(), start);
}

/// "Smart": a mod nobody pays for may roll anything.
#[test]
fn poe1_goes_by_what_a_mod_is_worth() {
    let mut o = Open::of(&ONE, RING);
    let worth = estimate(&o.preset.stats, &DEFAULT_SEED, None);
    apply(&mut o.preset.stats, &worth);
    assert_eq!([0, 2, 3].map(|i| o.min(i)), [Some(143.), Some(62.), Some(9.)]);
}

/// Each row of a PoE 2 item with everything ticked: its text, its roll, and its min after "Smart".
fn by_wanted(name: &str) -> Vec<(String, f64, Option<f64>)> {
    let mut o = Open::of(&TWO, &format!("poe2/{name}.txt"));
    let list = list_of(&TWO.tables, &o.item).expect("a list");
    let stats = &mut o.preset.stats;
    for s in stats.iter_mut() { if let FilterOrGroup::Row(f) = s && f.hidden.is_none() && !f.in_total { f.disabled = false } }
    apply_wanted(stats, list);
    stats.iter().filter_map(|s| match s {
        FilterOrGroup::Row(f) if f.hidden.is_none() && !f.in_total => f.roll.as_ref().map(|r| {
            (f.stat_ref.clone(), r.value, r.min)
        }),
        _ => None,
    }).collect()
}

#[test]
fn poe2_goes_by_the_wanted_mods() {
    let min = |name: &str, text: &str| by_wanted(name).into_iter().find(|r| r.0 == text).unwrap_or_else(|| panic!("{name} has no {text}")).2;
    // Bought for: 30% of the way down its tier. A total counts by the mods in it.
    assert_eq!(min("RareRingResLife", "#% total Elemental Resistance"), Some(102.));
    assert_eq!(min("RareRingResLife", "+# total maximum Life"), Some(91.));
    // Nobody buys a ring for it, and an implicit rarity is on every one of its base.
    assert_eq!(min("RareRingResLife", "+# total maximum Mana"), Some(165.));
    assert_eq!(min("RareRingResLife", "#% increased Rarity of Items found"), Some(6.));
    // A weapon's DPS counts by the mods in it: 1420 of 1220 to 1541 on one that rolled 1507.
    assert_eq!(min("HighDamageRareItem", "Physical DPS: #"), Some(1420.));
    assert_eq!(min("HighDamageRareItem", "# to Level of all Projectile Skills"), Some(7.));
    assert_eq!(min("HighDamageRareItem", "# to Accuracy Rating"), Some(175.));
    // No good mods in its damage: any roll.
    assert_eq!(min("RareItem", "Total DPS: #"), Some(147.));
}
