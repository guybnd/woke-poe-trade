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

/// A rune that unlocks modifiers puts them among the item's own, one pool, for each such rune the game has: socketed
/// here or on the copy. Without it they stay apart.
#[test]
fn runes_open_their_modifiers() {
    use std::sync::Arc;
    use woke_craft::edits::{Comes, add_step, base_step, rune_step, unsocket_step};
    use woke_craft::engine::outcome;
    use woke_craft::rows::{State, mod_rows, pool_rows};
    let w = World::load(Game::Poe2);
    let (mut rnd, mut seen) = (random(3), std::collections::BTreeSet::new());
    for kind in ["Gloves", "Boots", "Helmet", "Body Armour", "Bow", "Two Hand Mace", "Wand", "Talisman"] {
        let now = w.white(&w.bases.iter().find(|b| b.category == kind).unwrap().name).unwrap();
        let white = CraftItem { rarity: Rarity::Rare, ..(*now.item).clone() };
        assert!(Arc::ptr_eq(&now.base.pool, &now.base.pool.opened(&white)), "{kind}: nothing in it");
        for rune in now.runes.iter().filter(|r| r.effect.unlocks.is_some()) {
            let name = rune.effect.unlocks.clone().unwrap();
            seen.insert(rune.name.to_string());
            let had = now.base.pool.unlocked.iter().filter(|m| m.pool.as_ref() == Some(&name)).count();
            assert!(had > 0, "{kind}: {name}");
            let item = (*rune_step(&white, &now.base.pool, rune).item).clone();
            let pool = now.base.pool.opened(&item);
            assert_eq!(pool.mods.len(), now.base.pool.mods.len() + had, "{kind}: {name}");
            // The same from a copy, which has only the rune's line.
            let copied = CraftItem { rune_lines: rune.lines.clone(), ..white.clone() };
            assert_eq!(now.base.pool.opened(&copied).mods.len(), pool.mods.len());
            assert!(!Gen::BOTH.iter().any(|g| pool_rows(&item, &pool, *g).iter().any(|p| p.0 == name)), "{kind}: {name} is still apart");
            // Every chance of the one pool adds up, by the lists and by an Exalted Orb, and they come as often as they say.
            let rows: Vec<_> = Gen::BOTH.iter().flat_map(|g| mod_rows(&item, &pool, *g, None)).collect();
            near(rows.iter().filter_map(|r| r.chance).sum(), 1., 1e-9, kind);
            let keys: std::collections::HashSet<_> = rows.iter().map(|r| &r.key).collect();
            assert_eq!(keys.len(), rows.len(), "{kind}: a row twice");
            let ours = |m: &woke_craft::pool::CraftMod| m.pool.as_ref() == Some(&name);
            assert!(rows.iter().any(|r| r.state == State::Can && ours(&r.tiers[0].data)));
            let exalt = action(w.game, "exalt").unwrap();
            let odds: f64 = outcome(&item, &pool, exalt, &[]).lines().flat_map(|l| &l.tiers).filter(|t| ours(&t.0)).filter_map(|t| t.1).sum();
            assert!(odds > 0.01 && odds < 0.5, "{kind}: {odds}");
            let came = (0..1500).filter(|_| press(&item, &pool, exalt, &[], &mut rnd, &Extra::default()).unwrap().item.mods[0].data.as_ref().is_some_and(|m| ours(m))).count();
            near(came as f64 / 1500., odds, 0.045, kind);
            // Out again: apart again, and what it brought stays on the item.
            let on = add_step(&item, pool.mods.iter().find(|m| ours(m)).unwrap(), &mut rnd, Comes::default()).item;
            let out = unsocket_step(&on, 0).item;
            let shut = now.base.pool.opened(&out);
            assert!(Arc::ptr_eq(&shut, &now.base.pool) && out.mods.len() == 1);
            assert!(Gen::BOTH.iter().flat_map(|g| pool_rows(&out, &shut, *g)).flat_map(|p| p.1).any(|r| r.state == State::On));
            // Another kind of gear leaves the rune behind.
            let ring = w.white("Ruby Ring").unwrap();
            assert!(base_step(&item, &ring.item, &ring.base.pool, None).item.opens().is_empty());
        }
    }
    assert_eq!(seen.len(), 6, "{seen:?}");
    // PoE 1 has none.
    let one = World::load(Game::Poe1);
    assert!(one.file.kinds().all(|k| woke_craft::pool::ModPool::new(k, &one.file).unlocked.is_empty()));
}
/// A rune in a mace sets its most quality, and a jewel's room goes with the modifier that gave it, by a currency too.
#[test]
fn what_is_on_it_counts() {
    use woke_craft::edits::{Comes, rune_step};
    let w = World::load(Game::Poe2);
    let mace = w.white(&w.bases.iter().find(|b| b.category == "One Hand Mace").unwrap().name).unwrap();
    let grit = mace.runes.iter().find(|r| r.lines.iter().any(|l| l == "Maximum Quality is 40%")).expect("a rune with more quality");
    assert_eq!([&*mace.item, &*rune_step(&mace.item, &mace.base.pool, grit).item].map(CraftItem::top_quality), [20, 40]);
    let jewel = w.white(&w.bases.iter().find(|b| b.category == "Jewel").unwrap().name).unwrap();
    let giver = ItemMod { lines: vec!["+1 Prefix Modifier allowed".into()], crafted: true, ..ItemMod::new(Gen::Suffix) };
    let rare = CraftItem { rarity: Rarity::Rare, ..jewel.item.with(vec![giver]) };
    let limit = |i: &CraftItem| woke_craft::engine::limits(i, Rarity::Rare).prefix;
    let after = pressed(&w, &jewel, &rare, "annul", "", &mut random(1)).item;
    assert_eq!((limit(&rare) - limit(&after), after.mods.len()), (1, 0));
    // An emotion counts the room as it is once that one has gone: never past it.
    let kit = jewel.emotions.iter().flat_map(|e| Gen::BOTH.map(|g| e.held(Some(g)))).flatten();
    let mods = |g: Gen, n: usize| { let mut out: Vec<ItemMod> = vec![]; for m in jewel.base.pool.mods.iter().filter(|m| m.side == g) { if out.len() < n && out.iter().all(|o| !m.clashes(o.data.as_ref().unwrap().families())) { out.push(woke_craft::sim::rolled_mod(m, &mut random(2))) } } out };
    let full = CraftItem { mods: [rare.mods.clone(), mods(Gen::Prefix, 2)].concat(), ..rare.clone() };
    let mut used = 0;
    for e in kit {
        for seed in 0..12 {
            let Some(got) = press_essence(&full, &jewel.base.pool, &e, &woke_craft::actions::essence_action(&e, w.game), &[], &mut random(seed)) else { continue };
            used += 1;
            assert!(got.item.mods.iter().filter(|m| m.side == Gen::Prefix).count() as i32 <= limit(&got.item), "{}", got.note);
        }
    }
    assert!(used > 0);
    // An essence's modifier that reads as a rune's is still the essence's: one an item.
    let armour = w.bases.iter().find(|b| b.category == "Body Armour").unwrap();
    let text = w.white(&armour.name).unwrap().base.copy.replace("Rarity: Normal", "Rarity: Rare\nDoom Shell") + "\n--------\n{ Prefix Modifier \"Essences\" }\n9% increased maximum Life";
    let worn = w.read(&text).unwrap().unwrap();
    assert!(worn.item.mods.len() == 1 && worn.item.mods[0].data.as_ref().is_some_and(|d| d.pool.is_none()), "{:?}", worn.item.mods);
    assert!(woke_craft::engine::has_essence_mod(&worn.item, &worn.base.pool));
    // One desecrated modifier an item: no second one is offered.
    let ring = w.white("Ruby Ring").unwrap();
    let pool = &ring.base.pool;
    let comes = Comes { desecrated: true, ..Comes::default() };
    let rare = CraftItem { rarity: Rarity::Rare, ..(*ring.item).clone() };
    let can = |i: &CraftItem| Gen::BOTH.iter().flat_map(|g| woke_craft::rows::bone_rows(i, pool, *g)).filter(|r| r.state == woke_craft::rows::State::Can).count();
    assert!(can(&rare) > 0);
    assert_eq!(can(&woke_craft::edits::add_step(&rare, &pool.desecrated[0], &mut random(1), comes).item), 0);
}

