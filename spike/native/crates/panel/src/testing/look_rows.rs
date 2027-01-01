//! What the gear's Look has of its own, and the two settings that search and close by themselves. Every test is of both games.
use super::tooltip::{click, draw, place, spot, styled};
use super::*;
use gpui::{MouseButton, px};
use serde_json::json;
use woke_choices::{Pick, Ranges};

/// Tiers stand in the lines or wait for Alt, ranges leave the words, and lines come closer: each from the Look tab.
#[gpui::test]
fn the_look_changes_the_lines(cx: &mut TestAppContext) {
    for (game, name, words) in [(Game::Poe1, "rare-ring", "maximum Life"), (Game::Poe2, "RareRingResLife", "maximum Mana")] {
        let mut o = styled(game, name, cx);
        let id = o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head()).find(|f| f.text.contains(words) && !f.sources.is_empty() && f.sources.iter().all(|s| s.modifier.info.tier.is_some())).unwrap_or_else(|| panic!("no row {words}")).id.0);
        let (tier, line, says) = (format!("tip-tier-{id}"), format!("tip-row-{id}"), format!("words-{id}"));
        let press = |o: &mut Open, what: &str| { let at = place(o, what).center(); click(o, at, MouseButton::Left); draw(o) };
        let searched = |o: &Open| o.panel.read_with(o.cx, |p, _| p.body());
        let body = searched(&o);
        assert!(spot(&mut o, &tier).is_some(), "{name}: there from the start");
        // With Alt it is there once: beside the item, where there is room, or in the line.
        o.step("alt");
        draw(&mut o);
        assert!(spot(&mut o, &tier).is_some(), "{name}: with Alt too");
        o.step("alt=off");
        o.step("look");
        draw(&mut o);
        press(&mut o, "tiers-With Alt");
        assert!(spot(&mut o, &tier).is_none(), "{name}: waits for Alt");
        o.step("alt");
        draw(&mut o);
        assert!(spot(&mut o, &tier).is_some(), "{name}: with Alt");
        o.step("alt=off");
        draw(&mut o);
        press(&mut o, "tiers-Always");
        assert!(spot(&mut o, &tier).is_some(), "{name}: back");

        let wide = place(&mut o, &says).size.width;
        press(&mut o, "ranges-Off");
        let bare = place(&mut o, &says).size.width;
        assert!(bare < wide, "{name}: no range");
        press(&mut o, "ranges-Ticked");
        let on = o.panel.read_with(o.cx, |p, _| !p.row(woke_price::RowId(id)).unwrap().disabled);
        assert_eq!(place(&mut o, &says).size.width, if on { wide } else { bare }, "{name}");
        o.panel.update(o.cx, |p, cx| p.edit(cx, |p| p.tick(woke_price::RowId(id))));
        draw(&mut o);
        assert_eq!(place(&mut o, &says).size.width, if on { bare } else { wide }, "{name}: by its tick");
        o.panel.update(o.cx, |p, cx| p.edit(cx, |p| p.tick(woke_price::RowId(id))));
        draw(&mut o);

        let high = place(&mut o, &line).size.height;
        press(&mut o, "lines-Tight");
        assert_eq!(place(&mut o, &line).size.height, high - px(4.), "{name}");
        press(&mut o, "outline");
        let p = o.panel.read_with(o.cx, |p, _| p.kit.player());
        assert_eq!((p.tiers_always, p.ranges, p.tight, p.outline), (true, Ranges::Ticked, true, false), "{name}");
        assert_eq!(searched(&o), body, "{name}: none of it is searched");
    }
}

/// A rare waits for its mods unless that's switched on, and then only with something ticked.
#[gpui::test]
fn a_rare_can_search_at_once(cx: &mut TestAppContext) {
    for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareRingResLife")] {
        let o = styled(game, name, cx);
        let itself = |o: &Open| o.panel.read_with(o.cx, |p, _| p.searches_itself(false));
        assert!(!itself(&o), "{name}");
        o.panel.update(o.cx, |p, cx| p.set_picks(vec![Pick::RaresAtOnce(true)], cx));
        assert!(itself(&o), "{name}: on");
        o.panel.update(o.cx, |p, cx| p.tick_key(false, cx));
        assert!(!itself(&o), "{name}: nothing ticked");
    }
}

