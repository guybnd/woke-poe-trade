//! The Regex library's window off screen with a made-up list, in both games:
//! `regex_window <out folder>`. On Linux. It's worked as a player does, and a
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
use gpui::{Modifiers, MouseButton, px};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use woke_feature::*;
use woke_pages::sites::{Ask, Heard};
use woke_regex_library::KIND;
use woke_regex_library::feature::Regexes;
use woke_regex_library::ui::RegexWindow;
use woke_settings::{Game, Settings};
use woke_window::site;

#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>>, searched: Mutex<Vec<String>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
    fn ask(&self, _: Option<Game>, op: &str, _: &Value) -> Asked { panic!("{op}") }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, t: &str) { self.searched.lock().unwrap().push(t.into()) }
    fn sound(&self, _: Sound) {}
    fn open(&self, _: &str, _: Value) {}
    fn link(&self, _: &str) {}
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { println!("log: {line}") }
}
fn list(patch: &str) -> Value {
    let one = |id: i64, name: &str, text: &str, folder: &str, tags: &[&str], key: Option<&str>| json!({ "id": id, "name": name, "text": text, "category": folder, "tags": tags, "notes": "", "hotkey": key, "patch": patch });
    let long = (0..36).map(|i| format!("mod {i}")).collect::<Vec<_>>().join("|");
    let mut not = one(4, "No corrupted", "corrupted", "Vendor", &[], None);
    not["negate"] = true.into();
    let mut old = one(5, "Map mods I can't run", "\"reflect|cannot regen|less recovery|petrification statue\"", "Maps", &["maps", "rolling"], Some("Alt + M"));
    old["patch"] = "3.20".into();
    old["notes"] = "For the lightning build.".into();
    json!({ "starters": true, "folders": ["Maps", "Vendor", "Atlas strategies/Alvas"], "entries": [
        one(1, "Six links", "\"sockets: ......\"", "Vendor", &["links"], Some("Ctrl + F2")), one(2, "", "unidentified", "", &[], None), one(3, "Everything at once, a name that is far too long for its row", &format!("\"{long}\""), "Maps", &[], None), not, old,
        one(6, "Alva's room", "\"locus|doryani\"", "Atlas strategies/Alvas", &[], None)] })
}
struct Play { asks: Arc<Mutex<Vec<Ask>>>, r: Run, app: Arc<Fake>, all: Features, on: Settings, poe2: bool }
impl Play {
    fn new(out: PathBuf, game: Game, tag: &str, saved: Value) -> Play {
        let (poe2, app) = (game == Game::Poe2, Arc::<Fake>::default());
        let mut entry = <RegexWindow as woke_window::Body>::first(poe2);
        for (k, v) in json!({ "wmId": 4, "wmType": KIND, "wmWants": "show" }).as_object().unwrap() { entry[k] = v.clone() }
        if poe2 { entry["poe2"] = saved } else { for (k, v) in saved.as_object().unwrap() { entry[k] = v.clone() } }
        *app.settings.lock().unwrap() = Arc::new(json!({ "widgets": [entry] }));
        let all = Features::new(app.clone(), Played::new(game, "Mirage"));
        let h = all.add(Regexes::default);
        let mut on = Settings::new(game, json!({ "widgets": [{ "wmId": 4, "wmType": KIND }] }));
        let id = on.book().modules.iter().find(|m| m.widgets.iter().any(|w| w == KIND)).unwrap().id.clone();
        on.set_module(&id, true);
        all.settings(&|k| on.widget_on(k));
        let mut r = Run::new(out, tag, poe2, (1280., 1080.), vec![entry], move |a| a.add(move |at, w, cx| RegexWindow::new(at, h.clone(), w, cx)));
        let asks = Arc::<Mutex<Vec<Ask>>>::default();
        let to = asks.clone();
        r.with(|_, _, cx| site::connect(move |_, ask, _| { to.lock().unwrap().push(ask); true }, cx));
        r.open(0, None);
        Play { asks, r, app, all, on, poe2 }
    }
    fn saved(&self) -> Value { let s = self.app.settings(); let w = &s["widgets"][0]; if self.poe2 { w["poe2"].clone() } else { w.clone() } }
    fn entry(&self, id: i64) -> Option<Value> { self.saved()["entries"].as_array().unwrap().iter().find(|e| e["id"] == id).cloned() }
    fn asked(&mut self) -> Vec<Ask> { self.r.settle(); std::mem::take(&mut *self.asks.lock().unwrap()) }
    fn hears(&mut self, what: Heard) { self.r.with(|_, _, cx| { let id = site::kinds(cx)[0].0; site::heard(id, what, cx) }); self.r.settle() }
    fn typed(&mut self, words: &str) { for c in words.chars() { self.r.key(if c == ' ' { "space" } else { String::leak(c.to_string()) }) } }
    fn until(&mut self, what: &str, f: impl Fn(&Play) -> bool) {
        let end = std::time::Instant::now() + Duration::from_secs(5);
        while !f(self) { assert!(std::time::Instant::now() < end, "{}: {what}: {}", self.r.tag, self.saved()); self.r.settle() }
        let on = &self.on;
        self.all.settings(&|k| on.widget_on(k));
        self.r.settle();
    }
}

