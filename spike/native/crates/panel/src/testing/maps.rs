//! The box a map is searched by, and what follows a waystone's tier.
use super::*;
use crate::numbers::{Num, NumberBox};
use woke_price::{AddedModKind, CorruptedSearch};
use woke_price::maps::board::Facts;

fn blank<'a>(game: Game, cx: &'a mut TestAppContext) -> Open<'a> {
    let name = if game == Game::Poe2 { "Waystone (Tier 15)" } else { "Map" };
    let sent = serde_json::json!({ "rawText": "VIRTUAL_ITEM", "info": { "refName": name, "namespace": "ITEM", "unique": null } });
    open_made(game, |data| crate::by_name::asked(data, "VIRTUAL_ITEM", &sent).unwrap(), empty(), |p, _| p, cx)
}

fn board(o: &Open) -> std::rc::Rc<Facts> { o.panel.read_with(o.cx, |p, _| p.maps.board.clone().expect("the box")) }

fn press(o: &mut Open, what: &'static str) {
    let at = o.cx.debug_bounds(what).unwrap_or_else(|| panic!("no {what}")).center();
    o.cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
    o.cx.simulate_click(at, gpui::Modifiers::none());
    o.cx.run_until_parked();
}

/// Picked in Ctrl search it opens on the box, and every part of it does its work.
fn a_blank_one_can_be_filled(game: Game, cx: &mut TestAppContext) {
    let mut o = blank(game, cx);
    o.cx.simulate_resize(gpui::size(gpui::px(520.), gpui::px(1400.)));
    o.cx.run_until_parked();
    let poe2 = game == Game::Poe2;
    // PoE 2 starts with no farming button.
    if poe2 { assert!(o.cx.debug_bounds("farm-0").is_none()); o.step("map=tile=Rarity"); o.step("map=save=Rare") }
    for part in ["map-board", "farm-0", "save-template", "add-map-mod", "my-unwanted", "many-mods"] { assert!(o.cx.debug_bounds(part).is_some(), "{part}") }
    assert!(o.cx.debug_bounds("map-head").is_none() && o.cx.debug_bounds("mod-list").is_none());
    // A saved one is lit once saved, and there it goes off with a press.
    if poe2 { press(&mut o, "farm-0"); assert!(board(&o).tiles.iter().all(|t| !t.on)) }
    press(&mut o, "farm-0");
    assert!(board(&o).farms[0].on && board(&o).tiles.iter().any(|t| t.on));
    // The buttons are one joined bar, and a number is one line, asked for or not.
    let mut at = |what: &'static str| o.cx.debug_bounds(what).unwrap_or_else(|| panic!("no {what}"));
    let (bar, first, save) = (at(if poe2 { "farm-bar-1" } else { "farm-bar-0" }), at("farm-0"), at("save-template"));
    assert!(first.origin.y == save.origin.y && bar.contains(&first.center()) && bar.contains(&save.center()));
    for label in ["Rarity", "Pack"] { assert!(at(label).size.height <= gpui::px(27.), "{label}: {:?}", at(label)) }
    // The list stays open while mods are put on both sides, with the numbers in sight.
    press(&mut o, "add-map-mod");
    assert!(o.cx.debug_bounds("mod-list").is_some() && o.cx.debug_bounds("farm-0").is_none() && o.cx.debug_bounds("Rarity").is_some());
    // It goes by the number searched for; in PoE 1 by name.
    assert_eq!(o.cx.debug_bounds("listed-adds-0").is_some(), poe2);
    press(&mut o, "mod-sort-1");
    assert_eq!(o.panel.read_with(o.cx, |p, _| p.maps.picking.as_ref().map(|p| p.sort())), Some(woke_price::maps::catalog::Sort::of(poe2)[1]));
    press(&mut o, "listed-set-0");
    press(&mut o, "listed-set-3");
    assert_eq!((board(&o).must.len(), board(&o).never.len()), (1, 1));
    assert!(o.cx.debug_bounds("mod-list").is_some());
    // The other button moves it, the cross takes it out.
    press(&mut o, "must-set-1");
    assert_eq!((board(&o).must.len(), board(&o).never.len()), (0, 2));
    press(&mut o, "never-drop-0");
    assert_eq!(board(&o).never.len(), 1);
    press(&mut o, "shut-list");
    press(&mut o, "many-mods");
    assert_eq!((board(&o).many, o.panel.read_with(o.cx, |p, _| p.preset().filters.corrupted.unwrap().search)), (Some(true), CorruptedSearch::Any));
    o.step("map=save=Mine");
    let b = board(&o);
    assert!(b.farms.last().unwrap().on && b.farms.last().unwrap().name == "Mine");
    if poe2 { press(&mut o, "farm-1") } else { o.step("map=goal=Any") }
    assert!(poe2 || board(&o).farms.iter().any(|f| f.on));
    assert_eq!((board(&o).never.len(), board(&o).many), (1, Some(true)), "what you put in by hand stays");
    o.step("map=goal=Mine");
    assert_eq!((board(&o).never.len(), board(&o).many), (1, Some(true)));
}

#[gpui::test]
fn a_blank_one_can_be_filled_poe1(cx: &mut TestAppContext) { a_blank_one_can_be_filled(Game::Poe1, cx) }

/// A mod rated while the list shows the unwanted ones joins it, and one click puts it in Never.
fn rating_reaches_the_list(game: Game, cx: &mut TestAppContext) {
    let mut o = blank(game, cx);
    o.step("map=list=Rated bad");
    let before = board(&o).unwanted.0;
    o.step("map=bad=Chilled Ground");
    assert_eq!(board(&o).unwanted, (before + 1, before + 1));
    o.step("map=unwanted");
    let b = board(&o);
    assert!(b.unwanted.1 == 0 && b.never.iter().any(|r| r.text.contains("Chilled Ground")));
    let all = o.panel.read_with(o.cx, |p, _| p.preset().filters.added_mods.iter().all(|m| m.kind == AddedModKind::Explicit && !m.trade_id.is_empty()));
    assert!(all && b.must.is_empty());
}

#[gpui::test]
fn rating_reaches_the_list_poe1(cx: &mut TestAppContext) { rating_reaches_the_list(Game::Poe1, cx) }

/// A clean Tier 15 raised to 16 looks for Tier 16s, which are all corrupted.
#[gpui::test]
fn the_name_and_the_corrupted_chip_follow_the_tier(cx: &mut TestAppContext) {
    let text = item(Game::Poe2, "RareWaystoneT15Corrupted").replace('\r', "");
    let clean = text.trim_end().trim_end_matches("--------\nCorrupted").to_owned();
    for (text, below) in [(clean, CorruptedSearch::NotCorrupted), (text, CorruptedSearch::Any)] {
        let o = open(Game::Poe2, &text, empty(), |p, _| p, cx);
        let says = |o: &Open| o.panel.read_with(o.cx, |p, _| (p.heading().to_string(), p.preset().filters.corrupted.unwrap().search));
        assert_eq!(says(&o), ("Waystone (Tier 15)".into(), below));
        let tier = NumberBox::Head(Num::MapTier, false);
        // 17 is over the highest there is.
        for (typed, name, corrupted) in [(17., "Waystone (Tier 16)", CorruptedSearch::Any), (3., "Waystone (Tier 3)", below)] {
            o.panel.update(o.cx, |p, cx| p.set_number(tier, Some(typed), cx));
            assert_eq!(says(&o), (name.into(), corrupted));
        }
        o.panel.update(o.cx, |p, cx| p.switch_num(Num::MapTier, cx));
        assert_eq!(says(&o), ("Waystone".into(), below));
    }
}
