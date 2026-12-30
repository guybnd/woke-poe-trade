//! The rules an item is rolled by, held to the numbers they come from.
use crate::golden::{Now, World, random};
use woke_core::Game;
use woke_craft::actions::{action, omens_for};
use woke_craft::engine::essence_cap;
use woke_craft::item::{CraftItem, ItemMod, Rarity, Veil};
use woke_craft::pool::Gen;
use woke_craft::sim::{Extra, Pressed, became, draw_reveal, infuse_corrupts, press, press_essence, well_chances, well_choices};

fn pressed(w: &World, now: &Now, i: &CraftItem, orb: &str, omen: &str, rnd: &mut dyn FnMut() -> f64) -> Pressed {
    let a = action(w.game, orb).unwrap();
    let omens: Vec<_> = omens_for(a, i).into_iter().filter(|o| o.name == omen).cloned().collect();
    press(i, &now.base.pool, a, &omens, rnd, &Extra::default()).unwrap()
}
fn near(got: f64, want: f64, by: f64, what: &str) { assert!((got - want).abs() < by, "{what}: {got}, not {want}") }

#[test]
fn poe1() {
    let w = World::load(Game::Poe1);
    // Minion mods roll on a Bone Ring only.
    let minions = |base: &str| w.white(base).unwrap().base.pool.mods.iter().filter(|m| m.text.contains("Minions")).count();
    assert!(minions("Bone Ring") > 0 && minions("Ruby Ring") == 0);
    // An Elder helmet rolls the Elder's mods too.
    let helmet = w.bases.iter().find(|b| b.category == "Helmet").unwrap();
    let plain = w.read(&helmet.copy(84)).unwrap().unwrap();
    let elder = w.read(&format!("{}\n--------\nElder Item", helmet.copy(84).trim_end())).unwrap().unwrap();
    assert!(elder.base.pool.mods.len() > plain.base.pool.mods.len() + 20);
    // A Chaos Orb: 4, 5 and 6 mods at 8, 3 and 1 in 12.
    let (mut rnd, mut many) = (random(7), [0; 7]);
    let rare = CraftItem { rarity: Rarity::Rare, ..(*plain.item).clone() };
    let chaos = action(w.game, "chaos").unwrap();
    for _ in 0..1500 { many[press(&rare, &plain.base.pool, chaos, &[], &mut rnd, &Extra::default()).unwrap().item.mods.len()] += 1 }
    for (n, p) in [(4, 8.), (5, 3.), (6, 1.)] { near(many[n] as f64 / 1500., p / 12., 0.05, "mods") }
    // A Muttering essence keeps the random ones at level 45 or below.
    assert_eq!(["Muttering Essence of Greed", "Screaming Essence of Greed"].map(essence_cap), [Some(45), None]);
    let e = plain.base.pool.essences.iter().find(|e| e.essence.starts_with("Muttering ")).unwrap();
    for _ in 0..50 {
        let got = press_essence(&plain.item, &plain.base.pool, e, &woke_craft::actions::essence_action(e, w.game), &[], &mut rnd).unwrap().item;
        assert!(got.level == plain.item.level && got.mods.len() > 3 && got.mods.iter().all(|m| m.data.as_ref().is_none_or(|d| d.level <= 45)));
    }
    // "1 Prefix Modifier cannot be changed": one stays, whichever.
    let mut held = got_mods(&rare, &plain.base.pool, chaos, &mut rnd);
    held.mods.retain(|m| m.side == Gen::Prefix);
    held.mods.push(ItemMod { lines: vec!["1 Prefix Modifier Cannot Be Changed".into()], crafted: true, ..ItemMod::new(Gen::Suffix) });
    for _ in 0..50 {
        let after = press(&held, &plain.base.pool, chaos, &[], &mut rnd, &Extra::default()).unwrap().item;
        assert!(after.mods.iter().any(|m| m.side == Gen::Prefix && held.mods.iter().any(|h| h.lines == m.lines)) && after.mods.iter().all(|m| !m.stays));
    }
}
/// An influence goes with the item onto another base, its mods too. A counted lock counts for a Divine Orb and in the odds.
#[test]
fn influence_and_locks() {
    let w = World::load(Game::Poe1);
    let helmets: Vec<_> = w.bases.iter().filter(|b| b.category == "Helmet").take(2).collect();
    let of = [woke_core::parser::item::ItemInfluence::Elder];
    let [one, two] = [0, 1].map(|n: usize| w.read(&helmets[n].copy_of(84, &of)).unwrap().unwrap());
    let own = one.base.pool.mods.iter().find(|m| m.name.contains("Elder")).unwrap();
    let rare = CraftItem { rarity: Rarity::Rare, ..one.item.with(vec![woke_craft::sim::rolled_mod(own, &mut random(3))]) };
    let moved = woke_craft::edits::base_step(&rare, &two.item, &two.base.pool, None).item;
    assert!(moved.mods.len() == 1 && moved.influences == of);
    // Three prefixes, one of them staying.
    let pool = &one.base.pool;
    let mut held = rare.with(vec![]);
    for m in pool.mods.iter().filter(|m| m.side == Gen::Prefix && m.tier == 1 && m.text.contains('-')) {
        if held.mods.len() < 3 && held.mods.iter().all(|h| !m.clashes(h.data.as_ref().unwrap().families())) { held.mods.push(woke_craft::sim::rolled_mod(m, &mut random(5))) }
    }
    held.mods.push(ItemMod { lines: vec!["1 Prefix Modifier Cannot Be Changed".into()], crafted: true, ..ItemMod::new(Gen::Suffix) });
    let out = woke_craft::engine::outcome(&held, pool, action(w.game, "annul").unwrap(), &[]);
    near(out.removes.iter().map(|r| r.1).sum(), 1., 1e-9, "one goes");
    near(out.removes[0].1, 2. / 9., 1e-9, "a prefix");
    near(out.removes[3].1, 1. / 3., 1e-9, "the lock");
    let mut rnd = random(9);
    let scoured = press(&held, pool, action(w.game, "scour").unwrap(), &[], &mut rnd, &Extra::default()).unwrap();
    assert!(scoured.item.mods.len() == 1 && scoured.item.rarity == Rarity::Magic && scoured.note.contains("kept "), "{}", scoured.note);
}
fn got_mods(i: &CraftItem, pool: &woke_craft::pool::ModPool, a: &woke_craft::actions::Action, rnd: &mut dyn FnMut() -> f64) -> CraftItem {
    loop { let next = press(i, pool, a, &[], rnd, &Extra::default()).unwrap().item; if next.mods.iter().filter(|m| m.side == Gen::Prefix).count() > 1 { return next } }
}

