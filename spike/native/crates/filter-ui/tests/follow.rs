//! Strictness that follows your maps, and what the dock is told, on filters in a
//! stand-in for the game's folder. Both games.
use gpui::{Entity, TestAppContext};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use woke_filter_ui::areas::Areas;
use woke_filter_ui::ladder::Auto;
use woke_filter_ui::my_build::{Progress, Using};
use woke_filter_ui::before::Waits;
use woke_filter_ui::{Back, Disk, Filter, FilterEvent, GameFilter, Market};
use woke_loot::compose::Snapshot;
use woke_loot::tuning::Game;

fn public() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public") }
fn data(game: Game) -> Arc<woke_core::GameData> {
    static ALL: [std::sync::OnceLock<Arc<woke_core::GameData>>; 2] = [const { std::sync::OnceLock::new() }; 2];
    let two = game == Game::Poe2;
    ALL[two as usize].get_or_init(|| Arc::new(woke_core::GameData::load(&public(), if two { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).unwrap())).clone()
}

/// Today's answer for every area id of both games (goldens/loot/areas.golden.ts).
#[test]
fn areas_as_today() {
    for (poe2, name) in [(false, "areas-poe1"), (true, "areas-poe2")] {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../goldens/loot/{name}.json.gz"));
        let mut text = String::new();
        std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap()), &mut text).unwrap();
        for (table, areas) in [("table", Areas::load(&public(), poe2)), ("shapes", Areas::shapes(poe2))] {
            let all: serde_json::Value = serde_json::from_str(&text).unwrap();
            let list = all[table].as_array().unwrap();
            assert!(list.len() > 100, "{name} {table}: {}", list.len());
            for a in list {
                let id = a[0].as_str().unwrap();
                assert_eq!((areas.town(id), areas.ladder(id)), (a[1] == true, a[2] == true), "{name} {table} {id}");
            }
        }
    }
}

struct Run { filter: Entity<Filter>, said: Rc<RefCell<Vec<(String, Option<Back>)>>>, sent: Rc<RefCell<Vec<String>>>, dir: PathBuf, games: PathBuf, cx: TestAppContext, _sub: gpui::Subscription }
const MAPS: [[(&str, u32); 5]; 2] = [
    // town, a white map, T16, Uber Lab, hideout
    [("1_1_town", 1), ("MapWorldsStrand", 70), ("MapWorldsCemetery", 83), ("EndGame_Labyrinth_boss_1", 83), ("HideoutAlpine", 60)],
    [("G1_town", 1), ("MapAlpineRidge", 68), ("MapBloomingField", 80), ("Sanctum_1", 80), ("HideoutFelled", 60)],
];
impl Run {
    fn new(game: Game, reloads: bool, cx: &mut TestAppContext) -> Run {
        cx.executor().allow_parking();
        let two = game == Game::Poe2;
        let dir = std::env::temp_dir().join(format!("woke-follow-{}-{two}-{reloads}-{}", std::process::id(), std::thread::current().name().unwrap_or_default().replace(':', "-")));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("the game's")).unwrap();
        Run::open(dir, game, reloads, cx)
    }
    /// The app started on what is in the folder.
    fn open(dir: PathBuf, game: Game, reloads: bool, cx: &mut TestAppContext) -> Run {
        let games = dir.join("the game's");
        let disk = Disk::for_game(&dir.join("kept"), game, games.clone());
        let market = Market { prices: Some(Arc::new(Snapshot { divine: Some(170.), ..Snapshot::default() })), league: "Standard".into(), at: Some(woke_filter_ui::store::now()), ..Market::default() };
        let filter = cx.update(|cx| Filter::open(public(), disk, game, Some(data(game)), market, cx));
        let (said, sent) = (Rc::new(RefCell::new(vec![])), Rc::new(RefCell::new(vec![])));
        let _sub = cx.update(|cx| {
            let said = said.clone();
            cx.subscribe(&filter, move |_, e: &FilterEvent, _| match e {
                FilterEvent::Toast(t) | FilterEvent::Steps(t) => said.borrow_mut().push((t.to_string(), None)),
                FilterEvent::Switched(t, b) => said.borrow_mut().push((t.to_string(), Some(*b))),
                _ => {}
            })
        });
        if reloads {
            let sent = sent.clone();
            filter.update(cx, |f, _| f.reloads_with(Some(Rc::new(move |file: &std::path::Path, _: &mut gpui::App| sent.borrow_mut().push(file.to_string_lossy().into_owned())))));
        }
        let mut run = Run { filter, said, sent, dir, games, cx: cx.clone(), _sub };
        run.settle();
        run
    }
    fn settle(&mut self) {
        for _ in 0..20_000 {
            self.cx.run_until_parked();
            if self.filter.read_with(&self.cx, |f, _| f.error.is_some() || f.was_built() && !f.building && !f.saving) { return }
            std::thread::sleep(Duration::from_millis(1));
        }
        panic!("never settled");
    }
    fn go(&mut self, (id, level): (&str, u32)) { self.filter.update(&mut self.cx, |f, cx| f.entered(id, level, cx)); self.settle() }
    fn wait(&mut self, s: u64) { self.cx.executor().advance_clock(Duration::from_secs(s)); self.settle(); }
    fn act<T>(&mut self, f: impl FnOnce(&mut Filter, &mut gpui::Context<Filter>) -> T) -> T { let r = self.filter.update(&mut self.cx, f); self.settle(); r }
    fn is(&self) -> (usize, bool) { self.filter.read_with(&self.cx, |f, _| (f.cfg.level, f.auto().paused)) }
    fn auto(&self) -> Auto { self.filter.read_with(&self.cx, |f, _| f.auto()) }
    fn last(&self) -> (String, Option<Back>) { self.said.borrow().last().cloned().unwrap_or_default() }
    fn file(&self) -> String {
        let name = self.filter.read_with(&self.cx, |f, _| f.file());
        std::fs::read_to_string(self.games.join(name)).unwrap_or_default()
    }
}
impl Drop for Run { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.dir); } }
/// The app ends and starts again.
fn again(mut r: Run, game: Game, cx: &mut TestAppContext) -> Run {
    let (dir, kept) = (r.dir.clone(), r.dir.with_extension("kept"));
    r.dir = kept;
    drop(r);
    Run::open(dir, game, true, cx)
}
fn ids(r: &Run) -> Vec<&'static str> { r.filter.read_with(&r.cx, |f, _| f.dock_notes().iter().map(|n| n.id).collect()) }
fn reload(r: &Run) -> Option<woke_filter_ui::DockReload> { r.filter.read_with(&r.cx, |f, _| f.dock_reload()) }
fn config(r: &Run, game: Game, uses: &str) {
    let name = if game == Game::Poe2 { "poe2_production_Config.ini" } else { "production_Config.ini" };
    std::fs::write(r.games.join(name), format!("[UI]\r\nitem_filter={uses}\r\nitem_filter_loaded_successfully={uses}\r\n")).unwrap();
}