/// Real items off the trade site (their numbers, worded as an advanced copy): each rune's modifiers are its own, a line that
/// raises others does so as the game shows, and what is left of a weapon's damage is its base's.
#[test]
fn listed_items() {
    #[derive(serde::Deserialize)]
    struct Listed { rune: String, base: String, /** What each of its modifiers is raised by, in %. */ raises: Vec<i32>, text: String }
    let all: Vec<Listed> = serde_json::from_str(&std::env::var("WOKE_LISTED").map_or_else(|_| include_str!("listed.json").into(), |f| std::fs::read_to_string(f).unwrap())).unwrap();
    let w = World::load(Game::Poe2);
    let (mut runes, mut raised) = (std::collections::BTreeSet::new(), 0);
    let mut wrong = vec![];
    for l in &all {
        let Some(base) = w.bases.iter().find(|b| b.name == l.base) else { wrong.push(format!("no base {}", l.base)); continue };
        let now = w.read(&l.text.replace("{class}", base.copy(82).lines().next().unwrap())).unwrap().unwrap();
        let (i, what) = (&*now.item, format!("{} {} {}", l.rune, i_name(&l.text), l.base));
        let got: Vec<i32> = i.mods.iter().map(|m| i.raise(m)).collect();
        if got != l.raises || i.mods.iter().any(|m| m.more != 0) { wrong.push(format!("{what}: raised by {got:?}, not {:?}", l.raises)) }
        raised += got.iter().filter(|x| **x > 0).count();
        for m in i.mods.iter().filter(|m| m.data.is_none()) { wrong.push(format!("{what}: doesn't know {:?} {:?}", m.name, m.lines)) }
        if i.opens().iter().any(|p| **p == *l.rune) {
            runes.insert(l.rune.clone());
            let pool = now.base.pool.opened(i);
            if !pool.mods.iter().any(|m| m.pool.as_deref() == Some(&*l.rune)) { wrong.push(format!("{what}: its modifiers aren't among the others")) }
        } else if !["Fire", "Cold", "Lightning", "Chaos"].contains(&&*l.rune) { wrong.push(format!("{what}: the rune isn't seen")) }
        if let (Some(own), Some(has)) = (&base.weapon, &now.base.numbers.weapon) {
            let (lo, hi) = (has.base.hit.0 - own.hit.0, has.base.hit.1 - own.hit.1);
            if lo.abs() > 1. || hi.abs() > 1. { wrong.push(format!("{what}: base {:?}, not {:?}", has.base.hit, own.hit)) }
        }
    }
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
    assert!(runes.len() == 6 && raised > 5, "{runes:?} {raised}");
}
fn i_name(text: &str) -> &str { text.lines().nth(2).unwrap_or("") }

