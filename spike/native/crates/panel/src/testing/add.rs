//! Mods put in by hand, and empty sides asked for.
use super::*;

/// "+ 1 empty" adds a line whose number can go to 2, for each side.
fn open_sides_count(game: Game, text: &str, names: [&str; 2], cx: &mut TestAppContext) {
    let o = open(game, text, empty(), |p, _| p, cx);
    for (side, name) in [1., 2.].into_iter().zip(names) {
        let id = o.panel.read_with(o.cx, |p, _| woke_price::actions::rows(p.stats()).find(|r| woke_price::look::order::is_empty_row(r) && r.option == Some(side)).unwrap().id);
        let line = |o: &Open| o.panel.read_with(o.cx, |p, _| (woke_price::look::text::row_text(p.row(id).unwrap()), p.body().unwrap().to_string()));
        let listed = |o: &Open| o.panel.read_with(o.cx, |p, _| p.layout.lines.iter().any(|l| matches!(l, woke_price::look::order::Line::Row { at, .. } if p.stats()[*at].head().id == id)));
        assert!(!listed(&o));
        o.panel.update(o.cx, |p, cx| p.edit(cx, |p| p.tick(id)));
        o.cx.run_until_parked();
        let one = line(&o);
        assert!(listed(&o) && one.0 == format!("1 {name}"), "{}", one.0);
        o.panel.update(o.cx, |p, cx| p.set_number(crate::NumberBox::Row(id, crate::numbers::End2::Min), Some(2.), cx));
        o.cx.run_until_parked();
        let two = line(&o);
        assert_eq!(two.0, format!("2 {name}es"));
        assert_ne!(two.1, one.1, "the search asks for two");
        assert!(two.1.contains("\"min\":2") || two.1.contains("\"min\":2.0"), "{}", two.1);
    }
}

/// "3/3" on a full side searches for copies with an empty one, and typing "empty" finds both.
fn a_full_side_can_be_asked_for(game: Game, text: &str, cx: &mut TestAppContext) {
    use gpui::Modifiers;
    let o = open(game, text, empty(), |p, _| p, cx);
    o.cx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(1400.)));
    let lines = |o: &Open| o.panel.read_with(o.cx, |p, _| p.layout.lines.iter().filter_map(|l| match l { woke_price::look::order::Line::Row { at, .. } => Some(woke_price::look::text::row_text(p.stats()[*at].head())), _ => None }).collect::<Vec<_>>());
    let body = |o: &Open| o.panel.read_with(o.cx, |p, _| p.body().unwrap().to_string());
    let before = lines(&o);
    for (id, side, stat) in [("full-prefix", "Prefix", "number_of_empty_prefix_mods"), ("full-suffix", "Suffix", "number_of_empty_suffix_mods")] {
        o.cx.run_until_parked();
        let at = o.cx.debug_bounds(id).unwrap_or_else(|| panic!("{game:?}: {id} can't be clicked")).center();
        o.cx.simulate_click(at, Modifiers::none());
        let line = if game == Game::Poe2 { format!("1 Empty {side}") } else { format!("1 Empty or Crafted {side}") };
        let now = lines(&o);
        assert!(now.len() == before.len() + 1 && now.contains(&line), "{game:?}: {now:?}");
        assert!(body(&o).contains(stat), "{game:?}: {}", body(&o));
        let row = o.panel.read_with(o.cx, |p, _| woke_price::actions::rows(p.stats()).find(|r| woke_price::look::order::is_empty_row(r) && !r.disabled).cloned().unwrap());
        assert_eq!(row.roll.as_ref().map(|r| (r.value, r.min)), Some((0., Some(1.))), "{game:?}: yours has none, one is asked for");
        let at = o.cx.debug_bounds(id).unwrap().center();
        o.cx.simulate_click(at, Modifiers::none());
        assert_eq!(lines(&o), before, "{game:?}: a second click takes it off");
    }
    // Off, it is asked for as little as before it was ever there.
    assert!(!body(&o).contains("number_of_empty") || body(&o).contains("\"disabled\":true"), "{game:?}: {}", body(&o));
    o.panel.update_in(o.cx, |p, w, cx| p.type_added("empty", false, w, cx));
    o.cx.run_until_parked();
    let found = o.panel.read_with(o.cx, |p, _| p.found_mods());
    for side in ["Prefix", "Suffix"] { assert!(found.contains(&format!("# Empty {side} Modifiers")), "{game:?}: {found:?}") }
    o.panel.update_in(o.cx, |p, w, cx| p.type_added("empty prefix", true, w, cx));
    o.cx.run_until_parked();
    let added = o.panel.read_with(o.cx, |p, _| p.preset().filters.added_mods.clone());
    assert_eq!(added.iter().map(|m| (m.stat_ref.as_str(), m.min)).collect::<Vec<_>>(), [("# Empty Prefix Modifiers", Some(1.))], "{game:?}");
}