fn both(cx: &mut TestAppContext, reloads: bool, f: impl Fn(Run, [(&'static str, u32); 5])) {
    for (game, maps) in [Game::Poe1, Game::Poe2].into_iter().zip(MAPS) { f(Run::new(game, reloads, cx), maps) }
}

#[gpui::test]
fn it_switches_in_town_only(cx: &mut TestAppContext) {
    both(cx, false, |mut r, [town, low, top, lab, home]| {
        // Never saved: no file is made for it.
        r.go(top); r.go(town); r.wait(5);
        assert_eq!((r.is(), r.file()), ((1, false), String::new()));
        r.act(|f, cx| f.save(cx));
        let first = r.file();
        assert!(first.len() > 1000);
        // In the map nothing changes, and not while the town still loads.
        r.go(low); r.wait(60);
        assert_eq!(r.is().0, 1);
        r.go(town); r.wait(3);
        assert_eq!(r.is().0, 1);
        r.wait(2);
        // T16 and a low one: the highest decides.
        assert_eq!(r.is(), (4, false));
        assert!(r.file() != first);
        let (text, back) = r.last();
        assert_eq!((text.as_str(), back), (format!("Loot filter: Very strict, for area level {} maps.", top.1).as_str(), Some(Back { level: 1, paused: true })));
        // The lab isn't a map: three low ones bring it down, whatever its level.
        for m in [low, lab, low, lab, low, lab, home] { r.go(m) }
        assert_eq!(r.filter.read_with(&r.cx, |f, _| (f.area_level(), f.in_town())), (lab.1.into(), Some(true)));
        r.wait(5);
        assert_eq!(r.is(), (2, false));
        // Undo: the level before, and it stays there.
        let back = r.last().1.unwrap();
        r.act(|f, cx| f.undo_switch(back, cx));
        assert_eq!(r.is(), (4, true));
        r.go(town); r.wait(5);
        assert_eq!(r.is(), (4, true));
        assert_eq!(r.filter.read_with(&r.cx, |f, _| f.wanted()), Some(2));
        r.act(|f, cx| f.resume_auto(cx));
        assert_eq!((r.is(), r.filter.read_with(&r.cx, |f, _| f.wanted())), ((2, false), None));
        // Leaving town before it's loaded: nothing.
        r.go(top); r.go(town); r.wait(2); r.go(low); r.wait(60);
        assert_eq!(r.is(), (2, false));
    });
}

#[gpui::test]
fn it_waits_for_your_changes(cx: &mut TestAppContext) {
    both(cx, false, |mut r, [town, _, top, ..]| {
        r.act(|f, cx| f.save(cx));
        let saved = r.file();
        r.act(|f, cx| f.edit(cx, |c| c.presets.currency.on = !c.presets.currency.on));
        r.go(top); r.go(town); r.wait(5); r.go(town); r.wait(5);
        assert_eq!((r.is().0, r.file() == saved), (1, true));
        let waits = "Auto strictness wants Very strict, but waits until you save your changes.";
        assert_eq!(r.said.borrow().iter().filter(|s| s.0 == waits).count(), 1);
        r.act(|f, cx| f.save(cx));
        r.go(town); r.wait(5);
        assert_eq!(r.is(), (4, false));
    });
}

#[gpui::test]
fn picked_on_the_dock(cx: &mut TestAppContext) {
    both(cx, false, |mut r, [town, _, top, ..]| {
        r.act(|f, cx| f.save(cx));
        r.go(top); r.go(town); r.wait(5);
        r.act(|f, cx| f.pick_level(6, cx));
        assert_eq!(r.is(), (6, true));
        // Auto's own pick hands it back.
        r.act(|f, cx| f.pick_level(4, cx));
        assert_eq!((r.is(), r.auto().on), ((4, false), true));
        // The file can't be written: back to what it has.
        let _ = std::fs::remove_dir_all(&r.games);
        std::fs::write(&r.games, "in the way").unwrap();
        r.act(|f, cx| f.pick_level(0, cx));
        assert_eq!(r.is(), (4, false));
        assert!(r.last().0.starts_with("Couldn't switch to Soft."), "{}", r.last().0);
        std::fs::remove_file(&r.games).unwrap();
    });
}

#[gpui::test]
fn the_game_is_told_only_when_you_say(cx: &mut TestAppContext) {
    both(cx, true, |mut r, [town, _, top, ..]| {
        r.act(|f, cx| f.save(cx));
        // A new file: the steps first, no command.
        let reload = |r: &Run| r.filter.read_with(&r.cx, |f, _| f.dock_reload());
        assert!(reload(&r).unwrap().new_file && r.sent.borrow().is_empty());
        r.act(|f, cx| f.close_new_file(true, cx));
        assert_eq!((r.sent.borrow().len(), reload(&r)), (1, None));
        r.go(top); r.go(town); r.wait(5);
        assert_eq!((r.is().0, r.sent.borrow().len()), (4, 1));
        assert!(r.last().0.ends_with("maps. Click its dock icon to use it."), "{}", r.last().0);
        assert_eq!(reload(&r).unwrap().text, "Loot filter saved. The game still uses your old filter.");
        // One reminder in town.
        let before = r.said.borrow().len();
        for _ in 0..3 { r.go(town); r.wait(5) }
        assert_eq!((r.said.borrow().len() - before, r.last().0.as_str()), (1, "Loot filter saved. Click its dock icon to use it."));
        r.act(|f, cx| f.reload_now(cx));
        assert_eq!((r.sent.borrow().len(), reload(&r)), (2, None));
    });
}

fn steps(r: &Run) -> Option<String> { r.filter.read_with(&r.cx, |f, _| f.new_file_steps().map(str::to_owned)) }
const NOTE: &str = "Saved as a new filter file, which the game can't see yet: in Options › Game, press Reload next to Item Filter, then press Reload now.";
const HINT: &str = " To use it, in Options › Game, press Reload next to Item Filter.";

#[gpui::test]
fn a_new_file_shows_its_steps(cx: &mut TestAppContext) {
    both(cx, true, |mut r, [town, ..]| {
        r.act(|f, cx| f.save(cx));
        let file = r.filter.read_with(&r.cx, |f, _| f.file());
        assert_eq!((steps(&r), r.said.borrow().len()), (Some(file.clone()), 0));
        // Up already: no note in town, and none as the overlay shuts.
        r.act(|f, _| f.overlay_open(false));
        r.go(town); r.wait(5);
        assert_eq!((steps(&r), r.said.borrow().len()), (Some(file.clone()), 0));
        r.act(|f, cx| { f.overlay_open(true); f.close_new_file(false, cx) });
        assert_eq!((steps(&r), r.sent.borrow().len(), reload(&r).unwrap().new_file), (None, 0, true));
        // Known by now: a rebuild and a key's step only say how to use it. Save shows them again.
        r.act(|f, cx| assert!(f.rebuild_saved(cx)));
        assert_eq!((steps(&r), r.last().0), (None, format!("Loot filter rebuilt with today's prices.{HINT}")));
        r.act(|f, cx| f.step(1, cx));
        assert_eq!((steps(&r), r.filter.read_with(&r.cx, |f, _| f.new_file_hint())), (None, Some(HINT.trim().into())));
        r.act(|f, cx| f.save(cx));
        assert_eq!((steps(&r), r.filter.read_with(&r.cx, |f, _| f.new_file_hint())), (Some(file), None));
        r.act(|f, cx| f.close_new_file(true, cx));
        assert_eq!((steps(&r), r.sent.borrow().len(), reload(&r)), (None, 1, None));
    });
}

#[gpui::test]
fn with_the_overlay_shut_its_a_note(cx: &mut TestAppContext) {
    both(cx, true, |mut r, _| {
        r.act(|f, _| f.overlay_open(false));
        r.act(|f, cx| f.save(cx));
        assert_eq!((steps(&r), r.last().0.as_str(), r.sent.borrow().len()), (None, NOTE, 0));
        // You know them now: the next press is a yes.
        r.act(|f, cx| f.reload_now(cx));
        assert_eq!((steps(&r), r.said.borrow().len(), r.sent.borrow().len()), (None, 1, 1));
    });
    // Without the chat line you pick it there.
    both(cx, false, |mut r, _| {
        r.act(|f, _| f.overlay_open(false));
        r.act(|f, cx| f.save(cx));
        assert_eq!(r.last().0, NOTE.replace("press Reload now", "pick it in that list"));
    });
    // A key's first save says it at the end of its own note.
    both(cx, true, |mut r, _| {
        r.act(|f, _| f.overlay_open(false));
        r.act(|f, cx| f.step(1, cx));
        assert_eq!((steps(&r), r.said.borrow().len(), r.filter.read_with(&r.cx, |f, _| f.new_file_hint())), (None, 0, Some(HINT.trim().into())));
        r.act(|f, cx| f.reload_now(cx));
        assert_eq!(r.sent.borrow().len(), 1);
    });
}

#[gpui::test]
fn a_switch_of_profile_shuts_the_steps(cx: &mut TestAppContext) {
    both(cx, true, |mut r, _| {
        r.act(|f, cx| f.save(cx));
        let first = r.filter.read_with(&r.cx, |f, _| f.file());
        // A profile of its own makes a file of its own: the steps are for that one.
        r.act(|f, cx| f.add_profile("Second", true, cx));
        let second = r.filter.read_with(&r.cx, |f, _| f.file());
        assert!(first != second);
        assert_eq!((steps(&r), r.last().0.as_str()), (Some(second.clone()), "Switched to Second."));
        // Back to the first, which the game doesn't list either: its note has the steps, the pop-up is gone.
        let id = r.filter.read_with(&r.cx, |f, _| f.profiles.list().iter().map(|p| p["id"].as_u64().unwrap()).find(|id| *id != f.profiles.active()).unwrap());
        r.act(|f, cx| assert!(f.switch_profile(id, cx)));
        assert_eq!((steps(&r), r.sent.borrow().len(), reload(&r).unwrap().new_file), (None, 0, true));
        assert_eq!(r.last().0, format!("Switched to {}. To use it, in Options › Game, press Reload next to Item Filter.", r.filter.read_with(&r.cx, |f, _| f.profile_name(id))));
        // The second one goes to the first as well, by itself: no pop-up for that.
        let other = r.filter.read_with(&r.cx, |f, _| f.profiles.list().iter().map(|p| p["id"].as_u64().unwrap()).find(|x| *x != id).unwrap());
        r.act(|f, cx| assert!(f.switch_profile(other, cx)));
        r.act(|f, cx| f.delete_profile(other, cx));
        assert_eq!((steps(&r), r.sent.borrow().len(), r.filter.read_with(&r.cx, |f, _| f.file())), (None, 0, first));
        r.act(|f, cx| f.reload_now(cx));
        assert_eq!(r.sent.borrow().len(), 1);
    });
}

#[gpui::test]
fn what_the_dock_is_told(cx: &mut TestAppContext) {
    both(cx, true, |mut r, _| {
        let ids = |r: &Run| r.filter.read_with(&r.cx, |f, _| f.dock_notes().iter().map(|n| n.id).collect::<Vec<_>>());
        r.act(|f, cx| f.save(cx));
        r.act(|f, cx| f.close_new_file(true, cx));
        let uses = |r: &mut Run, name: &str, loaded| r.act(|f, cx| f.game_uses(GameFilter { name: Some(name.into()), loaded: Some(loaded) }, cx));
        uses(&mut r, "Someone else.filter", true);
        assert!(ids(&r).contains(&"wrong"), "{:?}", ids(&r));
        // Seen, until it's another one.
        r.act(|f, cx| f.got_it(cx));
        assert!(!ids(&r).contains(&"wrong"));
        uses(&mut r, "Another.filter", true);
        assert!(ids(&r).contains(&"wrong"));
        uses(&mut r, "Loot filter (offline).filter", true);
        assert!(ids(&r).contains(&"noapp"));
        uses(&mut r, "Another.filter", false);
        assert!(ids(&r).contains(&"load"));
        // Old prices: a word about them, and nothing written from them.
        let file = r.file();
        let old = |days: f64| { let at = woke_filter_ui::store::now() - days * 86_400_000.; move |f: &mut Filter, cx: &mut gpui::Context<Filter>| { let m = Market { at: Some(at), ..f.market.clone() }; f.set_market(m, cx) } };
        r.act(old(4.));
        assert!(ids(&r).contains(&"prices-old"));
        assert_eq!(r.file(), file);
    });
}

#[gpui::test]
fn the_games_own_settings(cx: &mut TestAppContext) {
    for (game, [town, low, ..]) in [Game::Poe1, Game::Poe2].into_iter().zip(MAPS) {
        let mut r = Run::new(game, true, cx);
        r.act(|f, cx| f.save(cx));
        let file = r.filter.read_with(&r.cx, |f, _| f.file());
        assert!(reload(&r).unwrap().new_file);
        // The app starts again, the game stays open: the steps are still there.
        let mut r = again(r, game, cx);
        assert!(reload(&r).unwrap().new_file && r.sent.borrow().is_empty());
        // Another filter in the game: said in town, as it's read there.
        config(&r, game, "Someone else.filter");
        r.go(low);
        assert!(!ids(&r).contains(&"wrong"));
        r.go(town); r.wait(1);
        assert!(ids(&r).contains(&"wrong"));
        // Picked in its options: it knows the file.
        config(&r, game, &file);
        r.go(town); r.wait(1);
        assert!(!ids(&r).contains(&"wrong") && !reload(&r).is_some_and(|x| x.new_file));
        let mut r = again(r, game, cx);
        assert_eq!(reload(&r), None);
        // 8 s after a save it's read again.
        r.act(|f, cx| f.save(cx));
        config(&r, game, "Third.filter");
        r.wait(7);
        assert!(!ids(&r).contains(&"wrong"));
        r.wait(2);
        assert!(ids(&r).contains(&"wrong"));
    }
}

#[gpui::test]
fn a_game_that_starts_later_finds_it(cx: &mut TestAppContext) {
    use woke_filter_ui::GameRun;
    both(cx, true, |mut r, _| {
        r.act(|f, cx| f.game_runs(GameRun::No, cx));
        r.act(|f, cx| f.save(cx));
        // No game: nothing to refresh there.
        assert!(!reload(&r).is_some_and(|x| x.new_file));
    });
    both(cx, true, |mut r, _| {
        let now = woke_filter_ui::store::now();
        r.act(|f, cx| f.game_runs(GameRun::Since(now - 1000.), cx));
        r.act(|f, cx| f.save(cx));
        assert!(reload(&r).unwrap().new_file);
        r.act(|f, cx| f.game_runs(GameRun::Since(now + 600_000.), cx));
        assert!(!reload(&r).is_some_and(|x| x.new_file));
    });
}

#[gpui::test]
fn a_key_reloads_in_town_only(cx: &mut TestAppContext) {
    both(cx, true, |mut r, [town, low, ..]| {
        r.act(|f, cx| f.save(cx));
        r.act(|f, cx| f.close_new_file(true, cx));
        r.go(low);
        r.act(|f, cx| f.step(1, cx));
        assert_eq!((r.is().0, r.sent.borrow().len()), (2, 1));
        assert_eq!(reload(&r).unwrap().text, "Loot filter saved. The game still uses your old filter.");
        r.go(town);
        r.act(|f, cx| f.step(1, cx));
        assert_eq!((r.is().0, r.sent.borrow().len(), reload(&r)), (3, 2, None));
        // The button reloads anywhere.
        r.go(low);
        r.act(|f, cx| f.save(cx));
        assert_eq!(r.sent.borrow().len(), 3);
        // Typing in chat turned off.
        r.act(|f, cx| f.keep_apart("reloadViaChat", false.into(), cx));
        r.act(|f, cx| f.save(cx));
        assert_eq!((r.sent.borrow().len(), reload(&r)), (3, None));
    });
}

/// The key pressed again as soon as the save before it is done, with no wait for anything else.
#[gpui::test]
fn quick_presses_each_go_a_step(cx: &mut TestAppContext) {
    both(cx, true, |mut r, [_, low, ..]| {
        r.act(|f, cx| f.save(cx));
        r.go(low);
        for want in 2..=6 {
            let said = r.filter.update(&mut r.cx, |f, cx| f.step(1, cx));
            assert!(said.1.is_some(), "{want}: {}", said.0);
            while r.filter.read_with(&r.cx, |f, _| f.saving) { r.cx.run_until_parked(); std::thread::sleep(Duration::from_millis(1)) }
            assert_eq!((r.is().0, r.filter.read_with(&r.cx, |f, _| f.error.clone())), (want, None));
        }
        r.settle();
        assert!(r.file().contains("own loot filter, Uber plus"), "{:?}", r.file().lines().take(3).collect::<Vec<_>>());
    });
}

#[gpui::test]
fn an_update_writes_it_again(cx: &mut TestAppContext) {
    for game in [Game::Poe1, Game::Poe2] {
        let mut r = Run::new(game, true, cx);
        r.act(|f, cx| f.save(cx));
        r.act(|f, cx| f.close_new_file(true, cx));
        let (settings, mine) = (r.dir.join("kept/loot").join(if game == Game::Poe2 { "poe2" } else { "poe1" }).join("settings.json"), r.games.join(r.filter.read_with(&r.cx, |f, _| f.file())));
        let new = r.file();
        let index = woke_filter_ui::before::dir(&Disk::for_game(&r.dir.join("kept"), game, r.games.clone())).join("index.json");
        // As an older version of the app left them.
        let old = || {
            let mut v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&settings).unwrap()).unwrap();
            assert!(v["savedDefaultsSig"].is_string());
            v["savedDefaultsSig"] = "old".into();
            std::fs::write(&settings, v.to_string()).unwrap();
            std::fs::write(&mine, "Show\n").unwrap();
            // It wrote that itself, so its mark is known: FNV-1a and the length.
            let mut v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&index).unwrap()).unwrap();
            let h = b"Show\n".iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100_0000_01b3));
            for k in v.as_object_mut().unwrap().values_mut() { k["ours"] = serde_json::json!([format!("{h:016x}-5")]) }
            std::fs::write(&index, v.to_string()).unwrap();
        };
        old();
        let mut r = again(r, game, cx);
        assert_eq!(r.file().lines().count(), new.lines().count());
        assert!(reload(&r).unwrap().text.contains("an app update."), "{:?}", reload(&r));
        assert!(r.sent.borrow().is_empty() && !ids(&r).contains(&"update-waits"));
        // Changes of yours: it waits for them.
        r.act(|f, cx| f.edit(cx, |c| c.presets.currency.on = !c.presets.currency.on));
        old();
        // Written over by the app only as it ends; here it had ended.
        let mut r = again(r, game, cx);
        assert_eq!(r.file(), "Show\n");
        assert!(ids(&r).contains(&"update-waits"), "{:?}", ids(&r));
        r.act(|f, cx| f.save(cx));
        assert!(!ids(&r).contains(&"update-waits") && r.file().len() > 1000);
    }
}

