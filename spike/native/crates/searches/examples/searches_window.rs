//! The Trade searches window off screen with a made-up list, in both games:
//! `searches_window <out folder>`. On Linux. It's worked as a player does, and a
//! step that does nothing fails it.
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
use gpui::{Modifiers, MouseButton, point, px};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use woke_base::time::now_ms;
use woke_feature::*;
use woke_searches::feature::{Do, KIND, Searches, Where};
use woke_dock::play::{Play as Dock, Spot};
use woke_searches::live::{Found, Rows};
use woke_pages::sites::{Ask, Heard, Placed};
use woke_searches::ui::{LiveIcon, SearchesWindow};
use woke_window::site;
use woke_settings::{Game, Settings};

#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>>, links: Mutex<Vec<String>>, opened: Mutex<Vec<String>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
    fn ask(&self, _: Option<Game>, op: &str, _: &Value) -> Asked { panic!("{op}") }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, kind: &str, _: Value) { self.opened.lock().unwrap().push(kind.into()) }
    fn link(&self, url: &str) { self.links.lock().unwrap().push(url.into()) }
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { println!("log: {line}") }
}
fn list(poe2: bool) -> Value {
    let link = |id: &str, live: bool| if poe2 { format!("https://www.pathofexile.com/trade2/search/poe2/Standard/{id}{}", if live { "/live" } else { "" }) } else { format!("https://www.pathofexile.com/trade/search/Standard/{id}{}", if live { "/live" } else { "" }) };
    let one = |id: i64, name: &str, folder: &str, ago: Option<i64>, times: i64| json!({ "id": id, "name": name, "url": link(&format!("abc{id}"), id == 6), "category": folder, "tags": [], "notes": "", "hotkeyOverlay": null, "hotkeyExternal": null, "lastOpened": ago.map(|m| now_ms() - m * 60_000), "openCount": times });
    let names = if poe2 { ["Sapphire Ring: Cold Resistance", "Sapphire Ring: Life", "Rare ring: life, two resistances", "Spark 21/20", "Mageblood live snipe"] } else { ["Two-Toned Boots: Fire Resistance, Cold Resistance", "Two-Toned Boots: Cold Resistance, Lightning Resistance", "Rare ring: life, two resistances", "Spark 21/20", "Mageblood live snipe"] };
    let mut live = one(6, names[4], "Uniques", Some(120), 12);
    live["pinned"] = true.into();
    live["hotkeyOverlay"] = "Alt + 1".into();
    json!({ "levelling": true, "folders": [{ "name": "Rings", "icon": "item:Divine Orb" }, { "name": "Gems" }, { "name": "Saved from price check" }, { "name": "Uniques" }],
        "entries": [one(1, names[0], "Rings", Some(1), 7), one(2, names[1], "Rings", Some(3 * 1440), 4), one(3, names[2], "Rings", None, 0), one(4, names[3], "Gems", Some(1440), 1), one(5, if poe2 { "Uncut Skill Gem level 19" } else { "Awakened Multistrike Support 5/20" }, "Saved from price check", None, 0), live] })
}
type Asks = Arc<Mutex<Vec<Ask>>>;
struct Play { /** What the site's browser was asked. */ asks: Asks, r: Run, app: Arc<Fake>, all: Features, h: Handle<Searches>, on: Settings, poe2: bool }
impl Play {
    fn new(out: PathBuf, game: Game, tag: &str, saved: Value, data: Arc<woke_core::data::GameData>) -> Play {
        let (poe2, app) = (game == Game::Poe2, Arc::<Fake>::default());
        let mut entry = <SearchesWindow as woke_window::Body>::first(poe2);
        for (k, v) in json!({ "wmId": 4, "wmType": KIND, "wmWants": "show" }).as_object().unwrap() { entry[k] = v.clone() }
        if poe2 { entry["poe2"] = saved } else { for (k, v) in saved.as_object().unwrap() { entry[k] = v.clone() } }
        *app.settings.lock().unwrap() = Arc::new(json!({ "widgets": [entry] }));
        let all = Features::new(app.clone(), Played::new(game, "Mirage"));
        let h = all.add(Searches::new);
        let mut on = Settings::new(game, json!({ "widgets": [{ "wmId": 4, "wmType": KIND }] }));
        let id = on.book().modules.iter().find(|m| m.widgets.iter().any(|w| w == KIND)).unwrap().id.clone();
        on.set_module(&id, true);
        all.settings(&|k| on.widget_on(k));
        let handle = h.clone();
        let mut r = Run::new(out, tag, poe2, (1280., 1080.), vec![entry], move |a| a.add(move |at, w, cx| SearchesWindow::new(at, handle.clone(), w, cx)));
        let asks = Asks::default();
        let (to, led) = (asks.clone(), h.clone());
        r.with(|_, _, cx| { site::connect(move |_, ask, _| { to.lock().unwrap().push(ask); true }, cx); woke_searches::ui::led(&led, cx) });
        r.with(|s, _, cx| s.all.update(cx, |a, cx| a.use_data(Some(data), cx)));
        r.open(0, None);
        Play { asks, r, app, all, h, on, poe2 }
    }
    /// Its list as it's saved now.
    fn saved(&self) -> Value { let s = self.app.settings(); let w = &s["widgets"][0]; if self.poe2 { w["poe2"].clone() } else { w.clone() } }
    fn asked(&mut self) -> Vec<Ask> { self.r.settle(); std::mem::take(&mut *self.asks.lock().unwrap()) }
    fn hears(&mut self, what: Heard) { self.r.with(|_, _, cx| { let id = site::kinds(cx)[0].0; site::heard(id, what, cx) }); self.r.settle() }
    fn until(&mut self, what: &str, f: impl Fn(&Value) -> bool) {
        let end = std::time::Instant::now() + Duration::from_secs(5);
        while !f(&self.saved()) { assert!(std::time::Instant::now() < end, "{}: {what}: {}", self.r.tag, self.saved()); self.r.settle() }
        let on = &self.on;
        self.all.settings(&|k| on.widget_on(k));
        self.r.settle();
    }
}
fn folder(l: &Value, id: i64) -> String { l["entries"].as_array().unwrap().iter().find(|e| e["id"] == id).map(|e| e["category"].as_str().unwrap().to_string()).unwrap_or("gone".into()) }
fn ids(l: &Value) -> Vec<i64> { l["entries"].as_array().unwrap().iter().map(|e| e["id"].as_i64().unwrap()).collect() }

