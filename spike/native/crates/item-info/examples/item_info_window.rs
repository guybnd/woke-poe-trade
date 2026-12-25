//! The Item info window off screen with a made-up game and no browser, in both
//! games: `item_info_window <out folder>`. On Linux. It's worked as a player
//! does, and a step that does nothing fails it.
#[cfg(not(target_os = "linux"))]
fn main() {}
#[cfg(target_os = "linux")]
#[path = "../../window/examples/stage/mod.rs"]
mod stage;
#[cfg(target_os = "linux")]
fn main() { linux::main() }
#[cfg(target_os = "linux")]
mod linux {
use super::stage::Run;
use gpui::{point, px};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_core::GameData;
use woke_feature::*;
use woke_item_info::feature::{Do, ItemInfo, KIND, Place, Shown, first};
use woke_item_info::press;
use woke_item_info::ui::ItemInfoWindow;
use woke_pages::sites::{Ask, Heard};
use woke_settings::Game;
use woke_window::site;

fn public() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public") }
#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>>, did: Mutex<Vec<String>> }
impl Fake { fn did(&self, what: String) { self.did.lock().unwrap().push(what) } }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
    fn ask(&self, _: Option<Game>, op: &str, _: &Value) -> Asked { panic!("{op}") }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, t: &str) { self.did(format!("stash {t}")) }
    fn sound(&self, _: Sound) {}
    fn open(&self, kind: &str, _: Value) { self.did(format!("open {kind}")) }
    fn link(&self, _: &str) {}
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn data_root(&self, _: Game) -> PathBuf { public() }
    fn log(&self, line: &str) { println!("log: {line}") }
}
struct Play { out: PathBuf, h: Handle<ItemInfo>, r: Run, app: Arc<Fake>, all: Features, data: GameData, asks: Rc<RefCell<Vec<(u64, Ask)>>> }
impl Play {
    fn new(out: PathBuf, poe2: bool, tag: &str) -> Play {
        let app = Arc::new(Fake::default());
        let mut entry = first();
        for (k, v) in json!({ "wmId": 3, "wmType": KIND, "wmWants": "hide", "hotkey": "Alt + I", "wikiKey": "Alt + W", "poedbKey": "Alt + Q", "craftOfExileKey": "C", "bookmarksKey": "Alt + B" }).as_object().unwrap() { entry[k] = v.clone() }
        *app.settings.lock().unwrap() = Arc::new(json!({ "widgets": [entry.clone()], "woke": { "off": [] } }));
        let all = Features::new(app.clone(), Played::new(if poe2 { Game::Poe2 } else { Game::Poe1 }, "Mirage"));
        let h = all.add(ItemInfo::default);
        let mut r = Run::new(out.clone(), tag, poe2, (1600., 900.), vec![entry], { let h = h.clone(); move |a| a.add(move |at, w, cx| ItemInfoWindow::new(at, h.clone(), w, cx)) });
        let asks: Rc<RefCell<Vec<(u64, Ask)>>> = Rc::default();
        let to = asks.clone();
        r.with(move |_, _, cx| site::connect(move |id, ask, _| { to.borrow_mut().push((id, ask)); true }, cx));
        let data = GameData::load(&public(), if poe2 { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).unwrap();
        let mut p = Play { out, h, r, app, all, data, asks };
        p.all.settings(&|k| k == KIND);
        p.until("starts", |_, _| true);
        p
    }
    fn entry(&self) -> Value { self.app.settings()["widgets"][0].clone() }
    fn until(&mut self, what: &str, f: impl Fn(&Shown, &Value) -> bool) {
        let end = Instant::now() + Duration::from_secs(5);
        loop { self.r.settle(); if let Some(s) = self.h.state() && f(&s, &self.entry()) { return } assert!(Instant::now() < end, "{}: {what}: {:?} {}", self.r.tag, self.h.state(), self.entry()) }
    }
    /// A key with the mouse on the item: the window comes where the settings have it by then.
    fn press(&mut self, target: &str, text: &str, right: bool) {
        let was = self.h.state().unwrap().visit;
        let poe2 = self.r.tag == "poe2";
        self.h.act(Do::Press(press::of(target, text, Some(&self.data), poe2, false), Some(Place { right, screen: (1600., 900.) })));
        self.until("opens", |s, _| s.visit > was && s.view.is_some());
        self.open();
    }
    /// As `cx.open` ends up, once the window may have been shut.
    fn open(&mut self) {
        self.follow();
        let e = self.entry();
        self.r.with(move |s, w, cx| s.all.clone().update(cx, |a, cx| a.open(&e, None, Duration::ZERO, w, cx)));
        self.r.settle();
    }
    fn is_open(&mut self) -> bool { self.r.with(|s, _, cx| s.all.read(cx).is_open(3)) }
    /// The settings as the app hands them on, with the overlay's own word on what is open.
    fn follow(&mut self) {
        let (mut e, poe2) = (self.entry(), self.r.tag == "poe2");
        e["wmWants"] = "show".into();
        self.r.with(move |s, w, cx| { s.entries = vec![e.clone()]; s.all.clone().update(cx, |a, cx| a.follow(&[e], poe2, |_| true, Duration::ZERO, w, cx)) });
        self.r.settle();
    }
    fn asked(&mut self) -> Vec<(u64, Ask)> { self.r.settle(); std::mem::take(&mut *self.asks.borrow_mut()) }
    fn hears(&mut self, id: u64, what: Heard) { self.r.with(|_, _, cx| site::heard(id, what, cx)); self.r.settle() }
    fn shot(&mut self, name: &str) {
        self.r.shot(name);
        let [areas, words] = self.r.places();
        std::fs::write(self.out.join(format!("{name}-{}.json", self.r.tag)), json!({ "areas": areas, "words": words }).to_string()).unwrap();
    }
}
fn opened(asks: &[(u64, Ask)]) -> (u64, String) { asks.iter().find_map(|(id, a)| if let Ask::Open(u) = a { Some((*id, u.clone())) } else { None }).unwrap_or_else(|| panic!("no page opened: {asks:?}")) }

const GAMES: [[&str; 4]; 2] = [
    ["poe1", include_str!("../../../../../testing/fixtures/items/rare-belt-catalysed.txt"), "poewiki.net/wiki/", "poedb.tw/us/"],
    ["poe2", include_str!("../../../../../testing/fixtures/poe2/RareGoldenTarge.txt"), "poe2wiki.net/wiki/", "poe2db.tw/us/"],
];
const WEAPON: [&str; 2] = ["Item Class: Bows\nRarity: Unique\nChin Sol\nAssassin Bow\n--------\nBow\nPhysical Damage: 230-460 (augmented)\nElemental Damage: 25-50 (augmented)\nCritical Strike Chance: 6.00%\nAttacks per Second: 1.38\nWeapon Range: 120 metres\n--------\nItem Level: 84\n--------\n(200-260)% increased Physical Damage", "Item Class: Bows\nRarity: Rare\nDoom Song\nWarmonger Bow\n--------\nPhysical Damage: 100-200 (augmented)\nElemental Damage: 20-40 (augmented)\nCritical Hit Chance: 5.00%\nAttacks per Second: 1.20\n--------\nItem Level: 80\n--------\nAdds 20 to 40 Fire Damage"];
fn one(out: PathBuf, n: usize) {
    let [tag, item, wiki, poedb] = GAMES[n];
    let mut p = Play::new(out, n == 1, tag);
    // What the settings say of it opens nothing.
    p.follow();
    assert!(!p.is_open());
    p.press(press::CARD, WEAPON[n], true);
    let at = p.r.wait("card");
    assert!(at.center().x > px(600.), "beside the inventory: {at:?}");
    p.shot("card-weapon");
    p.r.click("find-in-stash");
    p.until("stash", |_, _| true);
    assert!(p.app.did.lock().unwrap().iter().any(|d| d.starts_with("stash \"")));
    if n == 0 { p.press(press::CARD, include_str!("../../../../../testing/fixtures/items/map-rare-t16.txt"), false); p.r.wait("unrated"); p.shot("card-map"); }
    p.press(press::CARD, item, false);
    p.shot("card");
    let small = p.r.place(3);
    assert!(small.left() < px(700.));

    // From the card to its page: much bigger, on the same side, with every key it hears.
    p.r.click("open-wiki");
    p.until("page", |_, e| e["wmFlags"][0] == "invisible-on-blur");
    p.follow();
    let asks = p.asked();
    let (first, url) = opened(&asks);
    assert!(url.contains(wiki), "{url}");
    assert!(asks.iter().any(|a| a.1 == Ask::Keys(vec!["Alt + W".into(), "Alt + Q".into(), "Alt + B".into()])), "{asks:?}");
    let big = p.r.place(3);
    assert!((f32::from(big.size.width) - 960.).abs() < 2. && (f32::from(big.size.height) - 792.).abs() < 2. && (f32::from(big.top()) - 54.).abs() < 2., "{big:?}");
    p.shot("page-loading");
    // Made wider: that is the page's size, not the card's.
    let edge = point(big.right() - px(3.), big.center().y);
    p.r.drag(edge, point(edge.x - px(100.), edge.y));
    let sizes = p.r.with(|s, _, _| s.entries[0]["wokeSizes"].clone());
    assert!(sizes["item-lookup"]["w"].is_number() && sizes.get("main").is_none(), "{sizes}");
    p.hears(first, Heard::At { url: format!("https://www.{wiki}Other"), title: "Other page".into() });
    p.hears(first, Heard::Loads(false));
    // The star saves what is seen, not where it began.
    p.r.click("star");
    p.until("saved", |s, _| s.bookmarks.len() == 1 && s.bookmarks[0].name == "Other page" && s.bookmarks[0].url.ends_with("Other"));
    p.follow();
    p.shot("page");

    // Another tab's key, with the keyboard on the page, then with it in the window.
    p.asked();
    p.hears(first, Heard::Key("Alt + Q".into()));
    let (second, url) = opened(&p.asked());
    assert!(url.contains(poedb), "{url}");
    p.r.key("alt-w");
    assert!(!p.asked().iter().any(|a| matches!(a.1, Ask::Open(_) | Ask::Go(_))), "it's where it was left");
    // A key held on isn't a second press.
    p.r.key("alt-w");
    assert!(p.h.state().unwrap().view.is_some());
    p.r.click("tab-poedb");
    p.hears(second, Heard::Failed);
    p.hears(second, Heard::Loads(false));
    p.r.wait("page-again");
    p.shot("page-failed");
    p.asked();
    p.r.click("page-again");
    assert!(p.asked().iter().any(|a| a.0 == second && matches!(&a.1, Ask::Go(u) if u.contains(poedb))));

    p.r.key("alt-b");
    p.r.wait("bookmark-1");
    p.shot("bookmarks");
    p.r.click("bookmark-remove-1");
    p.until("removed", |s, _| s.bookmarks.is_empty());
    p.shot("bookmarks-none");
    p.r.click("note-undo");
    p.until("back", |s, _| s.bookmarks.len() == 1);
    p.r.key("/");
    p.r.key("x");
    // The tabs' keys are theirs also while you type.
    p.r.key("alt-w");
    p.r.wait("star");
    p.r.key("alt-b");
    p.r.key("/");
    p.r.key("x");
    p.r.wait("clear-search");
    p.r.click("clear-search");
    p.r.click("bookmark-1");
    let (third, url) = opened(&p.asked());
    assert!(url.ends_with("Other") && third != second);
    p.shot("saved-page");

    // The key of the tab you're on, a while later: the player's own browser, and it's over.
    p.r.click("tab-Wiki");
    std::thread::sleep(Duration::from_millis(450));
    p.asked();
    p.r.key("alt-w");
    p.until("over", |s, _| s.view.is_none());
    assert!(!p.is_open());
    let asks = p.asked();
    for id in [first, second, third] { assert!(asks.contains(&(id, Ask::Shut)), "{id}: {asks:?}") }
    // The bookmarks' own key, with no item.
    p.h.act(Do::Press(press::Press::Bookmarks, None));
    p.until("bookmarks", |s, _| s.view.is_some());
    p.open();
    p.r.wait("bookmark-1");
    assert!(p.r.find("tab-Wiki").is_none() && p.r.find("star").is_none());
    p.shot("bookmarks-alone");
    std::mem::forget(p);
}
pub fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("a folder for the pictures"));
    for n in 0..2 { one(out.clone(), n) }
    println!("both games pass");
}
}