#[gpui::test]
fn sounds_go_beside_it(cx: &mut TestAppContext) {
    both(cx, false, |mut r, _| {
        r.act(|f, cx| f.save(cx));
        let text = r.file();
        let pack = public().join("sounds/neversink");
        let used: Vec<String> = std::fs::read_dir(&pack).unwrap().flatten().map(|f| f.file_name().into_string().unwrap()).filter(|n| text.contains(&format!("\"{n}\""))).collect();
        println!("pack sounds in the filter: {used:?}");
        for n in &used { assert_eq!(std::fs::read(r.games.join(n)).unwrap(), std::fs::read(pack.join(n)).unwrap(), "{n}") }
        // One of that name stays as it is, one that's gone comes back.
        for (i, n) in used.iter().enumerate() { if i == 0 { std::fs::write(r.games.join(n), "mine").unwrap() } else { std::fs::remove_file(r.games.join(n)).unwrap() } }
        r.act(|f, cx| f.save(cx));
        for (i, n) in used.iter().enumerate() { assert_eq!(std::fs::read(r.games.join(n)).unwrap() == b"mine", i == 0) }
    });
}

#[gpui::test]
fn a_folder_of_your_own(cx: &mut TestAppContext) {
    for game in [Game::Poe1, Game::Poe2] {
        let mut r = Run::new(game, false, cx);
        let named = r.dir.join("named");
        let to = named.to_str().unwrap().to_string();
        r.act(|f, cx| f.keep_apart("folder", to.into(), cx));
        let mut r = again(r, game, cx);
        // It isn't there, and isn't made.
        r.act(|f, cx| f.save(cx));
        assert!(r.filter.read_with(&r.cx, |f, _| f.error.clone()).unwrap().contains("there is no filter folder at") && !named.exists());
        std::fs::create_dir(&named).unwrap();
        r.act(|f, cx| f.save(cx));
        let file = r.filter.read_with(&r.cx, |f, _| f.file());
        assert!(named.join(&file).exists() && !r.games.join(&file).exists());
    }
}