/// With a Homogenising omen only modifiers sharing a type with one on the item come, by the lists, the chances and the press;
/// what came first of two doesn't count for the second.
#[test]
fn homogenising() {
    use woke_craft::actions::omens;
    use woke_craft::edits::{Comes, add_step};
    use woke_craft::engine::outcome;
    use woke_craft::rows::{Lock, State, mod_rows};
    let w = World::load(Game::Poe2);
    let now = w.white("Ruby Ring").unwrap();
    let (pool, mut rnd) = (&now.base.pool, random(9));
    let rare = CraftItem { rarity: Rarity::Rare, ..(*now.item).clone() };
    let life = pool.mods.iter().find(|m| m.text.ends_with(" to maximum Life") && m.level <= 82).unwrap();
    let item = (*add_step(&rare, life, &mut rnd, Comes::default()).item).clone();
    let named = |names: &[&str]| omens(w.game).iter().filter(|o| names.contains(&o.name)).cloned().collect::<Vec<_>>();
    let (alike, two) = (named(&["Omen of Homogenising Exaltation"]), named(&["Omen of Homogenising Exaltation", "Omen of Greater Exaltation"]));
    let exalt = action(w.game, "exalt").unwrap();
    let is_life = |m: &woke_craft::pool::CraftMod| pool.counts.is(m, "life");
    for (omens, sum) in [(&alike, 1.), (&two, 2.)] {
        let o = outcome(&item, pool, exalt, omens);
        assert!(o.ok() && o.lines().flat_map(|l| &l.tiers).all(|t| is_life(&t.0)));
        near(o.lines().flat_map(|l| &l.tiers).filter_map(|t| t.1).sum(), sum, 1e-9, "their chances");
        let mut others = 0;
        for r in Gen::BOTH.iter().flat_map(|g| mod_rows(&item, pool, *g, Some(&o))).filter(|r| r.state != State::On && r.state != State::Special && !r.tiers.iter().any(|t| is_life(&t.data))) {
            assert!(r.chance.is_none() && r.state == State::Blocked, "{}", r.text);
            others += (r.lock == Some(Lock::Other) && r.badge == "No shared type") as i32;
        }
        assert!(others > 10);
        for _ in 0..200 { let got = press(&item, pool, exalt, omens, &mut rnd, &Extra::default()).unwrap().item; assert!(got.mods.len() == 1 + sum as usize && got.mods.iter().all(|m| is_life(m.data.as_ref().unwrap()))) }
    }
    // Nothing on it to match.
    assert!(outcome(&rare, pool, exalt, &alike).why.is_some() && outcome(&rare, pool, exalt, &[]).ok());
}
/// An Aldur's rune turns what the item has into the same tier of the other element, once: what comes later stays as it came.
#[test]
fn aldurs_runes_turn_once() {
    use woke_craft::edits::{Comes, add_step, base_step, rune_step, unsocket_step};
    use woke_craft::item::{Mark, Marked};
    use woke_craft::sim::reforge;
    let w = World::load(Game::Poe2);
    let sword = w.white(&w.bases.iter().find(|b| b.category == "One Hand Sword" && b.weapon.is_some()).unwrap().name).unwrap();
    let (pool, mut rnd) = (&sword.base.pool, random(4));
    let find = |end: &str| pool.mods.iter().filter(|m| m.text.starts_with("Adds ") && m.text.ends_with(end) && m.level <= 82).max_by_key(|m| m.level).unwrap();
    let rare = CraftItem { rarity: Rarity::Rare, ..(*sword.item).clone() };
    let fire = (*add_step(&rare, find(" Fire Damage"), &mut rnd, Comes { fractured: true, ..Comes::default() }).item).clone();
    let physical = (*add_step(&fire, find(" Physical Damage"), &mut rnd, Comes::default()).item).clone();
    let dps = |i: &CraftItem| sword.base.numbers.with(i, &woke_craft::numbers::stat_lines(i, &sword.runes)).weapon.unwrap();
    for (rune, to) in [("Breath of Aldur", "Cold"), ("Ire of Aldur", "Lightning"), ("Betrayal of Aldur", "Chaos")] {
        let Some(rune) = sword.runes.iter().find(|r| &*r.name == rune).filter(|r| r.effect.transform.get("Fire").is_some_and(|t| t == to)) else { panic!("{rune}: {:?}", sword.runes.iter().filter(|r| !r.effect.transform.is_empty()).map(|r| (&r.name, &r.effect.transform)).collect::<Vec<_>>()) };
        let step = rune_step(&physical, pool, rune);
        let [now, kept] = &step.item.mods[..] else { panic!() };
        assert!(now.fractured && now.lines[0].to_lowercase().ends_with(&format!(" {} damage", to.to_lowercase())) && kept.lines == physical.mods[1].lines, "{:?}", now.lines);
        assert!(step.note.contains(" is now ") && now.data.as_ref().unwrap().level > 60);
        let (was, is) = (dps(&physical), dps(&step.item));
        assert!(was.edps > 0. && was.cdps == 0. && if to == "Chaos" { is.cdps > 0. && is.edps == 0. } else { is.edps > 0. && is.cdps == 0. }, "{to}");
        // Later ones stay, and the runes out leave it as it is.
        let more = add_step(&step.item, find(" Fire Damage"), &mut rnd, Comes::default()).item;
        assert!(more.mods[2].lines[0].ends_with(" Fire Damage"));
        assert_eq!(unsocket_step(&step.item, 0).item.mods[0].lines, now.lines);
        // Onto another base it stays, and an Upgrading Forgemark finds its next tier.
        let other = w.white(&w.bases.iter().rfind(|b| b.category == "One Hand Sword" && b.name != sword.item.base).unwrap().name).unwrap();
        let moved = base_step(&step.item, &other.item, &other.base.pool, None);
        assert!(moved.item.mods.len() == 2 && moved.item.mods[0].lines == now.lines, "{}", moved.note);
        let best = now.data.as_ref().unwrap();
        let ladder = step.item.types.ladder(best);
        assert!(best.tier == 1 && ladder.len() as i32 == best.tiers && ladder[0].text == best.text, "{:?}", ladder.iter().map(|m| (m.tier, &m.text)).collect::<Vec<_>>());
        let mut low = (*step.item).clone();
        low.mods[0] = ItemMod { data: Some(ladder[1].clone()), tier: Some(2), mark: Some(Marked { kind: Mark::Upgrade, grade: None, min_level: None, vial: None }), ..low.mods[0].clone() };
        assert_eq!(reforge(&low, pool, None, &mut rnd).unwrap().item.mods[0].data.as_ref().unwrap().text, best.text);
    }
}