fn full(class: &str, base: &str) -> String {
    let mods = [("Prefix", "Hale", "+15(10-19) to maximum Life"), ("Prefix", "Beryl", "+22(20-24) to maximum Mana"), ("Prefix", "Glinting", "Adds 1 to 3 Physical Damage to Attacks"),
        ("Suffix", "of the Newt", "+8(6-10)% to Fire Resistance"), ("Suffix", "of the Inuit", "+8(6-10)% to Cold Resistance"), ("Suffix", "of the Cloud", "+8(6-10)% to Lightning Resistance")];
    let mods: Vec<_> = mods.iter().map(|(side, name, line)| format!("{{ {side} Modifier \"{name}\" (Tier: 8) }}\r\n{line}")).collect();
    format!("Item Class: {class}\r\nRarity: Rare\r\nDoom Loop\r\n{base}\r\n--------\r\nItem Level: 80\r\n--------\r\n{}", mods.join("\r\n"))
}

#[gpui::test]
fn a_full_side_can_be_asked_for_poe2(cx: &mut TestAppContext) { a_full_side_can_be_asked_for(Game::Poe2, &full("Rings", "Ruby Ring"), cx) }

/// The app feels the mouse where a mod's menu reaches, and not once it has shut.
fn a_mods_menu_is_felt(game: Game, cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton};
    let o = open(game, &full("Rings", "Ruby Ring"), empty(), |p, _| p, cx);
    o.cx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(1600.)));
    o.panel.update_in(o.cx, |p, w, cx| p.type_added("to dexterity", true, w, cx));
    o.cx.run_until_parked();
    let felt = |o: &Open| o.panel.read_with(o.cx, |p, _| p.frame.menu.get());
    assert_eq!(felt(&o), None);
    let at = o.cx.debug_bounds("added-0").unwrap().center();
    o.cx.simulate_event(gpui::MouseDownEvent { button: MouseButton::Right, position: at, modifiers: Modifiers::none(), click_count: 1, first_mouse: false });
    o.cx.run_until_parked();
    let menu = felt(&o).unwrap_or_else(|| panic!("{game:?}: not felt"));
    assert!(menu.size.width > gpui::px(100.) && menu.size.height > gpui::px(40.) && menu.contains(&(at + gpui::point(gpui::px(20.), gpui::px(20.)))), "{game:?}: {menu:?} from {at:?}");
    o.panel.update(o.cx, |p, cx| { p.shut_menu(); cx.notify() });
    o.cx.run_until_parked();
    assert_eq!(felt(&o), None, "{game:?}");
}

#[gpui::test]
fn a_mods_menu_is_felt_poe1(cx: &mut TestAppContext) { a_mods_menu_is_felt(Game::Poe1, cx) }