/// A build with one unique ring on, or another.
fn build(ring: &str) -> Using {
    let xml = format!("<PathOfBuilding><Build level=\"72\" className=\"Witch\"/><Items activeItemSet=\"1\"><Item id=\"1\">\nRarity: UNIQUE\nMine\n{ring}\nImplicits: 0\n</Item><ItemSet id=\"1\" title=\"All\"><Slot name=\"Ring 1\" itemId=\"1\"/></ItemSet></Items></PathOfBuilding>");
    Using { rel: "Mine.xml".into(), xml: Arc::new(move || Ok(xml.clone())), now: Progress::default(), live: None }
}
#[gpui::test]
fn another_build_waits_for_a_save(cx: &mut TestAppContext) {
    both(cx, true, |mut r, _| {
        // Nobody looked for a build yet: nothing to wait for before the first save.
        r.act(|f, cx| f.use_build(Some(build("Ruby Ring")), cx));
        assert_eq!(r.act(|f, _| f.build().map(|b| b.unique_bases.clone())).unwrap(), [woke_loot::Str::from("Ruby Ring")]);
        r.act(|f, cx| f.save(cx));
        let first = r.file();
        assert!(first.len() > 1000 && !r.act(|f, _| f.dirty()));
        // The same one read again changes nothing; another counts as a change, and isn't written by itself.
        r.act(|f, cx| f.use_build(Some(build("Ruby Ring")), cx));
        assert!(!r.act(|f, _| f.dirty()));
        r.act(|f, cx| f.use_build(Some(build("Topaz Ring")), cx));
        assert!(r.act(|f, _| f.dirty()));
        r.wait(120);
        assert_eq!(r.file(), first);
        r.act(|f, cx| f.save(cx));
        assert!(!r.act(|f, _| f.dirty()));
        assert!(r.file() != first);
        // No build any more is a change as well.
        r.act(|f, cx| f.use_build(None, cx));
        assert!(r.act(|f, _| f.dirty()));
    });
}
#[gpui::test]
fn the_settings_page_moves_the_folder(cx: &mut TestAppContext) {
    both(cx, false, |mut r, _| {
        r.act(|f, cx| f.save(cx));
        let first = r.file();
        let other = r.dir.join("elsewhere");
        std::fs::create_dir_all(&other).unwrap();
        // Told before the settings are in, as at the start, or after: the same.
        let page = serde_json::json!({ "folder": other, "fallbackAreaLevel": 71, "reloadWhenSafe": false, "level": 0 });
        r.act(|f, cx| f.page_settings(&page, cx));
        assert_eq!(r.act(|f, _| (f.folder(), f.area_level(), f.cfg.level)), (other.clone(), 71., 1));
        r.act(|f, cx| f.save(cx));
        let name = r.act(|f, _| f.file());
        assert!(std::fs::read_to_string(other.join(&name)).unwrap().len() > 1000);
        assert_eq!(r.file(), first);
        // Emptied there: the game's own again.
        r.act(|f, cx| f.page_settings(&serde_json::json!({ "folder": "" }), cx));
        assert_eq!(r.act(|f, _| f.folder()), r.games);
    });
}

