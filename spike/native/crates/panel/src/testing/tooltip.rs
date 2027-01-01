//! The price check drawn as the item's own tooltip, with a real mouse on it. Every test is of both games.
use super::*;
use crate::numbers::{End2, NumberBox};
use crate::tooltip::{LineId, Pop};
use gpui::{Bounds, Modifiers, MouseButton, Pixels, Point, point, px, size};
use woke_price::RowId;
use woke_price::look::kind::Kind;
use woke_price::look::tooltip::{Part, Words};

const NONE: Modifiers = Modifiers { control: false, alt: false, shift: false, platform: false, function: false };

pub(crate) fn draw(o: &mut Open) { for _ in 0..3 { o.cx.run_until_parked(); o.cx.update(|w, cx| { w.refresh(); w.draw(cx).clear(cx) }) } }
/// An item in the new look, its mods' tiers known.
pub(crate) fn styled<'a>(game: Game, name: &str, cx: &'a mut TestAppContext) -> Open<'a> { styled_text(game, &item(game, name), cx) }
pub(crate) fn styled_text<'a>(game: Game, text: &str, cx: &'a mut TestAppContext) -> Open<'a> {
    let mut o = open(game, text, empty(), move |p, _| { let _ = p.kit.tiers.set(woke_price::actions::Tiers::load(&public().join("data"), game).unwrap()); p }, cx);
    o.cx.simulate_resize(size(px(700.), px(1800.)));
    o.step("tooltip");
    draw(&mut o);
    o
}
pub(crate) fn spot(o: &mut Open, name: &str) -> Option<Bounds<Pixels>> { o.cx.debug_bounds(name.to_owned().leak()) }
pub(crate) fn place(o: &mut Open, name: &str) -> Bounds<Pixels> { spot(o, name).unwrap_or_else(|| panic!("{name} isn't drawn")) }
fn row(o: &Open, words: &str) -> RowId { o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head()).find(|f| f.text.contains(words)).unwrap_or_else(|| panic!("no row {words}")).id) }
fn line(o: &mut Open, id: RowId) -> Bounds<Pixels> { place(o, &format!("tip-row-{}", id.0)) }
fn min(o: &Open, id: RowId) -> Option<f64> { o.panel.read_with(o.cx, |p, _| p.number(NumberBox::Row(id, End2::Min))) }
fn max(o: &Open, id: RowId) -> Option<f64> { o.panel.read_with(o.cx, |p, _| p.number(NumberBox::Row(id, End2::Max))) }
fn pop(o: &Open) -> Option<Pop> { o.panel.read_with(o.cx, |p, _| p.tooltip.pop) }
/// What is searched, and how.
fn asked(o: &Open) -> Vec<(u32, bool, bool, Option<f64>, Option<f64>)> {
    o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head()).map(|f| (f.id.0, f.disabled, f.not, f.roll.as_ref().and_then(|r| r.min), f.roll.as_ref().and_then(|r| r.max))).collect())
}
pub(crate) fn click(o: &mut Open, at: Point<Pixels>, button: MouseButton) {
    o.cx.simulate_mouse_move(at, None, NONE);
    draw(o);
    o.cx.simulate_mouse_down(at, button, NONE);
    draw(o);
    o.cx.simulate_mouse_up(at, button, NONE);
    draw(o);
}
pub(crate) fn drag(o: &mut Open, from: Point<Pixels>, to: Point<Pixels>, button: MouseButton) {
    o.cx.simulate_mouse_move(from, None, NONE);
    o.cx.simulate_mouse_down(from, button, NONE);
    for k in [0.5, 1.] { o.cx.simulate_mouse_move(point(from.x + (to.x - from.x) * k, from.y + (to.y - from.y) * k), Some(button), NONE); draw(o) }
    o.cx.simulate_mouse_up(to, button, NONE);
    draw(o);
}
/// A picked line's own words, away from its numbers.
fn words(b: Bounds<Pixels>) -> Point<Pixels> { point(b.left() + px(150.), b.top() + px(9.)) }

const RARES: [(Game, &str, &str, &str); 2] = [(Game::Poe1, "rare-body-armour-tiers", "maximum Life", "increased Energy Shield"), (Game::Poe2, "HighDamageRareItem", "Attack Speed", "Accuracy")];

/// The handles of a number's box follow the mouse all the way, and the wheel over one steps it.
#[gpui::test]
fn the_slider_drags_and_scrolls(cx: &mut TestAppContext) {
    for (game, name, words, _) in RARES {
        let mut o = styled(game, name, cx);
        let id = row(&o, words);
        o.panel.update(o.cx, |p, cx| { if let Some(f) = p.row_mut(id) { f.disabled = false } p.changed(cx) });
        draw(&mut o);
        let m = o.panel.read_with(o.cx, |p, _| p.tooltip.spots.borrow()[&Pop::Number(LineId::Row(id))]);
        click(&mut o, m.center(), MouseButton::Left);
        let track = place(&mut o, "tip-track");
        let r = o.panel.update(o.cx, |p, _| p.reach_of(LineId::Row(id)).unwrap());
        let tiles: Vec<_> = { let mut t = r.tiers.clone(); t.sort_by(|a, b| a.min.total_cmp(&b.min)); t }.iter().map(|t| place(&mut o, &format!("tip-tier-pick-{}", t.tier))).collect();
        assert!(tiles.windows(2).all(|t| t[1].left() > t[0].left() || t[1].top() > t[0].top()), "{game:?}: the tiers go the slider's way, the most on the right");
        let at = |v: f64| point(track.left() + track.size.width * r.at(v) as f32, track.center().y);
        let from = at(min(&o, id).unwrap());
        let to = point(track.left() + track.size.width * 0.6, from.y + px(3.));
        drag(&mut o, from, to, MouseButton::Left);
        assert_eq!(min(&o, id), r.value(0.6, woke_price::look::slider::End::Min), "{game:?}");
        assert!(pop(&o).is_some() && o.panel.read_with(o.cx, |p, _| p.drag.is_none()), "{game:?}: let go, still open");
        let field = o.panel.read_with(o.cx, |p, cx| p.boxes[&NumberBox::Row(id, End2::Min)].0.read(cx).text().to_string());
        assert_eq!(field.parse::<f64>().ok(), min(&o, id), "{game:?}: the box shows it too");
        let wheel = |o: &mut Open, at: Point<Pixels>, y: f32| {
            o.cx.simulate_mouse_move(at, None, NONE);
            o.cx.simulate_event(gpui::ScrollWheelEvent { position: at, delta: gpui::ScrollDelta::Lines(point(0., y)), ..Default::default() });
            draw(o);
        };
        let was = min(&o, id).unwrap();
        wheel(&mut o, to, 1.);
        assert!((min(&o, id).unwrap() - was - r.step).abs() < 0.001, "{game:?}: {was} and one up");
        let end = point(track.right() - px(2.), track.center().y);
        wheel(&mut o, end, 1.);
        assert_eq!(max(&o, id), None, "{game:?}: no max is as far as it goes");
        wheel(&mut o, end, -1.);
        assert!((max(&o, id).unwrap() - r.hi + r.step).abs() < 0.001, "{game:?}: a max, one under the end");
    }
}

/// A box shuts by its number, Esc or a click anywhere else, and none of them ticks a mod. Another number's opens at once.
#[gpui::test]
fn shutting_a_box_changes_no_line(cx: &mut TestAppContext) {
    cx.update(|cx| cx.bind_keys([gpui::KeyBinding::new("escape", crate::Escape, None)]));
    for (game, name, first, second) in RARES {
        let mut o = styled(game, name, cx);
        o.cx.update(|w, _| w.activate_window());
        let (a, b) = (row(&o, first), row(&o, second));
        for id in [a, b] { o.panel.update(o.cx, |p, cx| { if let Some(f) = p.row_mut(id) { f.disabled = false } p.changed(cx) }) }
        draw(&mut o);
        let number = |o: &mut Open, id: RowId| o.panel.read_with(o.cx, |p, _| p.tooltip.spots.borrow()[&Pop::Number(LineId::Row(id))]).center();
        let (na, nb) = (number(&mut o, a), number(&mut o, b));
        let before = asked(&o);
        let empty = point(place(&mut o, "item").left() + px(200.), place(&mut o, "plate").top() + px(8.));
        let other = words(line(&mut o, b));
        for (how, at) in [("its number", na), ("another line", other), ("the plate", empty)] {
            click(&mut o, na, MouseButton::Left);
            assert_eq!(pop(&o), Some(Pop::Number(LineId::Row(a))), "{game:?} opens before {how}");
            click(&mut o, at, MouseButton::Left);
            assert_eq!(pop(&o), None, "{game:?} by {how}");
            assert_eq!(asked(&o), before, "{game:?} by {how}");
        }
        click(&mut o, na, MouseButton::Left);
        o.cx.simulate_keystrokes("escape");
        draw(&mut o);
        assert_eq!((pop(&o), asked(&o) == before), (None, true), "{game:?} by Esc");
        click(&mut o, na, MouseButton::Left);
        click(&mut o, nb, MouseButton::Left);
        assert_eq!((pop(&o), asked(&o) == before), (Some(Pop::Number(LineId::Row(b))), true), "{game:?} takes over");
        // Over the game: the box goes, the check stays.
        o.panel.update_in(o.cx, |p, w, cx| p.open_pop(Pop::Number(LineId::Row(a)), w, cx));
        draw(&mut o);
        o.shuts_beside("a number's box", |p| p.tooltip.pop.is_some());
    }
}

/// Middle-click leaves a mod out, and a click only takes that back. The x takes a line off, and "1 removed" puts it back.
#[gpui::test]
fn excluded_and_removed(cx: &mut TestAppContext) {
    for (game, name, _, words_of) in RARES {
        let mut o = styled(game, name, cx);
        let id = row(&o, words_of);
        let state = |o: &Open| o.panel.read_with(o.cx, |p, _| { let f = p.row(id).unwrap(); (f.not, f.disabled) });
        let at = words(line(&mut o, id));
        click(&mut o, at, MouseButton::Middle);
        assert_eq!(state(&o), (true, false), "{game:?}");
        click(&mut o, at, MouseButton::Left);
        assert_eq!(state(&o), (false, true), "{game:?}");
        click(&mut o, at, MouseButton::Left);
        assert_eq!(state(&o), (false, false), "{game:?}");
        let x = place(&mut o, &format!("tip-remove-{}", id.0)).center();
        click(&mut o, x, MouseButton::Left);
        assert_eq!((state(&o), spot(&mut o, &format!("tip-row-{}", id.0))), ((false, true), None), "{game:?}");
        let back = place(&mut o, "removed").center();
        click(&mut o, back, MouseButton::Left);
        line(&mut o, id);
    }
}

/// Rarity by its word, its arrow and the wheel, class and base by their words, and Corrupted goes only, not, either.
#[gpui::test]
fn the_words_of_the_plate(cx: &mut TestAppContext) {
    use crate::magic_menu::Scope;
    use woke_price::{CorruptedSearch::*, actions::rarity::Step};
    for (game, name) in [(Game::Poe1, "rare-body-armour-tiers"), (Game::Poe2, "HighDamageRareItem")] {
        let mut o = styled(game, name, cx);
        let press = |o: &mut Open, name: &str| { let at = place(o, name).center(); click(o, at, MouseButton::Left) };
        let rarity = |o: &Open| o.panel.read_with(o.cx, |p, _| (p.preset().filters.rarity.as_ref().map(Step::of).unwrap(), p.rarity_said()));
        assert_eq!(rarity(&o), (Step::Any, Step::Rare), "{game:?}: a rare asks for any");
        for on in [Step::Rare, Step::Any] { press(&mut o, "rarity"); assert_eq!(rarity(&o), (on, Step::Rare), "{game:?}: one press each way") }
        press(&mut o, "rarity-arrow");
        assert_eq!(rarity(&o).0, Step::Any, "{game:?}: the arrow only opens the list");
        press(&mut o, "Magic");
        for on in [Step::Magic, Step::Any, Step::Magic] { assert_eq!(rarity(&o), (on, Step::Magic), "{game:?}: it keeps the one picked"); press(&mut o, "rarity") }
        // Off now: the wheel puts it on first, and stops at both ends.
        for (up, to) in [(1., Step::Magic), (1., Step::Rare), (1., Step::Rare), (-1., Step::Magic), (-1., Step::Normal), (-1., Step::Normal)] {
            let at = place(&mut o, "rarity").center();
            o.cx.simulate_event(gpui::ScrollWheelEvent { position: at, delta: gpui::ScrollDelta::Lines(gpui::point(0., up)), ..Default::default() });
            draw(&mut o);
            assert_eq!(rarity(&o).0, to, "{game:?}");
        }
        press(&mut o, "base");
        assert!(o.panel.read_with(o.cx, |p, _| p.scope() == Scope::Own), "{game:?}");
        press(&mut o, "class");
        assert!(o.panel.read_with(o.cx, |p, _| p.scope() == Scope::Any), "{game:?}");
        let now = |o: &Open| o.panel.read_with(o.cx, |p, _| p.preset().filters.corrupted.unwrap().search);
        assert_eq!(now(&o), NotCorrupted, "{game:?}");
        for next in [Any, Corrupted, NotCorrupted] { press(&mut o, "corrupted"); assert_eq!(now(&o), next, "{game:?}") }
    }
}

