//! The Regex library inside a made-up app, in both games, with no window open.
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_feature::*;
use woke_regex_library::KIND;
use woke_regex_library::change::Draft;
use woke_regex_library::feature::{Do, Regexes, Shown};
use woke_regex_library::list::Sort;
use woke_settings::Game;
use woke_tree::Change;

#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>>, saves: Mutex<u32>, searched: Mutex<Vec<String>>, faults: Mutex<Vec<String>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) {
        let mut s = self.settings.lock().unwrap();
        let mut v = (**s).clone();
        f(&mut v);
        if v != **s { *self.saves.lock().unwrap() += 1; *s = Arc::new(v) }
    }
    fn ask(&self, _: Option<Game>, op: &str, _: &Value) -> Asked { panic!("asked for {op}") }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { panic!("chat") }
    fn search_stash(&self, t: &str) { self.searched.lock().unwrap().push(t.into()) }
    fn sound(&self, _: Sound) {}
    fn open(&self, _: &str, _: Value) {}
    fn link(&self, _: &str) {}
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { self.faults.lock().unwrap().push(line.into()) }
}
const GAMES: [Game; 2] = [Game::Poe1, Game::Poe2];
fn two(g: Game) -> bool { g == Game::Poe2 }
fn entry(id: i64, name: &str, folder: &str) -> Value { json!({ "id": id, "name": name, "text": format!("\"{name}\""), "category": folder, "tags": [], "notes": "mine", "hotkey": null, "patch": "3.20", "later": "kept" }) }
/// Both games have a list; the other's must never change.
fn settings() -> Value {
    let list = || json!({ "starters": true, "entries": [entry(1, "b10", "Maps"), entry(2, "b9", "Maps/Red"), entry(3, "a", "")], "folders": ["Maps", "Maps/Red", "Empty"], "later": 1 });
    let mut w = list();
    for (k, v) in json!({ "wmId": 5, "wmType": KIND, "enableHotkeys": true, "poe2": list() }).as_object().unwrap() { w[k] = v.clone() }
    json!({ "widgets": [{ "wmId": 1, "wmType": "price-check" }, w] })
}
struct Run { app: Arc<Fake>, all: Features, h: Handle<Regexes>, game: Game, was: Value }
fn run_on(game: Game, was: Value) -> Run {
    let app = Arc::<Fake>::default();
    *app.settings.lock().unwrap() = Arc::new(was.clone());
    let all = Features::new(app.clone(), Played::new(game, "Mirage"));
    let h = all.add(Regexes::default);
    all.settings(&|k| k == KIND);
    let r = Run { app, all, h, game, was };
    r.until("started", |_| true);
    r
}
impl Run {
    fn until(&self, what: &str, f: impl Fn(&Shown) -> bool) -> Arc<Shown> {
        let end = Instant::now() + Duration::from_secs(8);
        loop {
            if let Some(s) = self.h.state() && f(&s) { return s }
            assert!(Instant::now() < end, "{what}: {:?}", self.h.state());
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    /// Done, with all that was asked before it.
    fn act(&self, what: Do) -> Arc<Shown> {
        self.h.act(what);
        self.h.act(Do::Say("now".into()));
        let s = self.until("done", |s| s.note.as_ref().is_some_and(|n| n.text == "now"));
        self.h.act(Do::NoteOver(s.note.as_ref().unwrap().n));
        self.until("note gone", |s| s.note.is_none())
    }
    fn tool(&self) -> Value { self.app.settings()["widgets"][1].clone() }
    fn list(&self) -> Value { let t = self.tool(); if two(self.game) { t["poe2"].clone() } else { t } }
    fn ids(&self) -> Vec<i64> { self.list()["entries"].as_array().unwrap().iter().map(|e| e["id"].as_i64().unwrap()).collect() }
    fn saves(&self) -> u32 { *self.app.saves.lock().unwrap() }
    /// The other game's list and what the app doesn't know are as they were.
    fn stop(self) {
        assert!(self.all.stop(Duration::from_secs(5)));
        let (now, was) = (&self.app.settings()["widgets"], &self.was["widgets"]);
        if two(self.game) { assert_eq!((&now[1]["entries"], &now[1]["folders"]), (&was[1]["entries"], &was[1]["folders"])) } else { assert_eq!(now[1]["poe2"], was[1]["poe2"]) }
        assert_eq!((&now[0], &now[1]["later"]), (&was[0], &was[1]["later"]));
        assert_eq!(*self.app.faults.lock().unwrap(), Vec::<String>::new());
    }
}

#[test]
fn a_search_goes_to_the_game_and_a_form_is_saved() {
    for g in GAMES {
        let r = run_on(g, settings());
        r.act(Do::Tree(vec![Change::Open(1)]));
        r.act(Do::Search(3));
        r.act(Do::Search(77));
        assert_eq!(*r.app.searched.lock().unwrap(), ["\"b10\"", "\"a\""]);
        assert_eq!(r.saves(), 0, "nothing was changed");
        let d = Draft { name: " new ".into(), text: "life".into(), folder: "Maps".into(), tags: vec!["x".into()], notes: String::new(), hotkey: Some("F5".into()), negate: true };
        let s = r.act(Do::Put(None, d.clone()));
        assert_eq!((s.put.unwrap().1, s.library.get(4).unwrap().typed.as_str()), (4, "\"!life\""));
        // The one it was opened on went meanwhile: it comes as a new one.
        let s = r.act(Do::Put(Some((99, "gone".into())), d.clone()));
        assert_eq!(s.put.unwrap().1, 5);
        let was = r.list()["entries"][0].clone();
        r.act(Do::Put(Some((1, "\"b10\"".into())), Draft { name: "named".into(), text: "\"b10\"".into(), ..Draft::default() }));
        let now = r.list()["entries"][0].clone();
        assert_eq!((&now["name"], &now["patch"], &now["later"], now.get("negate")), (&json!("named"), &was["patch"], &was["later"], None));
        r.stop();
    }
}
#[test]
fn what_is_removed_comes_back_where_it_was() {
    for g in GAMES {
        let r = run_on(g, settings());
        r.h.act(Do::Tree(vec![Change::Remove(vec![1, 3])]));
        let n = r.until("removed", |s| s.note.is_some()).note.clone().unwrap();
        assert_eq!((n.text.as_str(), n.undo, r.ids()), ("Removed 2 strings", true, vec![2]));
        // Something new since stays.
        r.h.act(Do::Undo(n.n));
        r.until("back", |s| s.library.all.len() == 3 && s.note.is_none());
        assert_eq!(r.ids(), [1, 2, 3]);
        r.h.act(Do::Undo(n.n));
        r.h.act(Do::RemoveFolder("Maps".into()));
        let n = r.until("folder", |s| s.note.is_some()).note.clone().unwrap();
        assert_eq!((n.text.as_str(), r.ids(), &r.list()["folders"]), ("Removed \"Maps\" and 2 strings", vec![3], &json!(["Empty"])));
        r.h.act(Do::Undo(n.n));
        r.until("folder back", |s| s.library.all.len() == 3);
        assert_eq!((r.ids(), r.list()["folders"].as_array().unwrap().len()), (vec![1, 2, 3], 3));
        r.stop();
    }
}
#[test]
fn the_other_games_list_comes_when_it_is_played() {
    for g in GAMES {
        let r = run_on(g, settings());
        r.act(Do::Sort(Sort::Name));
        assert_eq!(r.list()["sortBy"], "name");
        let other = if two(g) { Game::Poe1 } else { Game::Poe2 };
        r.all.played(Played::new(other, "Mirage"));
        let s = r.until("the other", |s| s.poe2 == two(other) && !s.library.all.is_empty());
        assert_eq!((s.library.sort, s.note.clone()), (Sort::Manual, None));
        r.stop();
    }
}
#[test]
fn poe2_gets_its_starters_once() {
    let was = json!({ "widgets": [{ "wmId": 1, "wmType": "price-check" }, { "wmId": 5, "wmType": KIND, "entries": [entry(1, "mine", "")], "later": 1 }] });
    let r = run_on(Game::Poe2, was);
    let s = r.until("starters", |s| !s.library.all.is_empty());
    assert!(s.library.all.iter().all(|x| x.folder.starts_with("PoE 2")), "{:?}", s.library.all);
    let (all, saves) = (s.library.all.len(), r.saves());
    r.h.act(Do::RemoveFolder("PoE 2".into()));
    r.until("gone", |s| s.library.all.is_empty());
    r.all.settings(&|k| k == KIND);
    let s = r.act(Do::Search(1));
    assert!(all > 0 && s.library.all.is_empty() && r.saves() == saves + 1, "they don't come back");
    r.stop();
}
#[test]
fn what_a_site_built_is_saved_once() {
    for g in GAMES {
        let r = run_on(g, settings());
        let save = || Do::Save { name: "Map".into(), text: "pack".into(), folder: "Maps".into() };
        r.h.act(save());
        r.until("saved", |s| s.note.as_ref().is_some_and(|n| n.text == "Saved to the Regex library") && s.library.all.len() == 4);
        r.h.act(save());
        r.until("known", |s| s.note.as_ref().is_some_and(|n| n.text == "Already in the Regex library") && s.library.all.len() == 4);
        r.stop();
    }
}