/// Another profile goes to its file at once, and what is said is said when it's there.
#[gpui::test]
fn a_profile_you_switch_to_is_saved(cx: &mut TestAppContext) {
    for reloads in [false, true] {
        both(cx, reloads, |mut r, [town, low, ..]| {
            r.go(town);
            r.act(|f, cx| f.save(cx));
            r.act(|f, cx| f.close_new_file(true, cx));
            let (first, file) = (r.filter.read_with(&r.cx, |f, _| f.profiles.active()), r.filter.read_with(&r.cx, |f, _| f.file()));
            r.act(|f, cx| { f.add_profile("Second", false, cx); assert!(f.switching) });
            assert!(!r.filter.read_with(&r.cx, |f, _| f.switching));
            // Written, though nobody pressed Save, and beside the first one.
            assert!(r.file().len() > 1000 && r.filter.read_with(&r.cx, |f, _| f.file()) != file);
            assert!(!r.filter.read_with(&r.cx, |f, _| f.dirty()));
            assert!(r.last().0.starts_with("Switched to Second."), "{:?}", r.last());
            // Back to a file the game knows: it's told in town, and later from a map.
            r.act(|f, cx| f.switch_profile(first, cx));
            assert_eq!(r.last().0, if reloads { "Switched to My filter. The game is on it now." } else { "Switched to My filter." }.replace("My filter", &r.filter.read_with(&r.cx, |f, _| f.profile_name(first).to_string())));
            r.go(low);
            r.act(|f, cx| f.set_level(4, cx));
            r.act(|f, cx| f.rebuild_saved(cx));
            assert!(r.last().0.starts_with("Your filter has unsaved changes"));
            r.act(|f, cx| f.save(cx));
            r.act(|f, cx| f.rebuild_saved(cx));
            assert_eq!(r.last().0, "Loot filter rebuilt with today's prices.");
        });
    }
}
/// Discard and its Undo bring the Strictness along.
#[gpui::test]
fn undo_of_discard_brings_the_strictness(cx: &mut TestAppContext) {
    both(cx, false, |mut r, _| {
        r.act(|f, cx| f.save(cx));
        let back = Rc::new(RefCell::new(None));
        let _heard = { let (back, filter) = (back.clone(), r.filter.clone()); r.cx.update(|cx| cx.subscribe(&filter, move |_, e: &FilterEvent, _| if let FilterEvent::Undoable(_, part, level) = e { *back.borrow_mut() = Some((part.clone(), *level)) })) };
        r.act(|f, cx| f.set_level(5, cx));
        r.act(|f, cx| f.edit_currency(cx, |c| c.map_from = 7));
        r.act(|f, cx| f.discard(cx));
        assert_eq!(r.filter.read_with(&r.cx, |f, _| (f.cfg.level, f.currency().map_from == 7, f.dirty())), (1, false, false));
        let (part, level) = back.borrow().clone().unwrap();
        r.act(|f, cx| f.put_back(&part, level, cx));
        assert_eq!(r.filter.read_with(&r.cx, |f, _| (f.cfg.level, f.currency().map_from, f.dirty())), (5, 7, true));
    });
}

