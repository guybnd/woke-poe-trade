//! The button that puts iron runes in the sockets, and the two switches beside a DPS and a defence.
use super::tooltip::{click, draw, place, spot, styled, styled_text};
use super::*;
use crate::numbers::{End2, NumberBox};
use crate::tooltip::Pop;
use gpui::{MouseButton, point, px};
use woke_price::RowId;
use woke_price::filters::types::Origin;

const MANTLE: &str = "Item Class: Body Armours\nRarity: Rare\nTorment Mantle\nFeathered Raiment\n--------\nEnergy Shield: 453 (augmented)\n--------\nRequires: Level 65, 121 Int\n--------\nSockets: S S S S \n--------\nItem Level: 80\n--------\n{ Prefix Modifier \"Unfaltering\" (Tier: 1) \u{2014} Energy Shield }\n108(101-110)% increased Energy Shield\n{ Prefix Modifier \"Divine\" (Tier: 1) \u{2014} Energy Shield }\n+28(26-30) to maximum Energy Shield\n42(39-42)% increased Energy Shield\n";
const CROSSBOW: &str = "Item Class: Crossbows\nRarity: Rare\nDoom Song\nSiege Crossbow\n--------\nPhysical Damage: 120-480 (augmented)\nLightning Damage: 5-80 (augmented)\nCritical Hit Chance: 5.00%\nAttacks per Second: 1.65\nReload Time: 0.80\n--------\nRequires: Level 79, 89 Str, 89 Dex\n--------\nSockets: S S \n--------\nItem Level: 82\n--------\n{ Prefix Modifier \"Tyrannical\" (Tier: 2) \u{2014} Damage, Physical, Attack }\n150(135-154)% increased Physical Damage\n{ Prefix Modifier \"Electrocuting\" (Tier: 1) \u{2014} Damage, Elemental, Lightning, Attack }\nAdds 5(1-5) to 80(70-90) Lightning Damage\n";

fn number(o: &Open, id: &str) -> (RowId, f64, Option<f64>, Option<f64>) {
    o.panel.read_with(o.cx, |p, _| { let f = p.stats().iter().map(|s| s.head()).find(|f| f.trade_id.iter().any(|t| t == id)).unwrap_or_else(|| panic!("no {id}")); let r = f.roll.as_ref().unwrap(); (f.id, r.value.trunc(), r.min, r.max) })
}
fn press(o: &mut Open, what: &str, button: MouseButton) { let at = place(o, what).center(); click(o, at, button) }
fn wheel(o: &mut Open, what: &str, y: f32) {
    let at = place(o, what).center();
    o.cx.simulate_mouse_move(at, None, Default::default());
    o.cx.simulate_event(gpui::ScrollEvent { position: at, delta: gpui::ScrollDelta::Lines(point(0., y)), ..Default::default() });
    draw(o);
}
fn added(o: &Open) -> u32 { o.panel.read_with(o.cx, |p, _| { let f = p.filled(); f.n + f.picks.len() as u32 }) }
fn es(o: &Open) -> (f64, Option<f64>) { let n = number(o, "item.energy_shield"); (n.1, n.2) }

/// Click, wheel and undo, and the sockets and the search with them.
#[gpui::test]
fn a_click_fills_the_empty_sockets(cx: &mut TestAppContext) {
    let mut o = styled_text(Game::Poe2, MANTLE, cx);
    let (was, ticks) = (es(&o), |o: &Open| o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| (s.head().disabled, s.head().not)).collect::<Vec<_>>()));
    let on = ticks(&o);
    assert_eq!(was.0, 543.);
    assert!(spot(&mut o, "added-rune-1").is_none());
    let wide = place(&mut o, "runes-in-es").size.width;
    press(&mut o, "runes-in-es", MouseButton::Left);
    assert_eq!((added(&o), es(&o).0), (4, 700.));
    assert!(es(&o).1.unwrap() > was.1.unwrap() * 1.28, "{:?}", es(&o));
    assert!((1..=4).all(|n| spot(&mut o, &format!("added-rune-{n}")).is_some()) && spot(&mut o, "added-rune-5").is_none());
    assert_eq!(ticks(&o), on, "the line's own click isn't made, and nothing is ticked");
    wheel(&mut o, "runes-in-es", 1.);
    assert_eq!(added(&o), 4, "no more than fit");
    wheel(&mut o, "runes-in-es", -1.);
    wheel(&mut o, "runes-in-es", -1.);
    assert_eq!((added(&o), es(&o).0), (2, 621.));
    assert_eq!(place(&mut o, "runes-in-es").size.width, wide, "it doesn't move");
    assert!(spot(&mut o, "added-rune-2").is_some() && spot(&mut o, "added-rune-3").is_none());
    press(&mut o, "runes-in-es", MouseButton::Left);
    assert_eq!((added(&o), es(&o)), (0, was), "just as it was");
    // Back through each change, to the item as it is.
    for (n, number) in [(2, 621.), (4, 700.), (0, 543.)] {
        assert!(o.panel.update(o.cx, |p, cx| p.undo_change(cx)));
        draw(&mut o);
        assert_eq!((added(&o), es(&o).0), (n, number));
    }
    assert_eq!(es(&o), was);
}

