//! The lists beside the check.
use super::*;
use serde_json::json;
use std::cell::RefCell;
use std::rc::Rc;

/// The step of your loot filter beside a unique: also where the item has no list of its own.
#[gpui::test]
fn the_filter_step_draws(cx: &mut TestAppContext) {
    use crate::related::{FilterTier, Folds, Side};
    for name in ["unique-carcass-jack-6l", "rare-ring"] {
        let o = open(Game::Poe1, &item(Game::Poe1, name), empty(), |p, _| p, cx);
        let about = o.panel.read_with(o.cx, |p, _| crate::ninja::About { item: p.item().clone(), data: p.data.clone(), market: p.market.clone().unwrap(), league: p.title.clone(), unit: p.kit.unit(), league_start: None, chances: None, own: Default::default(), unid: None });
        let kept = std::env::temp_dir().join(format!("woke-side-{}", std::process::id()));
        std::fs::create_dir_all(&kept).unwrap();
        let words: Rc<RefCell<Vec<(String, bool)>>> = Default::default();
        for open in [false, true] {
            std::fs::write(kept.join("side-folds.json"), json!({ "tier": open }).to_string()).unwrap();
            let (folds, about, w) = (Arc::new(Folds::open(&kept)), about.clone(), words.clone());
            w.borrow_mut().clear();
            let draw = Rc::new(move |t: gpui::SharedString, _: f32, whole: bool| { w.borrow_mut().push((t.to_string(), whole)); gpui::IntoElement::into_any_element(gpui::Empty) });
            let tier = FilterTier { short: "Decent".into(), place: "Loot \u{203a} Uniques, Decent".into(), hidden: false, safety: false, goes: true, draw };
            let (side, cx) = o.cx.add_window_view(|_, cx| Side::new(about, folds, false, cx));
            let end = Instant::now() + Duration::from_secs(20);
            while side.read_with(cx, |s, _| s.dump() == "not loaded") && Instant::now() < end { std::thread::sleep(Duration::from_millis(3)); cx.run_until_parked(); }
            side.update(cx, |s, cx| s.set_filter_tier(Some(tier), cx));
            cx.run_until_parked();
            assert!(!side.read_with(cx, |s, _| s.is_empty()));
            let said = words.borrow();
            assert!(said.contains(&("Decent".into(), false)), "{said:?}");
            assert_eq!(said.iter().any(|w| w.1), open, "its label on the ground only when open");
        }
    }
}