/// What was in the file before our first save goes back, and stays until you save again.
#[gpui::test]
fn your_old_filter_goes_back(cx: &mut TestAppContext) {
    for game in [Game::Poe1, Game::Poe2] {
        let mut r = Run::new(game, true, cx);
        let name = r.filter.read_with(&r.cx, |f, _| f.file());
        std::fs::write(r.games.join(&name), "Show # mine\r\n").unwrap();
        r.act(|f, cx| f.save(cx));
        let ours = r.file();
        assert!(ours.len() > 1000);
        assert!(r.said.borrow().iter().any(|s| s.0.starts_with("Kept a copy of the filter")), "{:?}", r.said.borrow());
        // Not new to the game, so it's told at once, with the whole path.
        assert_eq!(*r.sent.borrow(), [r.games.join(&name).to_string_lossy()]);
        // Nothing half written lies beside it.
        let files: Vec<String> = std::fs::read_dir(&r.games).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
        assert!(!files.iter().any(|f| f.ends_with(".tmp")), "{files:?}");

        let b = r.filter.read_with(&r.cx, |f, _| f.before.clone());
        assert_eq!(b.len(), 1);
        r.act(|f, cx| f.put_file_back(&b[0], cx));
        assert_eq!((r.file().as_str(), r.sent.borrow().len()), ("Show # mine\r\n", 2));
        // New prices, a map and another start of the app: it stays.
        let news = |f: &mut Filter, cx: &mut gpui::Context<Filter>| { let m = Market { at: f.market.at.map(|a| a + 1000.), ..f.market.clone() }; f.set_market(m, cx) };
        r.act(news);
        let maps = MAPS[(game == Game::Poe2) as usize];
        r.go(maps[2]); r.go(maps[0]); r.wait(5);
        assert_eq!(r.file(), "Show # mine\r\n");
        let kept = r.dir.join("kept");
        let market = r.filter.read_with(&r.cx, |f, _| f.market.clone());
        let mut r = again(r, game, cx);
        r.act(news);
        assert_eq!(r.file(), "Show # mine\r\n");
        let disk = Disk::for_game(&kept, game, r.games.clone());
        assert!(!woke_filter_ui::keep_written(&public(), &disk, game, &market).unwrap());
        assert_eq!(r.file(), "Show # mine\r\n");
        // Save: ours again, with prices following, and the copy still there.
        r.act(|f, cx| f.save(cx));
        assert!(r.file().len() > 1000);
        assert_eq!(r.filter.read_with(&r.cx, |f, _| f.before.len()), 1);
    }
}
/// Another program writes the file while the app runs, or between two starts: it stays until you save, and the window says why.
#[gpui::test]
fn a_file_changed_outside_stays_until_you_save(cx: &mut TestAppContext) {
    for game in [Game::Poe1, Game::Poe2] {
        for restart in [false, true] {
            let mut r = Run::new(game, true, cx);
            let news = |f: &mut Filter, cx: &mut gpui::Context<Filter>| { let m = Market { at: f.market.at.map(|a| a + 1000.), ..f.market.clone() }; f.set_market(m, cx) };
            let why = |r: &Run| r.filter.read_with(&r.cx, |f, _| f.leaves_yours());
            r.act(|f, cx| f.save(cx));
            r.act(news); r.wait(1);
            assert!(r.file().len() > 1000 && why(&r).is_none());
            let path = r.games.join(r.filter.read_with(&r.cx, |f, _| f.file()));
            std::fs::write(&path, "theirs").unwrap();
            if restart { r = again(r, game, cx); }
            let maps = MAPS[(game == Game::Poe2) as usize];
            r.act(news); r.go(maps[2]); r.go(maps[0]); r.wait(5);
            assert_eq!((r.file().as_str(), why(&r), r.is().0), ("theirs", Some(Waits::Changed), 1), "{restart}");
            r.act(|f, cx| f.save(cx)); r.wait(1);
            assert!(r.file().len() > 1000 && why(&r).is_none());
            assert_eq!(r.filter.read_with(&r.cx, |f, _| f.before.len()), 1);
            let at = r.filter.read_with(&r.cx, |f, _| f.last_save().unwrap().prices_at);
            r.act(news); r.wait(1);
            assert_eq!(r.filter.read_with(&r.cx, |f, _| f.last_save().unwrap().prices_at), at.map(|a| a + 1000.));
        }
    }
}
/// The dock's Rebuild: only for a league without prices yet, as they'd go in by themselves. A
/// file changed outside waits for Save instead.
#[gpui::test]
fn another_league_offers_a_rebuild(cx: &mut TestAppContext) {
    let league = |r: &Run| r.filter.read_with(&r.cx, |f, _| f.rebuild_league().map(str::to_owned));
    let new = |f: &mut Filter, cx: &mut gpui::Context<Filter>| f.set_market(Market { league: "New one".into(), ..Market::default() }, cx);
    both(cx, true, |mut r, _| {
        r.act(|f, cx| f.save(cx)); r.wait(1);
        assert_eq!(league(&r), None);
        let path = r.games.join(r.filter.read_with(&r.cx, |f, _| f.file()));
        let wrote = || std::fs::metadata(&path).unwrap().modified().unwrap();
        let was = wrote();
        r.act(new); r.wait(1);
        assert_eq!((league(&r).as_deref(), wrote()), (Some("New one"), was));
        std::thread::sleep(Duration::from_millis(5));
        assert!(r.act(|f, cx| f.rebuild_saved(cx))); r.wait(1);
        assert!(wrote() > was);
        assert_eq!(league(&r), None);
        assert_eq!(r.filter.read_with(&r.cx, |f, _| f.last_save().unwrap().league), Some("New one".into()));
    });
    both(cx, true, |mut r, _| {
        r.act(|f, cx| f.save(cx)); r.wait(1);
        std::fs::write(r.games.join(r.filter.read_with(&r.cx, |f, _| f.file())), "theirs").unwrap();
        r.act(|f, cx| { let m = Market { league: "New one".into(), at: Some(woke_filter_ui::store::now()), ..f.market.clone() }; f.set_market(m, cx) }); r.wait(1);
        assert_eq!((league(&r), r.file().as_str()), (None, "theirs"));
    });
}
/// A filter saved while they went into the app's own folder isn't put over yours by itself.
#[gpui::test]
fn a_try_before_the_switch_stays_out(cx: &mut TestAppContext) {
    for game in [Game::Poe1, Game::Poe2] {
        let mut r = Run::new(game, true, cx);
        r.act(|f, cx| f.save(cx));
        let name = r.filter.read_with(&r.cx, |f, _| f.file());
        // As it lay then.
        let own = Disk::new(&r.dir.join("kept"), game);
        std::fs::create_dir_all(own.filters()).unwrap();
        std::fs::rename(r.games.join(&name), own.filters().join(&name)).unwrap();
        std::fs::remove_dir_all(woke_filter_ui::before::dir(&own)).unwrap();
        std::fs::write(r.games.join(&name), "mine").unwrap();
        let market = r.filter.read_with(&r.cx, |f, _| f.market.clone());
        let kept = r.dir.join("kept");
        assert!(!woke_filter_ui::keep_written(&public(), &Disk::for_game(&kept, game, r.games.clone()), game, &market).unwrap());
        let mut r = again(r, game, cx);
        r.act(|f, cx| { let m = Market { at: f.market.at.map(|a| a + 1000.), ..f.market.clone() }; f.set_market(m, cx) });
        assert_eq!(r.file(), "mine");
        assert!(r.filter.read_with(&r.cx, |f, _| f.last_save().is_none()));
        r.act(|f, cx| f.save(cx));
        assert!(r.file().len() > 1000 && r.filter.read_with(&r.cx, |f, _| f.before.len()) == 1);
    }
}

/// The switches on a build's Filter tab in PoB builds are the filter's own.
#[gpui::test]
fn the_builds_page_has_the_same_switches(cx: &mut TestAppContext) {
    for game in [Game::Poe1, Game::Poe2] {
        let mut r = Run::new(game, true, cx);
        let is = |r: &Run| r.filter.read_with(&r.cx, |f, _| (f.cfg.build_rules.uniques, f.cfg.build_rules.bases));
        assert_eq!(is(&r), (true, false));
        let page = |u: bool, b: bool| serde_json::json!({ "folder": "", "buildRules": { "uniques": u, "bases": b } });
        r.act(|f, cx| f.page_settings(&page(false, false), cx));
        assert_eq!(is(&r), (false, false));
        // Changed here: what the page had before doesn't undo it.
        r.act(|f, cx| f.edit(cx, |c| c.build_rules.bases = true));
        r.act(|f, cx| f.page_settings(&page(false, false), cx));
        assert_eq!(is(&r), (false, true));
        r.act(|f, cx| f.page_settings(&page(true, true), cx));
        assert_eq!(is(&r), (true, true));
    }
}

/// Settings taken over from today's app: their filter in the game stays until a save, or a level or profile picked here.
#[gpui::test]
fn todays_filter_stays_until_you_save(cx: &mut TestAppContext) {
    for game in [Game::Poe1, Game::Poe2] {
        for how in 0..3 {
            // As the takeover leaves it: saved settings, no word of ours about the file.
            let mut r = Run::new(game, true, cx);
            r.act(|f, cx| f.save(cx));
            let kept = r.dir.join("kept");
            std::fs::remove_dir_all(kept.join("filters-before")).ok();
            let name = r.filter.read_with(&r.cx, |f, _| f.file());
            std::fs::write(r.games.join(&name), "today's").unwrap();
            let market = r.filter.read_with(&r.cx, |f, _| Market { at: f.market.at.map(|a| a + 1000.), ..f.market.clone() });
            // With no window open, then with prices and a map.
            assert!(!woke_filter_ui::keep_written(&public(), &Disk::for_game(&kept, game, r.games.clone()), game, &market).unwrap());
            let mut r = again(r, game, cx);
            let maps = MAPS[(game == Game::Poe2) as usize];
            r.act(|f, cx| f.set_market(market.clone(), cx));
            r.go(maps[2]); r.go(maps[0]); r.wait(5);
            let stays = |r: &Run| r.filter.read_with(&r.cx, |f, _| f.leaves_yours() == Some(Waits::Never));
            assert_eq!((r.file().as_str(), r.is().0, stays(&r)), ("today's", 1, true));
            match how {
                0 => r.act(|f, cx| f.save(cx)),
                1 => r.act(|f, cx| f.pick_level(3, cx)),
                _ => r.act(|f, cx| f.add_profile("Second", true, cx)),
            }
            r.wait(1);
            assert!(!stays(&r), "{how}");
            assert!(r.file().len() > 1000, "{how}");
            if how == 2 { assert_eq!(std::fs::read_to_string(r.games.join(&name)).unwrap(), "today's"); continue }
            assert_eq!(r.filter.read_with(&r.cx, |f, _| f.before.len()), 1);
            // From here it keeps itself up.
            r.go(maps[2]); r.go(maps[0]); r.wait(5);
            if how == 0 { assert_eq!(r.is().0, 4) }
            let at = r.filter.read_with(&r.cx, |f, _| f.last_save().unwrap().prices_at);
            r.act(|f, cx| { let m = Market { at: at.map(|a| a + 1000.), ..f.market.clone() }; f.set_market(m, cx) });
            r.wait(1);
            assert_eq!(r.filter.read_with(&r.cx, |f, _| f.last_save().unwrap().prices_at), at.map(|a| a + 1000.));
        }
    }
}

