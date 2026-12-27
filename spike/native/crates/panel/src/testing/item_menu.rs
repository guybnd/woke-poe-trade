//! Names in the window, and the menu of what they stand for.
use super::*;
use crate::item_menu::Named;
use gpui::px;

fn a_name_has_its_items_menu(game: Game, check: &str, names: &[(Named, &str, bool)], cx: &mut TestAppContext) {
    let o = open(game, &item(game, check), empty(), |p, _| p, cx);
    for (name, plate, priced) in names {
        o.panel.update(o.cx, |p, cx| { p.item_menu = None; p.open_name_menu(name, gpui::point(px(40.), px(40.)), cx) });
        o.cx.run_until_parked();
        o.panel.read_with(o.cx, |p, _| {
            let e = p.item_menu.as_ref().and_then(|m| m.item.as_ref()).unwrap_or_else(|| panic!("no menu for {plate}"));
            assert_eq!((e.plate.as_str(), e.check.is_some()), (*plate, *priced));
        });
    }
    o.panel.update(o.cx, |p, cx| { p.item_menu = None; p.open_name_menu(&Named::Item("Nothing Of The Kind".into()), Default::default(), cx) });
    assert!(o.panel.read_with(o.cx, |p, _| p.item_menu.is_none()));
}

#[gpui::test]
fn a_name_has_its_items_menu_poe1(cx: &mut TestAppContext) {
    let of = |n: &str| Named::Item(n.into());
    a_name_has_its_items_menu(Game::Poe1, "rare-ring", &[
        (of("Headhunter"), "Rarity: Unique\nHeadhunter", true), (of("Enlighten Support"), "Rarity: Gem\nEnlighten Support", true),
        (of("Craicic Croaker"), "Rarity: Normal\nCraicic Croaker", true), (Named::Room("Locus of Corruption (Tier 3)".into()), "Rarity: Normal\nLocus of Corruption (Tier 3)", false),
    ], cx)
}