#[test]
fn poe2() {
    let w = World::load(Game::Poe2);
    let mut rnd = random(11);
    // Every kind of weapon rolls by weight, the ones poe2db has none for too, and all their mods can come.
    for kind in ["One Hand Sword", "Two Hand Axe", "Flail", "Staff", "Wand", "Sceptre"] {
        let Some(base) = w.bases.iter().find(|b| b.category == kind) else { panic!("{kind}: {:?}", w.bases.iter().map(|b| &b.category).collect::<std::collections::BTreeSet<_>>()) };
        let pool = w.white(&base.name).unwrap().base.pool;
        assert!(pool.mods.iter().all(|m| m.weight > 0.), "{kind}");
        assert_eq!(pool.estimated(), !matches!(kind, "Staff" | "Wand" | "Sceptre"), "{kind}");
    }
    // Sanctification multiplies what's there: never a reroll first.
    let ring = w.white("Ruby Ring").unwrap();
    let mut rare = CraftItem { rarity: Rarity::Rare, ..(*ring.item).clone() };
    rare.mods = vec![ItemMod { lines: vec!["+100(1-100) to maximum Life".into()], unique: true, ..ItemMod::new(Gen::Prefix) }];
    for _ in 0..200 {
        let got = pressed(&w, &ring, &rare, "divine", "Omen of Sanctification", &mut rnd).item;
        let n: f64 = got.mods[0].lines[0][1..].split('(').next().unwrap().parse().unwrap();
        assert!((78. ..=122.).contains(&n), "{n}");
    }
    // The Well: one desecrated for sure, seldom two; the chances it lists are how often each comes.
    let mut veiled = CraftItem { rarity: Rarity::Rare, ..(*ring.item).clone() };
    veiled.mods.push(ItemMod { desecrated: true, unrevealed: true, veil: Some(Veil { lord: None, min_level: None, otherworldly: false }), ..ItemMod::new(Gen::Suffix) });
    let pool = &ring.base.pool;
    let from = well_choices(&veiled, pool, 0);
    let listed = well_chances(&from, pool);
    near(listed.iter().sum(), 3., 1e-9, "three shown");
    let (mut two, mut seen) = (0, vec![0; from.len()]);
    for _ in 0..1500 {
        let three = draw_reveal(from.clone(), pool, &mut rnd);
        let many = three.iter().filter(|m| pool.desecrated.iter().any(|d| std::sync::Arc::ptr_eq(d, m))).count();
        assert!(three.len() == 3 && many > 0);
        two += (many == 2) as usize;
        for (i, c) in from.iter().enumerate() { if c.iter().any(|m| three.iter().any(|t| std::sync::Arc::ptr_eq(t, m))) { seen[i] += 1 } }
    }
    near(two as f64 / 1500., 0.147, 0.04, "two desecrated");
    for (i, p) in listed.iter().enumerate() { near(seen[i] as f64 / 1500., *p, 0.06, "a choice") }
    // An Infuser is safe at the maximum, and 5 points worse for each 1% past it.
    let sword = CraftItem { quality: 20, ..(*w.white(&w.bases.iter().find(|b| b.category == "Bow").unwrap().name).unwrap().item).clone() };
    assert_eq!([20, 21, 25].map(|q| (infuse_corrupts(&CraftItem { quality: q, ..sword.clone() }) * 100.).round()), [0., 5., 25.]);
    // An Orb of Chance: 1 in 20 at best, and hardly ever a Headhunter.
    let (all, by) = became(&["Headhunter".into(), "Another".into()]);
    assert!(all < 0.05 && by[0] < 0.01);
}
