//! Enter in the loot filter's search box lands on the item, also in the first moments of a start, before prices
//! are in. Both games.
#[path = "../../loot/tests/common/mod.rs"]
mod common;
use common::*;
use gpui::{Entity, Focusable, TestAppContext, VisualTestContext, px, size};
use std::sync::Arc;
use std::time::Duration;
use woke_filter_ui::nav::{Loot, Tab};
use woke_filter_ui::{Disk, Editor, Filter, Market};
use woke_loot::cats::Kind;
use woke_loot::compose::Snapshot;
use woke_loot::tuning::Game;

type Seen = [Vec<woke_ui::places::Place>; 2];
fn seen(vx: &mut VisualTestContext) -> Seen {
    vx.run_until_parked();
    let _ = woke_ui::places::taken();
    vx.update(|w, cx| { w.refresh(); w.draw(cx).clear(cx) });
    vx.run_until_parked();
    woke_ui::places::taken()
}
fn has(now: &Seen, place: &str) -> bool { now[0].iter().any(|p| p.0 == place) }
fn until(vx: &mut VisualTestContext, what: &str, ok: impl Fn(&mut VisualTestContext, &Seen) -> bool) -> Seen {
    for _ in 0..2000 {
        let now = seen(vx);
        if ok(vx, &now) { return now }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("never: {what}")
}
fn market(two: bool) -> Market {
    let set = prices::live();
    let snap = if two { Snapshot { divine: Some(prices::divine2()), two: set.two, ..Snapshot::default() } } else { Snapshot { divine: Some(174.), items: set.items, ..Snapshot::default() } };
    Market { prices: Some(Arc::new(snap)), league: "Standard".into(), at: Some(woke_filter_ui::store::now()), ..Market::default() }
}
/// Types it, presses Enter, and says what the list's first line was.
fn pick(editor: &Entity<Editor>, words: &str, vx: &mut VisualTestContext) -> String {
    let find = editor.read_with(vx, |e, _| e.search_box().clone());
    vx.update(|w, cx| { find.update(cx, |f, cx| f.set("", cx)); w.focus(&find.focus_handle(cx), cx) });
    vx.simulate_input(words);
    let now = seen(vx);
    vx.simulate_keystrokes("enter");
    now[1].iter().find_map(|w| w.0.strip_prefix("found ").map(str::to_owned)).unwrap_or_else(|| panic!("nothing found for {words}"))
}

#[gpui::test]
fn enter_lands_on_the_item(cx: &mut TestAppContext) {
    woke_ui::places::on();
    cx.update(woke_ui::text_input::bind_keys);
    for game in [Game::Poe1, Game::Poe2] {
        cx.executor().allow_parking();
        let two = game == Game::Poe2;
        let public = renderer().join("public");
        let data = Arc::new(woke_core::GameData::load(&public, if two { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).unwrap());
        let dir = std::env::temp_dir().join(format!("woke-filter-early-{}-{two}", std::process::id()));
        let filter = cx.update(|cx| Filter::open(public, Disk::new(&dir, game), game, Some(data), Market { league: "Standard".into(), ..Market::default() }, cx));
        let (editor, vx) = cx.add_window_view(|w, cx| Editor::new(filter.clone(), None, w, cx));
        vx.simulate_resize(size(px(1100.), px(800.)));
        until(vx, "the filter is built", |vx, _| filter.read_with(vx, |f, _| f.built.is_some()));
        let at = |vx: &mut VisualTestContext| editor.read_with(vx, |e, cx| { let n = e.nav().read(cx); (n.tab, n.loot, n.query.to_string()) });
        let page = |k: Kind, words: &str| (Tab::Loot, Loot::Priced(k), words.to_string());
        // Each on its own page with its card open, whether prices are in or not.
        let rows: &[(&str, Kind, &str)] = if two {
            &[("divine orb", Kind::Currency, "Divine Orb"), ("greater essence of ice", Kind::Currency, "Greater Essence of Ice"), ("logbook", Kind::League, "Expedition Logbook")]
        } else {
            &[("headhunt", Kind::Uniques, "Leather Belt"), ("divine orb", Kind::Currency, "Divine Orb"), ("the doctor", Kind::Cards, "The Doctor")]
        };
        for early in [true, false] {
            assert_eq!(filter.read_with(vx, |f, _| f.market.prices.is_none()), early);
            for (words, kind, row) in rows {
                pick(&editor, words, vx);
                let now = seen(vx);
                assert_eq!(at(vx), page(*kind, ""), "{game:?}, early {early}: {words}");
                assert!(has(&now, &format!("card-body-{row}")), "{game:?}, early {early}: the card of {row}");
            }
            if two {
                for tier in [1, 15] {
                    let line = pick(&editor, &format!("waystone (tier {tier})"), vx);
                    assert_eq!((at(vx).0, at(vx).1), (Tab::Loot, Loot::Waystones), "early {early}: {line}");
                }
            } else {
                // A gem's rows come with the prices, and one that nobody sells at this level has none.
                for (words, name) in [("empower", "Empower Support"), ("vaal grace", "Vaal Grace"), ("awakened spell echo", "Awakened Spell Echo Support")] {
                    let line = pick(&editor, words, vx);
                    assert_eq!(at(vx), page(Kind::Gems, if early || name != "Empower Support" { name } else { "" }), "early {early}: {line}");
                }
            }
            if early {
                if !two { pick(&editor, "vaal grace", vx); }
                filter.update(vx, |f, cx| f.set_market(market(two), cx));
                until(vx, "prices are in", |vx, now| filter.read_with(vx, |f, _| f.market.prices.is_some() && f.built.as_ref().is_some_and(|b| two || b.rows.len() > 5000)) && (two || has(now, "row-Vaal Grace 20/20c")));
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