/// A right-click on an added mod: every line of its menu, inside a group and out.
fn an_added_mod_has_a_menu(game: Game, cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton};
    use woke_price::actions::MenuItem;
    use woke_price::AddedGroupType::*;
    let mut o = open(game, &full("Rings", "Ruby Ring"), empty(), |p, _| p, cx);
    o.cx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(1600.)));
    for text in ["to dexterity", "to strength"] { o.panel.update_in(o.cx, |p, w, cx| p.type_added(text, true, w, cx)); o.cx.run_until_parked(); }
    o.panel.update(o.cx, |p, cx| { p.preset_mut().filters.added_mods[0].min = Some(30.); p.changed(cx) });
    // By the mouse and the keyboard: the line is found by its words.
    let pick = |o: &mut Open, at: usize, word: &str| {
        o.cx.run_until_parked();
        let place = o.cx.debug_bounds(format!("added-{at}").leak()).unwrap().center();
        o.cx.simulate_event(gpui::MouseDownEvent { button: MouseButton::Right, position: place, modifiers: Modifiers::none(), click_count: 1, first_mouse: false });
        o.cx.run_until_parked();
        let lines = o.panel.read_with(o.cx, |p, _| { assert!(p.menu.is_some(), "{game:?}: no menu on added mod {at}"); p.menu.as_ref().unwrap().items().to_vec() });
        let entries: Vec<_> = lines.iter().filter_map(|l| match l { MenuItem::Entry(e) => Some(e.label.to_string()), _ => None }).collect();
        let n = entries.iter().position(|l| l.starts_with(word)).unwrap_or_else(|| panic!("{game:?}: no {word} in {entries:?}"));
        for _ in 0..=n { o.cx.simulate_keystrokes("down") }
        o.cx.simulate_keystrokes("enter");
        o.cx.run_until_parked();
        assert!(o.panel.read_with(o.cx, |p, _| p.menu.is_none()), "{game:?}: it shuts");
    };
    let now = |o: &Open| o.panel.read_with(o.cx, |p, _| {
        let f = &p.preset().filters;
        let groups = woke_price::add::groups_of(f);
        f.added_mods.iter().map(|m| { let g = woke_price::add::home(m, &groups); (groups.iter().find(|x| x.id == g).unwrap().kind, m.min, m.disabled) }).collect::<Vec<_>>()
    });
    let groups = |o: &Open| o.panel.read_with(o.cx, |p, _| woke_price::add::groups_of(&p.preset().filters).len());
    let body = |o: &Open| o.panel.read_with(o.cx, |p, _| p.body().unwrap().to_string());
    assert_eq!(now(&o), [(And, Some(30.), false), (And, None, false)], "{game:?}");
    pick(&mut o, 0, "Leave It Out");
    assert_eq!(now(&o)[0], (Not, None, false), "{game:?}: items without it, whatever its roll");
    assert!(body(&o).contains("\"type\":\"not\""), "{game:?}: {}", body(&o));
    pick(&mut o, 0, "Leave It Out");
    assert_eq!((now(&o)[0], groups(&o)), ((And, Some(30.), false), 1), "{game:?}: back with its number, the Not gone");
    // A group of its own, of any kind, and back into the first.
    pick(&mut o, 0, "New Group");
    for kind in [And, If, Count, Weight, Weight2, Not] {
        o.panel.update(o.cx, |p, cx| { let id = p.preset().filters.added_groups[1].id; woke_price::add::set_type(&mut p.preset_mut().filters, id, kind); p.changed(cx) });
        assert_eq!((now(&o)[0].0, groups(&o)), (kind, 2), "{game:?}");
        pick(&mut o, 1, "Search Only This");
        assert_eq!(now(&o).iter().map(|m| m.2).collect::<Vec<_>>(), [true, false], "{game:?}, {kind:?}: only the other");
        assert!(o.panel.read_with(o.cx, |p, _| p.stats().iter().all(|s| s.head().disabled)), "{game:?}: nor the item's own");
        pick(&mut o, 0, "Search Only This");
        assert_eq!(now(&o).iter().map(|m| m.2).collect::<Vec<_>>(), [false, true], "{game:?}, {kind:?}");
    }
    pick(&mut o, 0, "And: ");
    assert_eq!((now(&o)[0].0, groups(&o)), (And, 1), "{game:?}");
    pick(&mut o, 0, "Remove");
    assert_eq!(now(&o).len(), 1, "{game:?}");
    // Clicks on its words, as on the item's own.
    let words = |o: &mut Open| { o.cx.run_until_parked(); o.cx.debug_bounds("added-0").unwrap().center() };
    let at = words(&mut o);
    let was = now(&o)[0].2;
    o.cx.simulate_click(at, Modifiers::none());
    assert_eq!(now(&o)[0].2, !was, "{game:?}: a click ticks");
    o.cx.simulate_click(at, Modifiers::alt());
    assert_eq!(now(&o)[0].0, Not, "{game:?}: Alt + click leaves it out");
}

#[gpui::test]
fn an_added_mod_has_a_menu_poe1(cx: &mut TestAppContext) { an_added_mod_has_a_menu(Game::Poe1, cx) }

#[gpui::test]
fn open_sides_count_poe1(cx: &mut TestAppContext) { open_sides_count(Game::Poe1, &item(Game::Poe1, "rare-eldritch"), ["Empty or Crafted Prefix", "Empty or Crafted Suffix"], cx) }

