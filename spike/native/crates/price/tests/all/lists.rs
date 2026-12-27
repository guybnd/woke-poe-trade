//! The lists a price check offers: the pickers, a mod's tiers, and what an unidentified unique can be.
use crate::world::*;
use std::sync::Arc;
use woke_core::parser::item::{ItemInfluence, ItemRarity};
use woke_core::{Namespace, ParsedItem};
use woke_price::PickerKind;
use woke_price::filters::pick_list::{matches, pick_list};
use woke_price::unid::{RuledOut, resolve};

#[test]
fn every_picker_has_its_list() {
    use PickerKind::*;
    let has = |w: &World, file: &str, kinds: &[PickerKind], asked: &[(PickerKind, &str, &str)]| {
        let item = woke_core::parse(&w.data, &text(file)).unwrap();
        let read = |f: &str| std::fs::read_to_string(root().join("renderer/public/data").join(f)).ok();
        for &kind in kinds {
            let list = pick_list(kind, &item, &w.data, &read).unwrap();
            assert!(!list.options.is_empty() && list.unknown == 0, "{kind:?}: {} and {} unknown", list.options.len(), list.unknown);
            for (_, typed, name) in asked.iter().filter(|a| a.0 == kind) {
                let found: Vec<&str> = matches(list.options.iter(), typed).into_iter().map(|m| m.0.label.as_str()).collect();
                assert!(found.contains(name), "{kind:?} {typed}: {found:?}");
            }
        }
    };
    has(&ONE, "items/rare-ring.txt", &[Ring, Keystone, Forbidden, Megalo, Cane, Auls, Split, Imbued], &[(Megalo, "herald of", "Heraldry"), (Split, "life", "# to maximum Life")]);
    has(&ONE, "items/rare-cluster-large.txt", &[Cluster], &[(Cluster, "life", "Doryani's Lesson")]);
    has(&TWO, "poe2/RareRingResLife.txt", &[Ring, Radius, Keystone, Megalo, Pale, Grip, Lich, Prism, Split], &[(Keystone, "attack speed", "Hollow Palm Technique"), (Prism, "fire", "Fireball")]);
}

#[test]
fn a_mods_tiers_and_its_own() {
    let table = |w: &'static World, file: &str, at: usize| { let o = Open::of(w, file); w.tiers.table(&w.tables, &o.item, o.row(at)).expect("a table") };
    let t = table(&ONE, "items/rare-ring.txt", 2);
    assert_eq!((t.title.as_str(), t.sub.as_str(), t.steps.len()), ("+64 to maximum Life", "Prefix · Ring", 1));
    assert_eq!((t.steps[0].tier as u32, t.steps[0].range.as_str(), t.mine as u32), (3, "60–69", 3));
    let bench = t.bench.as_ref().expect("the bench has it too");
    assert_eq!((bench.text.as_str(), bench.cost.as_str()), ("+(41–55) to maximum Life", "2 Orb of Alchemy"));
    let t = table(&TWO, "poe2/RareRingResLife.txt", 3);
    let (first, last) = (&t.steps[0], t.steps.last().unwrap());
    assert_eq!((t.title.as_str(), t.steps.len(), t.mine as u32), ("+178 to maximum Mana", 12, 1));
    assert_eq!((first.tier as u32, first.range.as_str(), last.tier as u32, last.range.as_str()), (1, "165–179", 12, "10–14"));
}

#[test]
fn an_unidentified_unique_can_be_these() {
    use ItemInfluence::*;
    let can = |w: &World, base: &str, has: Vec<ItemInfluence>, out: Option<&RuledOut>| {
        let info = w.data.items_by_ref(Namespace::Item, base).unwrap().remove(0);
        let item = ParsedItem { rarity: Some(ItemRarity::Unique), is_unidentified: true, influences: has, ..ParsedItem::from_info(info) };
        let u = resolve(&w.data, &Arc::new(item), out).unwrap();
        let names = |l: &[Arc<woke_core::BaseType>]| { let mut n: Vec<String> = l.iter().map(|b| b.ref_name.to_string()).collect(); n.sort(); n };
        (names(&u.on_base), names(&u.fits))
    };
    let all = ["Crown of Eyes", "Eber's Unification", "Indigon", "Ylfeban's Trickery"];
    for (has, fits) in [(vec![], &all[..]), (vec![Hunter], &all), (vec![Shaper], &["Indigon"]), (vec![Elder], &["Indigon"])] {
        let (on, left) = can(&ONE, "Hubris Circlet", has.clone(), None);
        assert_eq!((on, left), (all.map(String::from).to_vec(), fits.iter().map(|s| s.to_string()).collect()), "{has:?}");
    }
    // One that no longer drops is on the base, and never the answer.
    let out = RuledOut::read(&std::fs::read_to_string(root().join("renderer/public/data/poe2/uniques.json")).unwrap()).unwrap();
    let (on, left) = can(&TWO, "Shrine Sceptre", vec![], Some(&out));
    assert!(on.contains(&"Guiding Palm".to_string()));
    assert_eq!(left, ["Guiding Palm of the Eye", "Guiding Palm of the Heart", "Guiding Palm of the Mind", "Palm of the Dreamer", "Sacred Flame"]);
}
