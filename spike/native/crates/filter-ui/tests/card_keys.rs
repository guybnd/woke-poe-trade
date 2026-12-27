//! The item card and the keyboard, as it is drawn.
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
    cx.executor().allow_parking();
    let public = renderer().join("public");
    let data = Arc::new(woke_core::GameData::load(&public, woke_core::Game::Poe1).unwrap());
    let dir = std::env::temp_dir().join(format!("woke-card-keys-{}", std::process::id()));
    let snap = Snapshot { divine: Some(174.), items: prices::live().items, ..Snapshot::default() };
    let market = Market { prices: Some(Arc::new(snap)), league: "Standard".into(), at: Some(woke_filter_ui::store::now()), ..Market::default() };
    let filter = cx.update(|cx| Filter::open(public, Disk::new(&dir, Game::Poe1), Game::Poe1, Some(data.clone()), market, cx));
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
    click(&now, "tour-done", vx);
    now = seen(vx);
    assert!(!now[0].iter().any(|a| a.0 == "tour-done"));
    let other = if first.contains("Big") { "2" } else { "4" };
    vx.simulate_keystrokes(other);
    now = seen(vx);
    let set = says(&now);
    assert_ne!(set, first, "a number right after Got it");
    click(&now, "undo", vx);
    now = seen(vx);
    assert_eq!(says(&now), first);
    vx.simulate_keystrokes(other);
    now = seen(vx);
    assert_eq!(says(&now), set, "a number right after the last Undo");

    // Closed, the window around it has the keyboard, as the overlay does.
    let (focus, own) = (card.read_with(vx, |c, cx| c.focus_handle(cx)), vx.update(|_, cx| cx.focus_handle()));
    assert!(vx.update(|w, cx| focus.contains_focused(w, cx)));
    let to = own.clone();
    let _back = around.update_in(vx, |_, w, cx| cx.on_focus_lost(w, move |_, w, cx| w.focus(&to, cx)));
    card.update(vx, |c, _| c.put_away());
    around.update(vx, |a, cx| { a.0 = None; cx.notify() });
    vx.run_until_parked();
    assert!(vx.update(|w, _| own.is_focused(w)), "the closed card took the keyboard");
    let _ = std::fs::remove_dir_all(&dir);
}

/// "Go to rule" pressed before the first prices are in: it waits, and opens the item's own row once they are.
/// With none to come it opens after 5 seconds, and at once from then on.
#[gpui::test]
fn go_to_rule_waits_for_prices(cx: &mut TestAppContext) {
    use gpui::{Focusable, px, size};
    use std::{cell::RefCell, rc::Rc};
    cx.executor().allow_parking();
    for come in [true, false] {
        let public = renderer().join("public");
        let data = Arc::new(woke_core::GameData::load(&public, woke_core::Game::Poe2).unwrap());
        let dir = std::env::temp_dir().join(format!("woke-card-go-{}-{come}", std::process::id()));
        let filter = cx.update(|cx| Filter::open(public, Disk::new(&dir, Game::Poe2), Game::Poe2, Some(data.clone()), Market { league: "Standard".into(), ..Market::default() }, cx));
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
        // The background jobs are real threads: done once nothing has moved for 50 ms.
        let settle = |vx: &mut gpui::VisualTestContext| {
            let mut still = 0;
            for _ in 0..2400 {
                vx.run_until_parked();
                std::thread::sleep(Duration::from_millis(5));
                still = if filter.read_with(vx, |f, _| f.settled() && f.built.is_some()) { still + 1 } else { 0 };
                if still == 10 { break }
            }
            vx.run_until_parked();
        };
        settle(vx);
        vx.simulate_keystrokes("g");
        settle(vx);
        assert_eq!(*opened.borrow(), Vec::<Option<String>>::new(), "opened with no prices in");
        if come {
            let snap = Snapshot { divine: Some(prices::divine2()), two: prices::live().two, ..Snapshot::default() };
            filter.update(vx, |f, cx| f.set_market(Market { prices: Some(Arc::new(snap)), league: "Standard".into(), at: Some(woke_filter_ui::store::now()), ..Market::default() }, cx));
            for _ in 0..40 { settle(vx); if !opened.borrow().is_empty() { break } }
            assert_eq!(*opened.borrow(), [Some("Orb of Annulment".to_string())]);
        } else {
            vx.executor().advance_clock(Duration::from_secs(5));
            settle(vx);
            assert_eq!(*opened.borrow(), [None], "with no prices to come");
            vx.simulate_keystrokes("g");
            settle(vx);
            assert_eq!(*opened.borrow(), [None, None], "the second press waited too");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
