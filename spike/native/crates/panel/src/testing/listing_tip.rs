//! Pointing at a listing: its item's tooltip, and whose it is at its time.
use super::*;
use gpui::{Modifiers, MouseButton, VisualTestContext, point, px, size};
use serde_json::{Value, json};
use std::sync::Mutex;

/// Eighteen by one seller each, but the fourth, fifth and sixth are one's.
fn who(i: usize) -> String { format!("{}#1234", if (3..6).contains(&i) { "Trio".into() } else { format!("Seller{i}") }) }

fn sells(kind: Value) -> Trade { sells_each(move |_| kind.clone()) }
fn sells_each(kind: impl Fn(usize) -> Value + Send + Sync + 'static) -> Trade {
    Arc::new(move |req| {
        if req.path.contains("/search/") { return json(200, json!({ "id": "Q", "total": 18, "result": (0..18).map(|i| format!("row{i}")).collect::<Vec<_>>() })) }
        let Some(ids) = req.path.split("/fetch/").nth(1) else { return json(200, json!({})) };
        json(200, json!({ "result": ids.split('?').next().unwrap().split(',').map(|id| {
            let i: usize = id[3..].parse().unwrap();
            let mut row = json!({ "id": id, "item": kind(i), "listing": { "indexed": "2026-12-24T01:00:00Z", "hideout_token": format!("pass-{id}"), "price": { "type": "~price", "amount": i + 1, "currency": "divine" },
                "account": { "name": who(i), "lastCharacterName": id, "online": { "league": "Standard" } }, "whisper": format!("@{id} hi") } });
            // Bought with a fee: only such a line has a door.
            if i == 1 { row["listing"]["fee"] = json!(1) }
            row
        }).collect::<Vec<_>>() }))
    })
}

fn draw(cx: &mut VisualTestContext) { for _ in 0..2 { cx.run_until_parked(); cx.update(|w, cx| { w.refresh(); w.draw(cx).clear(cx) }) } }

