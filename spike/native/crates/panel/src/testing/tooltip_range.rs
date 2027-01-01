//! A line's numbers and the range between them, in both games.
use super::tooltip::{click, drag, draw, place, spot, styled, styled_text};
use super::*;
use crate::numbers::{End2, NumberBox};
use crate::tooltip::LineId;
use gpui::{Modifiers, MouseButton, point, px};
use woke_price::RowId;

const RARES: [(Game, &str, &str); 2] = [(Game::Poe1, "rare-body-armour-tiers", "increased Energy Shield"), (Game::Poe2, "HighDamageRareItem", "Attack Speed")];

fn picked<'a>(game: Game, name: &str, words: &str, cx: &'a mut TestAppContext) -> (Open<'a>, RowId) {
    let mut o = styled(game, name, cx);
    let id = o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head()).find(|f| f.text.contains(words) && f.sources.len() == 1).unwrap().id);
    o.panel.update(o.cx, |p, cx| { if let Some(f) = p.row_mut(id) { f.disabled = false; if let Some(r) = &mut f.roll { (r.min, r.max) = (Some(r.value), None) } } p.changed(cx) });
    draw(&mut o);
    (o, id)
}
fn nums(o: &Open, id: RowId) -> [Option<f64>; 2] { o.panel.read_with(o.cx, |p, _| [End2::Min, End2::Max].map(|e| p.number(NumberBox::Row(id, e)))) }
fn on(o: &Open, id: RowId) -> bool { o.panel.read_with(o.cx, |p, _| p.row(id).is_some_and(|f| !f.disabled)) }

/// The faint number of an empty box is the best roll, and a press asks for it. The line is dragged by either half and
/// past its best roll, a click still picks it, and a right click on a box empties it.
#[gpui::test]
fn boxes_and_drags(cx: &mut TestAppContext) {
    for (game, name, words) in RARES {
        let (mut o, id) = picked(game, name, words, cx);
        let line = LineId::Row(id);
        let roll = o.panel.update(o.cx, |p, _| { let r = p.reach_of(line).unwrap(); p.roll_of(line, &r) });
        let value = nums(&o, id)[0];
        // On a scale that is the top of its own tier.
        let best = roll.says(woke_price::look::slider::End::Max, value);
        let max = place(&mut o, &format!("{line:?} Max")).center();
        click(&mut o, max, MouseButton::Left);
        assert_eq!(nums(&o, id), [value, Some(best)], "{game:?}: the best roll");
        let max = place(&mut o, &format!("{line:?} Max")).center();
        click(&mut o, max, MouseButton::Right);
        assert_eq!(nums(&o, id), [value, None], "{game:?}: emptied");
        assert!(on(&o, id) && o.panel.read_with(o.cx, |p, _| p.menu.is_none()), "{game:?}");
        // By the words: each half has its own end, and the mouse there says which.
        let b = place(&mut o, &format!("tip-row-{}", id.0));
        let (left, right) = (point(b.left() + b.size.width * 0.3, b.top() + px(9.)), point(b.left() + b.size.width * 0.7, b.top() + px(9.)));
        for (at, end) in [(left, woke_price::look::slider::End::Min), (right, woke_price::look::slider::End::Max)] {
            o.cx.simulate_mouse_move(at, None, Modifiers::default());
            draw(&mut o);
            assert_eq!(o.panel.read_with(o.cx, |p, _| p.tooltip.half), Some(end), "{game:?}");
        }
        drag(&mut o, right, right - point(px(150.), px(0.)), MouseButton::Left);
        assert!(nums(&o, id)[1].is_some_and(|v| v < roll.hi), "{game:?}: {:?}", nums(&o, id));
        drag(&mut o, left, point(b.right() + px(120.), left.y), MouseButton::Left);
        assert!(nums(&o, id)[0].is_some_and(|v| v > best), "{game:?}: past the best, {:?}", nums(&o, id));
        // Out past the edge, from a number or from nothing and in one go: it stops there and still asks for it.
        for first in [Some(roll.hi), None] {
            o.panel.update(o.cx, |p, cx| { p.set_number(NumberBox::Row(id, End2::Max), None, cx); p.set_number(NumberBox::Row(id, End2::Min), Some(roll.lo), cx); p.set_number(NumberBox::Row(id, End2::Max), first, cx) });
            draw(&mut o);
            o.cx.simulate_mouse_move(right, None, Modifiers::default());
            o.cx.simulate_mouse_down(right, MouseButton::Left, Modifiers::default());
            for by in [-60., 40., 200.] { o.cx.simulate_mouse_move(right + point(px(by), px(0.)), Some(MouseButton::Left), Modifiers::default()); draw(&mut o) }
            o.cx.simulate_mouse_up(right + point(px(200.), px(0.)), MouseButton::Left, Modifiers::default());
            draw(&mut o);
            assert_eq!(nums(&o, id)[1], Some(roll.hi), "{game:?} {first:?}: past the edge");
        }
        drag(&mut o, left, left - point(px(700.), px(0.)), MouseButton::Left);
        assert!(nums(&o, id)[0].is_some(), "{game:?}: the least too");
        o.panel.update(o.cx, |p, cx| p.set_number(NumberBox::Row(id, End2::Min), Some(roll.hi + 10.), cx));
        // The empty most went along, and a press asks for just that.
        o.panel.update(o.cx, |p, cx| p.set_number(NumberBox::Row(id, End2::Max), None, cx));
        draw(&mut o);
        let least = nums(&o, id)[0];
        let max = place(&mut o, &format!("{line:?} Max")).center();
        click(&mut o, max, MouseButton::Left);
        assert!(nums(&o, id)[0] == least && nums(&o, id)[1] >= least, "{game:?}: {:?}", nums(&o, id));
        click(&mut o, left, MouseButton::Left);
        assert!(!on(&o, id), "{game:?}: a click still lets it go");
        // Off, the numbers that are handles go, with the mouse on the line and without. A click brings them back.
        let mut shown = |o: &mut Open| [End2::Min, End2::Max].map(|e| spot(o, &format!("{line:?} {e:?}")).is_some());
        assert_eq!(shown(&mut o), [false; 2], "{game:?}: under the mouse");
        o.cx.simulate_mouse_move(point(px(2.), px(2.)), None, Modifiers::default());
        draw(&mut o);
        assert_eq!(shown(&mut o), [false; 2], "{game:?}");
        click(&mut o, left, MouseButton::Left);
        assert_eq!(shown(&mut o), [true; 2], "{game:?}: picked again");
    }
}

