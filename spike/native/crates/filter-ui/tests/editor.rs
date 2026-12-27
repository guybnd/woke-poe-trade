//! What you change in the loot filter's window is kept, taken back, brought again and saved. Both games.
#[path = "../../loot/tests/common/mod.rs"]
mod common;
use common::*;
use gpui::{Focusable as _, Modifiers, TestAppContext, VisualTestContext, point, px, size};
use std::sync::Arc;
use std::time::Duration;
use woke_filter_ui::nav::{Loot, Tab};
use woke_filter_ui::{Disk, Editor, Filter, Market};
use woke_loot::compose::Snapshot;
use woke_loot::tuning::Game;

/// Pressed where it was last drawn. It may take a moment to come.
#[track_caller]
fn press(vx: &mut VisualTestContext, name: &str) {
    for _ in 0..1000 {
        vx.run_until_parked();
        let _ = woke_ui::places::taken();
        vx.update(|w, cx| { w.refresh(); w.draw(cx).clear(cx) });
        let all = woke_ui::places::taken();
        if let Some(b) = all[0].iter().find(|p| p.0 == name).map(|p| p.1) {
            let z = vx.update(|w, _| w.scale_factor());
            vx.simulate_click(point(px((b[0] as f32 + b[2] as f32 / 2.) / z), px((b[1] as f32 + b[3] as f32 / 2.) / z)), Modifiers::none());
            return vx.run_until_parked()
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("no {name} on the screen")
}

#[gpui::test]
fn a_rule_of_your_own_is_undone_redone_and_saved_by_key(cx: &mut TestAppContext) {
    woke_ui::places::on();
    cx.update(|cx| woke_ui::init("nowhere".as_ref(), cx));
    for game in [Game::Poe2, Game::Poe1] {
        cx.executor().allow_parking();
        let two = game == Game::Poe2;
        let public = renderer().join("public");
        let data = Arc::new(woke_core::GameData::load(&public, if two { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).unwrap());
        let dir = std::env::temp_dir().join(format!("woke-filter-editor-{}-{two}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let games = dir.join("the game's");
        std::fs::create_dir_all(&games).unwrap();
        let market = Market { prices: Some(Arc::new(Snapshot { divine: Some(170.), ..Snapshot::default() })), league: "Standard".into(), at: Some(woke_filter_ui::store::now()), ..Market::default() };
        let filter = cx.update(|cx| Filter::open(public, Disk::for_game(&dir.join("kept"), game, games), game, Some(data), market, cx));
        let (editor, vx) = cx.add_window_view(|w, cx| Editor::new(filter.clone(), None, w, cx));
        vx.simulate_resize(size(px(1100.), px(800.)));
        vx.update(|w, _| w.activate_window());
        let settle = |vx: &mut VisualTestContext| {
            for _ in 0..20_000 {
                vx.run_until_parked();
                if filter.read_with(vx, |f, _| f.error.is_some() || f.was_built() && !f.building && !f.saving) { return assert_eq!(filter.read_with(vx, |f, _| f.error.as_ref().map(|e| e.to_string())), None) }
                std::thread::sleep(Duration::from_millis(1));
            }
            panic!("never settled")
        };
        // Its notes are gone, and no box has the keyboard.
        let rest = |vx: &mut VisualTestContext| {
            vx.executor().advance_clock(Duration::from_secs(6));
            editor.update_in(vx, |e, w, cx| { let to = e.focus_handle(cx); w.focus(&to, cx) });
            settle(vx);
        };
        let rules = |vx: &mut VisualTestContext| filter.read_with(vx, |f, _| serde_json::to_string(&f.cfg.rules).unwrap());
        let dirty = |vx: &mut VisualTestContext| filter.read_with(vx, |f, _| f.dirty());
        let file = |vx: &mut VisualTestContext| std::fs::read_to_string(filter.read_with(vx, |f, _| f.folder().join(f.file()))).unwrap();
        settle(vx);
        filter.update(vx, |f, cx| f.save(cx));
        settle(vx);
        let first = file(vx);
        assert!(!dirty(vx) && first.contains("Show"), "{game:?}: saved as it came");

        editor.update(vx, |e, cx| e.nav().clone().update(cx, |n, cx| n.go(Tab::Loot, Some(Loot::OwnRules), cx)));
        press(vx, "new");
        rest(vx);
        let empty = rules(vx);
        press(vx, "adder");
        vx.simulate_input("Rings");
        vx.simulate_keystrokes("enter");
        rest(vx);
        let ringed = rules(vx);
        assert!(ringed.contains("Rings") && !empty.contains("Rings"), "{game:?}: {ringed}");
        assert!(dirty(vx) && file(vx) == first, "{game:?}: the file has it only once you save");

        // A box being typed in keeps Undo to itself.
        press(vx, "adder");
        vx.simulate_input("Am");
        vx.simulate_keystrokes("ctrl-z");
        settle(vx);
        assert_eq!(rules(vx), ringed, "{game:?}: the box's own");
        // Left with a word in it, it would add that.
        vx.simulate_keystrokes("ctrl-a backspace");
        rest(vx);

        vx.simulate_keystrokes("ctrl-z");
        settle(vx);
        assert_eq!(rules(vx), empty, "{game:?}: one change back");
        vx.simulate_keystrokes("ctrl-z");
        settle(vx);
        assert_eq!((rules(vx).as_str(), dirty(vx)), ("[]", false), "{game:?}: as it was saved");
        vx.simulate_keystrokes("ctrl-y ctrl-shift-z");
        settle(vx);
        assert_eq!(rules(vx), ringed, "{game:?}: either key brings one back");

        vx.simulate_keystrokes("ctrl-s");
        settle(vx);
        let saved = file(vx);
        assert!(!dirty(vx) && saved.lines().any(|l| l.trim().starts_with("Class") && l.contains("\"Rings\"")) && saved != first, "{game:?}: Ctrl+S writes it");
        // Discard goes back to that save, and Undo brings what it took.
        press(vx, "new");
        rest(vx);
        let more = rules(vx);
        filter.update(vx, |f, cx| f.discard(cx));
        settle(vx);
        assert_eq!((rules(vx), file(vx) == saved), (ringed, true), "{game:?}: back at the save");
        vx.simulate_keystrokes("ctrl-z");
        settle(vx);
        assert_eq!(rules(vx), more, "{game:?}: Discard can be undone");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