pub fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("searches_window <out folder>"));
    let public = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public");
    let icons = public.join("../../testing/fixtures/icons");
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    woke_panel::item_tip::set_data_root(public.clone());
    for game in [Game::Poe1, Game::Poe2] {
        let poe2 = game == Game::Poe2;
        let tag = if poe2 { "poe2" } else { "poe1" };
        let data = Arc::new(woke_core::data::GameData::load(&public, if poe2 { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).unwrap());
        woke_ui::parts::item::set(Some(std::rc::Rc::new(woke_panel::Names { data: data.clone(), league: "Mirage".into() })));

        let mut p = Play::new(out.clone(), game, tag, json!({ "levelling": true, "entries": [] }), data.clone());
        p.r.wait("no-searches");
        p.r.shot("searches-empty");
        std::mem::forget(p);

        let mut p = Play::new(out.clone(), game, tag, list(poe2), data.clone());
        let data2 = data;
        p.r.wait("saved-1");
        p.r.shot("searches");
        let ctrl = Modifiers { control: true, ..Modifiers::default() };
        // What comes up under the mouse, and what it does.
        let one = p.r.at("saved-1").center();
        p.r.hover(one);
        p.r.shot("searches-hover");
        p.r.later(Duration::from_millis(900));
        p.r.shot("searches-tooltip");
        let row = p.r.at("saved-1");
        let pin = p.r.all("pin").into_iter().find(|b| row.contains(&b.center())).expect("its pin");
        p.r.left(pin.center());
        p.until("pinned", |l| l["entries"][0]["pinned"] == true);
        // A click opens it here, and the row is lit.
        p.r.click("saved-4");
        p.until("opened", |l| l["entries"][3]["openCount"] == 2);
        assert_eq!(p.h.state().unwrap().site.as_ref().map(|s| (s.id, s.url.contains("Mirage"))), Some((4, true)));
        assert!(p.app.links.lock().unwrap().is_empty());
        p.h.act(Do::Open(4, Where::Browser));
        p.until("opened outside", |l| l["entries"][3]["openCount"] == 3);
        assert_eq!(p.app.links.lock().unwrap().len(), 1);
        // Renamed in its place, with F2 on the row.
        p.r.key("f2");
        p.r.wait("saved-field");
        p.r.shot("searches-rename");
        for k in ["n", "e", "w", "enter"] { p.r.key(k) }
        p.until("renamed", |l| l["entries"][3]["name"] == "new");
        // Several, moved at once by their menu; the folders are suggested.
        let at = p.r.at("saved-2").center();
        p.r.press(MouseButton::Left, at, 1, ctrl);
        let at = p.r.at("saved-3").center();
        p.r.press(MouseButton::Left, at, 1, ctrl);
        p.r.right("saved-3");
        p.r.shot("searches-group");
        p.r.click("Move 3 to folder");
        p.r.wait("saved-field");
        p.r.key("u");
        p.r.wait("saved-folders");
        p.r.shot("searches-move");
        let pick = p.r.all("Uniques").pop().unwrap().center();
        p.r.left(pick);
        p.until("moved", |l| [2, 3, 4].map(|i| folder(l, i)) == ["Uniques"; 3]);
        // Dragged into a folder: back to your own order, with a note.
        let (from, to) = (p.r.at("saved-6").center(), p.r.at("folder-Gems").center());
        p.r.drag(from, to);
        p.until("dragged", |l| folder(l, 6) == "Gems" && l["sort"] == "manual");
        // Among others, before one.
        let (from, to) = (p.r.at("saved-1").center(), p.r.at("saved-6"));
        p.r.hold(from, point(to.center().x, to.top() + px(5.)));
        p.r.shot("searches-drag");
        p.r.release(point(to.center().x, to.top() + px(5.)));
        p.until("placed", |l| folder(l, 1) == "Gems" && { let i = ids(l); i.iter().position(|x| *x == 1) < i.iter().position(|x| *x == 6) });
        // A folder's menu: its picture, a folder in it, and gone with Undo.
        p.r.right("folder-Gems");
        p.r.shot("searches-folder-menu");
        p.r.click("Change icon");
        p.r.wait("icon-plain");
        p.r.shot("searches-icons");
        p.r.click("icon-item:Chaos Orb");
        p.until("icon", |l| l["folders"].as_array().unwrap().iter().any(|f| f["name"] == "Gems" && f["icon"] == "item:Chaos Orb"));
        p.r.right("folder-Gems");
        p.r.click("Remove folder, keep searches");
        p.until("folder gone", |l| folder(l, 6).is_empty());
        p.r.click("note-undo");
        p.until("folder back", |l| folder(l, 6) == "Gems");
        p.r.click("new-folder");
        p.r.wait("saved-field");
        for k in ["z", "z", "enter"] { p.r.key(k) }
        p.until("new folder", |l| l["folders"].as_array().unwrap().iter().any(|f| f["name"] == "zz"));
        // Escape leaves a name as it was.
        p.r.right("saved-6");
        p.r.click("Rename");
        p.r.wait("saved-field");
        p.r.key("x");
        assert!(p.r.back(4));
        p.r.gone("saved-field");
        assert_eq!(p.saved()["entries"].as_array().unwrap().iter().find(|e| e["id"] == 6).unwrap()["name"], "Mageblood live snipe");
        // Views, and a filter through every folder.
        p.r.click("live");
        p.until("live view", |l| l["view"] == "live");
        assert!(p.r.find("saved-1").is_none() && p.r.find("saved-6").is_some());
        p.r.key("/");
        for k in ["l", "i", "f", "e"] { p.r.key(k) }
        p.r.settle();
        assert!(p.r.find("saved-3").is_some() && p.r.find("saved-6").is_none());
        p.r.shot("searches-filter");
        p.r.key("q");
        p.r.wait("clear-filter");
        p.r.click("clear-filter");
        p.r.click("sort");
        p.r.shot("searches-sorts");
        p.r.click("Name");
        p.until("sorted", |l| l["sort"] == "name");
        // Removed by the key, and back by Undo.
        p.r.click("all");
        p.until("all", |l| l["view"] == "all");
        p.r.click("saved-5");
        p.until("opened 5", |l| l["entries"].as_array().unwrap().iter().any(|e| e["id"] == 5 && e["openCount"] == 1));
        p.r.key("delete");
        p.until("removed", |l| folder(l, 5) == "gone");
        assert!(p.h.state().unwrap().site.is_none(), "what was open went with it");
        p.r.click("note-undo");
        p.until("back", |l| folder(l, 5) != "gone");
        p.r.shot("searches-end");
        // The site stands beside the list, which stays as wide as it was.
        p.asked();
        p.r.click("saved-2");
        let (rows, page) = (p.r.at("list"), p.r.wait("beside"));
        assert!(page.left() >= rows.right() && page.size.width > px(500.), "{rows:?} {page:?}");
        let asks = p.asked();
        assert!(matches!(&asks[0], Ask::Open(u) if u.contains("abc2") && u.contains("Mirage")), "{asks:?}");
        let place = |a: &[Ask]| a.iter().rev().find_map(|a| if let Ask::Place(Some(p)) = a { Some(p.clone()) } else { None });
        let was: Placed = place(&asks).expect("its place");
        p.hears(Heard::Loads(false));
        p.hears(Heard::At { url: "https://www.pathofexile.com/trade".into(), title: "Trade - Path of Exile".into() });
        assert!(p.r.find("site-ping").is_none());
        p.r.shot("searches-site");
        // Its edge makes the page wider or narrower, not the list, and that is kept apart.
        let edge = point(page.right() + px(6.), page.center().y);
        p.r.drag(edge, point(edge.x - px(120.), edge.y));
        let now = p.r.at("beside");
        assert!((f32::from(page.size.width - now.size.width) - 120.).abs() < 3. && p.r.at("list").size == rows.size, "{page:?} {now:?}");
        let new = place(&p.asked()).expect("a new place");
        assert!(new.at[2] < was.at[2] && new.at[0] == was.at[0], "{was:?} {new:?}");
        let sizes = p.r.with(|s, _, _| s.entries[0]["wokeSizes"].clone());
        assert!(sizes["browser"]["w"].is_number() && sizes.get("main").is_none(), "{sizes}");
        // Another one: the same page goes there.
        p.r.click("saved-5");
        p.until("the next", |l| l["entries"].as_array().unwrap().iter().any(|e| e["id"] == 5 && e["openCount"] == 2));
        assert!(p.asked().iter().any(|a| matches!(a, Ask::Go(u) if u.contains("abc5"))));
        p.r.click("site-close");
        p.r.gone("beside");
        assert!(p.asked().contains(&Ask::Shut) && p.r.at("list").size.width == rows.size.width);
        std::mem::forget(p);
        // Over the game: the live search's icon, its line, its card.
        let mut p = Play::new(out.clone(), game, tag, list(poe2), data2);
        let mut set = Settings::new(game, json!({ "widgets": [{ "wmId": 4, "wmType": KIND }] }));
        let id = set.book().modules.iter().find(|m| m.widgets.iter().any(|w| w == KIND)).unwrap().id.clone();
        set.set_module(&id, true);
        let h = p.h.clone();
        let d = p.r.with(|s, _, cx| {
            use gpui::AppContext as _;
            let d = cx.new(|cx| { let mut d = Dock::new(std::rc::Rc::new(std::cell::RefCell::new(set)), 0., cx); d.add(&h, |h, _| Some(Box::new(LiveIcon::new(h))), cx); d.state(true, false, false, cx); d });
            (s.over, s.order) = (Some(d.clone().into()), vec![]);
            d
        });
        let look = |p: &mut Play| { let d = d.clone(); p.r.with(|_, _, cx| d.read(cx).core().look("trade-live").map(|l| (l.badge.clone(), l.title.clone()))) };
        // A plain search has no icon.
        p.h.act(Do::Open(4, Where::Here));
        p.until("plain", |l| l["entries"][3]["openCount"] == 2);
        assert_eq!(look(&mut p), None);
        p.h.act(Do::Open(6, Where::Here));
        p.until("live", |l| l["entries"][5]["openCount"] == 13);
        assert_eq!(look(&mut p), Some((None, "Mageblood live snipe".into())));
        let visit = p.h.state().unwrap().site.as_ref().unwrap().visit;
        let found = |n: &str, price: &str| Found { name: n.into(), price: price.into() };
        let latest = if poe2 { vec![found("Doryani's Prototype Scale Vest", "120 divine"), found("Heart of the Well Diamond", "118 divine"), found("", "2 exalted")] } else { vec![found("Mageblood Heavy Belt", "120 divine"), found("Headhunter Leather Belt", "118 divine"), found("", "2 chaos")] };
        // Read by itself, and only the one script.
        p.asked();
        p.r.later(woke_searches::live::EVERY + Duration::from_millis(100));
        let run = p.asked().into_iter().find_map(|a| if let Ask::Run { call, code } = a { Some((call, code)) } else { None }).expect("it's read");
        assert!(woke_pages::signed::may_run(&run.1));
        p.hears(Heard::Answer(run.0, Ok(json!({ "count": 10, "latest": [] }))));
        assert_eq!(p.h.state().unwrap().live.total, Some(10));
        p.h.act(Do::Rows(visit, Rows { count: 10, latest: latest.clone() }));
        p.r.settle();
        assert_eq!(look(&mut p).unwrap().0, None);
        p.h.act(Do::Rows(visit, Rows { count: 12, latest }));
        p.r.wait("shelf-close-1");
        assert_eq!(look(&mut p).unwrap().0.as_deref(), Some("2"));
        p.r.shot("live-line");
        let on = |p: &mut Play, all: &[Spot]| { let (d, all) = (d.clone(), all.iter().map(|s| s.number()).collect::<Vec<_>>()); p.r.with(|_, _, cx| d.update(cx, |d, cx| d.mouse_over(&all, cx))); p.r.settle() };
        on(&mut p, &[Spot::Icon("trade-live")]);
        p.r.wait("listed");
        on(&mut p, &[Spot::Card("trade-live")]);
        p.r.shot("live-card");
        p.r.click("ping");
        p.until("ping", |_| true);
        assert_eq!(p.app.settings()["widgets"][0]["liveAlert"], true);
        on(&mut p, &[]);
        // Looked at: nothing is new any more, and its line isn't put up again.
        p.r.gone("listed");
        p.r.settle();
        assert_eq!(look(&mut p).unwrap().0, None);
        on(&mut p, &[Spot::Icon("trade-live")]);
        p.r.wait("seen");
        p.r.shot("live-card-seen");
        { let d = d.clone(); p.r.with(|_, _, cx| d.update(cx, |d, cx| d.with(cx, |c| c.act("trade-live", "stop", "")))) }
        p.r.gone("seen");
        assert_eq!(look(&mut p), None);
        // In the window: the ping, and the light when something comes.
        let d2 = d.clone();
        p.r.with(|s, _, cx| { s.over = None; d2.update(cx, |d, cx| d.state(false, false, false, cx)) });
        p.r.open(0, None);
        p.h.act(Do::Open(6, Where::Here));
        p.r.wait("site-ping");
        let visit = p.h.state().unwrap().site.as_ref().unwrap().visit;
        p.hears(Heard::Loads(false));
        for count in [5, 6] { p.h.act(Do::Rows(visit, Rows { count, latest: vec![] })); p.r.settle() }
        p.r.shot("searches-site-flash");
        p.r.later(Duration::from_millis(1000));
        p.r.shot("searches-site-live");
        p.r.click("site-ping");
        p.r.settle();
        assert_eq!(p.app.settings()["widgets"][0]["liveAlert"], false);
        // Its login gone, or its browser for good: it says so.
        p.hears(Heard::Gone);
        p.r.gone("beside");
        assert!(p.h.state().unwrap().site.is_none());
        std::mem::forget(p);
        println!("{tag}: all steps");
    }
    std::process::exit(0);
}
}
