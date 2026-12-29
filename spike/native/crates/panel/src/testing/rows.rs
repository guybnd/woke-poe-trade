//! The numbers and mods to search by: their boxes, ticks, sweeps, totals and groups.
use super::*;
use std::rc::Rc;

/// Up and Down step a number, clicking into the header's turns it on, and Esc leaves the box before it closes the check.
#[gpui::test]
fn the_keys_of_a_number_box(cx: &mut TestAppContext) {
    use crate::numbers::{AddBox, End2, NumberBox};
    cx.update(|cx| {
        woke_ui::text_input::bind_keys(cx);
        cx.bind_keys([gpui::KeyBinding::new("escape", crate::Escape, None)]);
    });
    for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareItem")] {
        let o = open(game, &item(game, name), empty(), |p, _| p, cx);
        let on = |o: &mut Open, id| o.panel.update_in(o.cx, |p, w, cx| p.boxes.get(&id).is_some_and(|b| b.0.read(cx).is_focused(w)));
        let mut o = o;
        // Only an active window's boxes hear that they're focused.
        o.cx.update(|w, _| w.activate_window());
        let level = o.panel.read_with(o.cx, |p, _| p.level_shown());
        let row = o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head()).find(|f| f.hidden.is_none() && f.roll.as_ref().is_some_and(|r| r.min.is_some() && !r.dp)).unwrap().id);
        o.panel.update(o.cx, |p, cx| p.set_number(NumberBox::Head(level, false), Some(50.), cx));
        for id in [NumberBox::Head(level, false), NumberBox::Row(row, End2::Min)] {
            if let NumberBox::Head(n, _) = id { o.panel.update(o.cx, |p, cx| p.switch_num(n, cx)) }
            o.cx.run_until_parked();
            let was = o.panel.read_with(o.cx, |p, _| p.number(id)).unwrap();
            o.panel.update_in(o.cx, |p, w, cx| { use gpui::Focusable; let f = p.boxes[&id].0.focus_handle(cx); w.focus(&f, cx) });
            o.cx.run_until_parked();
            assert!(on(&mut o, id));
            if let NumberBox::Head(n, _) = id { assert!(!o.panel.read_with(o.cx, |p, _| p.num(n)).unwrap().disabled) }
            o.cx.simulate_keystrokes("up");
            assert_eq!(o.panel.read_with(o.cx, |p, _| p.number(id)), Some(was + 1.));
            o.cx.simulate_keystrokes("down");
            assert_eq!(o.panel.read_with(o.cx, |p, _| p.number(id)), Some(was));
            o.cx.simulate_keystrokes("escape");
            o.cx.run_until_parked();
            assert!(!on(&mut o, id));
        }
        // Emptied while you type in it, it stays empty and goes off once you leave it. It isn't filled with a 0.
        let head = NumberBox::Head(level, false);
        o.panel.update_in(o.cx, |p, w, cx| { use gpui::Focusable; let f = p.boxes[&head].0.focus_handle(cx); w.focus(&f, cx) });
        o.cx.run_until_parked();
        o.cx.simulate_keystrokes("ctrl-a backspace");
        o.cx.run_until_parked();
        assert_eq!(o.panel.read_with(o.cx, |p, cx| p.boxes[&head].0.read(cx).value()), None, "{game:?}");
        o.cx.simulate_keystrokes("escape");
        o.cx.run_until_parked();
        assert!(o.panel.read_with(o.cx, |p, _| p.num(level)).unwrap().disabled, "{game:?}");
        // A mod added by hand: from nothing, and never below 0.
        o.panel.update_in(o.cx, |p, w, cx| p.type_added("life", true, w, cx));
        let least = NumberBox::Add(AddBox::Min(0));
        let step = |o: &mut Open, up| o.panel.update(o.cx, |p, cx| { p.set_number(least, Some(1.), cx); p.step(least, up, cx); p.step(least, up, cx); p.number(least) });
        assert_eq!((step(&mut o, true), step(&mut o, false)), (Some(3.), Some(0.)));
    }
}