/// The item's own runes stay, and the added ones go in the sockets after theirs.
#[gpui::test]
fn real_runes_stay(cx: &mut TestAppContext) {
    let text = MANTLE.replace("--------\n{ Prefix Modifier \"Unf", "--------\n36% increased Armour, Evasion and Energy Shield (rune)\n--------\n{ Prefix Modifier \"Unf");
    let mut o = styled_text(Game::Poe2, &text, cx);
    super::tooltip::runes_read(&mut o);
    press(&mut o, "runes-in-es", MouseButton::Left);
    assert_eq!(added(&o), 2);
    let shown: Vec<bool> = (1..=4).map(|n| spot(&mut o, &format!("added-rune-{n}")).is_some()).collect();
    assert_eq!(shown, [false, false, true, true]);
    // Full: nothing to offer.
    let mut o = styled_text(Game::Poe2, &text.replace("S S S S ", "S S "), cx);
    super::tooltip::runes_read(&mut o);
    assert!(spot(&mut o, "runes-in-es").is_none());
}

/// A weapon has one button, at the DPS the site counts all damage in.
#[gpui::test]
fn a_weapons_button_is_at_its_total(cx: &mut TestAppContext) {
    let mut o = styled_text(Game::Poe2, CROSSBOW, cx);
    let (total, phys, ele) = (number(&o, "item.total_dps").1, number(&o, "item.physical_dps").1, number(&o, "item.elemental_dps").1);
    assert!(spot(&mut o, "runes-in-phys").is_none() && spot(&mut o, "runes-in-ele").is_none());
    press(&mut o, "runes-in-dps", MouseButton::Left);
    assert!(number(&o, "item.total_dps").1 > total && number(&o, "item.physical_dps").1 > phys);
    assert_eq!(number(&o, "item.elemental_dps").1, ele);
}

/// A new range for the rolls goes by the item as it is, and the runes are still in it after.
#[gpui::test]
fn the_range_changes_with_runes_in(cx: &mut TestAppContext) {
    let mut plain = styled_text(Game::Poe2, MANTLE, cx);
    plain.panel.update(plain.cx, |p, cx| p.set_picks(vec![woke_choices::Pick::Range(20.)], cx));
    press(&mut plain, "runes-in-es", MouseButton::Left);
    let want = es(&plain);
    let was = { let mut o = styled_text(Game::Poe2, MANTLE, cx); press(&mut o, "runes-in-es", MouseButton::Left); o.panel.update(o.cx, |p, cx| p.set_picks(vec![woke_choices::Pick::Range(20.)], cx)); draw(&mut o); assert_eq!(added(&o), 4); es(&o) };
    assert_eq!(was, want);
}