/// Off by default, and what the tooltip can't draw keeps the usual layout with it on.
#[gpui::test]
fn only_when_it_is_on_and_fits(cx: &mut TestAppContext) {
    for (game, own, others) in [(Game::Poe1, "rare-ring", &["currency-divine", "scarab-ambush-containment-329"][..]), (Game::Poe2, "RareRingResLife", &["Logbook", "UncutSkillGem"][..])] {
        let mut o = open(game, &item(game, own), empty(), |p, _| p, cx);
        draw(&mut o);
        assert!(spot(&mut o, "tip-bar").is_none() && o.panel.read_with(o.cx, |p, _| !p.as_tooltip()), "{game:?}");
        for name in others {
            let mut o = styled(game, name, cx);
            assert!(spot(&mut o, "tip-bar").is_none(), "{name}");
        }
    }
}

/// "Add a mod": a click adds and takes it back, a middle click leaves it out, and a group has the item's own lines.
#[gpui::test]
fn added_mods_and_groups(cx: &mut TestAppContext) {
    use woke_price::AddedGroupType::{Count, Weight};
    for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareRingResLife")] {
        let mut o = styled(game, name, cx);
        o.step("find=Speed");
        draw(&mut o);
        let added = |o: &Open| o.panel.read_with(o.cx, |p, _| p.preset().filters.added_mods.iter().map(|m| (m.stat_ref.clone(), m.disabled, m.before_not.is_some())).collect::<Vec<_>>());
        let press = |o: &mut Open, name: &str, b: MouseButton| { let at = place(o, name).center(); click(o, at, b) };
        press(&mut o, "tip-mod-3", MouseButton::Left);
        assert_eq!(added(&o).len(), 1, "{game:?}");
        assert!(added(&o)[0].0.contains("Speed"), "{game:?}");
        line_of(&mut o, "tip-added-0");
        press(&mut o, "tip-mod-3", MouseButton::Left);
        assert_eq!(added(&o).len(), 0, "{game:?}");
        press(&mut o, "tip-mod-3", MouseButton::Middle);
        assert!(added(&o)[0].2, "{game:?}");
        o.step("shut-box");
        draw(&mut o);
        // Left out it is a red line; its chip has it back, a click has it off, the x takes it away.
        press(&mut o, "added-not-0", MouseButton::Left);
        assert_eq!((added(&o)[0].1, added(&o)[0].2), (false, false), "{game:?}");
        let at = words(line_of(&mut o, "tip-added-0"));
        click(&mut o, at, MouseButton::Left);
        assert!(added(&o)[0].1, "{game:?}");
        press(&mut o, "tip-remove-added-0", MouseButton::Left);
        assert_eq!(added(&o).len(), 0, "{game:?}");

        // A Count of the item's own lines asks for all but one of them, and they are asked for only there.
        o.step("find-group=Count");
        o.step("find-own=Life");
        o.step(if game == Game::Poe1 { "find-own=Physical" } else { "find-own=Mana" });
        o.step("shut-box");
        draw(&mut o);
        let group = o.panel.read_with(o.cx, |p, _| p.preset().filters.added_groups.last().unwrap().clone());
        assert_eq!((group.kind, group.min, added(&o).len()), (Count, Some(1.), 2), "{game:?}");
        let life = row(&o, "maximum Life");
        assert!(o.panel.read_with(o.cx, |p, _| p.row(life).unwrap().disabled), "{game:?}");
        press(&mut o, &format!("tip-type-{}", group.id), MouseButton::Left);
        press(&mut o, "type-Weighted sum", MouseButton::Left);
        assert_eq!(o.panel.read_with(o.cx, |p, _| p.preset().filters.added_groups.last().unwrap().kind), Weight, "{game:?}");
        line_of(&mut o, "weight-0");
        press(&mut o, &format!("tip-remove-group-{}", group.id), MouseButton::Left);
        assert_eq!((added(&o).len(), pop(&o)), (0, None), "{game:?}");
    }
}
fn line_of(o: &mut Open, name: &str) -> Bounds<Pixels> { place(o, name) }

/// What corrupting it can add is a list of its own, a unique's first one, and one of it asks for a corrupted item too.
#[gpui::test]
fn corruption_has_its_own_list(cx: &mut TestAppContext) {
    for (game, name, unique) in [(Game::Poe1, "rare-ring", "unique-belt-catalysed"), (Game::Poe2, "RareRingResLife", "UniqueItem")] {
        let mut o = styled(game, name, cx);
        o.step("find-cat=Corruption");
        draw(&mut o);
        let heads = |o: &Open| o.panel.read_with(o.cx, |p, _| p.finder_words());
        assert_eq!(heads(&o).len(), 1, "{game:?}");
        assert!(heads(&o)[0].1.len() > 5, "{game:?}");
        let at = place(&mut o, "tip-mod-0").center();
        click(&mut o, at, MouseButton::Left);
        assert_eq!(o.panel.read_with(o.cx, |p, _| p.preset().filters.corrupted.unwrap().search), woke_price::CorruptedSearch::Any, "{game:?}");
        let mut o = styled(game, unique, cx);
        let at = place(&mut o, "tip-add-button").center();
        click(&mut o, at, MouseButton::Left);
        let vaal = if game == Game::Poe1 { "Corrupted implicits" } else { "Corruption enchantments" };
        let only = heads(&o);
        assert!(only.len() == 1 && only[0].0.starts_with(vaal), "{game:?}: {only:?}");
        // A second click on what is picked shows all again: a category, and a kind.
        let mut press = |o: &mut Open, name: &str| { let at = place(o, name).center(); click(o, at, MouseButton::Left); heads(o) };
        let all = press(&mut o, "cat-Corruption");
        assert!(all.len() > 1 && all[0] == only[0], "{game:?}: {all:?}");
        assert_eq!(all.iter().any(|s| s.0 == "Runes and soul cores"), game == Game::Poe2, "{game:?}");
        assert!(press(&mut o, "cat-Resistances") != all, "{game:?}");
        assert!(press(&mut o, "cat-Resistances") == all, "{game:?}");
        assert!(press(&mut o, "tip-kind-1") != all, "{game:?}");
        assert!(press(&mut o, "tip-kind-1") == all, "{game:?}");
    }
}

const MAPS: [(Game, &str, &str, &str); 2] = [(Game::Poe1, "map-rare-t16-deadly", "Hexproof", "two Unique Bosses"), (Game::Poe2, "RareWaystoneT15Corrupted", "Stun Buildup", "Flask Charges")];
fn state(o: &Open, id: RowId) -> woke_price::maps::State { o.panel.read_with(o.cx, |p, _| woke_price::maps::strip::state_of(p.row(id).unwrap())) }
pub(crate) fn sent(o: &Open) -> serde_json::Value { o.panel.read_with(o.cx, |p, _| woke_price::trade::request::search_request(&p.data, &p.preset().filters, p.stats()).unwrap()) }

/// A click wants a map's mod, a middle click leaves it out, its chip goes from one to the other, and the x takes the line away.
#[gpui::test]
fn a_maps_mods_are_wanted_or_not(cx: &mut TestAppContext) {
    use woke_price::maps::State::{Any, Has, Not};
    for (game, name, words_of, _) in MAPS {
        let mut o = styled(game, name, cx);
        let id = row(&o, words_of);
        let line_of = |o: &mut Open| words(line(o, id));
        let chip = format!("tip-map-{}", id.0);
        assert!(spot(&mut o, &chip).is_none(), "{game:?}: not rated, not picked");
        for (button, to) in [(MouseButton::Left, Has), (MouseButton::Left, Any), (MouseButton::Middle, Not), (MouseButton::Middle, Any), (MouseButton::Left, Has)] {
            let at = line_of(&mut o);
            click(&mut o, at, button);
            assert_eq!(state(&o, id), to, "{game:?} by {button:?}");
        }
        for to in [Not, Has] {
            let at = place(&mut o, &chip).center();
            click(&mut o, at, MouseButton::Left);
            assert_eq!(state(&o, id), to, "{game:?} by its chip");
        }
        // A right click rates it, and the rating shows with nothing else changed.
        let at = line_of(&mut o);
        click(&mut o, at, MouseButton::Right);
        assert!(matches!(o.panel.read_with(o.cx, |p, _| p.maps.menu.is_some()), true), "{game:?}");
        o.panel.update(o.cx, |p, cx| { p.maps.menu = None; cx.notify() });
        draw(&mut o);
        let at = place(&mut o, &format!("tip-remove-{}", id.0)).center();
        click(&mut o, at, MouseButton::Left);
        assert_eq!(state(&o, id), Any, "{game:?}");
        assert!(spot(&mut o, &format!("tip-row-{}", id.0)).is_none(), "{game:?}");
    }
}

/// The tier is one number: only this one, or this and higher, which in PoE 2 are several bases.
#[gpui::test]
fn a_tier_is_only_this_one_or_higher(cx: &mut TestAppContext) {
    for (game, name, ..) in MAPS {
        let mut o = styled(game, name, cx);
        let (own, top) = if game == Game::Poe1 { (16., 17.) } else { (15., 16.) };
        let asked = |o: &Open| { let q = sent(o); let t = &q["query"]["filters"]["map_filters"]["filters"]["map_tier"]; (q["query"]["type"].as_str().map(str::to_owned), t["min"].as_f64(), t["max"].as_f64()) };
        let base = asked(&o).0;
        assert_eq!((asked(&o).1, asked(&o).2), (Some(own), Some(own)), "{game:?}");
        let at = place(&mut o, "tier-sign").center();
        click(&mut o, at, MouseButton::Left);
        assert_eq!(asked(&o).1, Some(own), "{game:?}");
        assert!(asked(&o).2.is_some_and(|m| m >= top), "{game:?}: {:?}", asked(&o));
        if game == Game::Poe2 { assert_eq!((base.as_deref(), asked(&o).0), (Some("Waystone (Tier 15)"), None)) } else { assert_eq!(asked(&o).0, base) }
        click(&mut o, at, MouseButton::Left);
        assert_eq!(asked(&o), (base, Some(own), Some(own)), "{game:?}");
        let at = place(&mut o, "tier").center();
        click(&mut o, at, MouseButton::Left);
        assert!(asked(&o).1.is_none(), "{game:?}");
        assert!(spot(&mut o, "tier-sign").is_none(), "{game:?}");
    }
}

/// Eight mods come only with corruption, and no Tier 16 waystone has them.
#[gpui::test]
fn eight_mods_stand_beside_corrupted(cx: &mut TestAppContext) {
    use woke_price::CorruptedSearch::{Any, NotCorrupted};
    let mut o = styled(Game::Poe1, "map-rare-t16-deadly", cx);
    let corrupted = |o: &Open| o.panel.read_with(o.cx, |p, _| p.preset().filters.corrupted.unwrap().search);
    assert_eq!(corrupted(&o), NotCorrupted);
    let at = place(&mut o, "many-mods").center();
    click(&mut o, at, MouseButton::Left);
    assert_eq!((corrupted(&o), o.panel.read_with(o.cx, |p, _| p.maps.board.as_ref().unwrap().many)), (Any, Some(true)));
    let mut o = styled(Game::Poe2, "WaystoneMagic", cx);
    assert!(spot(&mut o, "tier-sign").is_some() && spot(&mut o, "many-mods").is_none());
}

/// A saved search goes on the bar, brings back what it asked for, and has its menu on a right click.
#[gpui::test]
fn saved_searches_stand_in_the_bar(cx: &mut TestAppContext) {
    use woke_price::maps::State::{Any, Has, Not};
    cx.update(woke_ui::text_input::bind_keys);
    for (game, name, want, not) in MAPS {
        let mut o = styled(game, name, cx);
        let (a, b) = (row(&o, want), row(&o, not));
        let had = state(&o, b);
        for (id, button) in [(a, MouseButton::Left), (b, MouseButton::Middle)] { let at = words(line(&mut o, id)); click(&mut o, at, button) }
        assert_eq!((state(&o, a), state(&o, b)), (Has, Not), "{game:?}");
        o.cx.update(|w, _| w.activate_window());
        let at = place(&mut o, "tip-save").center();
        click(&mut o, at, MouseButton::Left);
        assert!(o.panel.read_with(o.cx, |p, _| p.maps.naming.is_some()), "{game:?}");
        o.cx.simulate_input("Boss runs");
        o.cx.simulate_keystrokes("enter");
        draw(&mut o);
        let farms = |o: &Open| o.panel.read_with(o.cx, |p, _| p.maps.board.as_ref().unwrap().farms.iter().map(|f| (f.name.clone(), f.on)).collect::<Vec<_>>());
        assert_eq!(farms(&o).last().unwrap(), &("Boss runs".to_owned(), true), "{game:?}");
        let last = farms(&o).len() - 1;
        // Everything off by the bar's tick, and back by the same.
        let all = place(&mut o, "all").center();
        click(&mut o, all, MouseButton::Left);
        assert_eq!((state(&o, a), state(&o, b)), (Any, Any), "{game:?}");
        // The bar goes down with the lines that are picked: they are taller.
        for _ in 0..if game == Game::Poe2 { 2 } else { 1 } { let at = place(&mut o, &format!("tip-farm-{last}")).center(); click(&mut o, at, MouseButton::Left) }
        assert_eq!((state(&o, a), state(&o, b)), (Has, Not), "{game:?} from the saved one, not {had:?}");
        let at = place(&mut o, &format!("tip-farm-{last}")).center();
        click(&mut o, at, MouseButton::Right);
        assert!(o.panel.read_with(o.cx, |p, _| p.maps.menu.is_some()), "{game:?}");
    }
}