/// A max alone is searched, 0 too, and so is a max typed under the min: Search is pressed with the keyboard still in the box.
#[gpui::test]
fn search_keeps_the_max(cx: &mut TestAppContext) {
    use super::tooltip::{draw, sent, styled};
    use crate::numbers::{Num, NumberBox};
    cx.update(woke_ui::text_input::bind_keys);
    for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareItem")] {
        let mut o = styled(game, name, cx);
        o.cx.update(|w, _| w.activate_window());
        let mut tried = 0;
        for (n, key) in [(Num::ItemLevel, "ilvl"), (Num::Quality, "quality"), (Num::Links, "links")] {
            if o.panel.read_with(o.cx, |p, _| p.num(n)).is_none() { continue }
            tried += 1;
            let [min, max] = [false, true].map(|max| NumberBox::Head(n, max));
            let asked = |o: &Open| { let all = sent(o); let groups = all["query"]["filters"].as_object().unwrap(); groups.values().find_map(|g| g["filters"].get(key)).map(|f| (f["min"].as_f64(), f["max"].as_f64())) };
            for (typed_in, keys, wants) in [(min, "ctrl-a backspace", (Some(0.), Some(6.))), (max, "ctrl-a 2", (Some(2.), Some(2.))), (max, "ctrl-a 0", (Some(0.), Some(0.)))] {
                o.panel.update(o.cx, |p, cx| { p.set_number(min, Some(6.), cx); p.set_number(max, Some(6.), cx) });
                draw(&mut o);
                o.panel.update_in(o.cx, |p, w, cx| { use gpui::Focusable; let f = p.boxes[&typed_in].0.focus_handle(cx); w.focus(&f, cx) });
                o.cx.run_until_parked();
                o.cx.simulate_keystrokes(keys);
                o.cx.run_until_parked();
                o.panel.update(o.cx, |p, cx| p.search(false, false, cx));
                draw(&mut o);
                assert_eq!(asked(&o), Some(wants), "{game:?}: {key}, {keys}");
            }
            // Neither end: it asks for nothing, so it's off.
            o.panel.update(o.cx, |p, cx| { p.set_number(max, None, cx); p.boxes[&min].0.clone().update(cx, |f, cx| f.set_value(None, cx)); p.search(false, false, cx) });
            assert_eq!(asked(&o), None, "{game:?}: {key}");
        }
        assert!(tried > 0, "{game:?}");
    }
}

/// A right click on a mod and its Never, then Escape: the menu goes, and the next one gets out to the window that
/// shuts the check. With Shift counted as held (`vendor/gpui_platform_windows/src/held.rs`) only the menu went.
#[gpui::test]
fn escape_after_a_mods_menu_gets_out_to_the_window(cx: &mut TestAppContext) {
    let out = Rc::new(std::cell::Cell::new(0));
    cx.update(|cx| {
        cx.bind_keys([gpui::KeyBinding::new("escape", crate::Escape, None)]);
        let out = out.clone();
        cx.on_action(move |_: &crate::Escape, _| out.set(out.get() + 1));
    });
    for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareItem")] {
        let o = open(game, &item(game, name), empty(), |p, _| p, cx);
        let row = o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head()).find(|f| f.hidden.is_none()).unwrap().id);
        for (key, gets_out) in [("shift-escape", 0), ("escape", 1)] {
            out.set(0);
            o.panel.update_in(o.cx, |p, w, cx| { p.open_menu(row, gpui::point(gpui::px(40.), gpui::px(40.)), cx); w.focus(&p.menu_focus, cx) });
            o.cx.run_until_parked();
            o.panel.update(o.cx, |p, cx| p.choose_tick(row, Some(false), cx));
            o.cx.run_until_parked();
            o.cx.simulate_keystrokes(key);
            o.cx.run_until_parked();
            assert_eq!((o.panel.read_with(o.cx, |p, _| p.menu.is_some()), out.get()), (false, 0), "{game:?} {key}: the menu first");
            o.cx.simulate_keystrokes(key);
            assert_eq!(out.get(), gets_out, "{game:?} {key}");
        }
    }
}

