//! Item info with no window open, in both games, on a made-up app.
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_core::GameData;
use woke_feature::*;
use woke_item_info::feature::{Do, ItemInfo, KIND, Place, Shown, View, first};
use woke_item_info::links::Site;
use woke_item_info::press;
use woke_settings::Game;

#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>>, did: Mutex<Vec<String>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
    fn ask(&self, _: Option<Game>, op: &str, _: &Value) -> Asked { panic!("{op}") }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, t: &str) { self.did(format!("stash {t}")) }
    fn sound(&self, _: Sound) {}
    fn open(&self, kind: &str, to: Value) { self.did(format!("open {kind} {to}")) }
    fn link(&self, url: &str) { self.did(format!("link {url}")) }
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn data_root(&self, _: Game) -> PathBuf { public() }
    fn log(&self, line: &str) { println!("log: {line}") }
}
impl Fake { fn did(&self, what: String) { self.did.lock().unwrap().push(what) } }
fn public() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public") }
struct Play { app: Arc<Fake>, all: Features, h: Handle<ItemInfo> }
impl Play {
    fn new(game: Game, more: Value) -> Play {
        let app = Arc::new(Fake::default());
        let mut entry = first();
        for (k, v) in json!({ "wmId": 2, "wmType": KIND, "wmWants": "hide", "maps": { "selectedStats": [1] } }).as_object().unwrap().iter().chain(more.as_object().unwrap()) { entry[k] = v.clone() }
        *app.settings.lock().unwrap() = Arc::new(json!({ "widgets": [entry], "woke": { "off": [] } }));
        let all = Features::new(app.clone(), Played::new(game, "Mirage"));
        let h = all.add(ItemInfo::default);
        let p = Play { app, all, h };
        p.told();
        p.until("starts", |_, _| true);
        p
    }
    fn told(&self) { self.all.settings(&|k| k == KIND) }
    fn entry(&self) -> Value { self.app.settings()["widgets"][0].clone() }
    fn set(&self, k: &str, v: Value) { self.app.change(&mut |s| s["widgets"][0][k] = v.clone()); self.told() }
    fn until(&self, what: &str, f: impl Fn(&Shown, &Value) -> bool) -> Arc<Shown> {
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            if let Some(s) = self.h.state() && f(&s, &self.entry()) { return s }
            assert!(Instant::now() < end, "{what}: {:?} {}", self.h.state(), self.entry());
            std::thread::sleep(Duration::from_millis(3));
        }
    }
}
const BELT: &str = include_str!("../../../../../../testing/fixtures/items/rare-belt-catalysed.txt");
const TARGE: &str = include_str!("../../../../../../testing/fixtures/poe2/RareGoldenTarge.txt");