/// Only a trip the site allowed closes the check, and only with the setting on and the check not pinned.
#[gpui::test]
fn a_trip_closes_the_check(cx: &mut TestAppContext) {
    for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareRingResLife")] {
        for (on, pinned, allowed, closes) in [(false, false, true, false), (true, false, true, true), (true, true, true, false), (true, false, false, false)] {
            let site: Trade = Arc::new(move |_| json(200, json!({ "success": allowed })));
            let mut o = open(game, &item(game, name), site, |p, _| p, cx);
            let shut = std::rc::Rc::new(std::cell::Cell::new(false));
            let (panel, to) = (o.panel.clone(), shut.clone());
            let _heard = o.cx.update(|_, cx| cx.subscribe(&panel, move |_, e: &crate::PanelEvent, _| if matches!(e, crate::PanelEvent::Close) { to.set(true) }));
            o.panel.update(o.cx, |p, cx| { p.pinned = pinned; p.set_picks(vec![Pick::TravelShuts(on)], cx); p.travel("a-pass", cx) });
            o.until("the site's answer", |p, _| p.market.as_ref().unwrap().client.trips().get("a-pass").is_some_and(|t| t != woke_net::travel::Trip::Sending));
            draw(&mut o);
            assert_eq!(shut.get(), closes, "{name}: on {on}, pinned {pinned}, allowed {allowed}");
        }
    }
}

/// A mod without a number: its tier stands clear of the x that takes it away, and a press on it opens no box.
#[gpui::test]
fn a_tier_leaves_the_x_alone(cx: &mut TestAppContext) {
    let deadly = item(Game::Poe1, "map-rare-t16-deadly").replace("\"Twinned\" }", "\"Twinned\" (Tier: 1) }");
    for (game, name, text) in [(Game::Poe1, "a map with Twinned", deadly), (Game::Poe1, "rare-body-armour-tiers", item(Game::Poe1, "rare-body-armour-tiers")), (Game::Poe2, "RareBodySanctified", item(Game::Poe2, "RareBodySanctified")), (Game::Poe2, "RareSpear", item(Game::Poe2, "RareSpear"))] {
        let mut seen = 0;
        let mut o = super::tooltip::styled_text(game, &text, cx);
        let rows = o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| (s.head().id.0, s.head().roll.is_some())).collect::<Vec<_>>());
        for (id, rolls) in rows {
            let Some(at) = spot(&mut o, &format!("tip-row-{id}")) else { continue };
            o.cx.simulate_mouse_move(at.center(), None, gpui::Modifiers::none());
            draw(&mut o);
            let (Some(tier), Some(x)) = (spot(&mut o, &format!("tip-tier-{id}")), spot(&mut o, &format!("tip-remove-{id}"))) else { continue };
            assert!(tier.right() <= x.left() || x.right() <= tier.left(), "{name} {id}: {tier:?} over {x:?}");
            if rolls { continue }
            seen += 1;
            click(&mut o, tier.center(), MouseButton::Left);
            assert!(o.panel.read_with(o.cx, |p, _| p.tooltip.pop.is_none()), "{name} {id}: no box");
        }
        assert!(seen > 0 || !matches!(name, "a map with Twinned" | "RareBodySanctified"), "{name}: no mod without a number was seen");
    }
}

/// Another item in the same window before the site answers: that check stays.
#[gpui::test]
fn a_trip_leaves_another_check_open(cx: &mut TestAppContext) {
    for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareRingResLife")] {
        for other in [false, true] {
            let mut o = open(game, &item(game, name), Arc::new(move |_| json(200, json!({ "success": true }))), |p, _| p, cx);
            let shut = std::rc::Rc::new(std::cell::Cell::new(false));
            let (panel, to) = (o.panel.clone(), shut.clone());
            let _heard = o.cx.update(|_, cx| cx.subscribe(&panel, move |_, e: &crate::PanelEvent, _| if matches!(e, crate::PanelEvent::Close) { to.set(true) }));
            o.panel.update(o.cx, |p, cx| {
                p.set_picks(vec![Pick::TravelShuts(true)], cx);
                p.travel("a-pass", cx);
                if other { p.item = Arc::new((*p.item).clone()) } else { p.back_again(cx) }
            });
            o.until("the site's answer", |p, _| p.market.as_ref().unwrap().client.trips().get("a-pass").is_some_and(|t| t != woke_net::travel::Trip::Sending));
            draw(&mut o);
            assert!(!shut.get(), "{name}, other {other}");
        }
    }
}