/// The x of a line stands clear of its numbers and their handles, whether it has a bar or none, so a press on a number
/// never takes the mod away.
#[gpui::test]
fn the_x_is_clear_of_the_numbers(cx: &mut TestAppContext) {
    for (game, name, words) in RARES {
        let (mut o, _) = picked(game, name, words, cx);
        let ids: Vec<RowId> = o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head().id).collect());
        let (mut seen, mut plain) = (0, 0);
        for id in ids {
            o.panel.update(o.cx, |p, cx| { if let Some(f) = p.row_mut(id) { f.disabled = false } p.changed(cx) });
            draw(&mut o);
            let line = LineId::Row(id);
            let Some(x) = spot(&mut o, &format!("tip-remove-{}", id.0)) else { continue };
            let parts = ["Min", "Max", "range Min", "range Max"].map(|e| spot(&mut o, &format!("{line:?} {e}")));
            if parts[0].is_some() && parts[2].is_none() { plain += 1 }
            for b in parts[..2].iter().flatten() {
                seen += 1;
                let gap = (x.left() - b.right()).max(b.left() - x.right()).max(x.top() - b.bottom()).max(b.top() - x.bottom());
                assert!(gap >= px(4.), "{game:?} {id:?}: {gap:?} between {x:?} and {b:?}");
            }
            // A handle can be dragged up to the x: a press where they meet is the handle's.
            for b in parts[2..].iter().flatten().filter(|b| b.intersects(&x)) {
                click(&mut o, b.intersect(&x).center(), MouseButton::Left);
                assert!(spot(&mut o, &format!("tip-row-{}", id.0)).is_some(), "{game:?} {id:?}: taken away");
            }
        }
        assert!(seen > 3 && (game == Game::Poe1 || plain > 0), "{game:?}: {seen} {plain}");
    }
}