/// "Stop showing" on a right click turns its switch off, and the gear turns it on again. Its line does nothing meanwhile.
#[gpui::test]
fn either_button_can_be_switched_off(cx: &mut TestAppContext) {
    for (game, item, percent, runes) in [(Game::Poe1, None, None, false), (Game::Poe2, Some(MANTLE), Some("divine-es"), true)] {
        let mut o = match item { Some(t) => styled_text(game, t, cx), None => styled(game, "rare-body-armour-tiers", cx) };
        let percent = percent.unwrap_or_else(|| ["divine-es", "divine-armour", "divine-evasion"].into_iter().find(|n| spot(&mut o, n).is_some()).expect("a roll percentage"));
        assert_eq!(spot(&mut o, "runes-in-es").is_some(), runes, "{game:?}");
        let body = o.panel.read_with(o.cx, |p, _| p.body());
        press(&mut o, percent, MouseButton::Right);
        assert!(matches!(o.panel.read_with(o.cx, |p, _| p.tooltip.pop), Some(Pop::Stop(..))) && o.panel.read_with(o.cx, |p, _| p.menu.is_none()), "{game:?}");
        press(&mut o, "stop-showing", MouseButton::Left);
        assert!(spot(&mut o, percent).is_none() && !o.panel.read_with(o.cx, |p, _| p.kit.player().roll_percent), "{game:?}");
        assert_eq!(spot(&mut o, "runes-in-es").is_some(), runes, "{game:?}: only that one");
        assert_eq!(o.panel.read_with(o.cx, |p, _| p.body()), body, "{game:?}: nothing else changed");
        if runes {
            press(&mut o, "runes-in-es", MouseButton::Left);
            press(&mut o, "runes-in-es", MouseButton::Right);
            press(&mut o, "stop-showing", MouseButton::Left);
            assert!(spot(&mut o, "runes-in-es").is_none());
            assert_eq!((added(&o), o.panel.read_with(o.cx, |p, _| p.body())), (0, body), "its runes go with it");
        }
        o.step("gear");
        draw(&mut o);
        press(&mut o, "fold-display", MouseButton::Left);
        press(&mut o, "roll-percent", MouseButton::Left);
        assert_eq!(spot(&mut o, "runes-added").is_some(), runes, "{game:?}: PoE 1 has no runes");
        if runes { press(&mut o, "runes-added", MouseButton::Left); }
        assert!(spot(&mut o, percent).is_some() && spot(&mut o, "runes-in-es").is_some() == runes, "{game:?}");
    }
}

/// A number typed by hand goes up as much as the item's.
#[gpui::test]
fn a_typed_number_follows(cx: &mut TestAppContext) {
    let mut o = styled_text(Game::Poe2, MANTLE, cx);
    let id = number(&o, "item.energy_shield").0;
    o.panel.update(o.cx, |p, cx| p.set_number(NumberBox::Row(id, End2::Min), Some(500.), cx));
    draw(&mut o);
    press(&mut o, "runes-in-es", MouseButton::Left);
    assert_eq!(es(&o).1, Some(645.));
    press(&mut o, "runes-in-es", MouseButton::Left);
    assert_eq!(es(&o).1, Some(500.));
    assert!(place(&mut o, "runes-in-es").size.width > px(40.));
}

/// Taken out by "Stop showing" and brought back by an undo, they keep their button: nothing else could take them out.
#[gpui::test]
fn undo_after_stop_showing_keeps_a_way_out(cx: &mut TestAppContext) {
    let mut o = styled_text(Game::Poe2, MANTLE, cx);
    let was = es(&o);
    press(&mut o, "runes-in-es", MouseButton::Left);
    press(&mut o, "runes-in-es", MouseButton::Right);
    press(&mut o, "stop-showing", MouseButton::Left);
    o.panel.update(o.cx, |p, cx| p.undo_change(cx));
    draw(&mut o);
    assert_eq!((added(&o), es(&o).0), (4, 700.));
    press(&mut o, "runes-in-es", MouseButton::Left);
    assert_eq!((added(&o), es(&o)), (0, was));
    assert!(spot(&mut o, "runes-in-es").is_none());
}

/// What other clicks put back goes up with the runes too: the ticks of a rare come back after Normal, and Base still goes off.
#[gpui::test]
fn other_steps_still_go_back(cx: &mut TestAppContext) {
    let marks = |o: &Open| o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head()).map(|f| (f.id, f.disabled, f.roll.as_ref().map(|r| (r.min, r.max)))).collect::<Vec<_>>());
    let mut o = styled_text(Game::Poe2, MANTLE, cx);
    press(&mut o, "runes-in-es", MouseButton::Left);
    let want = marks(&o);
    press(&mut o, "runes-in-es", MouseButton::Left);
    let base = |o: &mut Open| { o.panel.update(o.cx, |p, cx| p.edit(cx, |p| p.toggle_base())); draw(o) };
    base(&mut o);
    assert_ne!(marks(&o).iter().map(|m| m.1).collect::<Vec<_>>(), want.iter().map(|m| m.1).collect::<Vec<_>>());
    press(&mut o, "runes-in-es", MouseButton::Left);
    base(&mut o);
    assert_eq!(marks(&o), want);
    o.panel.update(o.cx, |p, cx| p.reset_changes(cx));
    draw(&mut o);
    assert_eq!((added(&o), es(&o).0), (0, 543.));
}