pub fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("regex_window <out folder>"));
    woke_panel::item_tip::set_data_root(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public"));
    for game in [Game::Poe1, Game::Poe2] {
        let poe2 = game == Game::Poe2;
        let tag = if poe2 { "poe2" } else { "poe1" };
        let now = woke_regex_library::starters::patch();
        let mut p = Play::new(out.clone(), game, tag, json!({ "starters": true, "entries": [] }));
        p.r.wait("empty-site");
        p.r.shot("regex-empty");
        p.r.click("empty-new");
        p.r.wait("form");
        p.typed("abc");
        // A second New leaves what is being written.
        p.r.click("new");
        p.r.key("enter");
        p.r.settle();
        assert!(p.saved()["entries"].as_array().unwrap().is_empty(), "nothing to search for yet");
        p.r.click("form-text");
        p.typed("\"a b");
        p.r.wait("slip");
        p.r.shot("regex-form-slip");
        p.typed("\"");
        p.r.gone("slip");
        p.r.click("exclude");
        p.r.click("entry-hotkey");
        p.r.key("alt-k");
        p.r.click("more");
        p.typed("a note");
        p.r.shot("regex-form");
        p.r.key("enter");
        p.until("a new one", |p| p.entry(1).is_some_and(|e| e["name"] == "abc" && e["text"] == "\"a b\"" && e["negate"] == true && e["hotkey"] == "Alt + K" && e["notes"] == "a note" && e["patch"] == now));
        p.r.gone("form");
        std::mem::forget(p);

        let mut p = Play::new(out.clone(), game, tag, list(now));
        p.r.wait("saved-1");
        p.r.shot("regex");
        let ctrl = Modifiers { control: true, ..Modifiers::default() };
        // A click puts it in the game's box, the "not" with it.
        p.r.click("saved-4");
        p.until("searched", |p| *p.app.searched.lock().unwrap() == ["\"!corrupted\""]);
        let row = p.r.at("saved-1");
        p.r.hover(row.center());
        p.r.shot("regex-hover");
        let in_row = |p: &mut Play, what: &str, id: &str| { let row = p.r.at(id); p.r.hover(row.center()); let b = p.r.all(what).into_iter().find(|b| row.contains(&b.center())).unwrap_or_else(|| panic!("{what} of {id}")); p.r.left(b.center()) };
        in_row(&mut p, "copy", "saved-1");
        p.r.settle();
        assert_eq!(p.r.with(|_, _, cx| cx.read_from_clipboard().and_then(|c| c.text())).as_deref(), Some("\"sockets: ......\""));
        // Its form, where its row is; the rest makes room.
        let was = p.r.at("saved-4").top();
        in_row(&mut p, "edit", "saved-1");
        let form = p.r.wait("form");
        assert!(p.r.find("saved-1").is_none() && p.r.at("saved-4").top() > was && form.bottom() <= p.r.at("saved-4").top() + px(1.));
        p.r.shot("regex-edit");
        p.r.click("form-tags");
        p.r.key("end");
        p.typed(", gear");
        assert!(p.r.back(4), "Escape shuts the form");
        p.r.gone("form");
        assert_eq!(p.entry(1).unwrap()["tags"], json!(["links"]));
        in_row(&mut p, "edit", "saved-1");
        p.r.wait("form");
        p.r.click("form-tags");
        p.r.key("end");
        p.typed(", gear");
        p.r.click("form-save");
        p.until("changed", |p| p.entry(1).unwrap()["tags"] == json!(["links", "gear"]));
        // "+ key" opens the form too.
        in_row(&mut p, "add-key", "saved-2");
        p.r.wait("form");
        p.r.click("form-cancel");
        p.r.gone("form");
        // Rows are as high as what is in them, and the next one stands right under.
        let (three, five) = (p.r.at("saved-3"), p.r.at("saved-5"));
        assert!(three.size.height > px(60.) && p.r.at("saved-2").size.height < px(36.), "{three:?}");
        assert!((three.bottom() - five.top()).abs() < px(1.5), "{three:?} {five:?}");
        // Several at once, dragged into a folder, and gone with Undo.
        let at = p.r.at("saved-1").center();
        p.r.left(at);
        let at = p.r.at("saved-4").center();
        p.r.press(MouseButton::Left, at, 1, ctrl);
        p.r.right("saved-4");
        p.r.shot("regex-group");
        p.r.click("Copy strings");
        p.r.settle();
        assert_eq!(p.r.with(|_, _, cx| cx.read_from_clipboard().and_then(|c| c.text())).as_deref(), Some("\"sockets: ......\"\n\"!corrupted\""));
        p.r.right("saved-4");
        p.r.click("Move 2 to folder");
        p.r.wait("saved-field");
        p.typed("zed");
        p.r.key("enter");
        p.until("both moved", |p| [1, 4].iter().all(|i| p.entry(*i).unwrap()["category"] == "zed"));
        p.r.right("saved-4");
        p.r.click("Move 2 to folder");
        p.r.wait("saved-field");
        p.typed("Vendor");
        p.r.key("enter");
        p.until("and back", |p| [1, 4].iter().all(|i| p.entry(*i).unwrap()["category"] == "Vendor"));
        let (from, to) = (p.r.at("saved-2").center(), p.r.at("folder-Vendor").center());
        p.r.drag(from, to);
        p.until("dragged", |p| p.entry(2).unwrap()["category"] == "Vendor");
        p.r.right("saved-2");
        p.r.shot("regex-menu");
        p.r.click("Remove");
        p.until("removed", |p| p.entry(2).is_none());
        p.r.shot("regex-undo");
        p.r.click("note-undo");
        p.until("back", |p| p.entry(2).is_some());
        // A folder's menu: a new one in it, and gone with all in it.
        p.r.right("folder-Vendor");
        p.r.shot("regex-folder-menu");
        p.r.click("New string here");
        p.r.wait("form");
        p.r.click("form-text");
        p.typed("quiver");
        p.r.key("enter");
        p.until("in the folder", |p| p.saved()["entries"].as_array().unwrap().iter().any(|e| e["text"] == "quiver" && e["category"] == "Vendor"));
        p.r.right("folder-Vendor");
        p.r.click("Remove folder");
        p.until("folder gone", |p| p.saved()["entries"].as_array().unwrap().len() == 3);
        p.r.click("note-undo");
        p.until("folder back", |p| p.saved()["entries"].as_array().unwrap().len() == 7);
        // The folder of another tool can't be renamed here.
        p.r.right("folder-Atlas strategies");
        p.r.shot("regex-locked");
        p.r.click("Remove folder");
        p.r.settle();
        assert_eq!(p.saved()["entries"].as_array().unwrap().len(), 7, "nor removed");
        assert!(p.r.back(4));
        // The filter, and a sort.
        p.r.key("/");
        p.typed("rolling");
        p.r.settle();
        assert!(p.r.find("saved-5").is_some() && p.r.find("saved-1").is_none());
        p.typed("q");
        p.r.wait("clear-search");
        p.r.click("clear-search");
        p.r.click("sort");
        p.r.click("Hotkeyed first");
        p.until("sorted", |p| p.saved()["sortBy"] == "hotkey");
        // Its place from the Ctrl + Space search, in a folder that is shut.
        p.r.click("folder-Maps");
        p.until("folded", |p| p.saved()["closedFolders"] == json!(["Maps"]));
        p.r.open(0, Some(json!({ "saved": "5" })));
        p.until("unfolded", |p| p.saved()["closedFolders"] == json!([]));
        p.r.wait("saved-5");
        // The keyboard follows a frame after the row.
        p.r.settle();
        p.r.key("f2");
        p.r.wait("saved-field");
        assert!(p.r.back(4), "the keyboard is on the row");
        p.r.shot("regex-shown");
        // The site beside it: what it built is saved.
        p.asked();
        let was = p.r.at("list").size.width;
        p.r.click("generate");
        let page = p.r.wait("beside");
        assert!(page.left() >= p.r.at("list").right() && p.r.at("list").size.width == was);
        let asks = p.asked();
        assert!(matches!(&asks[0], Ask::Open(u) if u == if poe2 { "https://poe2.re/waystone" } else { "https://poe.re/" }), "{asks:?}");
        p.hears(Heard::Loads(false));
        let answer = |p: &mut Play, v: Value| {
            p.r.click("site-save");
            let call = p.asked().into_iter().find_map(|a| if let Ask::Run { call, .. } = a { Some(call) } else { None }).expect("the page is read");
            p.hears(Heard::Answer(call, Ok(v)));
        };
        answer(&mut p, json!({ "found": true, "text": "", "page": "", "path": "/vendor" }));
        p.r.settle();
        assert!(p.r.find("site-form").is_none());
        p.r.shot("regex-site-nothing");
        // Its box is gone: what its Copy button gave.
        p.r.with(|_, _, cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string("from the clipboard".into())));
        answer(&mut p, json!({ "found": false, "text": "", "page": "", "path": "/vendor" }));
        p.r.wait("site-form");
        assert!(p.r.back(4));
        p.r.gone("site-form");
        answer(&mut p, json!({ "found": true, "text": "\"pack size\"", "page": if poe2 { "Waystone Regex" } else { "Map Regex" }, "path": if poe2 { "/waystone" } else { "/maps" } }));
        p.r.wait("site-form");
        p.r.shot("regex-site");
        p.r.click("site-confirm");
        let to = if poe2 { ("Waystone", "PoE 2/Waystones") } else { ("Map", "Maps") };
        p.until("saved from the site", |p| p.saved()["entries"].as_array().unwrap().iter().any(|e| e["text"] == "\"pack size\"" && e["name"] == to.0 && e["category"] == to.1));
        p.r.click("site-close");
        p.r.gone("beside");
        assert!(p.asked().contains(&Ask::Shut));
        let row = p.r.at("saved-6");
        p.r.wheel(row.center(), -20.);
        p.r.shot("regex-end");
        std::mem::forget(p);
        println!("{tag}: all steps");
    }
    std::process::exit(0);
}
}