/// With Alt the picked line under the mouse shows every tier in the room it has, its words staying, and one that is off
/// shows none. A press asks for that tier or better: the empty most says where it ends, and one that was asked for goes along.
#[gpui::test]
fn a_press_on_a_tier_asks_for_it(cx: &mut TestAppContext) {
    for (game, name, words, last) in [(Game::Poe1, "rare-body-armour-tiers", "increased Energy Shield", "T1"), (Game::Poe2, "FracturedFireResBody", "to Fire Resistance", "Vaal"), (Game::Poe2, "RareRingResLife", "maximum Mana", "Q60")] {
        let (mut o, id) = picked(game, name, words, cx);
        let (line, row) = (LineId::Row(id), format!("tip-row-{}", id.0));
        let all = o.panel.update(o.cx, |p, _| { let r = p.reach_of(line).unwrap(); p.tiers_of(line, &r) }).unwrap();
        assert_eq!(all.segs.last().map(|s| &*s.label), Some(last), "{game:?}");
        let want = all.segs.iter().filter(|s| s.label.starts_with('T')).count();
        let tiers = |o: &mut Open| all.segs.iter().filter(|s| spot(o, &format!("{line:?} tier {}", s.label)).is_some()).count();
        let best = all.segs.iter().find(|s| s.label == "T1").unwrap().clone();
        let was = place(&mut o, &row);
        let over = point(was.center().x, was.top() + px(6.));
        o.cx.simulate_mouse_move(point(px(2.), px(2.)), None, Modifiers::default());
        o.step("alt");
        draw(&mut o);
        assert_eq!(tiers(&mut o), 0, "{game:?}: only with the mouse on it");
        o.cx.simulate_mouse_move(over, None, Modifiers::default());
        draw(&mut o);
        assert_eq!((tiers(&mut o), place(&mut o, &row).size.height), (want, was.size.height), "{game:?}: all of them, in the same room");
        assert!(spot(&mut o, &format!("words-{}", id.0)).is_some(), "{game:?}: its words stay");
        for max in [None, Some(best.to)] {
            if max.is_some() { o.panel.update(o.cx, |p, cx| p.set_number(NumberBox::Row(id, End2::Max), Some(best.to + 50.), cx)); draw(&mut o) }
            let at = place(&mut o, &format!("{line:?} tier T1")).center();
            click(&mut o, at, MouseButton::Left);
            assert_eq!((nums(&o, id), on(&o, id)), ([Some(best.from), max], true), "{game:?}");
            let says = o.panel.update(o.cx, |p, _| { let r = p.reach_of(line).unwrap(); p.roll_of(line, &r).says(woke_price::look::slider::End::Max, Some(best.from)) });
            assert_eq!(says, best.to, "{game:?}: and the empty most says its end");
        }
        click(&mut o, over, MouseButton::Left);
        draw(&mut o);
        assert_eq!((on(&o, id), tiers(&mut o)), (false, 0), "{game:?}: off, it keeps its words");
    }
}

/// A mod you added has the tiers the same mod has on an item, no hybrid's among them, and with Alt each can be pressed.
#[gpui::test]
fn an_added_mod_has_its_tiers(cx: &mut TestAppContext) {
    for (game, name, words) in [(Game::Poe1, "rare-body-armour-tiers", "increased Energy Shield"), (Game::Poe2, "RareSpear", "increased Physical Damage")] {
        let (mut o, id) = picked(game, name, words, cx);
        let ranges = |o: &mut Open, line| o.panel.update(o.cx, |p, _| p.reach_of(line).unwrap().tiers.iter().map(|t| (t.tier, t.min, t.max)).collect::<Vec<_>>());
        let stat = o.panel.read_with(o.cx, |p, _| p.row(id).unwrap().stat_ref.clone());
        // Its own mod again, in a group: outside one it is only ticked.
        o.step("find-group=Count");
        o.step(&format!("find-own={words}"));
        o.step("shut-box");
        o.panel.update(o.cx, |p, cx| { let m = &mut p.preset_mut().filters.added_mods[0]; assert_eq!(m.stat_ref, stat); (m.min, m.max) = (None, None); p.changed(cx) });
        draw(&mut o);
        let line = LineId::Added(0);
        let own = ranges(&mut o, LineId::Row(id));
        assert_eq!(ranges(&mut o, line), own, "{game:?}");
        let r = o.panel.update(o.cx, |p, _| { let r = p.reach_of(line).unwrap(); p.roll_of(line, &r) });
        assert!(r.scale && r.segs.iter().all(|s| !s.mine) && r.ends == [r.lo, r.hi], "{game:?}: all of them, none its own");
        let b = place(&mut o, "tip-added-0");
        o.step("alt");
        o.cx.simulate_mouse_move(point(b.center().x, b.top() + px(6.)), None, Modifiers::default());
        draw(&mut o);
        for (tier, min, _) in [own[1], own[0]] {
            let at = place(&mut o, &format!("{line:?} tier T{tier}")).center();
            click(&mut o, at, MouseButton::Left);
            assert_eq!(o.panel.read_with(o.cx, |p, _| { let m = &p.preset().filters.added_mods[0]; (m.min, m.max, m.disabled) }), (Some(min), None, false), "{game:?} T{tier}");
        }
    }
}