const UNIQUE: &str = "Item Class: Body Armours\nRarity: Unique\nCloak of Flame\nSilk Robe\n--------\nEnergy Shield: 120 (augmented)\n--------\nRequires: Level 65, 121 Int\n--------\nSockets: S S \n--------\nItem Level: 80\n--------\n+12% to Fire Resistance (rune)\n+12% to Cold Resistance (rune)\n--------\n{ Unique Modifier \u{2014} Energy Shield }\n100(80-100)% increased Energy Shield\n";
/// Full of other runes, on a rare and on a unique: a click puts these in their place, and theirs are off the item and out of the search.
#[gpui::test]
fn they_go_in_place_of_others(cx: &mut TestAppContext) {
    let rare = MANTLE.replace("S S S S ", "S S ").replace("--------\n{ Prefix Modifier \"Unf", "--------\n+12% to Fire Resistance (rune)\n+12% to Cold Resistance (rune)\n--------\n{ Prefix Modifier \"Unf");
    for text in [rare.as_str(), UNIQUE] {
        let mut o = styled_text(Game::Poe2, text, cx);
        super::tooltip::runes_read(&mut o);
        o.panel.update(o.cx, |p, _| if !p.kit.folds.is_open("runes") { p.kit.folds.toggle("runes") });
        let runes: Vec<RowId> = o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head()).filter(|f| f.origin == Some(Origin::Rune)).map(|f| f.id).collect());
        assert_eq!(runes.len(), 2);
        o.panel.update(o.cx, |p, cx| p.edit(cx, |p| p.row_mut(runes[0]).unwrap().disabled = false));
        draw(&mut o);
        let on = |o: &Open| o.panel.read_with(o.cx, |p, _| runes.iter().map(|r| { let f = p.row(*r).unwrap(); !f.disabled && !f.out }).collect::<Vec<_>>());
        let was = es(&o);
        assert!(spot(&mut o, &format!("tip-row-{}", runes[0].0)).is_some());
        press(&mut o, "runes-in-es", MouseButton::Left);
        assert!(added(&o) == 2 && es(&o).0 > was.0 * 1.1, "{:?} {:?}", was, es(&o));
        assert_eq!(on(&o), [false, false]);
        assert!(runes.iter().all(|r| spot(&mut o, &format!("tip-row-{}", r.0)).is_none()));
        assert!((1..=2).all(|n| spot(&mut o, &format!("added-rune-{n}")).is_some()));
        wheel(&mut o, "runes-in-es", -1.);
        assert_eq!((added(&o), es(&o), on(&o)), (0, was, vec![true, false]), "all of them or none");
        press(&mut o, "runes-in-es", MouseButton::Left);
        // Neither is asked for, whatever ticks it meanwhile, and both come back.
        let asks = |o: &Open| o.panel.read_with(o.cx, |p, _| p.body().unwrap().to_string().contains("rune.stat"));
        assert!(!asks(&o));
        o.panel.update(o.cx, |p, cx| { p.edit(cx, |p| p.tick_every()); });
        draw(&mut o);
        assert!(!asks(&o) && on(&o) == [false, false]);
        o.panel.update(o.cx, |p, cx| while !p.filled().is_empty() { p.undo_change(cx); });
        draw(&mut o);
        assert_eq!((added(&o), es(&o), on(&o)), (0, was, vec![true, false]));
        // Out, in, and back by undo: the tick is still the player's.
        for _ in 0..2 { press(&mut o, "runes-in-es", MouseButton::Left); }
        o.panel.update(o.cx, |p, cx| p.undo_change(cx));
        draw(&mut o);
        press(&mut o, "runes-in-es", MouseButton::Left);
        assert_eq!((added(&o), es(&o), on(&o)), (0, was, vec![true, false]));
    }
}

