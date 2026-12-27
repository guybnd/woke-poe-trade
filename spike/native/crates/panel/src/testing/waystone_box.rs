//! The box of a map or a waystone: its numbers, the one search, what's offered.
use super::*;
use woke_price::maps::board::Facts;

fn board(o: &Open) -> std::rc::Rc<Facts> { o.panel.read_with(o.cx, |p, _| p.maps.board.clone().expect("the box")) }
fn blank<'a>(game: Game, cx: &'a mut TestAppContext) -> Open<'a> {
    let name = if game == Game::Poe2 { "Waystone (Tier 15)" } else { "Map" };
    let sent = serde_json::json!({ "rawText": "VIRTUAL_ITEM", "info": { "refName": name, "namespace": "ITEM", "unique": null } });
    open_made(game, |data| crate::by_name::asked(data, "VIRTUAL_ITEM", &sent).unwrap(), empty(), |p, _| p, cx)
}
fn drag(o: &mut Open, from: gpui::Point<gpui::Pixels>, by: f32) {
    let (left, none) = (gpui::MouseButton::Left, gpui::Modifiers::none());
    o.cx.simulate_mouse_move(from, None, none);
    o.cx.simulate_mouse_down(from, left, none);
    for part in [0.5, 1.] { o.cx.simulate_mouse_move(from + gpui::point(gpui::px(by * part), gpui::px(0.)), left, none) }
    o.cx.simulate_mouse_up(from + gpui::point(gpui::px(by), gpui::px(0.)), left, none);
    o.cx.run_until_parked();
}
/// A number drags past the map's own, on from off too; few values go slower. A press on Search bulk's number searches, a drag changes it.
fn numbers_drag(game: Game, name: &str, label: &'static str, cx: &mut TestAppContext) {
    let mut o = open(game, &item(game, name), empty(), |p, _| p, cx);
    o.cx.simulate_resize(gpui::size(gpui::px(crate::WIDTH), gpui::px(1400.)));
    o.cx.run_until_parked();
    assert!(o.panel.read_with(o.cx, |p, _| p.searches().len() == 1), "no Pseudo and Bulk");
    let tile = |o: &Open, l: &str| board(o).tiles.iter().find(|t| t.label == l).cloned().unwrap();
    let end = |o: &mut Open, l: &'static str| { let b = o.cx.debug_bounds(l).unwrap(); b.bottom_right() - gpui::point(gpui::px(22.), gpui::px(11.)) };
    let was = tile(&o, label);
    let from = if was.on { was.min.unwrap() } else { was.value.unwrap() };
    let at = end(&mut o, label);
    drag(&mut o, at, 160.);
    assert_eq!((tile(&o, label).on, tile(&o, label).min), (true, Some(from + 40.)), "{game:?}");
    if game == Game::Poe2 {
        let at = end(&mut o, "Revives");
        drag(&mut o, at, 60.);
        assert_eq!(tile(&o, "Revives").min, Some(3.));
        drag(&mut o, at, 400.);
        assert_eq!(tile(&o, "Revives").min, Some(6.));
    }
    let at = o.cx.debug_bounds("bulk-least").unwrap().center();
    drag(&mut o, at, 36.);
    assert_eq!(o.panel.read_with(o.cx, |p, _| (p.kit.maps.bulk_least(), p.listings.is_some())), (8, false), "{game:?}");
    o.cx.simulate_click(at, gpui::Modifiers::none());
    o.until("the search", |p, _| p.settled() && p.is_bulk());
    // Nothing was found: it says what to lower.
    o.cx.run_until_parked();
    assert!(o.cx.debug_bounds("lower-first").is_some(), "{game:?}");
}
#[gpui::test]
fn numbers_drag_poe1(cx: &mut TestAppContext) { numbers_drag(Game::Poe1, "map-rare-t16-330", "Drops", cx) }
#[gpui::test]
fn numbers_drag_poe2(cx: &mut TestAppContext) { numbers_drag(Game::Poe2, "RareWaystoneT15Corrupted", "Waystones", cx) }

/// A white one opened on Bulk, the switch that's gone: it asks for nothing but the map.
fn a_white_one_opens_plain(game: Game, text: &str, cx: &mut TestAppContext) {
    let o = open(game, text, empty(), |p, _| p, cx);
    assert_eq!(o.panel.read_with(o.cx, |p, _| (p.searches(), p.maps.plain)), (vec!["filters.preset_pseudo"], false), "{game:?}");
    assert!(board(&o).tiles.iter().all(|t| !t.on), "{game:?}");
    assert_eq!(board(&o).must.len() + board(&o).never.len(), 0, "{game:?}");
}
#[gpui::test]
fn a_white_one_opens_plain_poe1(cx: &mut TestAppContext) { a_white_one_opens_plain(Game::Poe1, "Item Class: Maps\nRarity: Normal\nMap (Tier 16)\n--------\nMap Tier: 16\n--------\nItem Level: 84\n", cx) }
#[gpui::test]
fn a_white_one_opens_plain_poe2(cx: &mut TestAppContext) { a_white_one_opens_plain(Game::Poe2, "Item Class: Waystones\nRarity: Normal\nWaystone (Tier 15)\n--------\nWaystone Tier: 15\n--------\nItem Level: 79\n", cx) }

/// A Tier 16 can't have eight mods: not offered there.
#[gpui::test]
fn eight_mods_is_not_offered_on_a_tier_16(cx: &mut TestAppContext) {
    let mut o = blank(Game::Poe2, cx);
    assert!(o.cx.debug_bounds("many-mods").is_some());
    o.panel.update(o.cx, |p, cx| p.set_number(crate::numbers::NumberBox::Head(crate::numbers::Num::MapTier, false), Some(16.), cx));
    o.cx.run_until_parked();
    assert!(o.cx.debug_bounds("many-mods").is_none());
}