/// Where the bar is always every tier: the boxes stand round what is asked for, clear of each other, and a drag of the
/// empty one goes on from there.
#[gpui::test]
fn on_a_scale_the_boxes_stand_round_a_tier(cx: &mut TestAppContext) {
    for (game, name, words) in [(Game::Poe1, "rare-body-armour-tiers", "increased Energy Shield"), (Game::Poe2, "RareRingResLife", "maximum Mana")] {
        let (mut o, id) = picked(game, name, words, cx);
        let line = LineId::Row(id);
        draw(&mut o);
        let r = o.panel.update(o.cx, |p, _| { let r = p.reach_of(line).unwrap(); p.roll_of(line, &r) });
        assert!(r.scale, "{game:?}");
        for s in &r.segs {
            o.panel.update(o.cx, |p, cx| p.ask_tier(line, s.from, s.to, cx));
            draw(&mut o);
            let track = o.panel.read_with(o.cx, |p, _| p.tooltip.bars.borrow()[&line]);
            let [min, max] = ["Min", "Max"].map(|e| place(&mut o, &format!("{line:?} {e}")));
            let x = |k: f64| track.left() + track.size.width * k as f32;
            assert!((min.right() - x(s.x.0)).abs() < px(2.) && (max.left() - x(s.x.1)).abs() < px(2.), "{game:?} {}: {min:?} {max:?}", s.label);
        }
        // With Alt they stay there. A press on one is for the tier it stands on, as the others are pressed beside it.
        let n = r.segs.len();
        o.panel.update(o.cx, |p, cx| p.ask_tier(line, r.segs[n - 2].from, r.segs[n - 2].to, cx));
        draw(&mut o);
        let both = |o: &mut Open| ["Min", "Max"].map(|e| place(o, &format!("{line:?} {e}")));
        let was = both(&mut o);
        let b = place(&mut o, &format!("tip-row-{}", id.0));
        o.step("alt");
        o.cx.simulate_mouse_move(point(b.center().x, b.top() + px(6.)), None, Modifiers::default());
        draw(&mut o);
        assert_eq!(both(&mut o), was, "{game:?}: Alt moves neither");
        for (end, to) in [(1, n - 1), (0, n - 2), (0, n - 3)] {
            let at = both(&mut o)[end].center();
            click(&mut o, at, MouseButton::Left);
            assert_eq!(nums(&o, id), [Some(r.segs[to].from), None], "{game:?}: {}", r.segs[to].label);
            assert!(o.panel.read_with(o.cx, |p, _| p.tooltip.pop.is_none()), "{game:?}: and no box opens");
        }
        // Dragged it is still a handle.
        let at = both(&mut o)[0].center();
        drag(&mut o, at, at - point(px(60.), px(0.)), MouseButton::Left);
        assert!(nums(&o, id)[0].is_some_and(|v| v < r.segs[n - 3].from), "{game:?}: {:?}", nums(&o, id));
        o.panel.update(o.cx, |p, cx| { p.tooltip.alt = None; cx.notify() });
        o.cx.simulate_mouse_move(point(px(2.), px(2.)), None, Modifiers::default());
        draw(&mut o);
        // The most, taken from the end of the second tier: a little to the left is still in that.
        let s = r.segs[1].clone();
        o.panel.update(o.cx, |p, cx| p.ask_tier(line, s.from, s.to, cx));
        draw(&mut o);
        let at = place(&mut o, &format!("{line:?} Max")).center();
        drag(&mut o, at, at - point(px(9.), px(0.)), MouseButton::Left);
        assert!(nums(&o, id)[1].is_some_and(|v| v >= s.from && v < s.to), "{game:?}: {:?} in {s:?}", nums(&o, id));
    }
}