/// The buttons are at the right edge, one under the other, and the words in the middle as without them.
#[gpui::test]
fn the_words_stay_in_the_middle(cx: &mut TestAppContext) {
    for (text, line, buttons) in [(CROSSBOW, "item.total_dps", ["divine-dps", "runes-in-dps"]), (MANTLE, "item.energy_shield", ["divine-es", "runes-in-es"])] {
        let mut o = styled_text(Game::Poe2, text, cx);
        let words = format!("words-{}", number(&o, line).0.0);
        let (with, right) = (place(&mut o, &words), place(&mut o, buttons[1]).right());
        assert!(place(&mut o, buttons[0]).left() > with.right(), "{line}: nothing is over the words");
        let row = format!("tip-row-{}", number(&o, line).0.0);
        let edge = place(&mut o, &row).right();
        assert!(edge - right >= px(0.) && edge - right < px(12.), "{line}: {:?}", edge - right);
        let before = with.left() - place(&mut o, &row).left();
        o.panel.update(o.cx, |p, cx| p.set_picks(vec![woke_choices::Pick::RollPercent(false), woke_choices::Pick::RunesAdded(false)], cx));
        draw(&mut o);
        let now = place(&mut o, &words).left() - place(&mut o, &row).left();
        let moved = now - before;
        // The tests' letters are wider than the app's: a long line gives way a little in them.
        assert!(moved < px(if line == "item.total_dps" { 0.5 } else { 40. }), "{line}: {moved:?}");
    }
}