/// A letter with no box in focus opens the list with it, in both looks, and the rest is typed on in its box.
#[gpui::test]
fn a_letter_opens_add_a_mod(cx: &mut TestAppContext) {
    use super::tooltip::{draw, styled};
    cx.update(woke_ui::text_input::bind_keys);
    for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareRingResLife")] {
        for tooltip in [true, false] {
            let mut o = styled(game, name, cx);
            if !tooltip { o.panel.update(o.cx, |p, cx| p.wear_tooltip(false, cx)); draw(&mut o) }
            let key = |o: &mut Open, c: &str| { let did = o.panel.update_in(o.cx, |p, w, cx| p.type_to_add(c, w, cx)); draw(o); did };
            let words = |o: &Open| o.panel.read_with(o.cx, |p, cx| if tooltip { p.tooltip.finder.as_ref().map(|f| f.field.read(cx).text().to_owned()) } else { p.add_words(cx) }.unwrap_or_default());
            for stray in ["", " ", "1", "\n"] { assert!(!key(&mut o, stray) && words(&o).is_empty(), "{game:?} {tooltip}: {stray:?}") }
            // With the gear's tips open, where it is read.
            o.step("tips");
            draw(&mut o);
            assert!(key(&mut o, "s"), "{game:?} {tooltip}");
            assert!(o.panel.read_with(o.cx, |p, _| p.frame.is_shut()), "{game:?} {tooltip}: the tips lie over the list");
            o.cx.simulate_keystrokes("p e e d");
            draw(&mut o);
            assert_eq!(words(&o), "speed", "{game:?} {tooltip}");
            o.cx.simulate_keystrokes("enter");
            draw(&mut o);
            let added = o.panel.read_with(o.cx, |p, _| p.preset().filters.added_mods.iter().map(|m| m.stat_ref.clone()).collect::<Vec<_>>());
            assert!(added.len() == 1 && added[0].to_lowercase().contains("speed"), "{game:?} {tooltip}: {added:?}");
        }
        // Another menu keeps its letters.
        for menu in ["ticks", "online"] {
            let mut o = styled(game, name, cx);
            o.panel.update_in(o.cx, |p, w, cx| if menu == "ticks" { p.open_pop(crate::tooltip::Pop::Ticks, w, cx) } else { p.open_online(Default::default(), false, cx) });
            assert!(!o.panel.update_in(o.cx, |p, w, cx| p.type_to_add("s", w, cx)), "{game:?} {menu}");
        }
    }
}
/// Maps, waystones and tablets have lists of their own.
#[gpui::test]
fn a_letter_opens_a_maps_list(cx: &mut TestAppContext) {
    use super::tooltip::{draw, styled};
    for (game, name) in [(Game::Poe1, "map-rare-t16"), (Game::Poe2, "RareWaystoneT15Corrupted"), (Game::Poe2, "TabletRareRemnant")] {
        for tooltip in [true, false] {
            let mut o = styled(game, name, cx);
            if !tooltip { o.panel.update(o.cx, |p, cx| p.wear_tooltip(false, cx)); draw(&mut o) }
            assert!(o.panel.update_in(o.cx, |p, w, cx| p.type_to_add("r", w, cx)), "{name} {tooltip}");
            draw(&mut o);
            o.cx.simulate_keystrokes("a");
            let said = o.panel.read_with(o.cx, |p, cx| [p.tooltip.finder.as_ref().map(|f| &f.field), p.maps.finder.as_ref().map(|f| &f.field), p.maps.picking.as_ref().map(|f| &f.field)].into_iter().flatten().map(|f| f.read(cx).text().to_owned()).collect::<Vec<_>>());
            assert_eq!(said, ["ra"], "{name} {tooltip}");
        }
    }
}
/// "Type to Search Mods" off: a key goes back to the game, but "+ Add" and a name being typed keep theirs.
#[gpui::test]
fn with_the_switch_off_a_key_leaves(cx: &mut TestAppContext) {
    use super::tooltip::{draw, styled};
    use crate::Typed;
    use woke_choices::Pick;
    for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareRingResLife"), (Game::Poe1, "map-rare-t16"), (Game::Poe2, "TabletRareRemnant")] {
        for tooltip in [true, false] {
            let mut o = styled(game, name, cx);
            if !tooltip { o.panel.update(o.cx, |p, cx| p.wear_tooltip(false, cx)); draw(&mut o) }
            let key = |o: &mut Open, c: &str, number: bool| { let did = o.panel.update_in(o.cx, |p, w, cx| p.key_typed(c, number, w, cx)); draw(o); did };
            assert_eq!([key(&mut o, "1", false), key(&mut o, "w", true)], [Typed::Nothing; 2], "{name} {tooltip}: on, as it starts");
            o.panel.update(o.cx, |p, cx| p.set_picks(vec![Pick::TypeAdds(false)], cx));
            for c in ["w", "W", "1", " "] { assert_eq!(key(&mut o, c, false), Typed::Leaves, "{name} {tooltip}: {c:?}") }
            for c in ["", "\n", "\u{1b}"] { assert_eq!(key(&mut o, c, false), Typed::Nothing, "{name} {tooltip}: {c:?}") }
            // A number box drops a letter, and takes its digits.
            assert_eq!([key(&mut o, "w", true), key(&mut o, "1", true)], [Typed::Leaves, Typed::Nothing], "{name} {tooltip}");
            // The list, opened by its button and no longer with the keyboard.
            if tooltip {
                o.panel.update_in(o.cx, |p, w, cx| { p.open_adding(0, w, cx); w.blur(cx) });
                draw(&mut o);
                assert_eq!(key(&mut o, "r", false), Typed::Added, "{name}");
            }
            o.panel.update(o.cx, |p, cx| p.set_picks(vec![Pick::TypeAdds(true)], cx));
            o.panel.update_in(o.cx, |p, w, cx| { p.shut_pop(w, cx); });
            assert_eq!(key(&mut o, "r", false), Typed::Added, "{name} {tooltip}");
        }
    }
}
/// The classic look's box folds away and scrolls off: a letter brings it back into sight.
#[gpui::test]
fn a_letter_shows_the_box_it_goes_to(cx: &mut TestAppContext) {
    use super::tooltip::{draw, styled};
    for (game, name, spot) in [(Game::Poe1, "rare-ring", "add-line"), (Game::Poe2, "RareRingResLife", "add-line"), (Game::Poe1, "map-rare-t16", "add-map-mod"), (Game::Poe2, "TabletRareRemnant", "tablet-find")] {
        for folded in [true, false] {
            let mut o = styled(game, name, cx);
            o.panel.update(o.cx, |p, cx| p.wear_tooltip(false, cx));
            draw(&mut o);
            o.cx.simulate_resize(gpui::size(gpui::px(crate::WIDTH), gpui::px(260.)));
            draw(&mut o);
            o.panel.update(o.cx, |p, cx| {
                if folded { p.list_open = false; p.open_mods(false, cx) }
                let most = p.scroll.max_offset().y;
                p.scroll.set_offset(gpui::point(gpui::px(0.), -most));
                cx.notify();
            });
            draw(&mut o);
            assert!(o.panel.update_in(o.cx, |p, w, cx| p.type_to_add("r", w, cx)), "{name}");
            draw(&mut o);
            draw(&mut o);
            let seen = o.panel.read_with(o.cx, |p, _| p.scroll.bounds());
            let at = o.cx.debug_bounds(spot).unwrap_or_else(|| panic!("{name} folded {folded}: no box"));
            assert!(at.top() >= seen.top() && at.top() + gpui::px(26.) <= seen.bottom(), "{name} folded {folded}: {at:?} in {seen:?}");
        }
    }
}