/// PoE 1: a ring's own "50% increased Suffix Modifier magnitudes" raises every suffix it has, those crafted here too, and stays behind with it.
#[test]
fn a_rings_own_raise() {
    use woke_craft::edits::{Comes, add_step, base_step};
    let w = World::load(Game::Poe1);
    let ring = w.white("Helical Ring").unwrap();
    let fire = ring.base.pool.mods.iter().find(|m| m.side == Gen::Suffix && m.text.ends_with("% to Fire Resistance")).unwrap();
    let copy = format!("{}{{ Suffix Modifier \"of the Drake\" (Tier: 6) — Elemental, Fire, Resistance — 50% Increased }}\n+20(18-23)% to Fire Resistance\n", ring.base.copy.replace("Rarity: Normal\n", "Rarity: Rare\nDoom Loop\n"));
    let read = w.read(&copy).unwrap().unwrap().item;
    assert!(read.mods.len() == 1 && read.raise(&read.mods[0]) == 50 && read.mods[0].more == 0, "{:?}", read.mods);
    let mut rnd = random(3);
    let rare = CraftItem { rarity: Rarity::Rare, ..(*ring.item).clone() };
    let made = add_step(&rare, fire, &mut rnd, Comes::default()).item;
    let made = CraftItem { mods: made.mods.iter().cloned().chain([ItemMod { side: Gen::Prefix, ..made.mods[0].clone() }]).collect(), ..(*made).clone() };
    assert_eq!(made.mods.iter().map(|m| made.raise(m)).collect::<Vec<_>>(), [50, 0]);
    let plain = w.white("Ruby Ring").unwrap();
    let odd = CraftItem { mods: vec![ItemMod { more: 7, ..made.mods[0].clone() }], ..made.clone() };
    let moved = base_step(&odd, &plain.item, &plain.base.pool, None).item;
    assert_eq!(moved.raise(&moved.mods[0]), 0);
}