/// A press on a tier isn't abrupt: both numbers run to it, the faint one of an empty box too, and then stand.
#[gpui::test]
fn the_numbers_run_to_a_tier(cx: &mut TestAppContext) {
    let (mut o, id) = picked(Game::Poe2, "RareRingResLife", "maximum Mana", cx);
    let line = LineId::Row(id);
    let runs = |o: &Open| o.panel.read_with(o.cx, |p, cx| [End2::Min, End2::Max].map(|e| p.tooltip.motion.runs_from(NumberBox::Row(id, e), cx)));
    let was = nums(&o, id);
    let r = o.panel.update(o.cx, |p, _| { let r = p.reach_of(line).unwrap(); p.tiers_of(line, &r) }).unwrap();
    let to = r.segs.iter().find(|s| s.label == "T3").unwrap().clone();
    o.panel.update(o.cx, |p, cx| p.ask_tier(line, to.from, to.to, cx));
    draw(&mut o);
    o.cx.executor().advance_clock(std::time::Duration::from_millis(120));
    let [min, max] = runs(&o).map(|v| v.expect("runs"));
    // The least from what it was, the empty most from what its box said.
    assert!(min.0 == was[0].unwrap() && max.0 >= r.segs.iter().find(|s| s.mine).unwrap().to && (0.5..0.9).contains(&min.1), "{min:?} {max:?}");
    o.cx.executor().advance_clock(std::time::Duration::from_millis(400));
    draw(&mut o);
    assert_eq!((runs(&o), nums(&o, id)), ([None, None], [Some(to.from), None]));
}

/// The wheel over a number that is a handle: the box slides off from under the mouse, and the wheel stays with it until the
/// mouse has moved away.
#[gpui::test]
fn the_wheel_stays_with_a_box_that_moves(cx: &mut TestAppContext) { wheel_stays(Game::Poe1, "rare-body-armour-tiers", "increased Energy Shield", cx) }
/// On its own: a wheel that just turned something else is still that one's.
#[gpui::test]
fn the_wheel_stays_with_a_box_that_moves_in_poe_2(cx: &mut TestAppContext) { wheel_stays(Game::Poe2, "RareRingResLife", "maximum Mana", cx) }
fn wheel_stays(game: Game, name: &str, words: &str, cx: &mut TestAppContext) {
        let (mut o, id) = picked(game, name, words, cx);
        let line = LineId::Row(id);
        // From its lowest roll, so there is room to slide.
        let was = o.panel.update(o.cx, |p, _| { let r = p.reach_of(line).unwrap(); p.roll_of(line, &r) }).lo;
        o.panel.update(o.cx, |p, cx| p.set_number(NumberBox::Row(id, End2::Min), Some(was), cx));
        draw(&mut o);
        let at = place(&mut o, &format!("{line:?} Min")).center();
        let turn = |o: &mut Open, at: gpui::Point<gpui::Pixels>| { o.cx.simulate_event(gpui::ScrollWheelEvent { position: at, delta: gpui::ScrollDelta::Lines(point(0., 1.)), ..Default::default() }); draw(o) };
        o.cx.simulate_mouse_move(at, None, Modifiers::default());
        for _ in 0..12 { turn(&mut o, at) }
        assert_eq!(nums(&o, id)[0], Some(was + 12.), "{game:?}");
        assert!(!place(&mut o, &format!("{line:?} Min")).contains(&at), "{game:?}: it slid away");
        // A hand on the wheel shakes a little.
        let near = at + point(px(4.), px(2.));
        o.cx.simulate_mouse_move(near, None, Modifiers::default());
        turn(&mut o, near);
        assert_eq!(nums(&o, id)[0], Some(was + 13.), "{game:?}");
        let off = at + point(px(14.), px(0.));
        o.cx.simulate_mouse_move(off, None, Modifiers::default());
        draw(&mut o);
        assert!(o.panel.read_with(o.cx, |p, _| p.tooltip.wheel_on.is_none()), "{game:?}: moved off");
}