#[gpui::test]
fn every_listing_says_what_and_whose_poe1(cx: &mut TestAppContext) {
    let sent = Arc::new(Mutex::new(vec![]));
    let (site, asked) = (sells(unique(json!([]))), sent.clone());
    let site: Trade = Arc::new(move |req| {
        if !req.path.ends_with("/whisper") { return site(req) }
        asked.lock().unwrap().push(req.body.clone().unwrap());
        json(200, json!({ "success": true }))
    });
    let mut o = open(Game::Poe1, &item(Game::Poe1, "rare-ring"), site, |p, _| p, cx);
    super::super::item_tip::set_data_root(public());
    super::super::related::read_tips(&o.panel.read_with(o.cx, |p, _| p.data.clone()));
    o.cx.simulate_resize(size(px(1500.), px(1600.)));
    o.step("search");
    o.until("the listings", |p, _| p.listings.as_ref().is_some_and(|l| l.lines() >= 10));
    o.panel.update(o.cx, |p, cx| p.open_sellers(cx));
    draw(o.cx);
    let n = o.panel.read_with(o.cx, |p, _| p.listings.as_ref().unwrap().lines());
    let place = |o: &mut Open, what: &str, i: usize| { let id: &'static str = format!("{what}-{i}").leak(); o.cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} isn't drawn")) };
    let mut wrong = vec![];
    // Straight from line to line, down and then by jumps, each in the next column; a frame between, or none.
    for (k, i) in (0..n).chain((0..n).map(|i| i * 7 % n)).enumerate() {
        let (column, frame) = (["price", "way", "middle", "time"][k % 4], k % 3 > 0);
        let row = place(&mut o, "listing", i);
        let at = match column {
            "price" => point(row.left() + px(20.), row.center().y),
            "way" => place(&mut o, "way", i).center(),
            "middle" => row.center(),
            _ => place(&mut o, "listed", i).center(),
        };
        o.cx.simulate_mouse_move(at, None, Modifiers::none());
        if frame { draw(o.cx) }
        o.cx.executor().advance_clock(Duration::from_millis(700));
        draw(o.cx);
        if o.cx.debug_bounds("item-tip").is_none() { wrong.push(format!("step {k}, {column}, frame {frame}: no tooltip on line {i}")) }
        let lit = o.panel.read_with(o.cx, |p, _| p.listings.as_ref().unwrap().lit().map(str::to_owned));
        if lit != Some(who(i)) { wrong.push(format!("step {k}, {column}, frame {frame}: line {i} says {lit:?}, not {}", who(i))) }
        for (what, id) in [("the row", format!("seller-{i}")), ("the tooltip", "tip-seller".into())] {
            if o.cx.debug_bounds(id.leak()).is_none() { wrong.push(format!("step {k}, {column}, frame {frame}: {what} doesn't name line {i}'s seller")) }
        }
    }
    assert!(wrong.is_empty(), "{} wrong\n{}", wrong.len(), wrong.iter().take(30).cloned().collect::<Vec<_>>().join("\n"));
    let tip = |o: &mut Open| { o.cx.executor().advance_clock(Duration::from_millis(900)); draw(o.cx); o.cx.debug_bounds("item-tip").is_some() };
    let over = |o: &Open| o.panel.read_with(o.cx, |p, _| p.listings.as_ref().unwrap().over);
    // After a turn of the wheel with the mouse at rest: another line's, with no move of the mouse.
    o.cx.simulate_resize(size(px(1500.), px(600.)));
    draw(o.cx);
    for from in [0, 2, 4] {
        let at = place(&mut o, "listing", from).center();
        o.cx.simulate_mouse_move(at, None, Modifiers::none());
        assert!(tip(&mut o), "line {from}");
        let was = place(&mut o, "listing", from);
        o.cx.simulate_event(gpui::ScrollEvent { position: at, delta: gpui::ScrollDelta::Pixels(point(px(0.), -was.size.height * 2.)), ..Default::default() });
        draw(o.cx);
        assert_ne!(place(&mut o, "listing", from), was, "it scrolled");
        assert!(tip(&mut o), "no tooltip after a scroll from line {from}");
        let now = over(&o).unwrap();
        assert!(now != from && place(&mut o, "listing", now).contains(&at), "over {now}");
    }
    // A refresh puts other lines under the mouse, and the window may have been left.
    o.panel.update(o.cx, |p, cx| p.refresh(cx));
    o.until("the listings again", |p, _| p.listings.as_ref().is_some_and(|l| l.lines() >= 10));
    draw(o.cx);
    for i in [1, 2, 4] {
        let at = place(&mut o, "listing", i).center();
        o.cx.simulate_mouse_move(at, None, Modifiers::none());
        assert!(tip(&mut o) && over(&o) == Some(i), "line {i} after a refresh");
        if i == 1 { o.cx.deactivate_window() }
    }
    // Travel clicked: it sends that line's own pass, once. Then the next line.
    let way = place(&mut o, "way", 1);
    let door = point(way.left() + px(10.), way.center().y);
    o.cx.simulate_mouse_move(door, None, Modifiers::none());
    o.cx.simulate_click(door, Modifiers::none());
    o.until("the trip", |_, _| !sent.lock().unwrap().is_empty());
    assert_eq!(*sent.lock().unwrap(), [json!({ "token": "pass-row1" }).to_string()]);
    let at = place(&mut o, "listing", 2).center();
    o.cx.simulate_mouse_move(at, None, Modifiers::none());
    assert!(tip(&mut o), "the line after a click on Travel");
    // A middle click copies that line's whisper.
    o.cx.simulate_mouse_down(at, MouseButton::Middle, Modifiers::none());
    assert_eq!(o.cx.read_from_clipboard().and_then(|c| c.text()).as_deref(), Some("@row2 hi"));
    assert_eq!(o.note().as_deref(), Some("Whisper to row2 copied"));
    // Off the list nothing stays.
    o.cx.simulate_mouse_move(point(px(1400.), px(1500.)), None, Modifiers::none());
    draw(o.cx);
    assert!(o.cx.debug_bounds("item-tip").is_none() && o.panel.read_with(o.cx, |p, _| p.listings.as_ref().unwrap().lit().is_none()), "gone with the mouse");
}

fn unique(sockets: Value) -> Value { json!({ "frameType": 3, "rarity": "Unique", "name": "Lochtonial Caress", "typeLine": "Tempered Mitts", "baseType": "Tempered Mitts", "ilvl": 80, "identified": true, "sockets": sockets, "explicitMods": ["12% increased Skill Speed", "+24 to Armour", "+53 to maximum Life"] }) }

/// In the item tooltip style the listings come in one after another, once; in the usual one they are just there.
#[gpui::test]
fn listings_come_in_one_after_another(cx: &mut TestAppContext) {
    for tooltip in [true, false] {
        let mut o = open(Game::Poe1, &item(Game::Poe1, "rare-ring"), sells(unique(json!([]))), |p, _| p, cx);
        o.cx.simulate_resize(size(px(700.), px(1600.)));
        if tooltip { o.step("tooltip") }
        draw(o.cx);
        o.step("search");
        o.until("the listings", |p, _| p.listings.as_ref().is_some_and(|l| l.lines() > 5));
        draw(o.cx);
        o.cx.update(|w, cx| w.show_at(std::time::Duration::ZERO, cx));
        assert_eq!(o.cx.update(|w, _| w.is_moving()), tooltip);
        for _ in 0..12 { o.cx.executor().advance_clock(std::time::Duration::from_millis(50)); draw(o.cx); o.cx.update(|w, cx| w.show_at(std::time::Duration::ZERO, cx)) }
        assert!(!o.cx.update(|w, _| w.is_moving()), "they came");
    }
}

/// A higher number: the listings under it fold away between the others and are gone; a lower one brings them back.
#[gpui::test]
fn listings_that_no_longer_fit_fold_away(cx: &mut TestAppContext) {
    use woke_price::FilterOrGroup;
    let ring = |i: usize| json!({ "frameType": 2, "rarity": "Rare", "name": "Woe Loop", "typeLine": "Two-Stone Ring", "baseType": "Two-Stone Ring", "ilvl": 84, "identified": true, "explicitMods": [format!("+{} to maximum Life", 40 + 2 * i)] });
    for tooltip in [true, false] {
        let mut o = open(Game::Poe1, &item(Game::Poe1, "rare-ring"), sells_each(ring), |p, _| p, cx);
        o.cx.simulate_resize(size(px(700.), px(1800.)));
        if tooltip { o.step("tooltip") }
        let least = |o: &mut Open, v: f64| {
            o.panel.update(o.cx, |p, cx| {
                let f = p.preset_mut().stats.iter_mut().find_map(|s| match s { FilterOrGroup::Row(f) if f.text.contains("maximum Life") => Some(f), _ => None }).unwrap();
                f.disabled = false;
                if let Some(r) = &mut f.roll { (r.min, r.max) = (Some(v), None) }
                p.changed(cx);
            });
            draw(o.cx);
        };
        let lines = |o: &Open| o.panel.read_with(o.cx, |p, _| p.listings.as_ref().unwrap().lines());
        let folds = |o: &mut Open| o.cx.debug_bounds("listing-leaves").map(|b| b.size.height);
        let wait = |o: &mut Open, ms: u64| { o.cx.executor().advance_clock(std::time::Duration::from_millis(ms)); draw(o.cx) };
        least(&mut o, 30.);
        o.step("search");
        // Both pages of them, two sellers short.
        o.until("the listings", |p, _| p.listings.as_ref().is_some_and(|l| l.lines() == 16));
        wait(&mut o, 1000);
        let all = lines(&o);
        least(&mut o, 47.);
        assert!(lines(&o) < all && lines(&o) > 0, "{} of {all}, {}", lines(&o), o.panel.read_with(o.cx, |p, _| match p.listings.as_ref().unwrap().now { woke_net::table::local::Results::Current => "current", woke_net::table::local::Results::Stale => "stale", _ => "narrowed" }));
        let high = folds(&mut o);
        assert_eq!(high.is_some(), tooltip, "between the others for now");
        wait(&mut o, 100);
        assert!(!tooltip || folds(&mut o) < high, "smaller and smaller");
        wait(&mut o, 400);
        assert!(folds(&mut o).is_none(), "gone");
        least(&mut o, 30.);
        wait(&mut o, 400);
        assert_eq!((lines(&o), folds(&mut o)), (all, None), "back");
    }
}