const COIN: &str = "Item Class: Coin\r\nRarity: Magic\r\nProspero's Coin - Unbound Avatar\r\n--------\r\nItem Level: 80\r\n--------\r\n{ Prefix Modifier \"\" (Tier: 2) }\r\nGain Deflection Rating equal to 14(8-15)% of Evasion Rating\r\n{ Suffix Modifier \"- Unbound Avatar\" (Tier: 1) — Ailment }\r\n50(40-50)% increased chance to inflict Ailments\r\n--------\r\nCorrupted";

/// The empty box of a check, clicked into: each heading with how many lines it has.
fn offered<'a>(game: Game, text: &str, cx: &'a mut TestAppContext) -> (Open<'a>, Vec<(String, usize)>) {
    let mut o = open(game, text, empty(), |p, _| p, cx);
    o.cx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(1400.)));
    o.panel.update(o.cx, |p, cx| { let _ = p.kit.tiers.set(woke_price::actions::Tiers::load(&public().join("data"), game).unwrap()); cx.notify() });
    o.cx.run_until_parked();
    let at = o.cx.debug_bounds("add-line").unwrap().center();
    o.cx.simulate_click(at, gpui::Modifiers::none());
    o.until("what it can have", |p, _| p.adding_known());
    o.cx.run_until_parked();
    let heads = o.panel.read_with(o.cx, |p, _| p.add_heads());
    (o, heads)
}

