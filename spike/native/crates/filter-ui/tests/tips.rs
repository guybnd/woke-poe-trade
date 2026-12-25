//! The hint of a price handle on the loot filter's Currency page keeps out of the way of setting the price. Both games.
#[path = "../../loot/tests/common/mod.rs"]
mod common;
use common::*;
use gpui::{Modifiers, MouseButton, Pixels, Point, TestAppContext, VisualTestContext, point, px, size};
use std::sync::Arc;
use std::time::Duration;
use woke_filter_ui::nav::{Loot, Tab};
use woke_filter_ui::{Disk, Editor, Filter, Market};
use woke_loot::cats::Kind;
use woke_loot::compose::Snapshot;
use woke_loot::tuning::Game;

type Seen = [Vec<woke_ui::places::Place>; 2];
/// Where things are, as last drawn.
fn seen(vx: &mut VisualTestContext) -> Seen {
    vx.run_until_parked();
    let _ = woke_ui::places::taken();
    vx.update(|w, cx| { w.refresh(); w.draw(cx).clear(cx) });
    woke_ui::places::taken()
}
/// The hint on screen: what it says.
fn hint(vx: &mut VisualTestContext) -> Option<String> { seen(vx)[0].iter().find_map(|p| p.0.strip_prefix("tip ").map(str::to_owned)) }

#[gpui::test]
fn a_price_handles_hint_is_away_while_it_is_dragged(cx: &mut TestAppContext) {
    woke_ui::places::on();
    for game in [Game::Poe2, Game::Poe1] {
        cx.executor().allow_parking();
        let two = game == Game::Poe2;
        let public = renderer().join("public");
        let data = Arc::new(woke_core::GameData::load(&public, if two { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).unwrap());
        let dir = std::env::temp_dir().join(format!("woke-filter-tips-{}-{two}", std::process::id()));
        let set = prices::live();
        let snap = if two { Snapshot { divine: Some(prices::divine2()), two: set.two, ..Snapshot::default() } } else { Snapshot { divine: Some(174.), items: set.items, ..Snapshot::default() } };
        let market = Market { prices: Some(Arc::new(snap)), league: "Standard".into(), at: Some(woke_filter_ui::store::now()), ..Market::default() };
        let filter = cx.update(|cx| Filter::open(public, Disk::new(&dir, game), game, Some(data), market, cx));
        let (editor, vx) = cx.add_window_view(|w, cx| Editor::new(filter, None, w, cx));
        vx.simulate_resize(size(px(1100.), px(800.)));
        editor.update(vx, |e, cx| e.nav().clone().update(cx, |n, cx| n.go(Tab::Loot, Some(Loot::Priced(Kind::Currency)), cx)));
        let mut now = seen(vx);
        for _ in 0..500 { if now[0].iter().any(|p| p.0 == "handle-1") { break } std::thread::sleep(Duration::from_millis(5)); now = seen(vx) }
        let z = vx.update(|w, _| w.scale_factor());
        let handle = |vx: &mut VisualTestContext| -> Point<Pixels> {
            let b = seen(vx)[0].iter().find(|p| p.0 == "handle-1").expect("no price handle").1;
            point(px((b[0] as f32 + b[2] as f32 / 2.) / z), px((b[1] as f32 + b[3] as f32 / 2.) / z))
        };
        let wait = |vx: &mut VisualTestContext, ms: u64| { vx.executor().advance_clock(Duration::from_millis(ms)); vx.run_until_parked() };
        let at = handle(vx);
        let none = Modifiers::none();
        vx.simulate_mouse_move(at, None, none);
        wait(vx, 460);
        let before = hint(vx).expect("the handle says its price");
        if two { assert!(before.ends_with("ex"), "in exalted orbs: {before}") }
        // Not over the handle or its price.
        vx.simulate_mouse_down(at, MouseButton::Left, none);
        assert_eq!(hint(vx), None, "{game:?}: gone with the press");
        for i in 1..=8 {
            vx.simulate_mouse_move(at + point(px(i as f32), px(0.)), MouseButton::Left, none);
            wait(vx, 200);
            assert_eq!(hint(vx), None, "{game:?}: none while it is dragged");
        }
        let to = at + point(px(8.), px(0.));
        vx.simulate_mouse_up(to, MouseButton::Left, none);
        wait(vx, 1000);
        assert_eq!(hint(vx), None, "{game:?}: none on the handle just set");
        assert!(f32::from((handle(vx) - at).x) > 4., "{game:?}: the price moved");
        // Away and back it says the new price.
        vx.simulate_mouse_move(point(px(2.), px(2.)), None, none);
        let at = handle(vx);
        vx.simulate_mouse_move(at, None, none);
        wait(vx, 460);
        assert_ne!(hint(vx).expect("back on the handle"), before);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