/// A tablet's mods go by the same two settings (PoE 2 only).
#[gpui::test]
fn a_tablet_follows_the_look(cx: &mut TestAppContext) {
    let mut o = styled(Game::Poe2, "TabletRareRemnant", cx);
    let tiers = |o: &mut Open| (0..4).filter(|i| spot(o, &format!("tablet-tier-{i}")).is_some()).count();
    assert!(tiers(&mut o) > 0, "there from the start");
    o.panel.update(o.cx, |p, cx| p.set_picks(vec![Pick::TiersAlways(false)], cx));
    draw(&mut o);
    assert_eq!(tiers(&mut o), 0, "waits for Alt");
    o.step("alt");
    draw(&mut o);
    assert!(tiers(&mut o) > 0, "with Alt");
}

/// "Fractured mods" on the open check: its ticks and its base go along, and an item without one is left as it was set.
#[gpui::test]
fn the_open_check_follows_fractured_mods(cx: &mut TestAppContext) {
    use woke_price::filters::wanted::Fractured;
    for (game, name, plain) in [(Game::Poe1, "rare-body-fractured-fire-res", "rare-ring"), (Game::Poe2, "NewExplicitTypeDefinitions", "RareRingResLife")] {
        let o = styled(game, name, cx);
        let now = |o: &Open| o.panel.read_with(o.cx, |p, _| (p.stats().iter().any(|s| s.head().frac_lead && !s.head().disabled), p.preset().filters.search_relaxed.as_ref().unwrap().disabled));
        for to in [Fractured::Never, Fractured::Always, Fractured::Never, Fractured::Good] {
            o.panel.update(o.cx, |p, cx| p.set_picks(vec![Pick::Fractured(to)], cx));
            let on = to != Fractured::Never;
            assert_eq!(now(&o), (on, on), "{name} {to:?}");
        }
        let o = styled(game, plain, cx);
        o.panel.update(o.cx, |p, cx| p.edit(cx, |p| { p.clear_all(); }));
        let body = o.panel.read_with(o.cx, |p, _| p.body());
        o.panel.update(o.cx, |p, cx| p.set_picks(vec![Pick::Fractured(Fractured::Never)], cx));
        assert_eq!(o.panel.read_with(o.cx, |p, _| p.body()), body, "{plain}: as it was");
    }
}

/// Always there, the tiers stand where Alt shows them: beside the item, or at the left of the line without room for that.
/// Alt moves neither them nor the words.
#[gpui::test]
fn alt_leaves_the_tiers_where_they_are(cx: &mut TestAppContext) {
    for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareRingResLife")] {
        for room in [true, false] {
            let mut o = styled(game, name, cx);
            let item = place(&mut o, "item");
            if !room { o.cx.simulate_resize(gpui::size(item.right() + px(20.), px(1800.))); draw(&mut o); draw(&mut o) }
            let item = place(&mut o, "item");
            let ids = o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head().id.0).collect::<Vec<_>>());
            let all = |o: &mut Open| ids.iter().map(|id| (spot(o, &format!("tip-tier-{id}")), spot(o, &format!("words-{id}")))).collect::<Vec<_>>();
            let was = all(&mut o);
            assert!(was.iter().any(|s| s.0.is_some()), "{name}, room {room}: there");
            for (tier, words) in was.iter().filter_map(|s| s.0.zip(s.1)) {
                if room { assert!(tier.right() <= item.left() || tier.left() >= item.right(), "{name}: beside the item, {tier:?}") } else { assert!(tier.left() >= item.left() && tier.right() <= words.left(), "{name}: left of its words, {tier:?} {words:?}") }
            }
            for step in ["alt", "alt=off"] { o.step(step); draw(&mut o); assert_eq!(all(&mut o).iter().map(|s| (s.0.map(|b| b.left()), s.1.map(|b| b.left()))).collect::<Vec<_>>(), was.iter().map(|s| (s.0.map(|b| b.left()), s.1.map(|b| b.left()))).collect::<Vec<_>>(), "{name}, room {room}, {step}") }
        }
    }
}