/// A Prospero's Coin lists its own mods before anything is typed, by side, and nothing else when something is.
#[gpui::test]
fn a_coin_lists_only_its_mods(cx: &mut TestAppContext) {
    let (mut o, heads) = offered(Game::Poe2, COIN, cx);
    assert!(heads.len() == 2 && heads[0].0 == "Prefixes" && heads[0].1 > 60 && heads[1].0 == "Suffixes" && heads[1].1 > 90, "{heads:?}");
    let all = o.panel.read_with(o.cx, |p, _| p.found_mods());
    assert!(!all.iter().any(|m| m == "#% increased chance to inflict Ailments"), "it has that one");
    // "15% reduced" is a stat counted the other way, and some are two lines: all are there.
    for m in ["#% increased Slowing Potency of Debuffs on You", "#% increased Movement Speed Penalty from using Skills while moving", "-# second to base Energy Shield Recharge delay"] { assert!(all.iter().any(|x| x == m), "{m}") }
    // Further down, then Tab: the new list is at its top.
    o.cx.simulate_keystrokes("down down down tab tab");
    assert_eq!(o.panel.read_with(o.cx, |p, _| p.found_mods()), all[heads[0].1..], "Tab: suffixes only");
    o.cx.simulate_keystrokes("tab");
    for (typed, wanted) in [("life", true), ("blind", true), ("slowing potency", true), ("rarity of items", false), ("legacy", false)] {
        o.panel.update_in(o.cx, |p, w, cx| p.type_added(typed, false, w, cx));
        o.cx.run_until_parked();
        let found = o.panel.read_with(o.cx, |p, _| p.found_mods());
        assert!(found.iter().all(|m| all.contains(m) || m.contains("Ailments")), "{typed}: {found:?}");
        assert_eq!(!found.is_empty(), wanted, "{typed}: {found:?}");
    }
    o.panel.update_in(o.cx, |p, w, cx| p.type_added("blind", true, w, cx));
    o.cx.run_until_parked();
    let body = o.panel.read_with(o.cx, |p, _| p.body().unwrap().to_string());
    assert!(body.contains("explicit.stat_"), "{body}");
}

/// Nothing known to sell on it is no reason for an empty list.
fn never_empty(game: Game, items: &[(&str, &[&str])], cx: &mut TestAppContext) {
    for &(text, wanted) in items {
        let (_, heads) = offered(game, text, cx);
        for w in wanted { assert!(heads.iter().any(|h| h.0.starts_with(w) && h.1 > 0), "{text}: {heads:?}") }
    }
}

#[gpui::test]
fn no_list_is_empty_poe2(cx: &mut TestAppContext) {
    let flask = "Item Class: Life Flasks\r\nRarity: Magic\r\nUltimate Life Flask of the Distiller\r\n--------\r\nItem Level: 80\r\n--------\r\n{ Suffix Modifier \"of the Distiller\" (Tier: 1) }\r\n30(28-31)% reduced Charges per use";
    never_empty(Game::Poe2, &[(flask, &["Prefixes", "Suffixes"]), (&item(Game::Poe2, "CharmQuality"), &["Prefixes", "Suffixes"]), (&item(Game::Poe2, "UniqueItem"), &["Corruption Enchantments on"])], cx)
}
#[gpui::test]
fn no_list_is_empty_poe1(cx: &mut TestAppContext) {
    never_empty(Game::Poe1, &[(&item(Game::Poe1, "unique-belt-catalysed"), &["Corrupted Implicits on"]), (&full("Rings", "Ruby Ring"), &["Popular"]), (&item(Game::Poe1, "magic-flask"), &["Open Slots"]), (&item(Game::Poe1, "rare-cluster-large"), &["Open Slots"])], cx)
}