/// What the item shows before a press is what the press does, as often as it says: for what comes off, what a Whittling
/// takes (the lowest modifier level, ties shared, an unrevealed one counted as level 1) and the side added to.
#[test]
fn marks_are_what_a_press_does() {
    use woke_craft::engine::outcome;
    use woke_craft::fates::{Fate, fates, lands};
    use woke_craft::sim::{mod_text, rolled_mod};
    for game in [Game::Poe1, Game::Poe2] {
        let w = World::load(game);
        let now = w.white("Ruby Ring").unwrap();
        let pool = &now.base.pool;
        let mut rnd = random(5);
        // Of these levels, no two of one family.
        let mut filled = |sides: &[(Gen, i32)]| { let mut out: Vec<ItemMod> = vec![]; for (g, level) in sides { let m = pool.mods.iter().filter(|m| m.side == *g && out.iter().all(|o| !m.clashes(o.data.as_ref().unwrap().families()))).min_by_key(|m| (m.level - level).abs()).unwrap(); out.push(rolled_mod(m, &mut rnd)) } CraftItem { rarity: Rarity::Rare, ..now.item.with(out) } };
        let (p, s) = (Gen::Prefix, Gen::Suffix);
        let item = filled(&[(p, 40), (p, 1), (p, 60), (s, 1), (s, 30)]);
        let mut all = vec![("annul", vec![]), ("chaos", vec![])];
        let mut items = vec![("plain", item.clone()), ("fractured", { let mut i = item.clone(); i.mods[1].fractured = true; i })];
        if game == Game::Poe2 {
            all.extend([("chaos", vec!["Omen of Whittling"]), ("chaos", vec!["Omen of Dextral Erasure"]), ("chaos", vec!["Omen of Sinistral Erasure", "Omen of Whittling"]), ("annul", vec!["Omen of Sinistral Annulment"]), ("fracture", vec![]), ("bone:preserved-collarbone", vec![]), ("bone:preserved-collarbone", vec!["Omen of Dextral Necromancy"])]);
            items.push(("full", { let mut i = filled(&[(p, 40), (p, 20), (p, 60), (s, 20), (s, 40), (s, 60)]); i.mods[0].fractured = true; i }));
            items.push(("unrevealed", { let mut i = filled(&[(p, 40), (p, 60), (s, 20)]); i.mods.push(ItemMod { desecrated: true, unrevealed: true, ..ItemMod::new(s) }); i }));
            let low = |i: &CraftItem, omens: &[&str]| { let a = action(game, "chaos").unwrap(); let omens: Vec<_> = omens_for(a, i).into_iter().filter(|o| omens.contains(&o.name)).cloned().collect(); fates(i, pool, None, &outcome(i, pool, a, &omens)).into_iter().map(|f| (f.at, f.chance)).collect::<Vec<_>>() };
            // By the level, not the tier; two of the same share it.
            assert_eq!(item.mods.iter().map(|m| m.data.as_ref().unwrap().level).filter(|l| *l == 1).count(), 2, "two of level 1");
            assert_eq!(low(&item, &["Omen of Whittling"]), [(1, Some(0.5)), (3, Some(0.5))]);
            assert_eq!(low(&items[1].1, &["Omen of Whittling"]), [(3, None)], "a fractured one stays");
            assert_eq!(low(&item, &["Omen of Whittling", "Omen of Sinistral Erasure"]), [(1, None)]);
            assert_eq!(low(&items.iter().find(|i| i.0 == "unrevealed").unwrap().1, &["Omen of Whittling"]), [(3, None)], "an unrevealed one counts as level 1");
        } else {
            all.extend([("scour", vec![]), ("bench:three", vec![])]);
            items.push(("locked", { let mut i = item.clone(); i.mods[4] = ItemMod { lines: vec!["Prefixes Cannot Be Changed".into()], crafted: true, ..ItemMod::new(s) }; i }));
            let (locked, annul) = (&items[2].1, action(game, "annul").unwrap());
            assert_eq!(fates(locked, pool, None, &outcome(locked, pool, annul, &[])).iter().filter(|f| f.fate == Fate::Stays).map(|f| f.at).collect::<Vec<_>>(), [0, 1, 2]);
        }
        for (name, i) in &items { for (orb, omens) in &all {
            let a = action(game, orb).unwrap();
            let omens: Vec<_> = omens_for(a, i).into_iter().filter(|o| omens.contains(&o.name)).cloned().collect();
            let o = outcome(i, pool, a, &omens);
            let (marks, adding, what) = (fates(i, pool, None, &o), lands(i, &o), format!("{game:?} {name} {orb} {:?}", omens.iter().map(|o| o.name).collect::<Vec<_>>()));
            if !o.ok() { assert!(marks.is_empty(), "{what}"); continue }
            let (mut gone, mut came) = (vec![0; i.mods.len()], [0, 0]);
            const TIMES: usize = 1500;
            for _ in 0..TIMES {
                let got = press(i, pool, a, &omens, &mut rnd, &Extra::default()).unwrap();
                // A reroll can bring one back with the same words: what it leaves is the first ones.
                let off = got.note.split("added ").next().unwrap();
                for (at, m) in i.mods.iter().enumerate() {
                    let hit = if a.op == woke_craft::actions::Op::Reroll { !got.item.mods.iter().any(|x| x.lines == m.lines && x.fractured == m.fractured) } else if *orb == "scour" { !got.item.mods.iter().any(|x| x.lines == m.lines) } else { off.contains(&mod_text(m)) };
                    gone[at] += hit as usize;
                }
                if (*orb == "chaos" || orb.starts_with("bone")) && game == Game::Poe2 { came[(got.item.mods.last().unwrap().side == s) as usize] += 1 }
            }
            for at in 0..i.mods.len() {
                let said = marks.iter().find(|f| f.at == at && f.fate != Fate::Stays).map_or(0., |f| f.chance.unwrap_or(1.));
                near(gone[at] as f64 / TIMES as f64, said, if said == 0. { 1e-9 } else { 0.05 }, &format!("{what}: modifier {at}"));
            }
            if (*orb == "chaos" || orb.starts_with("bone")) && game == Game::Poe2 { for (n, g) in [p, s].into_iter().enumerate() { near(came[n] as f64 / TIMES as f64, if adding[g].on { adding[g].chance.unwrap_or(1.) } else { 0. }, 0.05, &format!("{what}: {}", g.word())) } }
        } }
    }    // What only corrupted items take.
    let w = World::load(Game::Poe2);
    let now = w.white("Ruby Ring").unwrap();
    let (pool, mut rnd) = (&now.base.pool, random(9));
    let data = w.extras.special.as_ref().unwrap();
    let plain = |i: &CraftItem, id: &str| { let o = outcome(i, pool, action(Game::Poe2, id).unwrap(), &[]); fates(i, pool, Some(data), &o) };
    let tiers = |lowest: bool| pool.mods.iter().filter(|m| m.side == Gen::Prefix && woke_craft::special::tier_down(&rolled_mod(m, &mut random(1)), pool).is_none() == lowest).max_by_key(|m| m.level).unwrap();
    let low = tiers(true);
    let high = pool.mods.iter().filter(|m| m.side == Gen::Suffix && !m.clashes(low.families())).max_by_key(|m| m.level).unwrap();
    let corrupted = CraftItem { rarity: Rarity::Rare, corrupted: true, ..now.item.with(vec![rolled_mod(low, &mut rnd), rolled_mod(high, &mut rnd)]) };
    assert_eq!(plain(&corrupted, "siphon").iter().map(|f| (f.at, f.fate, f.chance)).collect::<Vec<_>>(), [(1, Fate::Lowered, Some(0.5))], "one at its lowest stays");
    for (name, own) in data.cultivation.iter().take(40) {
        let item = CraftItem { rarity: Rarity::Unique, corrupted: true, name: name.clone(), ..now.item.with(own.iter().take(3).map(|t| ItemMod { lines: t.split('\n').map(str::to_owned).collect(), unique: true, ..ItemMod::new(Gen::Prefix) }).collect()) };
        let said = woke_craft::special::cultivated(&item, Some(data));
        let mut gone = vec![0; item.mods.len()];
        for _ in 0..1500 { let got = woke_craft::special::cultivate(&item, Some(data), &mut rnd); for (at, m) in got.item.mods.iter().enumerate() { gone[at] += m.cultivated as usize } }
        for at in 0..item.mods.len() { near(gone[at] as f64 / 1500., said.iter().find(|x| x.0 == at).map_or(0., |x| x.1), 0.06, &format!("{name}: {at}")) }
    }
}