/// The Q20 chip shows the roll before the catalyst, and asks for it; back again it is just as it was.
#[gpui::test]
fn a_roll_before_its_catalyst(cx: &mut TestAppContext) {
    for (game, name, words_of, before) in [(Game::Poe1, "rare-belt-catalysed", "to Dexterity", 47.), (Game::Poe2, "RareRingResLife", "maximum Mana", 178.)] {
        let mut o = styled_text(game, &item(game, name).replace("Tier: 1) \u{2014} Mana }", "Tier: 1) \u{2014} Mana \u{2014} 18% Increased }"), cx);
        let id = row(&o, words_of);
        let at = words(line(&mut o, id));
        click(&mut o, at, MouseButton::Left);
        o.step("near");
        draw(&mut o);
        let (had, all) = (min(&o, id).unwrap(), asked(&o));
        assert!(had > before, "{game:?}: {had}");
        let chip = format!("tip-catalyst-{}", id.0);
        let at = place(&mut o, &chip).center();
        click(&mut o, at, MouseButton::Left);
        assert!(min(&o, id).is_some_and(|m| m <= before && m > before * 0.85), "{game:?}: {:?}", min(&o, id));
        let at = place(&mut o, &chip).center();
        click(&mut o, at, MouseButton::Left);
        assert_eq!(asked(&o), all, "{game:?}");
        // The rolls for every line are with it again.
        click(&mut o, at, MouseButton::Left);
        o.step("near");
        draw(&mut o);
        assert_eq!(min(&o, id), Some(had), "{game:?}");
    }
}

/// A Vaal Orb's line has no rune beside it, though a soul core can give the same one, and is searched as an enchantment. A real rune's line has its rune.
#[gpui::test]
fn only_a_runes_line_has_a_rune(cx: &mut TestAppContext) {
    const CRIT: &str = "increased Critical Hit Chance for Spells";
    let staff = |runes: &str, vaal: &str| format!("Item Class: Staves\nRarity: Unique\nThe Searing Touch\nPyrophyte Staff\n--------\nRequires: Level 58, 133 Int\n--------\nSockets: S S\n--------\nItem Level: 75\n--------\n{runes}{vaal}--------\n{{ Implicit Modifier }}\nGrants Skill: Level 18 Solar Orb\n--------\n{{ Unique Modifier \u{2014} Damage, Elemental, Fire, Caster }}\n60(51-62)% more Spell Fire Damage\n{{ Unique Modifier \u{2014} Caster, Speed }}\n19(10-20)% increased Cast Speed\n--------\nCorrupted\n");
    let core = format!("20% {CRIT} (rune)\n--------\n");
    let head = |roll: &str| format!("{{ Corruption Enhancement \u{2014} Caster, Critical }}\n{roll} {CRIT}\n");
    // The last: both roll the same.
    for (runes, vaal, value) in [("", head("23(20-30)%"), 23.), ("", format!("23% {CRIT} (enchant)\n"), 23.), (&*core, head("23(20-30)%"), 23.), (&*core, head("20(20-30)%"), 20.)] {
        let mut o = styled_text(Game::Poe2, &staff(runes, &vaal), cx);
        let rows = o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head()).filter(|f| f.text.contains(CRIT)).map(|f| (f.id, f.trade_id[0].clone(), f.disabled, f.roll.as_ref().unwrap().value)).collect::<Vec<_>>());
        assert_eq!(rows.len(), 1 + !runes.is_empty() as usize, "{rows:?}");
        for (id, trade, off, rolled) in rows {
            let rune = trade.starts_with("rune.");
            assert_eq!((&*trade, off, rolled), if rune { ("rune.stat_737908626", true, 20.) } else { ("enchant.stat_737908626", false, value) });
            line(&mut o, id);
            assert_eq!(spot(&mut o, &format!("tip-rune-{}", id.0)).is_some(), rune, "{trade} {value}");
            assert_eq!(spot(&mut o, &format!("vaal-line-{}", id.0)).is_some(), !rune, "{trade} {value}");
        }
        // Its roll's range stays beside it, though a rune's line with the same number is over it.
        assert!(!vaal.contains('{') || said(&o).iter().any(|l| l.1 == vaal.lines().nth(1).unwrap()), "{:?}", said(&o));
        let filters = sent(&o)["query"]["stats"][0]["filters"].as_array().unwrap().clone();
        let on: Vec<_> = filters.iter().filter(|f| f["disabled"] != true).map(|f| f["id"].as_str().unwrap()).filter(|id| id.ends_with("stat_737908626")).collect();
        assert_eq!(on, ["enchant.stat_737908626"]);
    }
    for name in ["unique-dawnbreaker", "rare-onyx-amulet-anointed"] {
        let o = styled(Game::Poe1, name, cx);
        assert!(o.panel.read_with(o.cx, |p, _| p.extras.rune_art.is_empty()), "{name}");
    }
}

fn said(o: &Open) -> Vec<(Part, String, Kind)> {
    o.panel.read_with(o.cx, |p, _| p.tooltip.tip.as_ref().unwrap().sections.iter().flat_map(|s| s.1.iter().filter_map(|l| match &l.words { Words::Line(t) => Some((s.0, t.clone(), l.kind)), _ => None })).collect())
}
/// What Vaal Orbs did shows as in the game: PoE 1's corrupted implicit and a line the trade site can't search have the orb, a cultivated mod is white, has its own orb and is searched as any other.
#[gpui::test]
fn what_vaal_orbs_did(cx: &mut TestAppContext) {
    let ring = "Item Class: Rings\nRarity: Rare\nWoe Loop\nIron Ring\n--------\nItem Level: 80\n--------\n{ Corruption Implicit Modifier }\n+1 to Maximum Power Charges\n--------\n{ Prefix Modifier \"Healthy\" (Tier: 8) }\n+25(20-29) to maximum Life\n--------\nCorrupted\n";
    let mut o = styled_text(Game::Poe1, ring, cx);
    let id = row(&o, "Maximum Power Charges");
    assert!(spot(&mut o, &format!("vaal-line-{}", id.0)).is_some());
    let bow = "Item Class: Bows\nRarity: Unique\nWidowhail\nCrude Bow\n--------\nItem Level: 80\n--------\n{ Corruption Enhancement }\n+10% to Quality of all Skills\n--------\n{ Vaal Unique Modifier }\n+35(30-40) to Strength\n{ Unique Modifier }\n+20(10-30) to Dexterity\n--------\nCorrupted\n";
    let mut o = styled_text(Game::Poe2, bow, cx);
    assert_eq!(said(&o), [(Part::Enchants, "+10% to Quality of all Skills".into(), Kind::Enchant), (Part::Mods, "+35(30-40) to Strength".into(), Kind::Cultivated), (Part::Mods, "+20(10-30) to Dexterity".into(), Kind::Explicit)]);
    assert!(spot(&mut o, "vaal-line-+10% to Quality of all Skills").is_some());
    let id = row(&o, "to Strength");
    assert!(spot(&mut o, &format!("cultivated-line-{}", id.0)).is_some());
    let own = row(&o, "to Dexterity");
    assert!(spot(&mut o, &format!("cultivated-line-{}", own.0)).is_none());
    assert_eq!(o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head()).find(|f| f.id == id).unwrap().trade_id.clone()), ["explicit.stat_4080418644"]);
}

/// What sets an item apart is asked for from the start: quality over 20%, more sockets than its base has.
#[gpui::test]
fn what_is_special_is_picked(cx: &mut TestAppContext) {
    let mut o = styled(Game::Poe2, "UniqueBriskwrapCorrupted3Sockets", cx);
    let sockets = row(&o, "Augmentable Sockets");
    line(&mut o, sockets);
    assert_eq!((o.panel.read_with(o.cx, |p, _| p.row(sockets).unwrap().disabled), min(&o, sockets)), (false, Some(3.)));
    let quality = |o: &Open| o.panel.read_with(o.cx, |p, _| p.preset().filters.quality.map(|q| (q.value, q.disabled)));
    assert_eq!(quality(&styled(Game::Poe2, "HighDamageRareItem", cx)), Some((29., false)));
    assert_eq!(quality(&styled(Game::Poe2, "FracturedFireResBody", cx)).map(|q| q.1), Some(true));
}

/// What the runes give folds under the sockets, and stays so. What is searched, a Vaal Orb's enchantment and the sockets stay.
#[gpui::test]
fn runes_fold_under_the_sockets(cx: &mut TestAppContext) {
    let mut o = styled(Game::Poe2, "CorruptedHelmetVaalAdvanced", cx);
    let (rage, vaal, sockets) = (row(&o, "Maximum Rage"), row(&o, "Attribute Requirements"), row(&o, "Augmentable Sockets"));
    let shown = |o: &mut Open, id: RowId| { draw(o); spot(o, &format!("tip-row-{}", id.0)).is_some() };
    let fold = |o: &mut Open| { let at = place(o, "runes-fold").center(); click(o, at, MouseButton::Left) };
    let was = asked(&o);
    assert!(shown(&mut o, rage));
    fold(&mut o);
    assert_eq!((shown(&mut o, rage), shown(&mut o, vaal), shown(&mut o, sockets)), (false, true, true));
    assert_eq!(asked(&o), was, "folding searches nothing else");
    // One that is searched is in sight, and unticked again it stays until they are folded anew: nothing moves under the mouse.
    o.panel.update(o.cx, |p, cx| { p.row_mut(rage).unwrap().disabled = false; p.changed(cx) });
    assert!(shown(&mut o, rage));
    let at = words(line(&mut o, rage));
    click(&mut o, at, MouseButton::Left);
    assert!(shown(&mut o, rage) && o.panel.read_with(o.cx, |p, _| p.row(rage).unwrap().disabled));
    let at = words(line(&mut o, sockets));
    o.cx.simulate_mouse_move(at, None, NONE);
    assert!(shown(&mut o, rage));
    fold(&mut o);
    fold(&mut o);
    assert!(!shown(&mut o, rage));
    // With the sockets taken off nothing could unfold them: they are there, for a drag too.
    o.panel.update(o.cx, |p, cx| p.tip_remove(sockets, cx));
    assert!(shown(&mut o, rage) && o.panel.read_with(o.cx, |p, _| p.tip_rows().contains(&rage)));
    o.panel.update(o.cx, |p, cx| p.put_back(cx));
    assert!(!shown(&mut o, rage));
    fold(&mut o);
    assert!(shown(&mut o, rage));
    // The next start finds it as it was left.
    let kept = std::env::temp_dir().join(format!("woke-panel-folds-{}", std::process::id()));
    std::fs::create_dir_all(&kept).unwrap();
    crate::chips::Folds::open(&kept).toggle("runes");
    assert!(!crate::chips::Folds::open(&kept).is_open("runes"));
    let _ = std::fs::remove_dir_all(kept);
    // Sockets with nothing in them have nothing to fold, and PoE 1 has no such lines.
    for (game, name) in [(Game::Poe2, "UniqueBriskwrapCorrupted3Sockets"), (Game::Poe1, "rare-body-armour-tiers")] { assert!(spot(&mut styled(game, name, o.cx), "runes-fold").is_none(), "{name}") }
}

/// A weapon's rune is the one that gives just this much damage, and one that gives two lines is told by both.
#[gpui::test]
fn the_right_rune_is_named(cx: &mut TestAppContext) {
    let mace = |lines: &str| format!("Item Class: One Hand Maces\nRarity: Rare\nDoom Bane\nSmithing Hammer\n--------\nPhysical Damage: 20-40\nCritical Hit Chance: 5.00%\nAttacks per Second: 1.45\n--------\nSockets: S S\n--------\nItem Level: 82\n--------\n{lines}\n--------\n{{ Prefix Modifier \"Vigorous\" (Tier: 2) }}\n+90(85-99) to maximum Life");
    for (lines, runes) in [("Adds 1 to 10 Lightning Damage (rune)", vec!["Lesser Storm Rune"]), ("Adds 2 to 40 Lightning Damage (rune)", vec!["Storm Rune"]), ("Adds 13 to 16 Fire Damage (rune)\n15% of Skill Mana Costs Converted to Life Costs (rune)", vec!["Rune of Vital Flame"; 2])] {
        let mut o = styled_text(Game::Poe2, &mace(lines), cx);
        runes_read(&mut o);
        let names = o.panel.read_with(o.cx, |p, _| p.stats().iter().filter_map(|s| p.extras.rune_names.get(&s.head().id)).map(|n| n[0].clone()).collect::<Vec<_>>());
        assert_eq!(names, runes, "{lines}");
    }
}
/// The item list is read away from the window.
pub(crate) fn runes_read(o: &mut Open) {
    let end = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while !o.panel.read_with(o.cx, |p, _| p.extras.runes_read) && std::time::Instant::now() < end { std::thread::sleep(std::time::Duration::from_millis(5)); draw(o) }
    draw(o);
}