#[test]
fn a_card_goes_with_the_overlay_and_a_page_stays() {
    for (game, text) in [(Game::Poe1, BELT), (Game::Poe2, TARGE)] {
        let (p, poe2) = (Play::new(game, json!({ "wikiKey": "Alt + W", "poedbKey": "P" })), game == Game::Poe2);
        let data = GameData::load(&public(), if poe2 { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).unwrap();
        let key = |target: &str| press::of(target, text, Some(&data), poe2, true);
        let at = |right| Some(Place { right, screen: (1600., 900.) });
        p.h.act(Do::Press(key(press::CARD), at(true)));
        let s = p.until("card", |s, _| matches!(s.view.as_deref(), Some(View::Card(_))));
        assert_eq!((s.keys.sites[0].as_deref(), &s.keys.sites[1]), (Some("Alt + W"), &None), "a plain letter is typed on a page");
        let e = p.entry();
        assert_eq!((&e["wmWants"], &e["wmFlags"][0], &e["anchor"]["pos"], &e["anchor"]["y"]), (&json!("hide"), &json!("hide-on-blur"), &json!("cr"), &json!(50)));
        assert!((e["anchor"]["x"].as_f64().unwrap() - (100. - 986. / 1600. * 900. / 16.)).abs() < 0.01);
        // From the card to a page: on the same side, and kept while you play.
        p.h.act(Do::Open(Site::Poedb));
        let page = p.until("page", |s, _| matches!(s.view.as_deref(), Some(View::Page(_, Site::Poedb))));
        assert_ne!(page.visit, s.visit);
        let e = p.entry();
        assert_eq!((&e["wmFlags"][0], &e["anchor"]["pos"], &e["anchor"]["y"]), (&json!("invisible-on-blur"), &json!("tr"), &json!(6)));
        // Another key on the other side, the same item: a new visit.
        p.h.act(Do::Press(key("open-wiki"), at(false)));
        p.until("wiki", |s, e| s.visit > page.visit && matches!(s.view.as_deref(), Some(View::Page(_, Site::Wiki))) && e["anchor"]["pos"] == "tl");
        // What the overlay writes of its windows, late or early, is nothing to it.
        p.set("wmWants", json!("show"));
        p.set("wmWants", json!("hide"));
        p.h.act(Do::Closed(page.visit));
        assert!(matches!(p.until("still", |_, _| true).view.as_deref(), Some(View::Page(..))), "that was the one before");
        p.h.act(Do::Closed(p.h.state().unwrap().visit));
        p.until("over", |s, _| s.view.is_none());
        p.h.act(Do::Press(press::Press::Bookmarks, None));
        p.until("saved pages", |s, e| s.view.as_deref() == Some(&View::Bookmarks) && e["anchor"]["pos"] == "tl");
        p.h.act(Do::Similar);
        p.h.act(Do::Closed(p.h.state().unwrap().visit));
        p.until("ended", |s, _| s.view.is_none());
        assert_eq!(p.app.did.lock().unwrap()[..], vec![format!("open {KIND} null"); 4], "no item, no search");
        // Its name in quotes, by the key and from the card.
        let name = if poe2 { "Golden Targe" } else { text.lines().nth(3).unwrap() };
        p.h.act(Do::Press(key("search-similar"), at(false)));
        p.h.act(Do::Press(key(press::CARD), at(false)));
        let card = p.until("a card", |s, _| matches!(s.view.as_deref(), Some(View::Card(_)))).visit;
        p.h.act(Do::Closed(card));
        p.h.act(Do::Similar);
        p.until("stash", |_, _| p.app.did.lock().unwrap().iter().filter(|d| d.starts_with("stash")).count() == 2);
        assert_eq!(p.app.did.lock().unwrap()[4..], [format!("stash \"{name}\""), format!("open {KIND} null"), format!("stash \"{name}\"")]);
        assert_eq!(p.entry()["maps"], json!({ "selectedStats": [1] }), "the old map ratings are Map Mods' to read");
    }
}
#[test]
fn saved_pages_are_the_settings_own() {
    for game in [Game::Poe1, Game::Poe2] {
        let p = Play::new(game, json!({ "bookmarks": [{ "id": 3, "name": "Fossils", "url": "https://www.poewiki.net/wiki/Fossil" }] }));
        let star = |url: &str| p.h.act(Do::Star { url: url.into(), title: "Ring".into() });
        star("https://poedb.tw/us/Ring");
        let s = p.until("saved", |s, _| s.bookmarks.len() == 2);
        // Changed on another machine or an import meanwhile: that is kept.
        p.set("bookmarks", json!([{ "id": 3, "name": "Mine", "url": "https://www.poewiki.net/wiki/Fossil" }, { "id": 4, "name": "Ring", "url": "https://poedb.tw/us/Ring" }]));
        p.h.act(Do::Remove(3));
        p.until("removed", |s, _| s.bookmarks.len() == 1);
        p.h.act(Do::Put(0, s.bookmarks[0].clone()));
        p.until("back", |s, e| s.bookmarks[0].id == 3 && e["bookmarks"].as_array().unwrap().len() == 2);
        star("https://poedb.tw/us/Ring");
        p.until("taken out", |s, _| s.bookmarks.len() == 1);
        star("javascript:alert(1)");
        p.told();
        assert_eq!(p.entry()["bookmarks"].as_array().unwrap().len(), 1);
    }
}
#[test]
fn nothing_is_there_after_a_start_or_in_the_other_game() {
    let p = Play::new(Game::Poe1, json!({ "wmWants": "show", "wmFlags": ["invisible-on-blur", "menu::skip"] }));
    p.until("nothing", |s, _| s.view.is_none());
    p.h.act(Do::Press(press::of("open-wiki", "Rarity: Unique\nMade Up Cord", Some(&GameData::load(&public(), woke_core::Game::Poe1).unwrap()), false, true), None));
    p.until("a page by its name", |s, _| matches!(s.view.as_deref(), Some(View::Page(n, _)) if n.ref_name == "Made Up Cord"));
    p.all.played(Played::new(Game::Poe2, "Standard"));
    p.until("other game", |s, _| s.poe2 && s.view.is_none());
}