/// The sockets that are asked for say how many runes the button counts: more than it has, up to what it can have.
#[gpui::test]
fn the_button_goes_by_the_sockets_asked_for(cx: &mut TestAppContext) {
    let two = MANTLE.replace("S S S S ", "S S ");
    let mut o = styled_text(Game::Poe2, &two, cx);
    let (was, four) = (es(&o), 700.);
    press(&mut o, "runes-in-es", MouseButton::Left);
    assert_eq!((added(&o), es(&o).0), (2, 621.));
    press(&mut o, "tip-ring-4", MouseButton::Left);
    assert_eq!((added(&o), es(&o).0), (4, four), "they go along");
    let body = |o: &Open| o.panel.read_with(o.cx, |p, _| p.body().unwrap().to_string());
    assert!(body(&o).contains(r#""rune_sockets":{"min":4}"#));
    assert!((1..=4).all(|n| spot(&mut o, &format!("added-rune-{n}")).is_some()));
    // One undo for the ring and its runes.
    o.panel.update(o.cx, |p, cx| p.undo_change(cx));
    draw(&mut o);
    assert_eq!((added(&o), es(&o).0), (2, 621.));
    press(&mut o, "tip-ring-4", MouseButton::Left);
    // Fewer, picked with the wheel, stay so many while they fit.
    wheel(&mut o, "runes-in-es", -1.);
    press(&mut o, "tip-ring-4", MouseButton::Left);
    assert_eq!(added(&o), 2, "only its own two are left");
    press(&mut o, "tip-ring-3", MouseButton::Left);
    assert_eq!(added(&o), 3);
    press(&mut o, "runes-in-es", MouseButton::Left);
    assert_eq!((added(&o), es(&o)), (0, was));
    // A number no such item can have.
    let id = number(&o, "item.rune_sockets").0;
    o.panel.update(o.cx, |p, cx| p.set_number(NumberBox::Row(id, End2::Min), Some(6.), cx));
    draw(&mut o);
    press(&mut o, "runes-in-es", MouseButton::Left);
    assert_eq!((added(&o), es(&o).0), (4, four));
    press(&mut o, "runes-in-es", MouseButton::Left);
    assert_eq!(es(&o), was);
}

/// Full of its own, one more socket takes one beside them, and back without it the item is as it was.
#[gpui::test]
fn a_socket_more_beside_its_own(cx: &mut TestAppContext) {
    let text = MANTLE.replace("S S S S ", "S S ").replace("--------\n{ Prefix Modifier \"Unf", "--------\n+12% to Fire Resistance (rune)\n+12% to Cold Resistance (rune)\n--------\n{ Prefix Modifier \"Unf");
    let mut o = styled_text(Game::Poe2, &text, cx);
    super::tooltip::runes_read(&mut o);
    let (was, out) = (es(&o), |o: &Open| o.panel.read_with(o.cx, |p, _| p.stats().iter().filter(|s| s.head().out).count()));
    press(&mut o, "tip-ring-3", MouseButton::Left);
    press(&mut o, "runes-in-es", MouseButton::Left);
    assert_eq!((added(&o), out(&o)), (3, 2));
    wheel(&mut o, "runes-in-es", -1.);
    assert_eq!((added(&o), out(&o)), (1, 0));
    assert!(spot(&mut o, "added-rune-2").is_none() && spot(&mut o, "added-rune-3").is_some());
    press(&mut o, "tip-ring-3", MouseButton::Left);
    assert_eq!((added(&o), es(&o), out(&o)), (0, was, 0));
}

fn pick(o: &mut Open, ring: u32, what: &str) {
    press(o, &format!("tip-ring-{ring}"), MouseButton::Right);
    draw(o);
    let at = match what { "" => "socket-back-0".into(), name => { let i = o.panel.read_with(o.cx, |p, _| p.in_list(name)); format!("socket-rune-{i}") } };
    assert!(spot(o, &at).is_some(), "{what}: {at}");
    if what.is_empty() { press(o, &at, MouseButton::Left) } else { o.panel.update(o.cx, |p, cx| { p.tooltip.pop = None; p.pick_rune(ring, Some(what.into()), cx) }); draw(o) }
}
fn sent(o: &Open) -> String { o.panel.read_with(o.cx, |p, _| p.body().unwrap().to_string()) }

/// A right click on a socket: one that changes the numbers changes them, another is searched by what it gives, and back.
#[gpui::test]
fn a_rune_for_one_socket(cx: &mut TestAppContext) {
    let mut o = styled_text(Game::Poe2, &MANTLE.replace("S S S S ", "S S "), cx);
    let (was, body) = (es(&o), sent(&o));
    press(&mut o, "tip-ring-1", MouseButton::Right);
    assert!(spot(&mut o, "socket-makes-0").is_some() && spot(&mut o, "socket-back-0").is_none());
    o.panel.read_with(o.cx, |p, _| assert!(p.in_list("Greater Iron Rune") < p.in_list("Iron Rune") && p.in_list("Iron Rune") < p.in_list("Greater Desert Rune")));
    let iron = o.panel.read_with(o.cx, |p, _| p.in_list("Greater Iron Rune"));
    press(&mut o, &format!("socket-rune-{iron}"), MouseButton::Left);
    assert!(added(&o) == 1 && es(&o).0 > was.0, "{:?}", es(&o));
    let one = es(&o);
    // One that gives a resistance: asked for, and two of them are asked for together.
    pick(&mut o, 2, "Greater Desert Rune");
    let fire = |o: &Open| o.panel.read_with(o.cx, |p, _| p.preset().filters.added_mods.iter().map(|m| (m.stat_ref.clone(), m.min)).collect::<Vec<_>>());
    let each = fire(&o)[0].1.unwrap();
    assert_eq!((added(&o), es(&o), fire(&o).len()), (2, one, 1));
    assert!(sent(&o).contains("rune.stat"));
    pick(&mut o, 1, "Greater Desert Rune");
    assert_eq!((es(&o), fire(&o)[0].1), (was, Some(each * 2.)));
    for _ in 0..3 { o.panel.update(o.cx, |p, cx| p.undo_change(cx)); }
    draw(&mut o);
    assert_eq!((added(&o), es(&o), sent(&o)), (0, was, body.clone()));
    // The button fills the rest, and takes out all. A socket is put back from its list.
    pick(&mut o, 1, "Greater Desert Rune");
    press(&mut o, "runes-in-es", MouseButton::Left);
    assert_eq!((added(&o), es(&o)), (2, one));
    pick(&mut o, 1, "");
    assert_eq!((added(&o), es(&o), fire(&o).len()), (1, one, 0));
    press(&mut o, "runes-in-es", MouseButton::Left);
    assert_eq!((added(&o), es(&o), sent(&o)), (0, was, body));
    // One it doesn't have is asked for.
    pick(&mut o, 3, "Greater Iron Rune");
    assert!(added(&o) == 1 && sent(&o).contains(r#""rune_sockets":{"min":3}"#), "{}", sent(&o));
}

/// In place of one of its own: only that one goes.
#[gpui::test]
fn in_place_of_one_of_its_own(cx: &mut TestAppContext) {
    let text = MANTLE.replace("S S S S ", "S S ").replace("--------\n{ Prefix Modifier \"Unf", "--------\n+28% to Fire Resistance (rune)\n--------\n{ Prefix Modifier \"Unf");
    let mut o = styled_text(Game::Poe2, &text, cx);
    super::tooltip::runes_read(&mut o);
    let (was, row) = (es(&o), o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head()).find(|f| f.origin == Some(Origin::Rune)).unwrap().id));
    let fire = |o: &Open| o.panel.read_with(o.cx, |p, _| { let f = p.row(row).unwrap(); (f.out, f.roll.as_ref().unwrap().value, f.roll.as_ref().unwrap().min) });
    assert_eq!(fire(&o), (false, 28., Some(28.)));
    pick(&mut o, 2, "Greater Iron Rune");
    assert!(es(&o).0 > was.0);
    assert_eq!(fire(&o), (false, 14., Some(14.)));
    pick(&mut o, 1, "Greater Iron Rune");
    assert!(fire(&o).0);
    pick(&mut o, 1, "");
    pick(&mut o, 2, "");
    assert_eq!((added(&o), es(&o), fire(&o)), (0, was, (false, 28., Some(28.))));
}

/// Other sockets asked for, and back: what was picked is as it was, edits to its line too, and nothing else went in or out.
#[gpui::test]
fn sockets_there_and_back(cx: &mut TestAppContext) {
    let own = MANTLE.replace("S S S S ", "S S ").replace("--------\n{ Prefix Modifier \"Unf", "--------\n+12% to Fire Resistance (rune)\n+12% to Cold Resistance (rune)\n--------\n{ Prefix Modifier \"Unf");
    let mut o = styled_text(Game::Poe2, &own, cx);
    super::tooltip::runes_read(&mut o);
    let was = es(&o);
    let out = |o: &Open| o.panel.read_with(o.cx, |p, _| p.stats().iter().filter(|s| s.head().out).count());
    // Two beside its own go out with their sockets, and come back with them. Its own stay all along.
    press(&mut o, "tip-ring-4", MouseButton::Left);
    press(&mut o, "runes-in-es", MouseButton::Left);
    wheel(&mut o, "runes-in-es", -1.);
    let two = es(&o);
    assert_eq!((added(&o), out(&o)), (2, 0));
    press(&mut o, "tip-ring-4", MouseButton::Left);
    assert_eq!((added(&o), es(&o), out(&o)), (0, was, 0));
    press(&mut o, "tip-ring-4", MouseButton::Left);
    assert_eq!((added(&o), es(&o), out(&o)), (2, two, 0));

    // A picked one in a socket that isn't asked for now waits for it, its line unticked as it was.
    let mut o = styled_text(Game::Poe2, &MANTLE.replace("S S S S ", "S S "), cx);
    pick(&mut o, 3, "Greater Desert Rune");
    let lines = |o: &Open| o.panel.read_with(o.cx, |p, _| p.preset().filters.added_mods.iter().map(|m| (m.disabled, m.min)).collect::<Vec<_>>());
    o.panel.update(o.cx, |p, _| p.preset_mut().filters.added_mods[0].disabled = true);
    draw(&mut o);
    let line = lines(&o);
    assert!(line.len() == 1 && line[0].0);
    press(&mut o, "tip-ring-3", MouseButton::Left);
    assert!(lines(&o).is_empty() && spot(&mut o, "added-rune-3").is_none());
    press(&mut o, "tip-ring-3", MouseButton::Left);
    assert_eq!(lines(&o), line);
    o.panel.update(o.cx, |p, cx| p.set_picks(vec![woke_choices::Pick::Range(20.)], cx));
    draw(&mut o);
    assert_eq!(lines(&o), line, "a new range leaves it unticked");

    // Every socket picked by hand: one more stays empty.
    let mut o = styled_text(Game::Poe2, &MANTLE.replace("S S S S ", "S "), cx);
    let was = es(&o).0;
    pick(&mut o, 1, "Greater Desert Rune");
    press(&mut o, "tip-ring-2", MouseButton::Left);
    assert_eq!((added(&o), es(&o).0), (1, was));
}

/// With some in, the button that takes them out stays, whatever they come to. With only others picked it offers, never less.
#[gpui::test]
fn the_button_stays_while_runes_are_in(cx: &mut TestAppContext) {
    let text = MANTLE.replace("S S S S ", "S S ").replace("--------\n{ Prefix Modifier \"Unf", "--------\n18% increased Armour, Evasion and Energy Shield (rune)\n--------\n{ Prefix Modifier \"Unf");
    let mut o = styled_text(Game::Poe2, &text, cx);
    super::tooltip::runes_read(&mut o);
    let was = es(&o);
    pick(&mut o, 1, "Greater Desert Rune");
    let less = es(&o).0;
    assert!(less < was.0);
    press(&mut o, "runes-in-es", MouseButton::Left);
    assert_eq!((added(&o), es(&o).0), (2, was.0), "as with its own one");
    press(&mut o, "runes-in-es", MouseButton::Left);
    assert_eq!((added(&o), es(&o)), (0, was));
}

/// A weapon with physical damage only has no number a lightning rune would change: it is searched by its line.
#[gpui::test]
fn another_kind_of_damage_is_searched(cx: &mut TestAppContext) {
    let text = CROSSBOW.replace("Lightning Damage: 5-80 (augmented)\n", "").split("{ Prefix Modifier \"Electrocuting\"").next().unwrap().to_string();
    let mut o = styled_text(Game::Poe2, &text, cx);
    press(&mut o, "tip-ring-1", MouseButton::Right);
    o.panel.read_with(o.cx, |p, _| assert!(p.in_list("Iron Rune") < p.in_list("Greater Storm Rune")));
    pick(&mut o, 1, "Greater Storm Rune");
    assert!(o.panel.read_with(o.cx, |p, _| p.preset().filters.added_mods.len()) == 1 && sent(&o).contains("rune.stat"), "{}", sent(&o));
}

/// "Fractured mods" makes the list of a finished item anew: the runes put in it stay in, and come out to the item as it is.
#[gpui::test]
fn fractured_mods_change_with_runes_in(cx: &mut TestAppContext) {
    use woke_price::filters::wanted::Fractured;
    let set = |o: &mut Open, to| { o.panel.update(o.cx, |p, cx| p.set_picks(vec![woke_choices::Pick::Fractured(to)], cx)); draw(o) };
    let rows = |o: &Open| o.panel.read_with(o.cx, |p, _| (p.stats().iter().map(|s| s.head()).map(|f| (f.stat_ref.clone(), f.frac_lead, f.disabled, f.out, f.roll.as_ref().map(|r| (r.value, r.min)))).collect::<Vec<_>>(), p.preset().filters.added_mods.iter().map(|m| (m.stat_ref.clone(), m.min, m.disabled)).collect::<Vec<_>>()));
    // As it is with the setting from the start, without runes and with them.
    let mut want = vec![];
    for to in [Fractured::Always, Fractured::Good] {
        let mut o = styled(Game::Poe2, "FracturedFireResBody", cx);
        set(&mut o, Fractured::Always);
        set(&mut o, to);
        let bare = rows(&o);
        pick(&mut o, 1, "Greater Desert Rune");
        pick(&mut o, 2, "Greater Iron Rune");
        let with = rows(&o);
        assert!(added(&o) == 2 && with.1.len() == 1 && with != bare, "{with:?}");
        want.push((to, bare, with));
    }
    assert_eq!([0, 1].map(|i| want[i].1.0.iter().any(|r| r.1)), [true, false], "another list");
    let mut o = styled(Game::Poe2, "FracturedFireResBody", cx);
    set(&mut o, Fractured::Always);
    set(&mut o, Fractured::Good);
    pick(&mut o, 1, "Greater Desert Rune");
    pick(&mut o, 2, "Greater Iron Rune");
    for i in [0, 1, 0] {
        set(&mut o, want[i].0);
        assert_eq!((added(&o), rows(&o)), (2, want[i].2.clone()), "{:?}", want[i].0);
    }
    o.panel.update(o.cx, |p, cx| p.fill_runes(&Default::default(), false, cx));
    draw(&mut o);
    // The second socket, which it doesn't have, is still asked for.
    let but_sockets = |mut r: (Vec<_>, Vec<_>)| { r.0.retain(|f: &(String, bool, bool, bool, Option<(f64, Option<f64>)>)| !f.0.contains("Sockets")); r };
    assert_eq!(but_sockets(rows(&o)), but_sockets(want[0].1.clone()));
}