/// The runes stand beside the sockets: one that gives two lines once. A click on it searches those two, beside the next one's.
#[gpui::test]
fn a_click_on_a_rune_searches_its_lines(cx: &mut TestAppContext) {
    let text = "Item Class: Sceptres\nRarity: Rare\nDoom Call\nOmen Sceptre\n--------\nSpirit: 100\n--------\nRequires: Level 78\n--------\nSockets: S S S\n--------\nItem Level: 80\n--------\nCompanions have 12% increased Attack Speed (rune)\nCompanions in your Presence have -20% to all Elemental Resistances (rune)\nCompanions in your Presence Gain 20% of Damage as Extra Damage of a random Element (rune)\nMinions have 8% increased Attack and Cast Speed (rune)\n--------\n{ Prefix Modifier \"Vigorous\" (Tier: 2) }\n+90(85-99) to maximum Life";
    let mut o = styled_text(Game::Poe2, text, cx);
    runes_read(&mut o);
    let lines = ["Companions have", "Presence have", "random Element", "Minions have"].map(|t| row(&o, t));
    let shown = |o: &mut Open| { draw(o); lines.iter().map(|id| spot(o, &format!("tip-row-{}", id.0)).is_some()).collect::<Vec<_>>() };
    let press = |o: &mut Open, what: &str| { let at = place(o, what).center(); click(o, at, MouseButton::Left) };
    let was = asked(&o);
    assert!(spot(&mut o, "rune-seen-2").is_some() && spot(&mut o, "rune-seen-3").is_none(), "three runes");
    assert_eq!(shown(&mut o), [true; 4]);
    let on = |o: &Open| o.panel.read_with(o.cx, |p, _| lines.iter().map(|id| p.row(*id).is_some_and(|f| !f.disabled && !f.not)).collect::<Vec<_>>());
    press(&mut o, "runes-fold");
    assert_eq!(shown(&mut o), [false; 4]);
    for (rune, now) in [("rune-seen-1", [false, true, true, false]), ("rune-seen-0", [true, true, true, false]), ("rune-seen-1", [true, false, false, false])] {
        press(&mut o, rune);
        assert_eq!((shown(&mut o), on(&o)), (now.to_vec(), now.to_vec()), "{rune}");
    }
    // One of its two searched already, and the other left out: a click asks for both.
    o.panel.update(o.cx, |p, cx| { p.tip_click(lines[1], false, cx); p.tip_exclude(lines[2], cx) });
    press(&mut o, "rune-seen-1");
    assert_eq!(on(&o), [true, true, true, false]);
    // Unfolded they all stay in sight.
    press(&mut o, "runes-fold");
    press(&mut o, "rune-seen-1");
    press(&mut o, "rune-seen-0");
    assert_eq!((shown(&mut o), asked(&o)), (vec![true; 4], was), "and it's as it was");
}

/// The Fractured chip asks for the mod fractured, either way, or for no fractured item, and moves no word of its line. A total opens to the mods it adds up.
#[gpui::test]
fn fractured_or_not_and_a_total_unwinds(cx: &mut TestAppContext) {
    let mut o = styled(Game::Poe2, "FracturedFireResBody", cx);
    let fire = row(&o, "to Fire Resistance");
    let only = |o: &Open| o.panel.read_with(o.cx, |p, _| p.facts.of(fire).fractured);
    use woke_price::actions::Fracture::{Any, Not, Only};
    assert_eq!(only(&o), Some(Only));
    let still = words(line(&mut o, fire));
    for to in [Any, Not, Only] {
        let at = place(&mut o, &format!("tip-fractured-{}", fire.0)).center();
        click(&mut o, at, MouseButton::Left);
        assert_eq!((only(&o), words(line(&mut o, fire))), (Some(to), still));
        assert_eq!(o.panel.read_with(o.cx, |p, _| p.preset().filters.fractured), (to == Not).then_some(false));
    }
    let cold = row(&o, "to Cold Resistance");
    assert!(spot(&mut o, &format!("tip-row-{}", cold.0)).is_none(), "in the total");
    let total = o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head()).find(|f| f.sources.len() == 3 && p.facts.of(f.id).unfolded == Some(false)).unwrap().id);
    let at = place(&mut o, &format!("tip-open-{}", total.0)).center();
    click(&mut o, at, MouseButton::Left);
    let cold = o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head()).filter(|f| f.text.contains("to Cold Resistance")).map(|f| f.id).collect::<Vec<_>>());
    assert!(cold.iter().any(|c| spot(&mut o, &format!("tip-row-{}", c.0)).is_some()), "its own line");
    let at = place(&mut o, &format!("tip-open-{}", total.0)).center();
    click(&mut o, at, MouseButton::Left);
    assert!(cold.iter().all(|c| spot(&mut o, &format!("tip-row-{}", c.0)).is_none()), "folded again");
}

/// With Alt held and no tooltip under the mouse, a click on a line still picks it.
#[gpui::test]
fn alt_and_a_click_picks_a_line(cx: &mut TestAppContext) {
    for (game, name, _, off) in RARES {
        let mut o = styled(game, name, cx);
        let id = row(&o, off);
        let was = o.panel.read_with(o.cx, |p, _| p.row(id).unwrap().disabled);
        let at = words(line(&mut o, id));
        o.cx.simulate_click(at, gpui::Modifiers::alt());
        o.cx.run_until_parked();
        assert_eq!(o.panel.read_with(o.cx, |p, _| p.row(id).unwrap().disabled), !was, "{game:?}");
    }
}
/// A click on a line leaves the lines over it and its own words where they are, with Alt too, and a second one puts back all.
#[gpui::test]
fn a_click_moves_no_words(cx: &mut TestAppContext) {
    for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe1, "map-rare-t16-deadly"), (Game::Poe2, "RareRingResLife"), (Game::Poe2, "RareWaystoneT15Corrupted")] {
        let mut o = styled(game, name, cx);
        for alt in ["alt=off", "alt"] {
            o.step(alt);
            draw(&mut o);
            let ids = o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head().id).collect::<Vec<_>>());
            let ids: Vec<RowId> = ids.into_iter().filter(|id| spot(&mut o, &format!("tip-row-{}", id.0)).is_some()).collect();
            let all = |o: &mut Open| ids.iter().map(|id| (line(o, *id).origin, spot(o, &format!("tip-tier-{}", id.0)).map(|b| b.left()), spot(o, &format!("words-{}", id.0)))).collect::<Vec<_>>();
            let was = all(&mut o);
            for id in &ids {
                let at = line(&mut o, *id);
                let on = point(at.center().x, at.top() + px(4.));
                click(&mut o, on, MouseButton::Left);
                let text = o.panel.read_with(o.cx, |p, _| p.row(*id).unwrap().text.clone());
                for (then, now) in was.iter().zip(all(&mut o)).filter(|(then, _)| then.0.y <= at.top()) { assert_eq!(*then, now, "{game:?} {name} {alt}: {text}") }
                click(&mut o, on, MouseButton::Left);
                assert_eq!(all(&mut o), was, "{game:?} {name} {alt}: {text}, back");
            }
        }
    }
}

/// A tablet's own lines are its search box: a click asks for a mod, its icon goes from Must to Any to Never, and no words move.
#[gpui::test]
fn a_tablet_is_its_own_box(cx: &mut TestAppContext) {
    use woke_price::maps::tablet::Want;
    let mut o = styled(Game::Poe2, "TabletRareRemnant", cx);
    let states = |o: &Open| o.panel.read_with(o.cx, |p, _| p.tablet_tip().expect("in this look").lines().map(|l| l.state).collect::<Vec<_>>());
    let start = [Want::Off, Want::Must, Want::Off, Want::Must];
    assert_eq!(states(&o), start);
    for alt in ["alt=off", "alt"] {
        o.step(alt);
        draw(&mut o);
        let all = |o: &mut Open| [0, 1, 2, 3].map(|n| place(o, &format!("own-words-{n}")).left());
        let was = all(&mut o);
        for i in 0..4 {
            let start = states(&o)[i];
            let line = place(&mut o, &format!("tip-added-{i}"));
            let on_words = point(line.center().x, line.top() + px(9.));
            if start == Want::Must { click(&mut o, on_words, MouseButton::Left); assert_eq!((states(&o)[i], all(&mut o) == was), (Want::Off, true)) }
            click(&mut o, on_words, MouseButton::Left);
            assert_eq!((states(&o)[i], all(&mut o) == was), (Want::Must, true), "{alt} {i}");
            for to in [Want::Some, Want::Never, Want::Must] {
                let sign = place(&mut o, &format!("tablet-sign-{i}")).center();
                click(&mut o, sign, MouseButton::Left);
                assert_eq!((states(&o)[i], all(&mut o) == was), (to, true), "{alt} {i}");
                assert_eq!(spot(&mut o, "tablet-any").is_some(), to == Want::Some, "how many of them");
            }
            click(&mut o, on_words, MouseButton::Middle);
            assert_eq!((states(&o)[i], all(&mut o) == was), (Want::Never, true));
            click(&mut o, on_words, MouseButton::Middle);
            if start == Want::Must { click(&mut o, on_words, MouseButton::Left) }
        }
    }
    // Its other type, its uses and the tick of them all.
    let uses = place(&mut o, &format!("tip-head-{}", crate::numbers::Num::Uses as usize)).center();
    let on = |o: &Open| o.panel.read_with(o.cx, |p, _| p.tablet_tip().unwrap().uses.unwrap().1);
    let was = on(&o);
    click(&mut o, uses, MouseButton::Left);
    assert_ne!(on(&o), was);
    for want in [[Want::Off; 4], start] {
        let all = place(&mut o, "all").center();
        click(&mut o, all, MouseButton::Left);
        assert_eq!(states(&o), want);
    }
}
/// A mod from the list stands under the tablet's own, and taken out there it is gone.
#[gpui::test]
fn a_tablets_list_adds_and_takes_out(cx: &mut TestAppContext) {
    use woke_price::maps::tablet::Want;
    let mut o = styled(Game::Poe2, "TabletRareRemnant", cx);
    o.panel.update_in(o.cx, |p, w, cx| p.finder_step("find", "Pack Size", w, cx));
    draw(&mut o);
    let i = o.panel.read_with(o.cx, |p, _| p.kit.maps.tablets(&p.data).unwrap().mods.iter().position(|m| m.text.contains("Pack Size")).unwrap());
    let added = |o: &Open| o.panel.read_with(o.cx, |p, _| p.tablet_tip().unwrap().added.iter().map(|l| l.state).collect::<Vec<_>>());
    for (part, want) in [(1, vec![Want::Some]), (2, vec![Want::Never]), (0, vec![Want::Must]), (0, vec![])] {
        let at = place(&mut o, &format!("tablet-put-{}", i * 3 + part)).center();
        click(&mut o, at, MouseButton::Left);
        assert_eq!(added(&o), want);
        assert_eq!(pop(&o), Some(Pop::Add), "the list stays open");
    }
    // Enter takes the first.
    o.panel.update_in(o.cx, |p, w, cx| p.enter_tablet(0, w, cx));
    draw(&mut o);
    assert_eq!((added(&o), pop(&o)), (vec![Want::Must], None));
}

/// One resistance is searched as the total of all three, and says so; it opens to the mod and to that element alone.
#[gpui::test]
fn one_resistance_is_the_total(cx: &mut TestAppContext) {
    for (game, name, element) in [(Game::Poe1, "rare-body-armour-ar-ev", "Resistance"), (Game::Poe2, "RareBuckler", "Resistance")] {
        let mut o = styled(game, name, cx);
        let all = o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head()).filter(|f| f.text.contains(element)).map(|f| (f.id, f.text.clone(), f.disabled, f.hidden.is_some())).collect::<Vec<_>>());
        let total = all.iter().find(|r| r.1.contains("total") && r.1.contains("Elemental")).unwrap_or_else(|| panic!("{game:?}: {all:?}")).0;
        let exact = all.iter().find(|r| r.3).unwrap_or_else(|| panic!("{game:?}: {all:?}")).0;
        let seen = |o: &mut Open, id: RowId| spot(o, &format!("tip-row-{}", id.0)).is_some();
        assert!(seen(&mut o, total) && !seen(&mut o, exact), "{game:?}");
        let look = |o: &Open| o.panel.read_with(o.cx, |p, _| { let t = p.tooltip.tip.clone().unwrap(); let at = p.stats().iter().position(|s| s.head().id == total); t.lines().find(|l| l.row == at).map(|l| (l.words.clone(), l.kind, l.adds)) });
        assert_eq!(look(&o), Some((woke_price::look::tooltip::Words::Row, woke_price::look::kind::Kind::Pseudo, Some(1))), "{game:?}");
        let at = place(&mut o, &format!("tip-open-{}", total.0)).center();
        click(&mut o, at, MouseButton::Left);
        assert!(seen(&mut o, total) && seen(&mut o, exact), "{game:?}");
    }
}

/// A granted skill has a section of its own under what it takes, with its level, and its tooltip is of that level.
#[gpui::test]
fn a_granted_skill_is_as_in_the_game(cx: &mut TestAppContext) {
    use woke_price::look::tooltip::{Part, Words};
    for (name, lines) in [("MagicOmenSceptre", vec!["Grants Skill: Level 9 Malice"]), ("WandRareItem", vec!["Grants Skill: Level 20 Chaos Bolt"]), ("RareBuckler", vec!["Grants Skill: Parry"])] {
        let mut o = styled(Game::Poe2, name, cx);
        let (parts, said, rows) = o.panel.read_with(o.cx, |p, _| { let t = p.tooltip.tip.clone().unwrap(); (
            t.sections.iter().map(|s| s.0).collect::<Vec<_>>(),
            t.sections.iter().filter(|s| s.0 == Part::Skills).flat_map(|s| &s.1).map(|l| match &l.words { Words::Line(t) => t.clone(), w => format!("{w:?}") }).collect::<Vec<_>>(),
            t.sections.iter().filter(|s| s.0 == Part::Skills).flat_map(|s| &s.1).map(|l| l.row.is_some()).collect::<Vec<_>>()) });
        assert_eq!((said, rows), (lines.iter().map(|l| l.to_string()).collect(), vec![lines[0].contains("Level")]), "{name}");
        assert!(parts.is_sorted() && parts.iter().filter(|p| **p == Part::Skills).count() == 1, "{name}: {parts:?}");
    }
    let of = |line: &str| woke_price::look::tooltip::skill_name(line).to_owned();
    assert_eq!((of("Grants Skill: Level 17 Eternal Screams (Max Level 18)"), of("Grants Skill: Raise Shield")), ("Eternal Screams".into(), "Raise Shield".into()));
}

