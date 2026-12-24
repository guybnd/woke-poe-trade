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
use woke_filter_ui::{Back, Disk, Filter, FilterEvent, GameFilter, Market};
use woke_loot::compose::Snapshot;
use woke_loot::tuning::Game;

fn public() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public") }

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
        let games = dir.join("the game's");
        let disk = Disk::for_game(&dir.join("kept"), game, games.clone());
        let market = Market { prices: Some(Arc::new(Snapshot { divine: Some(170.), ..Snapshot::default() })), league: "Standard".into(), at: Some(woke_filter_ui::store::now()), ..Market::default() };
        let filter = cx.update(|cx| Filter::open(public(), disk, game, None, market, cx));
        let (said, sent) = (Rc::new(RefCell::new(vec![])), Rc::new(RefCell::new(vec![])));
        let _sub = cx.update(|cx| {
            let said = said.clone();
            cx.subscribe(&filter, move |_, e: &FilterEvent, _| match e {
                FilterEvent::Toast(t) => said.borrow_mut().push((t.to_string(), None)),
                FilterEvent::Switched(t, b) => said.borrow_mut().push((t.to_string(), Some(*b))),
                _ => {}
            })
        });
        if reloads {
            let sent = sent.clone();
            filter.update(cx, |f, _| f.reloads_with(Some(Rc::new(move |file: &str, _: &mut gpui::App| sent.borrow_mut().push(file.to_string())))));
        }
        let mut run = Run { filter, said, sent, dir, games, cx: cx.clone(), _sub };
        run.settle();
        run
    }
    fn settle(&mut self) {
        for _ in 0..20_000 {
            self.cx.run_until_parked();
            if self.filter.read_with(&self.cx, |f, _| f.error.is_some() || f.built.is_some() && !f.building && !f.saving) { return }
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