/// A settings file that can't be read is never taken for a new player's: nothing goes over it, and Retry reads it.
#[gpui::test]
fn settings_that_cannot_be_read_stay(cx: &mut TestAppContext) {
    for game in [Game::Poe1, Game::Poe2] {
        let mut r = Run::new(game, true, cx);
        r.act(|f, cx| f.add_profile("Second", true, cx));
        let kept = r.dir.join("kept/loot").join(if game == Game::Poe2 { "poe2" } else { "poe1" });
        let (file, away) = (kept.join("settings.json"), kept.join("away.json"));
        let mut r = again(r, game, cx);
        std::fs::rename(&file, &away).unwrap();
        std::fs::create_dir(&file).unwrap();
        r = again(r, game, cx);
        assert!(r.filter.read_with(&r.cx, |f, _| !f.ready() && f.error.is_some()));
        r.act(|f, cx| { f.keep_apart("x", 1.into(), cx); f.add_profile("Third", false, cx); f.rename_profile(1, "Other", cx); f.delete_profile(1, cx) });
        assert!(file.is_dir());
        std::fs::remove_dir(&file).unwrap();
        std::fs::rename(&away, &file).unwrap();
        r.act(|f, cx| f.retry(cx));
        assert_eq!(r.filter.read_with(&r.cx, |f, _| (f.error.clone(), f.profiles.list().len(), f.profile_name(f.profiles.active()))), (None, 2, "Second".into()));
    }
}
/// A name typed letter by letter is one step, until the box is left.
#[gpui::test]
fn typing_is_one_step(cx: &mut TestAppContext) {
    both(cx, false, |mut r, _| {
        let steps = |r: &Run| r.filter.read_with(&r.cx, |f, _| f.timeline.steps.len());
        r.act(|f, cx| f.edit(cx, |c| c.rules.insert(0, woke_filter_ui::rules::new_rule(1., 1))));
        // Also with as many steps as are kept.
        for n in 0..60 { r.act(|f, cx| f.edit_currency(cx, |c| c.on = n % 2 == 0)); r.act(|f, cx| f.edit(cx, |c| c.rules[0].on = n % 2 == 0)) }
        r.act(|f, cx| f.edit(cx, |c| c.rules[0].name = "First".into()));
        let n = steps(&r);
        let mut name = |r: &mut Run, to: &'static str| r.act(|f, cx| f.edit_growing("name-1", cx, |c| c.rules[0].name = to.into()));
        for to in ["M", "My", "My rule"] { name(&mut r, to) }
        assert_eq!(steps(&r), (n + 1).min(50));
        r.act(|f, _| f.grown_up());
        name(&mut r, "Mine");
        assert_eq!(steps(&r), (n + 2).min(50));
        r.act(|f, cx| f.undo(cx));
        assert_eq!(r.filter.read_with(&r.cx, |f, _| f.cfg.rules[0].name.to_string()), "My rule");
        r.act(|f, cx| f.undo(cx));
        assert_eq!(r.filter.read_with(&r.cx, |f, _| f.cfg.rules[0].name.to_string()), "First");
    });
}
/// Prices on their way into the file don't take changes along that wait for Save.
#[gpui::test]
fn prices_never_save_your_changes(cx: &mut TestAppContext) {
    both(cx, false, |mut r, _| {
        r.act(|f, cx| f.save(cx));
        let was = r.file();
        r.act(|f, cx| {
            let m = Market { at: Some(woke_filter_ui::store::now() + 1.), ..f.market.clone() };
            f.set_market(m, cx);
            f.set_level(5, cx);
        });
        assert_eq!((r.file() == was, r.filter.read_with(&r.cx, |f, _| (f.dirty(), f.last_save().unwrap().level))), (true, (true, 1)));
        // Taken back, they go in after all.
        r.act(|f, cx| f.set_level(1, cx));
        assert!(r.filter.read_with(&r.cx, |f, _| !f.dirty() && f.last_save().unwrap().prices_at == f.market.at));
    });
}

/// Prices that arrive before the settings are read reach the file too, and one without any never does.
#[gpui::test]
fn prices_that_come_first_go_in(cx: &mut TestAppContext) {
    for game in [Game::Poe1, Game::Poe2] {
        let mut r = Run::new(game, false, cx);
        r.act(|f, cx| f.save(cx));
        let (was, file) = (r.filter.read_with(&r.cx, |f, _| f.last_save().unwrap().prices_at), r.games.join(r.filter.read_with(&r.cx, |f, _| f.file())));
        std::thread::sleep(Duration::from_millis(5));
        // `open` hands its prices over before anything is read.
        let mut r = again(r, game, cx);
        let (now, at) = r.filter.read_with(&r.cx, |f, _| (f.last_save().unwrap().prices_at, f.market.at));
        assert!(now > was && now == at, "{game:?}: {was:?}, then {now:?} of {at:?}");
        let wrote = std::fs::metadata(&file).unwrap().modified().unwrap();
        r.act(|f, cx| f.set_market(Market { league: "Standard".into(), ..Market::default() }, cx));
        assert_eq!(std::fs::metadata(&file).unwrap().modified().unwrap(), wrote, "{game:?}: written without prices");
    }
}

/// A copy that can't be put back leaves the file alone, so its profile goes on following
/// prices, also when you switched to another one while it was tried.
#[gpui::test]
fn a_failed_put_back_forgets_nothing(cx: &mut TestAppContext) {
    for game in [Game::Poe1, Game::Poe2] {
        for switch in [false, true] {
            let mut r = Run::new(game, true, cx);
            let (first, name) = r.filter.read_with(&r.cx, |f, _| (f.profiles.active(), f.file()));
            std::fs::write(r.games.join(&name), "Show # mine\r\n").unwrap();
            r.act(|f, cx| f.save(cx));
            r.act(|f, cx| f.add_profile("Other", true, cx));
            let other = r.filter.read_with(&r.cx, |f, _| f.profiles.active());
            r.act(|f, cx| f.switch_profile(first, cx));
            r.wait(1);
            let (saved, b) = r.filter.read_with(&r.cx, |f, _| (f.last_save(), f.before.clone()));
            assert!(saved.is_some());
            // The copy is gone.
            let copies = woke_filter_ui::before::dir(&Disk::for_game(&r.dir.join("kept"), game, r.games.clone()));
            for f in std::fs::read_dir(&copies).unwrap() { let f = f.unwrap().path(); if f.extension().is_some_and(|e| e == "filter") { std::fs::remove_file(f).unwrap() } }
            r.act(|f, cx| { f.put_file_back(&b[0], cx); if switch { assert!(f.switch_profile(other, cx)) } });
            r.wait(1);
            r.filter.update(&mut r.cx, |f, _| { assert!(f.error.as_ref().is_some_and(|e| e.starts_with("Not put back")), "{:?}", f.error); f.error = None });
            let last = |f: &Filter| if switch { f.profiles.list().iter().find(|p| p["id"] == first).and_then(|p| woke_filter_ui::store::last_save(p["data"].as_object()?)) } else { f.last_save() };
            assert_eq!(r.filter.read_with(&r.cx, |f, _| last(f)), saved, "{game:?} switched {switch}");
            // And after another start of the app, whose newer prices went in.
            let r = again(r, game, cx);
            let now = r.filter.read_with(&r.cx, |f, _| last(f));
            assert!(now.as_ref().and_then(|s| s.prices_at) >= saved.as_ref().and_then(|s| s.prices_at));
            let bare = |s: Option<woke_filter_ui::store::LastSave>| s.map(|s| woke_filter_ui::store::LastSave { prices_at: None, ..s });
            assert_eq!(bare(now), bare(saved), "{game:?} switched {switch}, started again");
        }
    }
}