/// Held over the rows, the mouse marks them, back and forth; nothing ticks or moves until it's let go.
#[gpui::test]
fn a_sweep_shows_first_and_ticks_when_let_go(cx: &mut TestAppContext) {
    use gpui::{Bounds, Modifiers, MouseButton, Pixels, VisualTestContext, point, px, size};
    use woke_price::RowId;
    fn draw(cx: &mut VisualTestContext) { for _ in 0..2 { cx.run_until_parked(); cx.update(|w, cx| { w.refresh(); w.draw(cx).clear(cx) }) } }
    fn place(o: &mut Open, id: RowId) -> Bounds<Pixels> { let name: &'static str = format!("row-{}", id.0).leak(); o.cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} isn't drawn")) }
    // Its words, away from the boxes.
    fn at(o: &mut Open, id: RowId) -> gpui::Point<Pixels> { let b = place(o, id); point(b.left() + px(60.), b.top() + px(12.)) }
    let mut o = open(Game::Poe1, &item(Game::Poe1, "rare-body-armour-tiers"), empty(), |p, _| p, cx);
    o.cx.simulate_resize(size(px(700.), px(2000.)));
    draw(o.cx);
    let rows = o.panel.read_with(o.cx, |p, _| p.sweepable());
    assert!(rows.len() >= 4, "{} rows", rows.len());
    let ticks = |o: &mut Open| o.panel.read_with(o.cx, |p, _| rows.iter().map(|r| !p.row(*r).unwrap().disabled).collect::<Vec<_>>());
    let marks = |o: &mut Open| o.panel.read_with(o.cx, |p, _| rows.iter().map(|r| p.will_be(*r)).collect::<Vec<_>>());
    let (none, held) = (Modifiers::none(), Some(MouseButton::Left));
    let before = ticks(&mut o);
    let to = !before[0];
    let places: Vec<_> = rows.iter().map(|r| place(&mut o, *r)).collect();
    let spots: Vec<_> = rows.iter().map(|r| at(&mut o, *r)).collect();
    o.cx.simulate_mouse_move(spots[0], None, none);
    o.cx.simulate_mouse_down(spots[0], MouseButton::Left, none);
    for (over, covered) in [(2, 3), (3, 4), (1, 2), (2, 3)] {
        o.cx.simulate_mouse_move(spots[over], held, none);
        draw(o.cx);
        assert_eq!(marks(&mut o), (0..rows.len()).map(|i| (i < covered).then_some(to)).collect::<Vec<_>>(), "over row {over}");
        assert_eq!(ticks(&mut o), before, "nothing ticks yet");
        assert_eq!(rows.iter().map(|r| place(&mut o, *r)).collect::<Vec<_>>(), places, "nothing moves");
    }
    o.cx.simulate_mouse_up(spots[2], MouseButton::Left, none);
    draw(o.cx);
    assert_eq!(ticks(&mut o)[..3], [to; 3], "let go");
    assert_eq!(ticks(&mut o)[3..], before[3..], "the rest stay");
    assert!(marks(&mut o).iter().all(|m| m.is_none()), "no mark stays");
    // With a key held there is no sweep.
    let now = ticks(&mut o);
    // An unticked row can go out of view.
    let left = o.panel.read_with(o.cx, |p, _| p.sweepable());
    let (first, second) = (at(&mut o, left[0]), at(&mut o, left[1]));
    o.cx.simulate_mouse_down(first, MouseButton::Left, Modifiers::shift());
    o.cx.simulate_mouse_move(second, held, Modifiers::shift());
    assert!(marks(&mut o).iter().all(|m| m.is_none()), "a key is held");
    o.cx.simulate_mouse_up(second, MouseButton::Left, Modifiers::shift());
    draw(o.cx);
    assert_eq!(ticks(&mut o), now);
    // Let go out of the window's sight: it ends without a change.
    o.cx.simulate_mouse_down(first, MouseButton::Left, none);
    o.cx.simulate_mouse_move(second, held, none);
    o.cx.simulate_mouse_move(first, None, none);
    assert_eq!((marks(&mut o).iter().all(|m| m.is_none()), ticks(&mut o)), (true, now), "let go unseen");
}

/// A pseudo total opens into its mods from its left side, an implicit as an implicit, and folds
/// back. The site is never asked for a total and one of its own mods at once.
#[gpui::test]
fn a_total_opens_into_its_mods(cx: &mut TestAppContext) {
    use gpui::{Modifiers, VisualTestContext, px, size};
    use woke_price::actions::{self, Keys, rolls::RollPreset};
    use woke_price::look::kind::{self, Kind, Section};
    use woke_price::look::order::{AffixSide, Line, side_of};
    use woke_price::{FilterOrGroup, RowId};
    fn draw(cx: &mut VisualTestContext) { for _ in 0..2 { cx.run_until_parked(); cx.update(|w, cx| { w.refresh(); w.draw(cx).clear(cx) }) } }
    fn press(o: &mut Open, id: RowId) {
        draw(o.cx);
        let name: &'static str = format!("unfold-{}", id.0).leak();
        let at = o.cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} isn't drawn")).center();
        o.cx.simulate_mouse_move(at, None, Modifiers::none());
        o.cx.simulate_click(at, Modifiers::none());
        draw(o.cx);
    }
    let ruby = item(Game::Poe2, "RareRingResLife").replace("Gold Ring", "Ruby Ring").replace("{ Implicit Modifier }", "{ Implicit Modifier \u{2014} Elemental, Fire, Resistance }")
        .replace("12(6-15)% increased Rarity of Items found", "+25(20-30)% to Fire Resistance");
    for (game, text, mods) in [(Game::Poe1, item(Game::Poe1, "rare-ring"), 4), (Game::Poe2, ruby, 4)] {
        let mut o = open(game, &text, empty(), |p, _| p, cx);
        o.cx.simulate_resize(size(px(700.), px(2000.)));
        let rows = |o: &mut Open| o.panel.read_with(o.cx, |p, _| actions::rows(p.stats()).map(|f| (f.id, f.text.clone(), !f.disabled)).collect::<Vec<_>>());
        let on = |o: &mut Open, id: RowId| o.panel.read_with(o.cx, |p, _| !p.row(id).unwrap().disabled);
        let body = |o: &mut Open| o.panel.read_with(o.cx, |p, _| p.body().unwrap().to_string());
        let shares = |o: &mut Open| o.panel.read_with(o.cx, |p, _| actions::worth::estimate(p.stats(), &actions::worth::DEFAULT_SEED, None));
        let (before, asked, worth) = (rows(&mut o), body(&mut o), shares(&mut o));
        let total = before.iter().find(|r| r.1.contains("total Elemental Resistance")).unwrap_or_else(|| panic!("{game:?}: {before:?}")).0;
        assert!(on(&mut o, total), "{game:?}: starts ticked");

        o.step("search");
        o.until("its answer", |p, _| p.found_total() == Some(0.));
        press(&mut o, total);
        assert!(!o.panel.read_with(o.cx, |p, _| p.is_old()), "{game:?}: the prices found still stand");
        let parts: Vec<RowId> = rows(&mut o).iter().filter(|r| !before.contains(r)).map(|r| r.0).collect();
        assert_eq!(parts.len(), mods, "{game:?}: {:?}", rows(&mut o));
        assert_eq!(body(&mut o), asked, "{game:?}: looking changes nothing in the search");
        assert_eq!(shares(&mut o), worth, "{game:?}: nor what each mod is worth");
        // They stand right under the total, one after the other, the implicit too.
        o.panel.read_with(o.cx, |p, _| {
            let (mut implicit, mut under) = (0, None);
            let shown: Vec<(RowId, bool)> = p.layout.lines.iter().filter_map(|l| match l { Line::Row { at, .. } => Some((p.stats()[*at].head().id, p.layout.nested.contains(at))), _ => None }).collect();
            let at = shown.iter().position(|r| r.0 == total).unwrap();
            assert!(shown[at + 1..=at + mods].iter().all(|r| parts.contains(&r.0) && r.1), "{game:?}: {shown:?}");
            assert_eq!(shown.iter().filter(|r| r.1).count(), mods, "{game:?}: nothing else is set in");
            for l in &p.layout.lines {
                match l {
                    Line::Heading { side, .. } => under = Some(*side),
                    Line::Row { at, .. } => {
                        let FilterOrGroup::Row(f) = &p.stats()[*at] else { continue };
                        if !parts.contains(&f.id) { continue }
                        if kind::section(f) == Section::Implicit {
                            implicit += 1;
                            assert_eq!((kind::look(f).kind == Kind::Implicit, under, side_of(f)), (true, Some(AffixSide::Suffix), None), "{game:?}: {}", f.text);
                        } else {
                            assert_eq!(under, Some(AffixSide::Suffix), "{game:?}: {}", f.text);
                            assert!(kind::look(f).kind == Kind::Explicit && kind::tier(f).starts_with('T'), "{game:?}: {}", f.text);
                        }
                    }
                    _ => {}
                }
            }
            assert_eq!(implicit, 1, "{game:?}: one implicit");
        });

        // One of them ticked takes the total's place, and back; a sweep over all of them keeps the total.
        let click = |o: &mut Open, id: RowId| o.panel.update(o.cx, |p, cx| p.click(id, Keys::default(), cx));
        click(&mut o, parts[0]);
        click(&mut o, parts[1]);
        assert_eq!([total, parts[0], parts[1]].map(|r| on(&mut o, r)), [false, true, true], "{game:?}: a mod was ticked");
        assert!(o.panel.read_with(o.cx, |p, _| p.is_old()), "{game:?}: another search");
        click(&mut o, total);
        assert_eq!([total, parts[0], parts[1]].map(|r| on(&mut o, r)), [true, false, false], "{game:?}: the total was ticked");
        assert_eq!(body(&mut o), asked, "{game:?}: as it began");
        assert!(!o.panel.read_with(o.cx, |p, _| p.is_old()), "{game:?}: the first search again");
        click(&mut o, total);
        o.panel.update(o.cx, |p, cx| p.edit(cx, |p| { p.tick(total); p.tick(parts[0]) }));
        assert_eq!([total, parts[0]].map(|r| on(&mut o, r)), [true, false], "{game:?}: both at once");
        o.panel.update(o.cx, |p, cx| p.roll_one(parts[2], RollPreset::Near, cx));
        assert_eq!([total, parts[2]].map(|r| on(&mut o, r)), [false, true], "{game:?}: a roll button ticks too");

        // Folded, the total searches again for the mods it took back.
        press(&mut o, total);
        assert_eq!(rows(&mut o), before, "{game:?}: folded");
        assert_eq!(body(&mut o), asked, "{game:?}: folded");
        // Folded with nothing of it searched, nothing gets ticked.
        click(&mut o, total);
        press(&mut o, total);
        press(&mut o, total);
        assert!(!on(&mut o, total), "{game:?}: it was off");

        // One mod's total says so too, and opens into that mod.
        let life = before.iter().find(|r| r.1.contains("total maximum Life")).unwrap().0;
        press(&mut o, life);
        let one: Vec<_> = rows(&mut o).into_iter().filter(|r| !before.iter().any(|b| b.0 == r.0)).collect();
        assert!(matches!(&one[..], [(_, text, false)] if text.contains("to maximum Life")), "{game:?}: {one:?}");
        press(&mut o, life);
        assert_eq!(rows(&mut o).len(), before.len(), "{game:?}: folded");
    }
}

