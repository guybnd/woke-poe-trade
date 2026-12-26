//! The item card and the keyboard, as it is drawn. Both games.
#[path = "../../loot/tests/common/mod.rs"]
mod common;
use common::*;
use gpui::{Entity, TestAppContext};
use std::sync::Arc;
use std::time::Duration;
use woke_filter_ui::{Disk, Filter, Market};
use woke_loot::compose::Snapshot;
use woke_loot::tuning::Game;

/// The item card's number keys go on after its first-run note was put away by a click, and after its Undo: the
/// button that had the keyboard is gone then. Closed, the card doesn't take the keyboard back.
#[gpui::test]
fn the_cards_keys_stay_its_own(cx: &mut TestAppContext) {
    use gpui::{Focusable, Modifiers, point, px, size};
    woke_ui::places::on();
    for game in [Game::Poe1, Game::Poe2] {
        cx.executor().allow_parking();
        let two = game == Game::Poe2;
        let public = renderer().join("public");
        let data = Arc::new(woke_core::GameData::load(&public, if two { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).unwrap());
        let dir = std::env::temp_dir().join(format!("woke-card-keys-{}-{two}", std::process::id()));
        let set = prices::live();
        let snap = if two { Snapshot { divine: Some(prices::divine2()), two: set.two, ..Snapshot::default() } } else { Snapshot { divine: Some(174.), items: set.items, ..Snapshot::default() } };
        let market = Market { prices: Some(Arc::new(snap)), league: "Standard".into(), at: Some(woke_filter_ui::store::now()), ..Market::default() };
        let filter = cx.update(|cx| Filter::open(public, Disk::new(&dir, game), game, Some(data.clone()), market, cx));
        let text = "Item Class: Stackable Currency\nRarity: Currency\nOrb of Annulment\n--------\nStack Size: 5/20\n";
        let parsed = woke_core::parse(&data, text).ok().map(Arc::new);
        struct Around(Option<Entity<woke_filter_ui::ItemCard>>);
        impl gpui::Render for Around {
            fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl gpui::IntoElement { use gpui::prelude::*; gpui::div().size_full().children(self.0.clone()) }
        }
        let card = cx.update(|cx| { use gpui::AppContext; cx.new(|cx| woke_filter_ui::ItemCard::new(filter, None, cx)) });
        let held = card.clone();
        let (around, vx) = cx.add_window_view(|_, _| Around(Some(held)));
        vx.simulate_resize(size(px(900.), px(900.)));
        card.update(vx, |c, cx| c.show(text.into(), parsed, cx));
        vx.update(|w, cx| w.focus(&card.focus_handle(cx), cx));
        // What it says and where its buttons are, as last drawn.
        let seen = |vx: &mut gpui::VisualTestContext| { vx.run_until_parked(); let _ = woke_ui::places::taken(); vx.update(|w, cx| { w.refresh(); w.draw(cx).clear(cx) }); vx.run_until_parked(); woke_ui::places::taken() };
        let mut now = seen(vx);
        for _ in 0..500 { if now[1].iter().any(|w| w.0.starts_with("card keys: ")) { break } std::thread::sleep(Duration::from_millis(5)); now = seen(vx) }
        let says = |now: &[Vec<woke_ui::places::Place>; 2]| now[1].iter().find(|w| w.0.starts_with("card keys: ")).expect("the card says nothing").0.clone();
        let click = |now: &[Vec<woke_ui::places::Place>; 2], name: &str, vx: &mut gpui::VisualTestContext| {
            let b = now[0].iter().find(|a| a.0 == name).unwrap_or_else(|| panic!("no {name}: {:?}", now[0].iter().map(|a| &a.0).collect::<Vec<_>>())).1;
            let z = vx.update(|w, _| w.scale_factor());
            vx.simulate_click(point(px((b[0] as f32 + b[2] as f32 / 2.) / z), px((b[1] as f32 + b[3] as f32 / 2.) / z)), Modifiers::default());
        };
        let first = says(&now);
        // Once for both games.
        if game == Game::Poe1 { click(&now, "tour-done", vx) }
        now = seen(vx);
        assert!(!now[0].iter().any(|a| a.0 == "tour-done"));
        let other = if first.contains("Big") { "2" } else { "4" };
        vx.simulate_keystrokes(other);
        now = seen(vx);
        let set = says(&now);
        assert_ne!(set, first, "{game:?}: a number right after Got it");
        click(&now, "undo", vx);
        now = seen(vx);
        assert_eq!(says(&now), first);
        vx.simulate_keystrokes(other);
        now = seen(vx);
        assert_eq!(says(&now), set, "{game:?}: a number right after the last Undo");

        // Closed, the window around it has the keyboard, as the overlay does.
        let (focus, own) = (card.read_with(vx, |c, cx| c.focus_handle(cx)), vx.update(|_, cx| cx.focus_handle()));
        assert!(vx.update(|w, cx| focus.contains_focused(w, cx)));
        let to = own.clone();
        let _back = around.update_in(vx, |_, w, cx| cx.on_focus_lost(w, move |_, w, cx| w.focus(&to, cx)));
        card.update(vx, |c, _| c.put_away());
        around.update(vx, |a, cx| { a.0 = None; cx.notify() });
        vx.run_until_parked();
        assert!(vx.update(|w, _| own.is_focused(w)), "{game:?}: the closed card took the keyboard");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// "Go to rule" pressed before the first prices are in: it waits, and opens the item's own row once they are.
/// With none to come it opens after 5 seconds, and at once from then on.
#[gpui::test]
fn go_to_rule_waits_for_prices(cx: &mut TestAppContext) {
    use gpui::{AppContext, Focusable, px, size};
    use std::{cell::RefCell, rc::Rc};
    cx.executor().allow_parking();
    let set = prices::live();
    for game in [Game::Poe1, Game::Poe2] {
        for come in [true, false] {
            let two = game == Game::Poe2;
            let public = renderer().join("public");
            let data = Arc::new(woke_core::GameData::load(&public, if two { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).unwrap());
            let dir = std::env::temp_dir().join(format!("woke-card-go-{}-{two}-{come}", std::process::id()));
            let filter = cx.update(|cx| Filter::open(public, Disk::new(&dir, game), game, Some(data.clone()), Market { league: "Standard".into(), ..Market::default() }, cx));
            let text = "Item Class: Stackable Currency\nRarity: Currency\nOrb of Annulment\n--------\nStack Size: 5/20\n";
            let parsed = woke_core::parse(&data, text).ok().map(Arc::new);
            let own = filter.clone();
            let (card, vx) = cx.add_window_view(|_, cx| woke_filter_ui::ItemCard::new(own, None, cx));
            vx.simulate_resize(size(px(900.), px(900.)));
            let opened: Rc<RefCell<Vec<Option<String>>>> = Rc::default();
            let to = opened.clone();
            let _sub = vx.update(|_, cx| cx.subscribe(&card, move |_, e, _| if let woke_filter_ui::CardEvent::Open(Some((_, row))) = e { to.borrow_mut().push(row.as_ref().map(|r| r.name.to_string())) }));
            card.update(vx, |c, cx| c.show(text.into(), parsed, cx));
            vx.update(|w, cx| w.focus(&card.focus_handle(cx), cx));
            // The background jobs are real threads: give them time.
            let settle = |vx: &mut gpui::VisualTestContext| for _ in 0..60 { vx.run_until_parked(); std::thread::sleep(Duration::from_millis(5)); if filter.read_with(vx, |f, _| f.settled() && f.built.is_some()) { vx.run_until_parked() } };
            for _ in 0..40 { settle(vx); if filter.read_with(vx, |f, _| f.built.is_some()) { break } }
            settle(vx);
            vx.simulate_keystrokes("g");
            settle(vx);
            assert_eq!(*opened.borrow(), Vec::<Option<String>>::new(), "{game:?}: opened with no prices in");
            if come {
                let snap = if two { Snapshot { divine: Some(prices::divine2()), two: set.two.clone(), ..Snapshot::default() } } else { Snapshot { divine: Some(174.), items: set.items.clone(), ..Snapshot::default() } };
                filter.update(vx, |f, cx| f.set_market(Market { prices: Some(Arc::new(snap)), league: "Standard".into(), at: Some(woke_filter_ui::store::now()), ..Market::default() }, cx));
                for _ in 0..40 { settle(vx); if !opened.borrow().is_empty() { break } }
                assert_eq!(*opened.borrow(), [Some("Orb of Annulment".to_string())], "{game:?}");
            } else {
                vx.executor().advance_clock(Duration::from_secs(5));
                settle(vx);
                assert_eq!(*opened.borrow(), [None], "{game:?}: with no prices to come");
                vx.simulate_keystrokes("g");
                settle(vx);
                assert_eq!(*opened.borrow(), [None, None], "{game:?}: the second press waited too");
            }
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}