/// Save, and at once the other game: it's written all the same, once, and nothing is typed into the other game.
#[gpui::test]
fn a_save_survives_a_change_of_games(cx: &mut TestAppContext) {
    use woke_filter_ui::leaving::Leaving;
    for game in [Game::Poe1, Game::Poe2] {
        let mut r = Run::new(game, true, cx);
        let leaving = Leaving::default();
        r.filter.update(&mut r.cx, |f, cx| { f.set_level(5, cx); f.save(cx) });
        let (filter, weak) = (r.filter.clone(), r.filter.downgrade());
        r.cx.update(|cx| { leaving.let_go(filter, cx); assert!(leaving.has(game, cx)) });
        // The overlay holds nothing of it from here on.
        let (sent, dir, games, run, name) = (r.sent.clone(), r.dir.clone(), r.games.clone(), r.cx.clone(), r.filter.read_with(&r.cx, |f, _| f.file()));
        r.dir = dir.with_extension("kept");
        drop(r);
        for _ in 0..20_000 {
            run.run_until_parked();
            if !run.update(|cx| leaving.has(game, cx)) { break }
            run.executor().advance_clock(Duration::from_millis(100));
            std::thread::sleep(Duration::from_millis(1));
        }
        run.run_until_parked();
        assert!(!run.update(|cx| leaving.has(game, cx)) && weak.upgrade().is_none(), "let go once it's written");
        assert!(std::fs::read_to_string(games.join(&name)).unwrap().len() > 1000);
        assert!(sent.borrow().is_empty(), "{:?}", sent.borrow());
        let r = Run::open(dir, game, true, cx);
        assert_eq!(r.filter.read_with(&r.cx, |f, _| (f.cfg.level, f.last_save().map(|s| s.level), f.dirty())), (5, Some(5), false));

        // The game comes back before that is done: the same filter goes on.
        let mut r = r;
        r.filter.update(&mut r.cx, |f, cx| { f.set_level(2, cx); f.save(cx) });
        let filter = r.filter.clone();
        let same = r.cx.update(|cx| { leaving.let_go(filter, cx); let other = if game == Game::Poe1 { Game::Poe2 } else { Game::Poe1 }; assert!(leaving.take(other, cx).is_none()); leaving.take(game, cx) });
        assert!(same.as_ref() == Some(&r.filter) && !r.cx.update(|cx| leaving.has(game, cx)));
        r.settle();
        assert_eq!(r.filter.read_with(&r.cx, |f, _| f.last_save().map(|s| s.level)), Some(2));
        // One with nothing to write is let go at once.
        r.wait(1);
        let filter = r.filter.clone();
        r.cx.update(|cx| { leaving.let_go(filter, cx); assert!(!leaving.has(game, cx)) });
    }
}

/// Nothing shows the filter: its build is let go, and all that was known of it still is. What shows it has it again.
#[gpui::test]
fn it_is_let_go_when_nothing_shows_it(cx: &mut TestAppContext) {
    both(cx, true, |mut r, [town, low, ..]| {
        r.act(|f, cx| f.save(cx));
        let first = r.file();
        let held = |r: &Run| r.filter.read_with(&r.cx, |f, _| f.built.is_some());
        let known = |r: &Run| (ids(r), r.filter.read_with(&r.cx, |f, _| (f.waiting(), f.homeless(), f.by_hand(), f.stamp(), f.dirty(), f.game_failed())));
        let up = r.act(|f, cx| f.show(cx));
        r.wait(65);
        assert!(held(&r));
        let was = known(&r);
        drop(up);
        r.wait(25);
        assert!(!held(&r));
        assert_eq!(known(&r), was);
        // The same one again for what shows it.
        let up = r.act(|f, cx| f.show(cx));
        assert!(held(&r));
        assert_eq!(known(&r).0, was.0);
        drop(up);
        r.wait(25);
        // A key's step and a save write a whole file, with no build held.
        assert!(!held(&r));
        r.go(town);
        r.act(|f, cx| { f.step(1, cx); });
        r.wait(1);
        let second = r.file();
        assert!(second.len() > 1000 && second != first);
        r.wait(25);
        assert!(!held(&r));
        r.go(low);
        r.act(|f, cx| f.edit(cx, |c| c.level = 1));
        r.wait(25);
        assert!(!held(&r));
        r.act(|f, cx| f.save(cx));
        r.wait(1);
        assert_eq!(r.file(), first);
    });
}

/// PoE 1: what the last prices listed is in the settings at once, for a start with none.
#[gpui::test]
fn the_safety_nets_list_is_kept_without_a_save(cx: &mut TestAppContext) {
    let mut r = Run::new(Game::Poe1, false, cx);
    // Without a single item's price it's as if there were none.
    let last = |r: &Run| r.filter.read_with(&r.cx, |f, _| f.cfg.safety_net.last.clone());
    assert!(last(&r).is_none());
    let mirror = woke_loot::economy::Price { kind: "Currency".into(), name: "Mirror of Kalandra".into(), chaos: 90_000., ..Default::default() };
    r.act(|f, cx| { let m = Market { prices: Some(Arc::new(Snapshot { divine: Some(170.), items: vec![mirror], ..Snapshot::default() })), ..f.market.clone() }; f.set_market(m, cx) });
    r.wait(5);
    let listed = last(&r);
    assert_eq!(listed.as_ref().and_then(|l| l.line), Some(20.));
    let r = again(r, Game::Poe1, cx);
    assert_eq!(r.filter.read_with(&r.cx, |f, _| f.cfg.safety_net.last.clone()), listed);
    let kept = serde_json::from_slice::<serde_json::Value>(&std::fs::read(r.dir.join("kept/loot/poe1/settings.json")).unwrap()).unwrap();
    assert!(kept["safetyNet"]["last"].is_object(), "{kept}");
}

/// Undo puts back settings as they were: an update's one-time changes to old ones aren't done to them again.
#[gpui::test]
fn undo_gives_back_the_same_settings(cx: &mut TestAppContext) {
    both(cx, false, |mut r, _| {
        let of = |r: &Run| r.filter.read_with(&r.cx, |f, _| f.cfg.save()["presets"].clone());
        let was = of(&r);
        r.act(|f, cx| f.edit_currency(cx, |c| c.line = 3.5));
        assert_ne!(of(&r), was);
        r.act(|f, cx| f.undo(cx));
        assert_eq!(of(&r), was);
    });
}