/// From a list or Ctrl + Space, where an item has a name and no copy, it is drawn the same way.
#[gpui::test]
fn one_known_by_name_is_drawn_too(cx: &mut TestAppContext) {
    for (game, name, kind) in [(Game::Poe1, "Vaal Regalia", "ITEM"), (Game::Poe1, "Watcher's Eye", "UNIQUE"), (Game::Poe2, "Lavish Crown", "ITEM"), (Game::Poe2, "Gold Ring", "ITEM")] {
        let sent = serde_json::json!({ "info": { "refName": name, "namespace": kind } });
        let mut o = open_made(game, |data| crate::by_name::asked(data, "VIRTUAL_ITEM", &sent).unwrap(), empty(), |p, _| p, cx);
        o.cx.simulate_resize(size(px(700.), px(1800.)));
        o.step("tooltip");
        draw(&mut o);
        place(&mut o, "plate");
        assert!(o.panel.read_with(o.cx, |p, _| p.as_tooltip()), "{game:?}: {name}");
    }
}

/// A base opened by its name asks for nothing but itself: its quality, own numbers, sockets, links and level are lines to click.
#[gpui::test]
fn a_named_base_has_its_own_lines(cx: &mut TestAppContext) {
    use crate::numbers::Num;
    crate::item_tip::set_data_root(fixtures().join("../../renderer/public"));
    for (game, name, rows, heads) in [
        (Game::Poe1, "Vaal Regalia", vec!["item.energy_shield"], vec![Num::Quality, Num::Links, Num::ItemLevel]),
        (Game::Poe1, "Vaal Axe", vec!["item.physical_dps", "item.aps", "item.crit"], vec![Num::Quality, Num::Links, Num::ItemLevel]),
        (Game::Poe2, "Waxed Jacket", vec!["item.evasion_rating", "item.energy_shield"], vec![Num::Quality, Num::ItemLevel]),
        (Game::Poe2, "Siege Crossbow", vec!["item.physical_dps", "item.aps", "item.crit"], vec![Num::Quality, Num::ItemLevel]),
        // PoE 2's data has names of its own for these kinds.
        (Game::Poe2, "Akoyan Club", vec!["item.physical_dps", "item.aps", "item.crit"], vec![Num::Quality, Num::ItemLevel]),
        (Game::Poe2, "Ancestral Sword", vec!["item.physical_dps", "item.aps", "item.crit"], vec![Num::Quality, Num::ItemLevel]),
    ] {
        let made = serde_json::json!({ "info": { "refName": name, "namespace": "ITEM" } });
        let mut o = open_made(game, |data| crate::by_name::asked(data, "VIRTUAL_ITEM", &made).unwrap(), empty(), |p, _| p, cx);
        o.cx.simulate_resize(size(px(700.), px(1800.)));
        o.step("tooltip");
        draw(&mut o);
        let start = sent(&o);
        for part in ["ilvl", "quality", "equipment_filters", "armour_filters", "weapon_filters", "socket_filters"] { assert!(!start.to_string().contains(part), "{name}: {part} is asked for in {start}") }
        let mut lines: Vec<String> = heads.iter().map(|n| format!("tip-head-{}", *n as usize)).collect();
        lines.extend(o.panel.read_with(o.cx, |p, _| rows.iter().map(|id| format!("tip-row-{}", p.stats().iter().map(|s| s.head()).find(|f| f.trade_id.first().is_some_and(|t| t == id)).unwrap_or_else(|| panic!("{name}: {id}")).id.0)).collect::<Vec<_>>()));
        for l in &lines {
            let (before, at) = (sent(&o), place(&mut o, l));
            let on = gpui::point(at.left() + px(120.), at.top() + px(11.));
            click(&mut o, on, MouseButton::Left);
            assert_ne!(sent(&o), before, "{name}: {l}");
        }
        if game == Game::Poe2 {
            let ring = place(&mut o, "tip-ring-3").center();
            click(&mut o, ring, MouseButton::Left);
            assert!(sent(&o).to_string().contains(r#""rune_sockets":{"min":3}"#), "{name}: {}", sent(&o));
        }
    }
}

/// A copied item's sockets are a line too, uniques' and those of one that has none yet, and so are a white base's own numbers.
#[gpui::test]
fn sockets_and_own_numbers_are_there_to_click(cx: &mut TestAppContext) {
    for (name, own) in [("UniqueItem", None), ("RareRingResLife", None), ("NormalItem", Some("item.armour"))] {
        let mut o = styled(Game::Poe2, name, cx);
        assert_eq!(spot(&mut o, "tip-ring-2").is_some(), !name.contains("Ring"), "{name}");
        if name.contains("Ring") { continue }
        assert!(!sent(&o).to_string().contains("rune_sockets"), "{name}");
        let was = place(&mut o, "corrupted-line");
        let ring = place(&mut o, "tip-ring-2").center();
        click(&mut o, ring, MouseButton::Left);
        assert!(sent(&o).to_string().contains(r#""rune_sockets":{"min":2}"#), "{name}: {}", sent(&o));
        if let Some(id) = own {
            let id = o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head()).find(|f| f.trade_id.first().is_some_and(|t| t == id)).unwrap().id);
            let at = place(&mut o, &format!("tip-row-{}", id.0)).center();
            assert!(!sent(&o).to_string().contains(r#""ar""#));
            click(&mut o, at, MouseButton::Left);
            assert!(sent(&o).to_string().contains(r#""ar":{"min""#), "{}", sent(&o));
        }
        else { assert_eq!(place(&mut o, "corrupted-line"), was, "{name}: a click moved a line") }
    }
}

/// Any identified unique can be searched unidentified, and its own lines come back as they were ticked. In both looks.
#[gpui::test]
fn an_identified_unique_as_it_drops(cx: &mut TestAppContext) {
    for (game, name) in [(Game::Poe1, "unique-forbidden-flame-unnatural-strength"), (Game::Poe2, "PrismOfBelief"), (Game::Poe2, "UniqueItem")] {
        for tooltip in [false, true] {
            let mut o = open(game, &item(game, name), empty(), |p, _| p, cx);
            if tooltip {
                o.step("tooltip");
                draw(&mut o);
                assert!(spot(&mut o, "unidentified").is_none(), "{name}: only with Alt");
                o.step("alt");
            }
            draw(&mut o);
            let before = sent(&o);
            let at = place(&mut o, "unidentified").center();
            click(&mut o, at, gpui::MouseButton::Left);
            let body = sent(&o);
            assert!(body.to_string().contains(r#""identified":{"option":"false"}"#), "{name}: {body}");
            o.step("alt=off");
            draw(&mut o);
            assert_eq!((&body["query"]["name"], &body["query"]["stats"][0]["filters"]), (&before["query"]["name"], &serde_json::json!([])), "{name}");
            let at = place(&mut o, "unidentified").center();
            click(&mut o, at, gpui::MouseButton::Left);
            assert_eq!(sent(&o), before, "{name}");
        }
    }
}

/// Some jewels only ever drop corrupted, so every jewel starts at either, copied, by its name and as it drops.
#[gpui::test]
fn jewels_start_at_any_corruption(cx: &mut TestAppContext) {
    use woke_price::CorruptedSearch::Any;
    let asks = |o: &Open| (o.panel.read_with(o.cx, |p, _| p.preset().filters.corrupted.unwrap().search), sent(o).to_string().contains(r#""corrupted""#));
    for (game, name) in [(Game::Poe1, "rare-jewel-cobalt"), (Game::Poe1, "rare-murderous-eye-jewel"), (Game::Poe1, "rare-cluster-large"), (Game::Poe1, "unique-forbidden-flame-unnatural-strength"), (Game::Poe2, "RareRubyJewel"), (Game::Poe2, "RareTimeLostSapphire")] {
        assert_eq!(asks(&styled(game, name, cx)), (Any, false), "{name}");
    }
    let mut o = styled(Game::Poe2, "PrismOfBelief", cx);
    o.step("alt");
    draw(&mut o);
    let at = place(&mut o, "unidentified").center();
    click(&mut o, at, MouseButton::Left);
    assert_eq!(asks(&o), (Any, false));
}

/// A timeless jewel says its line once, and each other leader is a line to click with it.
#[gpui::test]
fn a_timeless_jewel_has_a_line_for_each_leader(cx: &mut TestAppContext) {
    let mut o = styled(Game::Poe1, "unique-glorious-vanity-historic", cx);
    let ids = o.panel.read_with(o.cx, |p, _| p.stats().iter().find_map(|s| match s { woke_price::FilterOrGroup::Group(g) => Some(g.stats.iter().map(|f| f.id).collect::<Vec<_>>()), _ => None }).unwrap());
    assert!(ids.len() > 1);
    let was: Vec<_> = ids.iter().map(|id| place(&mut o, &format!("tip-row-{}", id.0))).collect();
    let asked = |o: &Open| sent(o).to_string().matches(r#""disabled":false,"id""#).count().max(sent(o).to_string().matches("pseudo_timeless").count());
    let before = sent(&o);
    click(&mut o, was[1].center(), MouseButton::Left);
    assert_ne!(sent(&o), before, "{}", asked(&o));
    assert_eq!(ids.iter().map(|id| place(&mut o, &format!("tip-row-{}", id.0))).collect::<Vec<_>>(), was, "a click moved a line");
}

/// The palette's menu has both looks: the open check changes at once, and the settings hear of it.
#[gpui::test]
fn the_look_is_picked_in_the_window(cx: &mut TestAppContext) {
    for (game, name, _, _) in RARES {
        let mut o = open(game, &item(game, name), empty(), |p, _| p, cx);
        o.cx.simulate_resize(size(px(700.), px(1800.)));
        let heard = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
        let (told, panel) = (heard.clone(), o.panel.clone());
        let _heard = o.cx.update(|_, cx| cx.subscribe(&panel, move |_, e: &crate::PanelEvent, _| if let crate::PanelEvent::Tooltip(on) = e { told.borrow_mut().push(*on) }));
        for (to, spot_of) in [(true, "style-tooltip"), (false, "style-list")] {
            o.step("look");
            draw(&mut o);
            let at = place(&mut o, spot_of).center();
            click(&mut o, at, MouseButton::Left);
            assert_eq!((o.panel.read_with(o.cx, |p, _| p.as_tooltip()), spot(&mut o, "plate").is_some()), (to, to), "{game:?}");
        }
        assert_eq!(*heard.borrow(), [true, false], "{game:?}");
    }
}

/// Never a word of flavour text, in either look, with Alt or without.
#[gpui::test]
fn no_flavour_text(cx: &mut TestAppContext) {
    for (game, name) in [(Game::Poe1, "unique-headhunter"), (Game::Poe2, "UniqueBriskwrapCorrupted3Sockets")] {
        let o = styled(game, name, cx);
        let (raw, tip) = o.panel.read_with(o.cx, |p, _| (p.item.raw_text.clone(), format!("{:?}", woke_price::look::tooltip::tooltip(&p.data, &p.item, p.stats(), &[], true, false))));
        let own: Vec<&str> = raw.split("--------").map(str::trim).filter(|s| s.starts_with('"')).flat_map(str::lines).collect();
        assert!(!own.is_empty(), "{game:?}");
        for l in own { assert!(!tip.contains(l.trim()), "{game:?}: {l}") }
    }
}

/// A line that was taken off comes back once something asks for it again, so nothing is searched that isn't shown.
#[gpui::test]
fn a_removed_line_is_never_searched_unseen(cx: &mut TestAppContext) {
    for (game, name, picked, _) in RARES {
        let mut o = styled(game, name, cx);
        let id = row(&o, picked);
        if o.panel.read_with(o.cx, |p, _| p.row(id).unwrap().disabled) { let at = words(line(&mut o, id)); click(&mut o, at, MouseButton::Left) }
        let at = place(&mut o, &format!("tip-remove-{}", id.0)).center();
        click(&mut o, at, MouseButton::Left);
        assert!(spot(&mut o, &format!("tip-row-{}", id.0)).is_none(), "{game:?}");
        assert!(o.panel.read_with(o.cx, |p, _| !p.tip_rows().contains(&id)), "{game:?}: no sweep over it");
        o.panel.update(o.cx, |p, cx| p.edit(cx, |p| p.row_mut(id).unwrap().disabled = false));
        draw(&mut o);
        line(&mut o, id);
    }
}

/// With a box open, neither the place where a line's number was nor the sign beside a number ticks a mod.
#[gpui::test]
fn old_places_of_numbers_do_nothing(cx: &mut TestAppContext) {
    for (game, name, a, b) in RARES {
        let mut o = styled(game, name, cx);
        let (a, b) = (row(&o, a), row(&o, b));
        for id in [a, b] { if o.panel.read_with(o.cx, |p, _| p.row(id).unwrap().disabled) { let at = words(line(&mut o, id)); click(&mut o, at, MouseButton::Left) } }
        let cell = |o: &Open, id| o.panel.read_with(o.cx, |p, _| p.tooltip.cells.borrow().iter().find(|c| c.0 == LineId::Row(id)).unwrap().1);
        let was = cell(&o, b);
        let sign = point(was.left() - px(6.), was.center().y);
        let open = |o: &mut Open| { let at = cell(o, a).center(); click(o, at, MouseButton::Left); assert_eq!(pop(o), Some(Pop::Number(LineId::Row(a))), "{game:?}") };
        open(&mut o);
        let had = asked(&o);
        click(&mut o, sign, MouseButton::Left);
        assert_eq!((pop(&o), asked(&o)), (None, had), "{game:?}: the sign");
        let at = words(line(&mut o, b));
        click(&mut o, at, MouseButton::Left);
        open(&mut o);
        let had = asked(&o);
        click(&mut o, was.center(), MouseButton::Left);
        assert_eq!((pop(&o), asked(&o)), (None, had), "{game:?}: where it was");
    }
}

/// A typed min over the max takes the max along when you leave the box, and an excluded mod that is off is asked for by one click.
#[gpui::test]
fn typed_numbers_and_switched_off_ones(cx: &mut TestAppContext) {
    for (game, name, _, a) in RARES {
        let mut o = styled(game, name, cx);
        let id = row(&o, a);
        o.panel.update(o.cx, |p, cx| {
            for (end, v) in [(End2::Max, 40.), (End2::Min, 50.)] { p.set_number(NumberBox::Row(id, end), Some(v), cx) }
            p.left_box(NumberBox::Row(id, End2::Min), cx);
        });
        assert_eq!((min(&o, id), max(&o, id)), (Some(50.), Some(50.)), "{game:?}");
        let now = |o: &Open| o.panel.read_with(o.cx, |p, _| { let f = p.row(id).unwrap(); (f.disabled, f.not) });
        draw(&mut o);
        let at = words(line(&mut o, id));
        click(&mut o, at, MouseButton::Middle);
        assert_eq!(now(&o), (false, true), "{game:?}");
        o.panel.update(o.cx, |p, cx| p.edit(cx, |p| p.row_mut(id).unwrap().disabled = true));
        draw(&mut o);
        click(&mut o, at, MouseButton::Left);
        assert_eq!(now(&o), (false, false), "{game:?}");
    }
}

/// An own mod in a Not group is left out whatever its roll, and its numbers are back with another type.
#[gpui::test]
fn a_not_group_has_no_numbers(cx: &mut TestAppContext) {
    use woke_price::{AddedGroupType, add};
    for (game, name, a, _) in RARES {
        let o = styled(game, name, cx);
        o.panel.update(o.cx, |p, _| {
            let f = p.stats().iter().map(|s| s.head()).find(|f| f.text.contains(a)).unwrap().clone();
            let filters = &mut p.preset_mut().filters;
            let group = add::add_group(filters);
            add::set_type(filters, group, AddedGroupType::Count);
            let made = woke_price::add_list::own_mod(&f, group).unwrap();
            let had = (made.min, made.max);
            assert!(had.0.is_some(), "{game:?}");
            filters.added_mods.push(made);
            for (kind, want) in [(AddedGroupType::Not, (None, None)), (AddedGroupType::Count, had)] {
                add::set_type(filters, group, kind);
                add::numbers_follow(filters, group);
                assert_eq!((filters.added_mods[0].min, filters.added_mods[0].max), want, "{game:?}");
            }
        });
    }
}

/// The base search has its own numbers: the Q20 chip of the other one changes none of them.
#[gpui::test]
fn the_catalyst_chip_is_of_one_search(cx: &mut TestAppContext) {
    let text = item(Game::Poe1, "rare-belt-catalysed").replace("+20%", "+10%").replace("20% Increased", "10% Increased");
    let mut o = styled_text(Game::Poe1, &text, cx);
    let all = |o: &Open| o.panel.read_with(o.cx, |p, _| p.presets.presets.iter().map(|p| p.stats.iter().map(|s| s.head().roll.as_ref().map(|r| (r.min, r.max))).collect::<Vec<_>>()).collect::<Vec<_>>());
    let had = all(&o);
    o.step("catalyst");
    draw(&mut o);
    assert_ne!(all(&o), had);
    let other = o.panel.read_with(o.cx, |p, _| p.presets.presets.iter().map(|x| x.id).find(|id| *id != p.presets.active).unwrap());
    o.panel.update(o.cx, |p, cx| p.switch_preset(other, cx));
    assert_eq!((all(&o), o.panel.read_with(o.cx, |p, _| p.tooltip.raw.is_some())), (had, false));
}

/// Eight mods and Not Corrupted find nothing together, and Want wants a mod that was left out.
#[gpui::test]
fn map_words_agree(cx: &mut TestAppContext) {
    use woke_price::CorruptedSearch::NotCorrupted;
    let mut o = styled(Game::Poe1, "map-rare-t16-deadly", cx);
    let at = place(&mut o, "many-mods").center();
    click(&mut o, at, MouseButton::Left);
    let now = |o: &Open| o.panel.read_with(o.cx, |p, _| (p.preset().filters.corrupted.unwrap().search, p.maps.board.as_ref().unwrap().many));
    for _ in 0..3 {
        if now(&o).0 == NotCorrupted { break }
        let at = place(&mut o, "corrupted").center();
        click(&mut o, at, MouseButton::Left);
    }
    assert_eq!(now(&o), (NotCorrupted, Some(false)));
}

/// What a click changes moves there and comes to rest. With animations off it's just there.
#[gpui::test]
fn a_click_moves_what_it_changes(cx: &mut TestAppContext) {
    let mut o = styled(Game::Poe2, "RareBodySanctified", cx);
    o.step("alt");
    draw(&mut o);
    let id = row(&o, "increased Energy Shield");
    let rests = |o: &mut Open| { for _ in 0..12 { o.cx.executor().advance_clock(std::time::Duration::from_millis(50)); draw(o); o.cx.update(|w, cx| w.show_at(std::time::Duration::ZERO, cx)) } !o.cx.update(|w, _| w.is_moving()) };
    assert!(rests(&mut o));
    for off in [false, true] {
        o.cx.update(|_, cx| cx.set_reduce_motion(off));
        for what in ["corrupted", "sanctified", "all-Top", "all-Any", &format!("tip-row-{}", id.0)] {
            let b = place(&mut o, what);
            let at = if what.starts_with("tip-row") { words(b) } else { b.center() };
            click(&mut o, at, MouseButton::Left);
            o.cx.update(|w, cx| w.show_at(std::time::Duration::ZERO, cx));
            assert_eq!(o.cx.update(|w, _| w.is_moving()), !off, "{what}");
            assert!(rests(&mut o), "{what} comes to rest");
        }
    }
    // The switch in the look menu is this look's own, and is kept.
    o.cx.update(|_, cx| cx.set_reduce_motion(false));
    let told = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let (panel, tells) = (o.panel.clone(), told.clone());
    let _heard = o.cx.update(|_, cx| cx.subscribe(&panel, move |_, e: &crate::PanelEvent, _| if let crate::PanelEvent::TooltipMoves(on) = e { tells.borrow_mut().push(*on) }));
    for on in [false, true] {
        o.step("look");
        draw(&mut o);
        let at = place(&mut o, "style-moves").center();
        click(&mut o, at, MouseButton::Left);
        o.panel.update(o.cx, |p, cx| { p.frame.shut(); cx.notify() });
        assert!(rests(&mut o));
        let at = place(&mut o, "sanctified").center();
        click(&mut o, at, MouseButton::Left);
        o.cx.update(|w, cx| w.show_at(std::time::Duration::ZERO, cx));
        assert_eq!(o.cx.update(|w, _| w.is_moving()), on, "switched {on}");
    }
    assert_eq!(*told.borrow(), [false, true]);
}

/// The menus of a check go by its own switch too, in both games.
#[gpui::test]
fn its_menus_stand_still_with_animations_off(cx: &mut TestAppContext) {
    for (game, name, words_of) in [(Game::Poe1, "rare-body-armour-es", "increased Energy Shield"), (Game::Poe2, "RareBodySanctified", "increased Energy Shield")] {
        let mut o = styled(game, name, cx);
        let id = row(&o, words_of);
        for on in [false, true] {
            o.panel.update(o.cx, |p, cx| { p.menu = None; p.move_tooltip(on, cx) });
            for _ in 0..12 { o.cx.executor().advance_clock(std::time::Duration::from_millis(50)); draw(&mut o); o.cx.update(|w, cx| w.show_at(std::time::Duration::ZERO, cx)) }
            assert!(!o.cx.update(|w, _| w.is_moving()), "{game:?} at rest");
            let at = words(place(&mut o, &format!("tip-row-{}", id.0)));
            click(&mut o, at, MouseButton::Right);
            o.cx.update(|w, cx| w.show_at(std::time::Duration::ZERO, cx));
            assert!(o.panel.read_with(o.cx, |p, _| p.menu.is_some()), "{game:?}: the menu is open");
            assert_eq!(o.cx.update(|w, _| w.is_moving()), on, "{game:?} {on}");
        }
    }
}

/// The plain strip over the item holds all of the title bar, side by side, whatever the league is called.
#[gpui::test]
fn the_strip_has_everything_side_by_side(cx: &mut TestAppContext) {
    for (game, name, _, _) in RARES {
        let mut o = styled(game, name, cx);
        for step in ["moved", "craft"] { o.step(step) }
        for league in ["Standard", "Ruthless SSF Hardcore Conquerors of Wraeclast"] {
            o.panel.update(o.cx, |p, cx| { p.title = league.into(); cx.notify() });
            draw(&mut o);
            let rate = spot(&mut o, "divine-rate");
            assert!(rate.is_some() || league != "Standard", "{game:?}: the rate");
            let all = ["pin", "dock", "league"].map(|n| (n, place(&mut o, n))).into_iter().chain(rate.map(|b| ("divine-rate", b))).chain(["craft", "look", "close"].map(|n| (n, place(&mut o, n)))).collect::<Vec<_>>();
            for two in all.windows(2) { assert!(two[0].1.right() <= two[1].1.left() && two[1].1.bottom() <= px(30.), "{game:?} {league}: {two:?}") }
            assert!(all[all.len() - 1].1.right() <= px(700.));
        }
        for (menu, at) in [("league", place(&mut o, "league")), ("look", place(&mut o, "look"))] {
            click(&mut o, at.center(), MouseButton::Left);
            assert!(!o.panel.read_with(o.cx, |p, _| p.frame_shut()), "{game:?}: {menu}");
            click(&mut o, at.center(), MouseButton::Left);
        }
    }
}

/// The scroll bar hangs beside the window: what is in it stands and is as wide as it was without one. In both looks and games.
#[gpui::test]
fn the_scroll_bar_moves_nothing(cx: &mut TestAppContext) {
    for (game, name, _, _) in RARES {
        for look in ["tooltip", "tooltip=off"] {
            let mut o = styled(game, name, cx);
            o.step(look);
            let panel = o.panel.clone();
            o.cx.update(|w, cx| { w.replace_root(cx, |_, _| crate::testing::Stands(panel)); });
            let mut stands = |tall: f32| {
                o.panel.update(o.cx, |p, cx| { (p.frame.outside, p.frame.tall) = (true, Some(tall)); cx.notify() });
                for _ in 0..3 { draw(&mut o) }
                let all = ["filters", "pin", "look"].map(|n| { let b = place(&mut o, n); (b.left(), b.size.width) });
                (all, place(&mut o, "filters").size.height, o.panel.read_with(o.cx, |p, _| (p.frame.hung, p.scroll.bounds().right())))
            };
            let (long, short) = (stands(1700.), stands(260.));
            assert_eq!((long.0, long.1), (short.0, short.1), "{game:?} {look}");
            assert_eq!((long.2.0, short.2.0), (0., crate::HANGS), "{game:?} {look}");
            assert_eq!(short.2.1, px(crate::WIDTH + crate::HANGS - 1.), "{game:?} {look}: beside the window");
        }
    }
}

/// Alt has Fractured for any gear, and Sanctified for what is corrupted. What is picked stays without it, and a unique has none.
#[gpui::test]
fn alt_has_fractured_and_sanctified(cx: &mut TestAppContext) {
    let asked = |o: &Open, what: &str| sent(o)["query"]["filters"]["misc_filters"]["filters"][what]["option"].as_str().map(String::from);
    let press = |o: &mut Open, what: &str| { let at = place(o, what).center(); click(o, at, MouseButton::Left) };
    for (game, name, corrupted) in [(Game::Poe1, "rare-ring", false), (Game::Poe2, "RareRingResLife", false), (Game::Poe2, "CorruptedHelmetVaalAdvanced", true)] {
        let mut o = styled(game, name, cx);
        assert!(spot(&mut o, "fractured").is_none(), "{name}: not without Alt");
        assert_eq!(asked(&o, "fractured_item"), None, "{name}: either, to begin with");
        for want in [Some("true"), Some("false")] {
            o.step("alt");
            draw(&mut o);
            let was = place(&mut o, "fractured");
            press(&mut o, "fractured");
            assert_eq!((asked(&o, "fractured_item").as_deref(), place(&mut o, "fractured")), (want, was), "{name}: nothing moves");
            o.step("alt=off");
            draw(&mut o);
            assert!(spot(&mut o, "fractured").is_some(), "{name}: {want:?} is there without Alt");
        }
        o.step("alt");
        draw(&mut o);
        if corrupted {
            press(&mut o, "sanctified");
            assert_eq!((asked(&o, "sanctified").as_deref(), asked(&o, "corrupted").as_deref()), (Some("true"), Some("false")), "{name}");
        }
        o.step("alt=off");
        draw(&mut o);
        assert!(!corrupted || spot(&mut o, "sanctified").is_some(), "{name}: what is picked stays");
    }
    for (game, name) in [(Game::Poe1, "unique-dawnbreaker"), (Game::Poe2, "UniqueItem")] {
        let mut o = styled(game, name, cx);
        o.step("alt");
        draw(&mut o);
        assert!(spot(&mut o, "fractured").is_none(), "{name}");
    }
}

/// A fractured item can be searched as not fractured from its chip, also once its mod isn't asked for, and with Alt from the word.
/// A mod folded into a total has no chip: the word stays then.
#[gpui::test]
fn a_fractured_item_as_not_fractured(cx: &mut TestAppContext) {
    let asked = |o: &Open| sent(o)["query"]["filters"]["misc_filters"]["filters"]["fractured_item"]["option"].as_str().map(String::from);
    let press = |o: &mut Open, what: &str| { let at = place(o, what).center(); click(o, at, MouseButton::Left) };
    for (game, name) in [(Game::Poe1, "rare-body-fractured-fire-res"), (Game::Poe2, "FracturedFireResBody")] {
        let mut o = styled(game, name, cx);
        let fire = row(&o, "to Fire Resistance");
        let chip = format!("tip-fractured-{}", fire.0);
        let ticked = |o: &Open| o.panel.read_with(o.cx, |p, _| !p.row(fire).unwrap().disabled);
        if ticked(&o) { let at = words(line(&mut o, fire)); click(&mut o, at, MouseButton::Left) }
        assert!(!ticked(&o) && asked(&o).is_none(), "{name}");
        let was = line(&mut o, fire);
        press(&mut o, &chip);
        assert_eq!((asked(&o).as_deref(), ticked(&o), line(&mut o, fire)), (Some("false"), false, was), "{name}: one click on the chip");
        assert!(spot(&mut o, "fractured").is_none(), "{name}: the chip says it");
        press(&mut o, &chip);
        assert!(ticked(&o) && asked(&o).is_none(), "{name}: its mod fractured again");
        // The word: from the mod's own to none, to either, to any fractured item.
        o.step("alt");
        draw(&mut o);
        for want in [Some("false"), None, Some("true"), Some("false")] {
            press(&mut o, "fractured");
            assert_eq!(asked(&o).as_deref(), want, "{name}");
            assert!(!sent(&o).to_string().contains("\"fractured."), "{name}: {want:?}");
        }
    }
}

/// Beside Corrupted: lit on a sanctified item, and a click away on any other of PoE 2, with Alt.
#[gpui::test]
fn sanctified_is_a_click_beside_corrupted(cx: &mut TestAppContext) {
    for (name, own) in [("RareBodySanctified", true), ("FracturedItem", false)] {
        let mut o = styled(Game::Poe2, name, cx);
        let asked = |o: &Open| sent(o)["query"]["filters"]["misc_filters"]["filters"]["sanctified"]["option"].as_str().map(String::from);
        let yes = Some("true".to_owned());
        assert_eq!(asked(&o), yes.clone().filter(|_| own), "{name}");
        assert_eq!(spot(&mut o, "sanctified").is_some(), own, "{name}: without Alt only where it's searched");
        if !own { o.step("alt"); draw(&mut o) }
        let was = [place(&mut o, "sanctified"), place(&mut o, "corrupted")];
        for on in [!own, own, !own] {
            let at = place(&mut o, "sanctified").center();
            click(&mut o, at, MouseButton::Left);
            assert_eq!(asked(&o), yes.clone().filter(|_| on), "{name}");
            assert_eq!([place(&mut o, "sanctified"), place(&mut o, "corrupted")], was, "{name}: nothing moves");
        }
        o.step("alt");
        draw(&mut o);
        // One or the other: from Sanctified a click on Corrupted only goes back to it, and the other way round.
        let now = |o: &Open| o.panel.read_with(o.cx, |p, _| (p.is_sanctified(), p.preset().filters.corrupted.unwrap().search));
        use woke_price::filters::types::CorruptedSearch::{Any, Corrupted, NotCorrupted};
        if !now(&o).0 { let at = place(&mut o, "sanctified").center(); click(&mut o, at, MouseButton::Left) }
        for (word, to) in [("corrupted", (false, NotCorrupted)), ("corrupted", (false, Any)), ("corrupted", (false, Corrupted)), ("sanctified", (true, NotCorrupted)), ("corrupted", (false, NotCorrupted))] {
            let at = place(&mut o, word).center();
            click(&mut o, at, MouseButton::Left);
            assert_eq!(now(&o), to, "{name}: {word}");
        }
        // Switched off, it stays under the mouse and goes with it.
        let at = place(&mut o, "sanctified").center();
        click(&mut o, at, MouseButton::Left);
        o.step("alt=off");
        draw(&mut o);
        let at = place(&mut o, "sanctified").center();
        click(&mut o, at, MouseButton::Left);
        assert!(spot(&mut o, "sanctified").is_some(), "{name}");
        o.cx.simulate_mouse_move(point(px(2.), px(2.)), None, NONE);
        draw(&mut o);
        assert!(spot(&mut o, "sanctified").is_none(), "{name}");
    }
    let mut o = styled(Game::Poe1, "rare-body-armour-es", cx);
    assert!(spot(&mut o, "sanctified").is_none());
}

/// The wheel over "Mine" widens every ticked mod both ways, and one search runs when it rests.
#[gpui::test]
fn the_wheel_over_mine_widens_them_all(cx: &mut TestAppContext) {
    for (game, name, words_of, _) in RARES {
        let mut o = styled(game, name, cx);
        let id = row(&o, words_of);
        o.panel.update(o.cx, |p, cx| { if let Some(f) = p.row_mut(id) { f.disabled = false } p.changed(cx) });
        draw(&mut o);
        let (at, l) = (place(&mut o, "all-Mine").center(), line(&mut o, id));
        let turn = |o: &mut Open, y: f32| {
            o.cx.simulate_mouse_move(at, None, NONE);
            o.cx.simulate_event(gpui::ScrollWheelEvent { position: at, delta: gpui::ScrollDelta::Lines(point(0., y)), ..Default::default() });
            draw(o);
            (min(o, id).unwrap(), max(o, id).unwrap())
        };
        let (one, two, three) = (turn(&mut o, 1.), turn(&mut o, 1.), turn(&mut o, 1.));
        assert!(two.0 < one.0 && two.1 > one.1 && three.0 < two.0 && three.1 > two.1, "{game:?}: {one:?} {two:?} {three:?}");
        assert_eq!(turn(&mut o, -1.), two, "{game:?}");
        assert_eq!(o.panel.read_with(o.cx, |p, _| (p.roll_now(), p.listings.is_some())), (Some("Mine"), false), "{game:?}: not searched yet");
        assert_eq!(line(&mut o, id), l, "{game:?}: no line moved");
        o.cx.executor().advance_clock(std::time::Duration::from_millis(800));
        draw(&mut o);
        assert!(o.panel.read_with(o.cx, |p, _| p.listings.is_some()), "{game:?}: searched");
    }
}

/// With Alt held the wheel does the same where nothing is under the mouse; over a mod, over a check that scrolls and without Alt it doesn't.
#[gpui::test]
fn alt_and_the_wheel_beside_the_mods_widen_them_all(cx: &mut TestAppContext) {
    for (game, name, words_of, _) in RARES {
        let mut o = styled(game, name, cx);
        let id = row(&o, words_of);
        o.panel.update(o.cx, |p, cx| { if let Some(f) = p.row_mut(id) { f.disabled = false } p.changed(cx) });
        draw(&mut o);
        let turn = |o: &mut Open, at: Point<Pixels>, alt: bool, y: f32| {
            let modifiers = Modifiers { alt, ..NONE };
            o.cx.simulate_mouse_move(at, None, modifiers);
            o.cx.simulate_event(gpui::ScrollEvent { position: at, delta: gpui::ScrollDelta::Lines(point(0., y)), modifiers, ..Default::default() });
            draw(o);
            (min(o, id), max(o, id))
        };
        let l = line(&mut o, id);
        // The bar is lower with Alt held, as the item says more of itself then.
        let free = |o: &mut Open| point(place(o, "all-Any").left() - px(12.), place(o, "tip-bar").center().y);
        let at = free(&mut o);
        let was = (min(&o, id), max(&o, id));
        assert!(o.panel.read_with(o.cx, |p, _| p.will_offer_mine() && p.offers_mine.get()), "{game:?}");
        assert_eq!(turn(&mut o, at, false, 1.), was, "{game:?}: without Alt");
        // A wheel that just scrolled goes on scrolling till it rests.
        let rest = || std::thread::sleep(std::time::Duration::from_millis(520));
        rest();
        assert_eq!(turn(&mut o, words(l), true, 1.), was, "{game:?}: over a mod");
        rest();
        let at = free(&mut o);
        let (one, two) = (turn(&mut o, at, true, 1.), turn(&mut o, at, true, 1.));
        assert!(two.0 < one.0 && two.1 > one.1, "{game:?}: {one:?} {two:?}");
        assert_eq!(turn(&mut o, at, true, -1.), one, "{game:?}");
        assert!(o.panel.read_with(o.cx, |p, _| p.listings.is_none()), "{game:?}: not searched yet");
        o.cx.executor().advance_clock(std::time::Duration::from_millis(800));
        draw(&mut o);
        assert!(o.panel.read_with(o.cx, |p, _| p.listings.is_some()), "{game:?}: searched");
        // Too long for its window, it scrolls.
        o.cx.simulate_resize(size(px(700.), px(260.)));
        draw(&mut o);
        let now = (min(&o, id), max(&o, id));
        assert_eq!(turn(&mut o, point(px(300.), px(120.)), true, 1.), now, "{game:?}: a long check");
    }
}

/// A drag from the left half of a line moves its min, from the right half its max. Lines the mouse passes don't light up.
#[gpui::test]
fn a_drag_goes_by_the_half_it_starts_in(cx: &mut TestAppContext) {
    for (game, name, words_of, _) in RARES {
        let mut o = styled(game, name, cx);
        let id = row(&o, words_of);
        o.panel.update(o.cx, |p, cx| { if let Some(f) = p.row_mut(id) { f.disabled = false } p.changed(cx) });
        draw(&mut o);
        let l = line(&mut o, id);
        let (left, right) = (words(l), point(l.center().x + px(60.), l.top() + px(9.)));
        let (low, high) = (min(&o, id), max(&o, id));
        drag(&mut o, left, left + point(px(if game == Game::Poe1 { -40. } else { 200. }), px(0.)), MouseButton::Left);
        assert!(min(&o, id) != low && max(&o, id) == high, "{game:?}: the min alone, {low:?} {high:?} to {:?} {:?}", min(&o, id), max(&o, id));
        let low = min(&o, id);
        drag(&mut o, right, right - point(px(30.), px(0.)), MouseButton::Left);
        assert!(max(&o, id).is_some() && max(&o, id) != high && min(&o, id) == low, "{game:?}: the max alone, {low:?} {high:?} to {:?} {:?}", min(&o, id), max(&o, id));
        // Askew over other lines it is still this line's number.
        let other = o.panel.read_with(o.cx, |p, _| p.tip_rows().into_iter().find(|r| *r != id).unwrap());
        let (over, was) = (words(line(&mut o, other)), o.panel.read_with(o.cx, |p, _| p.row(other).unwrap().disabled));
        o.cx.simulate_mouse_move(left, None, NONE);
        o.cx.simulate_mouse_down(left, MouseButton::Left, NONE);
        for at in [left + point(px(20.), px(2.)), over] { o.cx.simulate_mouse_move(at, Some(MouseButton::Left), NONE); draw(&mut o) }
        assert!(o.panel.read_with(o.cx, |p, _| p.moves_number() && !p.sweeping() && p.tooltip.at != Some(LineId::Row(other))), "{game:?}: no other line lights up");
        o.cx.simulate_mouse_up(over, MouseButton::Left, NONE);
        draw(&mut o);
        assert_eq!(o.panel.read_with(o.cx, |p, _| (p.drag.is_none(), p.row(other).unwrap().disabled)), (true, was), "{game:?}: let go");
    }
}

/// Ctrl + Z takes back one change at a time, a whole drag as one. Reset puts back what opened, and shows only while something is changed.
#[gpui::test]
fn changes_are_taken_back(cx: &mut TestAppContext) {
    for (game, name, a, b) in RARES {
        let mut o = styled(game, name, cx);
        let (a, b) = (row(&o, a), row(&o, b));
        let now = |o: &Open| o.panel.read_with(o.cx, |p, _| (super::super::edits::ticks(p.stats()), p.preset().filters.clone()));
        let undo = |o: &mut Open| { let done = o.panel.update(o.cx, |p, cx| p.undo_change(cx)); draw(o); done };
        let opened = now(&o);
        assert!(spot(&mut o, "tip-reset").is_none() && !undo(&mut o), "{game:?}: nothing changed yet");
        let mut seen = vec![opened.clone()];
        for id in [a, b] { let at = words(line(&mut o, id)); click(&mut o, at, MouseButton::Left); seen.push(now(&o)) }
        let picked = [a, b].into_iter().find(|id| o.panel.read_with(o.cx, |p, _| !p.row(*id).unwrap().disabled)).unwrap();
        let from = words(line(&mut o, picked));
        drag(&mut o, from, from + point(px(60.), px(0.)), MouseButton::Left);
        assert_ne!(now(&o), seen[2], "{game:?}");
        assert!(spot(&mut o, "tip-reset").is_some(), "{game:?}");
        let last = now(&o);
        for was in seen.iter().rev() { assert!(undo(&mut o), "{game:?}"); assert!(now(&o) == *was, "{game:?}") }
        assert!(!undo(&mut o) && spot(&mut o, "tip-reset").is_none(), "{game:?}: as it opened");
        // Reset, and that taken back.
        let at = words(line(&mut o, a));
        click(&mut o, at, MouseButton::Left);
        let changed = now(&o);
        assert!(changed != opened && last != opened, "{game:?}");
        let at = place(&mut o, "tip-reset").center();
        click(&mut o, at, MouseButton::Left);
        assert!(now(&o) == opened, "{game:?}: reset");
        assert!(undo(&mut o) && now(&o) == changed, "{game:?}: the reset taken back");
    }
}

/// The arrow beside the count: none, obvious, best, and what new checks start with. The two keys do the same, and nothing searches.
#[gpui::test]
fn the_menu_and_the_keys_tick_mods(cx: &mut TestAppContext) {
    use woke_price::filters::wanted::Start;
    for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareFocus")] {
        let mut o = styled(game, name, cx);
        let on = |o: &Open| o.panel.read_with(o.cx, |p, _| p.stats().iter().filter(|s| !s.head().disabled && s.head().hidden.is_none()).map(|s| s.head().stat_ref.clone()).collect::<Vec<_>>());
        let press = |o: &mut Open, what: &'static str| { let at = place(o, what).center(); click(o, at, MouseButton::Left); draw(o) };
        let best = on(&o);
        press(&mut o, "ticks");
        press(&mut o, "ticks-none");
        assert!(on(&o).is_empty(), "{name}");
        press(&mut o, "ticks-obvious");
        let obvious = on(&o);
        assert!(!obvious.is_empty() && obvious.len() < best.len(), "{name}: {obvious:?} of {best:?}");
        press(&mut o, "ticks-best");
        assert_eq!(on(&o), best, "{name}");

        let told: std::rc::Rc<std::cell::RefCell<Vec<woke_choices::Pick>>> = Default::default();
        let (tells, panel) = (told.clone(), o.panel.clone());
        let _heard = o.cx.update(|_, cx| cx.subscribe(&panel, move |_, e: &crate::PanelEvent, _| if let crate::PanelEvent::Picks(to) = e { tells.borrow_mut().extend(to.clone()) }));
        press(&mut o, "start-None");
        assert_eq!((told.borrow().clone(), on(&o).len()), (vec![woke_choices::Pick::Start(Start::Nothing)], 0), "{name}");

        for (is_best, to) in [(true, &best), (false, &vec![]), (true, &best)] {
            o.panel.update(o.cx, |p, cx| p.tick_key(is_best, cx));
            draw(&mut o);
            assert_eq!(&on(&o), to, "{name}");
        }
        assert!(o.panel.read_with(o.cx, |p, _| p.listings.is_none()), "{name}: not searched");
        // One Ctrl + Z for the last of them.
        assert!(o.panel.update(o.cx, |p, cx| p.undo_change(cx)) && on(&o).is_empty(), "{name}");
    }
}
/// How many of the best: set in the gear, on the open check at once, by its key too, and never under one.
#[gpui::test]
fn the_best_go_by_their_number(cx: &mut TestAppContext) {
    for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareFocus")] {
        let mut o = styled(game, name, cx);
        let mods = |o: &Open| o.panel.read_with(o.cx, |p, _| p.stats().iter().filter(|s| !s.head().disabled && s.head().hidden.is_none() && !s.head().frac_lead && s.head().tag != woke_price::FilterTag::Property).count());
        let press = |o: &mut Open, what: &'static str| { let at = place(o, what).center(); click(o, at, MouseButton::Left); draw(o) };
        o.panel.update(o.cx, |p, cx| p.set_picks(woke_choices::Pick::defaults(), cx));
        o.step("gear");
        draw(&mut o);
        // Its first click picks Best too.
        for most in [3, 2, 1, 1] {
            press(&mut o, "start-on-fewer");
            let p = o.panel.read_with(o.cx, |p, _| p.kit.player());
            assert_eq!((p.start, p.most, mods(&o)), (woke_price::filters::wanted::Start::Best, most, most), "{name}");
        }
        press(&mut o, "start-on-more");
        o.panel.update(o.cx, |p, cx| p.tick_key(false, cx));
        o.panel.update(o.cx, |p, cx| p.tick_key(true, cx));
        assert_eq!(mods(&o), 2, "{name}: by its key");
    }
}
/// With none ticked from the start the box ticks the best, not every mod.
#[gpui::test]
fn the_box_of_a_blank_start_ticks_the_best(cx: &mut TestAppContext) {
    for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareFocus")] {
        let mut o = styled(game, name, cx);
        let on = |o: &Open| o.panel.read_with(o.cx, |p, _| p.stats().iter().filter(|s| !s.head().disabled).map(|s| s.head().id).collect::<Vec<_>>());
        let best = on(&o);
        o.panel.update(o.cx, |p, cx| { for s in p.preset_mut().stats.iter_mut() { s.head_mut().disabled = true } p.changed(cx) });
        draw(&mut o);
        for to in [&best, &vec![], &best] {
            let at = place(&mut o, "all").center();
            click(&mut o, at, MouseButton::Left);
            assert_eq!(&on(&o), to, "{name}");
        }
    }
}

/// The gear's settings go on the open check at once, are told to the app, and go back to a new player's.
#[gpui::test]
fn the_gear_changes_the_open_check(cx: &mut TestAppContext) {
    use woke_choices::Pick;
    use woke_price::filters::types::CorruptedSearch;
    use woke_price::filters::wanted::{Kind, Start};
    for (game, name, state) in [(Game::Poe1, "rare-ring", "state-Match"), (Game::Poe2, "RareStaffSanctified", "state-Match")] {
        let mut o = styled(game, name, cx);
        let on = |o: &Open| o.panel.read_with(o.cx, |p, _| p.stats().iter().filter(|s| !s.head().disabled && s.head().hidden.is_none()).map(|s| s.head().stat_ref.clone()).collect::<Vec<_>>());
        let press = |o: &mut Open, what: &'static str| { let at = place(o, what).center(); click(o, at, MouseButton::Left); draw(o) };
        let told: std::rc::Rc<std::cell::RefCell<Vec<Pick>>> = Default::default();
        let (tells, panel) = (told.clone(), o.panel.clone());
        let _heard = o.cx.update(|_, cx| cx.subscribe(&panel, move |_, e: &crate::PanelEvent, _| if let crate::PanelEvent::Picks(to) = e { tells.borrow_mut().extend(to.clone()) }));
        o.panel.update(o.cx, |p, cx| p.set_picks(vec![Pick::Start(Start::Best), Pick::LikeMine(true)], cx));
        press(&mut o, "look");
        press(&mut o, "gear-defaults");
        let obvious = on(&o);
        assert!(!obvious.is_empty(), "{name}");
        let of = |o: &Open| o.panel.read_with(o.cx, |p, _| { let f = &p.preset().filters; (f.corrupted.unwrap().search, f.sanctified.is_some_and(|s| !s.disabled), f.trade.merchant_only, f.trade.currency.clone()) });
        assert_eq!(of(&o), (CorruptedSearch::Any, false, true, None), "{name}");
        // Life of the ring, and the levels of the staff.
        let (chip, kind) = if game == Game::Poe1 { ("kind-life", Kind::Life) } else { ("kind-levels", Kind::Levels) };
        press(&mut o, chip);
        assert_eq!(on(&o).len(), obvious.len() - 1, "{name}: {chip}");
        assert!(spot(&mut o, state).is_none(), "{name}: folded");
        press(&mut o, "fold-special");
        press(&mut o, state);
        press(&mut o, "currency-Divine");
        press(&mut o, "merchant-start");
        assert_eq!(of(&o), (CorruptedSearch::NotCorrupted, game == Game::Poe2, false, Some("divine".into())), "{name}");
        // What was set by hand on this check stays when the other of the two changes, and with the defaults it already has.
        o.panel.update(o.cx, |p, cx| { p.preset_mut().filters.trade.currency = Some("chaos".into()); p.changed(cx) });
        press(&mut o, "merchant-start");
        assert_eq!(of(&o).3.as_deref(), Some("chaos"), "{name}");
        press(&mut o, "merchant-start");
        press(&mut o, "start-on-None");
        assert!(on(&o).is_empty() && spot(&mut o, chip).is_none(), "{name}");
        for p in [Pick::Kind(kind, false), Pick::LikeMine(true), Pick::MerchantOnly(false), Pick::Start(Start::Nothing)] { assert!(told.borrow().contains(&p), "{name}: {p:?}") }
        press(&mut o, "gear-defaults");
        assert_eq!((on(&o), of(&o)), (obvious, (CorruptedSearch::Any, false, true, None)), "{name}");
        press(&mut o, "tab-tips");
        assert!(spot(&mut o, "gear-defaults").is_none(), "{name}");
    }
}
/// "Search again after a click": one search once the clicks rest, and none before the first.
#[gpui::test]
fn a_searched_check_can_search_again_by_itself(cx: &mut TestAppContext) {
    for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareFocus")] {
        let mut o = styled(game, name, cx);
        o.panel.update(o.cx, |p, cx| p.set_picks(vec![woke_choices::Pick::SearchAgain(true)], cx));
        let wait = |o: &mut Open| { o.cx.executor().advance_clock(std::time::Duration::from_millis(1000)); draw(o) };
        o.panel.update(o.cx, |p, cx| p.tick_key(false, cx));
        wait(&mut o);
        assert!(o.panel.read_with(o.cx, |p, _| p.listings.is_none()), "{name}");
        o.panel.update(o.cx, |p, cx| p.submit(cx));
        o.until("listings", |p, _| !p.can_search());
        o.panel.update(o.cx, |p, cx| p.tick_key(true, cx));
        assert!(o.panel.read_with(o.cx, |p, _| p.can_search()), "{name}: old");
        wait(&mut o);
        assert!(!o.panel.read_with(o.cx, |p, _| p.can_search()), "{name}: searched");
        o.panel.update(o.cx, |p, cx| p.tick_key(false, cx));
        wait(&mut o);
        assert!(o.panel.update(o.cx, |p, cx| p.undo_change(cx)));
        wait(&mut o);
        assert!(!o.panel.read_with(o.cx, |p, _| p.can_search()), "{name}: after Ctrl + Z too");
    }
}

/// The button after a DPS or a defence: its card comes on hover with "Worth divining" under 50%, and a click is the line's.
#[gpui::test]
fn how_good_its_rolls_are(cx: &mut TestAppContext) {
    for (game, text, chip, percent) in [
        (Game::Poe1, "Item Class: Body Armours\nRarity: Rare\nVengeance Guardian\nVaal Regalia\n--------\nQuality: +20% (augmented)\nEnergy Shield: 655 (augmented)\n--------\nItem Level: 86\n--------\n{ Prefix Modifier \"Unfaltering\" (Tier: 1) \u{2014} Energy Shield }\n102(101-110)% increased Energy Shield\n{ Prefix Modifier \"Incandescent\" (Tier: 1) \u{2014} Energy Shield }\n+92(91-100) to maximum Energy Shield\n", "divine-es", 10.),
        (Game::Poe2, "Item Class: Two Hand Swords\nRarity: Rare\nDragon Edge\nGreatsword\n--------\nQuality: +20% (augmented)\nPhysical Damage: 200-400 (augmented)\nCritical Hit Chance: 7.50%\nAttacks per Second: 1.10\n--------\nItem Level: 82\n--------\n{ Prefix Modifier \"Tyrannical\" (Tier: 2) \u{2014} Damage, Physical, Attack }\n160(155-165)% increased Physical Damage\n", "divine-phys", 50.),
    ] {
        let mut o = styled_text(game, text, cx);
        let (id, said) = o.panel.read_with(o.cx, |p, _| {
            let tip = woke_price::look::tooltip::tooltip(&p.data, &p.item, p.stats(), &[], false, false);
            let l = tip.lines().find(|l| l.divine.is_some()).expect("a number with rolls");
            (p.stats()[l.row.unwrap()].head().id, l.divine.as_ref().unwrap().percent)
        });
        assert!((said - percent).abs() <= 2., "{game:?}: {said}");
        let at = place(&mut o, chip).center();
        assert!(line(&mut o, id).contains(&at), "{game:?}: on its line");
        o.cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
        o.cx.executor().advance_clock(std::time::Duration::from_secs(2));
        draw(&mut o);
        place(&mut o, "divine-card");
        let on = |o: &Open| o.panel.read_with(o.cx, |p, _| !p.row(id).unwrap().disabled);
        let was = on(&o);
        click(&mut o, at, MouseButton::Left);
        assert_eq!(on(&o), !was, "{game:?}: a click is the line's");
    }
}

/// The ornament at the left of a glove's plate says something on hover, the same each time, and nothing on other items.
#[gpui::test]
fn the_plate_of_gloves(cx: &mut TestAppContext) {
    for (game, class, base, boots) in [(Game::Poe1, "Gloves", "Crusader Gloves", "Crusader Boots"), (Game::Poe2, "Gloves", "Blacksteel Gauntlets", "Rawhide Boots")] {
        let text = |class: &str, base: &str, end: &str| format!("Item Class: {class}\nRarity: Rare\nEntropy Clutches\n{base}\n--------\nItem Level: 82\n--------\n{{ Prefix Modifier \"Rotund\" (Tier: 3) \u{2014} Life }}\n+64(60-69) to maximum Life\n{end}");
        let roll = |o: &Open| o.panel.read_with(o.cx, |p, _| crate::tooltip_plate::rolled(&p.item));
        let mut o = styled_text(game, &text(class, base, ""), cx);
        let (at, plate) = (place(&mut o, "plate-end"), place(&mut o, "plate"));
        assert!(plate.contains(&at.origin) && plate.contains(&at.bottom_right()), "{game:?}");
        o.cx.simulate_mouse_move(at.center(), None, gpui::Modifiers::none());
        o.cx.executor().advance_clock(std::time::Duration::from_secs(2));
        draw(&mut o);
        place(&mut o, "plate-said");
        let first = roll(&o);
        assert!((3. ..=9.).contains(&first) && (first * 10.).fract() == 0., "{game:?}: {first}");
        let o = styled_text(game, &text(class, base, "--------\nNote: ~price 1 divine\n"), cx);
        assert_eq!(roll(&o), first, "{game:?}: with a price on it");
        let mut o = styled_text(game, &text("Boots", boots, ""), cx);
        assert!(spot(&mut o, "plate").is_some() && spot(&mut o, "plate-end").is_none(), "{game:?}: boots");
    }
}
