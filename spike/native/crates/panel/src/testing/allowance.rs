//! The trade allowance with the app's own count: the PoE 2 stash sync's share, and its pause.
use super::*;
use crate::frame::Framed;
use serde_json::{Value, json};
use std::sync::Mutex;

#[gpui::test]
fn the_stash_sync_can_be_paused(cx: &mut TestAppContext) {
    for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareItem")] {
        let paused = Arc::new(Mutex::new(false));
        let p = paused.clone();
        let ask: crate::allowance::Ask = Arc::new(move |op, args| Some(match op {
            "trade-allowance" => json!({ "at": 1000, "search": { "readAt": 1000, "blockedUntil": 9000, "fullest": { "hits": 5, "max": 5, "period": 10 } },
                "usage": [{ "period": 10, "byTool": { "price-check": { "searches": 3, "fetches": 0 }, "stash-sync": { "searches": 2, "fetches": 0 } }, "byType": [] }] }),
            "poe2-stash-sync-pause" => {
                if let Some(m) = args["minutes"].as_f64() { *p.lock().unwrap() = m > 0. }
                json!({ "pausedUntil": if *p.lock().unwrap() { json!(3_601_000) } else { Value::Null } })
            }
            _ => json!({}),
        }));
        let o = open(game, &item(game, name), empty(), |p, _| p, cx);
        let settle = |o: &mut Open| { o.cx.executor().advance_clock(Duration::from_secs(6)); o.cx.run_until_parked() };
        let mut o = o;
        o.panel.update(o.cx, |p, cx| { p.frame().ask_with(ask); cx.notify() });
        settle(&mut o);
        let line = |o: &Open| o.panel.read_with(o.cx, |p, _| p.frame.meter.traffic(p.frame.client.as_ref().unwrap()));
        assert_eq!(line(&o).why().unwrap(), ("5 searches in 10 s (limit 5): 3 price checks, 2 stash sync.".into(), 2));
        // Only PoE 2 has a stash sync.
        assert_eq!(line(&o).sync.is_some(), game == Game::Poe2);
        if game == Game::Poe1 { continue }
        for (minutes, left) in [(60, 3_600_000.), (0, 0.)] {
            o.panel.update(o.cx, |p, cx| crate::allowance::ask_app(p, "poe2-stash-sync-pause", json!({ "minutes": minutes }), cx));
            o.cx.run_until_parked();
            assert_eq!(line(&o).sync.unwrap().paused_for, left);
        }
        assert!(!*paused.lock().unwrap());
    }
}

/// A kind left out of the stash sync comes back with Undo.
#[gpui::test]
fn exclude_can_be_undone(cx: &mut TestAppContext) {
    let asked: Arc<Mutex<Vec<Value>>> = Default::default();
    let log = asked.clone();
    let ask: crate::allowance::Ask = Arc::new(move |op, args| {
        if op == "poe2-sync-exclusions" && args["category"].is_string() { log.lock().unwrap().push(args.clone()) }
        Some(json!({}))
    });
    let o = open(Game::Poe2, &item(Game::Poe2, "RareItem"), empty(), |p, _| p, cx);
    o.panel.update(o.cx, |p, cx| { p.frame().ask_with(ask); crate::allowance::leave_out(p, "gem", cx) });
    o.cx.run_until_parked();
    assert_eq!(o.panel.read_with(o.cx, |p, _| p.note.clone()).as_deref(), Some("Left out of the stash sync"));
    // As its button and Ctrl + Z do: while the panel, which it changes, is in use.
    o.panel.update(o.cx, |p, cx| p.undo_note(cx));
    o.cx.run_until_parked();
    assert_eq!(*asked.lock().unwrap(), [json!({ "category": "gem", "excluded": true }), json!({ "category": "gem", "excluded": false })]);
}

/// On its way to a button the mouse passes over the bar: only resting on it opens the card.
#[gpui::test]
fn the_card_waits_for_the_mouse_to_rest(cx: &mut TestAppContext) {
    for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareItem")] {
        let ask: crate::allowance::Ask = Arc::new(|op, _| Some(match op {
            "trade-allowance" => json!({ "at": 1000, "search": { "readAt": 1000, "blockedUntil": null, "fullest": { "hits": 313, "max": 600, "period": 21600 } },
                "usage": [{ "period": 21600, "byTool": { "price-check": { "searches": 4, "fetches": 0 } }, "byType": [] }] }),
            _ => json!({}),
        }));
        let o = open(game, &item(game, name), empty(), |p, _| p, cx);
        o.panel.update(o.cx, |p, cx| { p.frame().ask_with(ask); cx.notify() });
        let after = |o: &mut Open, ms: u64| {
            o.cx.executor().advance_clock(Duration::from_millis(ms));
            o.cx.run_until_parked();
            o.cx.update(|w, cx| { w.refresh(); w.draw(cx).clear(cx) });
            o.cx.debug_bounds("allowance-card").is_some()
        };
        let mut o = o;
        after(&mut o, 6000);
        let (bar, off) = (o.cx.debug_bounds("allowance").expect("the bar").center(), gpui::point(gpui::px(2.), gpui::px(2.)));
        let to = |o: &mut Open, at| o.cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
        to(&mut o, bar);
        assert!(!after(&mut o, 300), "{game:?}: passing over it");
        to(&mut o, off);
        assert!(!after(&mut o, 1000), "{game:?}: gone before it came");
        to(&mut o, bar);
        assert!(after(&mut o, 450), "{game:?}: resting on it");
        to(&mut o, off);
        assert!(!after(&mut o, 300), "{game:?}: it goes with the mouse");
    }
}