/// A group's arrow opens it and searches nothing new; its links show what is asked.
#[gpui::test]
fn a_warrants_group_opens_without_a_tick(cx: &mut TestAppContext) {
    let text = "Item Class: Mercenary Warrants\nRarity: Normal\nMercenary Warrant\n--------\nMercenary Level: 84\nBuild: Bastion\n--------\nShield Crush\nGreater Pulverise\nGreater Fortify\nBrutality\nFaster Attacks\n--------\nDetermination\n--------\nDash";
    let mut o = open(Game::Poe1, text, empty(), |p, _| p, cx);
    let group = |o: &mut Open, at: usize| o.panel.read_with(o.cx, |p, _| {
        let gs: Vec<_> = p.stats().iter().filter_map(|s| match s { woke_price::FilterOrGroup::Group(g) => Some(g), _ => None }).collect();
        (gs[at].expanded, gs[at].meta.disabled, crate::group::gems(gs[at]))
    });
    let body = |o: &mut Open| o.panel.read_with(o.cx, |p, _| p.body().unwrap());
    let before = body(&mut o);
    let (open, off, links) = group(&mut o, 0);
    assert!(!open && off && !links.1 && links.0.len() == 5 && links.0.iter().all(|l| !l.asked), "{links:?}");
    o.step("fold=Shield Crush");
    assert_eq!((group(&mut o, 0).0, group(&mut o, 0).1), (true, true));
    assert_eq!(body(&mut o), before);
    o.step("fold=Shield Crush");
    assert!(!group(&mut o, 0).0);
    // A tick opens it, and a support's tick rings it.
    o.step("click=Shield Crush");
    o.step("click=Faster Attacks");
    let (open, off, links) = group(&mut o, 0);
    assert!(open && !off);
    assert_eq!(links.0.iter().filter(|l| l.asked).count(), 1);
    assert_ne!(body(&mut o), before, "the support is searched");
    o.step("click=Faster Attacks");
    assert!(group(&mut o, 0).2.0.iter().all(|l| !l.asked));
    // Ctrl + Click on the group's own row leaves it alone on.
    o.step("click=Determination");
    o.step("only=Shield Crush");
    let on = o.panel.read_with(o.cx, |p, _| p.stats().iter().filter(|s| !s.head().disabled).map(|s| s.head().text.clone()).collect::<Vec<_>>());
    assert_eq!(on, ["Shield Crush"]);
    assert_eq!((group(&mut o, 1).0, group(&mut o, 1).1), (false, true));
}