/// With Alt the tier's card tells the mod's tags, and one of them opens Craft on it.
#[gpui::test]
fn a_tag_opens_craft(cx: &mut TestAppContext) {
    // The crossbow's copy says no tiers.
    for (game, name, words) in [RARES[0], (Game::Poe2, "FracturedFireResBody", "increased Energy Shield")] {
        let (mut o, id) = picked(game, name, words, cx);
        o.panel.update(o.cx, |p, cx| { p.frame.craft = Some("Craft".into()); cx.notify() });
        o.step("alt");
        draw(&mut o);
        let tag = o.panel.read_with(o.cx, |p, _| p.row(id).unwrap().sources[0].modifier.info.tags[0].clone());
        let heard = std::rc::Rc::new(std::cell::RefCell::new(None));
        let (panel, to) = (o.panel.clone(), heard.clone());
        let _heard = o.cx.update(|_, cx| cx.subscribe(&panel, move |_, e: &crate::PanelEvent, _| if let crate::PanelEvent::Craft { tag, .. } = e { *to.borrow_mut() = tag.clone() }));
        let tier = place(&mut o, &format!("tip-tier-{}", id.0)).center();
        o.cx.simulate_mouse_move(tier, None, Modifiers::default());
        draw(&mut o);
        let chip = place(&mut o, &format!("tag-{tag}")).center();
        // On the way there the mouse is on the card.
        let card = place(&mut o, "tier-card").center();
        o.cx.simulate_mouse_move(card, None, Modifiers::default());
        draw(&mut o);
        click(&mut o, chip, MouseButton::Left);
        assert_eq!(heard.borrow().as_deref(), Some(&*tag), "{game:?}");
    }
}

/// "30% reduced" is -30 in Add a mod: where less is better its best tier asks for no more than that.
#[gpui::test]
fn an_added_reduced_mod_asks_for_less(cx: &mut TestAppContext) {
    let jewel = "Item Class: Jewels\nRarity: Rare\nDoom Hold\nCrimson Jewel\n--------\nItem Level: 84\n--------\n{ Suffix Modifier \"of Testing\" (Tier: 1) }\n32(30-35)% reduced Poison Duration on you\n";
    let boots = "Item Class: Boots\nRarity: Rare\nDoom Hold\nRawhide Boots\n--------\nItem Level: 84\n--------\n{ Suffix Modifier \"of Testing\" (Tier: 1) }\n58(56-60)% reduced Poison Duration on you\n";
    for (game, text, v) in [(Game::Poe1, jewel, 32.), (Game::Poe2, boots, 58.)] {
        let mut o = styled_text(game, text, cx);
        o.step("find-group=Count");
        o.step("find-own=Poison Duration");
        o.step("shut-box");
        draw(&mut o);
        o.panel.update(o.cx, |p, _| {
            let m = p.preset().filters.added_mods[0].clone();
            assert!(m.min.is_none() && m.max.is_some_and(|m| m < 0. && m >= -v), "{game:?} {m:?}");
            let r = p.reach_of(LineId::Added(0)).unwrap();
            assert!(r.is_low() && r.own.1 < 0. && r.hi < 0., "{game:?} {r:?}");
            if let Some(best) = r.tiers.first() { assert_eq!(r.tier_of([None, Some(best.max)]), Some(best.tier), "{game:?}") }
            // The item's own number beside the listings', which have it below zero.
            assert_eq!(p.columns().iter().find(|c| c.key.starts_with("added")).and_then(|c| c.yours), Some(-v), "{game:?}");
        });
        // From the list, Enter leaves the most it may be ready to type.
        let without = text.lines().map(|l| if l.contains(" reduced ") { "+20(15-25) to maximum Life" } else { l }).collect::<Vec<_>>().join("\n");
        let mut o = styled_text(game, &without, cx);
        o.step("find=Poison Duration on you");
        o.panel.update_in(o.cx, |p, w, cx| { p.tooltip.finder.as_mut().unwrap().sel = Some(0); p.enter_mod(w, cx) });
        let field = o.panel.read_with(o.cx, |p, _| p.boxes[&crate::numbers::NumberBox::Add(crate::numbers::AddBox::Max(0))].0.clone());
        assert!(o.cx.update(|w, cx| gpui::Focusable::focus_handle(&field, cx).is_focused(w)), "{game:?}");
    }
}
