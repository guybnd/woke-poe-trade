//! The Trades window off screen with a made-up game, in both games: `trades_window <out folder>`.
//! On Linux. It's worked as a player does, and a step that does nothing fails it.
#[cfg(not(target_os = "linux"))]
fn main() {}
#[cfg(target_os = "linux")]
#[path = "../../window/examples/stage/mod.rs"]
mod stage;
#[cfg(target_os = "linux")]
#[path = "../tests/all/shop.rs"]
#[allow(dead_code)]
mod shop;
#[cfg(target_os = "linux")]
fn main() { linux::main() }
#[cfg(target_os = "linux")]
mod linux {
use super::{shop::Shop, stage::Run};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use woke_base::time::now_ms;
use woke_feature::log::Opened;
use woke_feature::*;
use woke_net::prices::book::PriceBook;
use woke_ui::parts::{item::Named, on, popup::{Did, Entry, Popups, item, open_menu}};
use woke_settings::{Game, Settings};
use woke_trades::feature::{Around, KIND, Trades};
use woke_dock::play::{Play as Dock, Spot};
use woke_trades::ui::{TradesIcon, TradesWindow};

/// The files of one game, in memory.
#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>>, offers: Mutex<Vec<Value>>, trades: Mutex<Vec<Value>>, chat: Mutex<Vec<String>>, opened: Mutex<Vec<(String, Value)>>, locked: Mutex<bool> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
    fn ask(&self, _: Option<Game>, op: &str, args: &Value) -> Asked {
        if *self.locked.lock().unwrap() && op == "trades-list" { return Err("held by another program".into()) }
        let (mut offers, mut trades) = (self.offers.lock().unwrap(), self.trades.lock().unwrap());
        Ok(match op {
            "offer-history-list" => json!(*offers).to_string(),
            "trades-list" => json!(*trades).to_string(),
            "offer-history-add" => { offers.retain(|o| o["id"] != args["offer"]["id"]); offers.insert(0, args["offer"].clone()); "true".into() }
            "offer-history-delete" => { offers.retain(|o| o["id"] != args["id"]); "true".into() }
            "trades-add" => { trades.insert(0, args["trade"].clone()); "true".into() }
            "trades-delete" => { trades.retain(|o| o["id"] != args["id"]); "true".into() }
            "doc-get" | "doc-get-strict" | "poe2-stash" => "null".into(),
            "doc-put" => "true".into(),
            _ => panic!("{op}"),
        })
    }
    fn data_root(&self, _: Game) -> PathBuf { public() }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, text: &str) -> u32 { let mut c = self.chat.lock().unwrap(); c.push(text.into()); c.len() as u32 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, kind: &str, to: Value) { self.opened.lock().unwrap().push((kind.into(), to)) }
    fn link(&self, _: &str) {}
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { println!("log: {line}") }
}
fn public() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public") }
struct Rest(Arc<woke_core::GameData>, woke_net::Client);
impl woke_trades::feature::Outside for Rest {
    fn data(&self, _: Game) -> Option<Arc<woke_core::GameData>> { Some(self.0.clone()) }
    fn client(&self, _: bool) -> Option<woke_net::Client> { Some(self.1.clone()) }
}
struct Play { h: Handle<Trades>, r: Run, app: Arc<Fake>, all: Features, at: u64, on: Settings }
impl Play {
    /// Everybody hears of a change in the settings, as in the app.
    fn told(&mut self) { self.r.settle(); let on = &self.on; self.all.settings(&|k| on.widget_on(k)); self.r.settle() }
    /// The feature works on a thread of its own: waits for what it did, 5 s at most.
    fn until(&mut self, what: &str, f: impl Fn(&Fake) -> bool) {
        let end = std::time::Instant::now() + Duration::from_secs(5);
        while !f(&self.app) { assert!(std::time::Instant::now() < end, "{}: {what}: {:?}", self.r.tag, self.app.chat.lock().unwrap()); self.r.settle() }
    }
    fn tab(&mut self, name: &str) { self.r.click(name); self.told(); }
    fn new(out: PathBuf, game: Game, tag: &str, more: Value, trades: Vec<Value>, offers: Vec<Value>) -> Play {
        let poe2 = game == Game::Poe2;
        let app = Arc::new(Fake { trades: Mutex::new(trades), offers: Mutex::new(offers), locked: Mutex::new(more["locked"] == true), ..Fake::default() });
        let mut entry = <TradesWindow as woke_window::Body>::first(poe2);
        for (k, v) in json!({ "wmId": 3, "wmType": KIND, "wmWants": "show" }).as_object().unwrap().iter().chain(more.as_object().unwrap()) { entry[k] = v.clone() }
        *app.settings.lock().unwrap() = Arc::new(json!({ "widgets": [entry] }));
        let all = Features::new(app.clone(), Played::new(game, "Mirage"));
        let around = Around::new(now_ms());
        let rest = Arc::new(Rest(Arc::new(woke_core::GameData::load(&public(), if poe2 { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).unwrap()), Shop { poe2, ..Shop::default() }.client()));
        let h = all.add(move || Trades::new(around.clone()).with(rest.clone()));
        let mut s = Settings::new(game, json!({ "widgets": [{ "wmId": 3, "wmType": KIND }] }));
        let id = s.book().modules.iter().find(|m| m.widgets.iter().any(|w| w == KIND)).unwrap().id.clone();
        s.set_module(&id, true);
        all.settings(&|k| s.widget_on(k));
        let text = json!([{ "type": "Currency", "lines": [{ "name": "Divine Orb", "chaos": if poe2 { 300 } else { 200 } }, { "name": "Exalted Orb", "chaos": 10 }] }]).to_string();
        all.prices(Arc::new(PriceBook::read(text, "Mirage", poe2, now_ms() as f64).unwrap()));
        all.log_opened(Opened { path: "log".into(), poe2, id: 1, at: 0 });
        let mut r = Run::new(out, tag, poe2, (1280., 1080.), vec![entry], { let h = h.clone(); move |a| a.add(move |at, w, cx| TradesWindow::new(at, h.clone(), w, cx)) });
        if more["closed"] != true { r.open(0, None) }
        Play { h, r, app, all, at: 0, on: s }
    }
    fn write(&mut self, text: &str) {
        self.at += 10;
        self.all.log_lines("log", &[format!("2026/11/04 21:40:00 {} cff94598 [INFO Client 21088] {text}", now_ms())], |l| l.split(' ').nth(2)?.parse().ok(), self.at);
    }
    /// The icon in the dock, over the game.
    fn dock(&mut self) -> gpui::Entity<Dock> {
        let h = self.h.clone();
        let mut set = Settings::new(self.on.game, json!({ "widgets": [{ "wmId": 3, "wmType": KIND }] }));
        let id = set.book().modules.iter().find(|m| m.widgets.iter().any(|w| w == KIND)).unwrap().id.clone();
        set.set_module(&id, true);
        self.r.with(|s, _, cx| {
            use gpui::AppContext as _;
            let d = cx.new(|cx| { let mut d = Dock::new(std::rc::Rc::new(std::cell::RefCell::new(set)), 0., cx); d.add(&h, |h, _| Some(Box::new(TradesIcon::new(h))), cx); d.state(true, false, false, cx); d });
            s.over = Some(d.clone().into());
            d
        })
    }
    fn mouse_on(&mut self, d: &gpui::Entity<Dock>, on: &[Spot]) { let all: Vec<u32> = on.iter().map(|s| s.number()).collect(); let d = d.clone(); self.r.with(|_, _, cx| d.update(cx, |d, cx| d.mouse_over(&all, cx))); self.r.settle() }
    fn wants(&mut self, who: &str, what: &str) { self.write(&format!("@From {who}: Hi, I would like to buy your {what} in Mirage (stash tab \"Sale\"; position: left 3, top 5)")) }
}
fn offers(poe2: bool) -> [(&'static str, &'static str); 4] {
    if poe2 { [("Kaltenhalt", "Tabula Rasa Garment listed for 5 exalted"), ("MonkeyGripMonk", "Heart of the Well Diamond listed for 2 divine"), ("Ozzy_Seller", "Doryani's Prototype Scale Vest listed for 40 exalted"), ("MirrorTierMaraWithAName", "Choir of the Storm Lunar Amulet listed for 30 exalted")] }
    else { [("Kaltenhalt", "Headhunter Leather Belt listed for 120 divine"), ("xXLeagueStartXx", "Awakened Multistrike Support listed for 14 divine"), ("Ozzy_Seller", "Doedre's Damning Paua Ring listed for 10 chaos"), ("MirrorTierMaraWithAName", "Kalandra's Touch Ring listed for 30 chaos")] }
}
fn sale(id: u32, dir: &str, item: &str, amount: f64, chaos: Option<f64>, ago_h: i64) -> Value {
    json!({ "id": format!("s{id}"), "dir": dir, "who": "Ignithor", "item": item, "qty": 1, "price": { "amount": amount, "currency": "div" }, "chaos": chaos, "divine": 200, "league": "Mirage", "at": now_ms() - ago_h * 3_600_000 })
}
/// The app's own, but for the menu: what is in it needs the app's prices.
struct Items(woke_panel::Names);
impl woke_ui::parts::item::Items for Items {
    fn picture(&self, of: &Named) -> Option<String> { self.0.picture(of) }
    fn tip(&self, of: &Named, w: &mut gpui::Window, cx: &mut gpui::App) -> gpui::AnyView { self.0.tip(of, w, cx) }
    fn is(&self, what: woke_ui::parts::item::Is, name: &str) -> bool { self.0.is(what, name) }
    fn bases(&self, unique: &str) -> Vec<String> { self.0.bases(unique) }
    fn menu(&self, of: &Named, mut more: Vec<Entry>, at: gpui::Point<gpui::Pixels>, popups: &gpui::Entity<Popups>, _: &mut gpui::Window, cx: &mut gpui::App) {
        let (name, inner) = (of.name.clone(), popups.clone());
        more.insert(0, item("Copy name", on(move |(), _, cx| inner.update(cx, |_, cx| cx.emit(Did(format!("Copied {name}").into(), None))))).into());
        open_menu("item-menu", more, at, popups, cx)
    }
}
pub fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("trades_window <out folder>"));
    let public = public();
    let icons = public.join("../../testing/fixtures/icons");
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    woke_panel::item_tip::set_data_root(public.clone());
    for game in [Game::Poe1, Game::Poe2] {
        let poe2 = game == Game::Poe2;
        let data = Arc::new(woke_core::data::GameData::load(&public, if poe2 { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).unwrap());
        woke_ui::parts::item::set(Some(std::rc::Rc::new(Items(woke_panel::Names { data, league: "Mirage".into() }))));
        let tag = if poe2 { "poe2" } else { "poe1" };
        let four = offers(poe2);

        // Nothing yet, and no key set.
        let mut p = Play::new(out.clone(), game, tag, json!({}), vec![], vec![]);
        p.r.wait("no-offers");
        p.r.shot("empty");
        p.r.click("set-next-step");
        p.until("settings", |a| a.opened.lock().unwrap().len() == 1);
        p.tab("Log");
        p.r.shot("empty-log");
        std::mem::forget(p);

        let log = vec![sale(1, "sell", four[0].1.split(" listed").next().unwrap(), 120., Some(24_000.), 1), sale(2, "buy", four[2].1.split(" listed").next().unwrap(), 2., Some(400.), 2), sale(3, "sell", four[1].1.split(" listed").next().unwrap(), 14., Some(2_800.), 30), sale(4, "sell", four[3].1.split(" listed").next().unwrap(), 1., None, 31)];
        let mut p = Play::new(out.clone(), game, tag, json!({ "stepHotkey": "F3" }), log, vec![]);
        for (who, what) in four { p.wants(who, what); std::thread::sleep(Duration::from_millis(3)) }
        for (who, _) in four { p.r.wait(who); }
        p.r.shot("offers");
        // The button of one behind the front does its next step and brings it there.
        let row = p.r.at(four[1].0);
        p.r.hover(row.center());
        p.r.shot("offers-hover");
        let next = p.r.all("next").into_iter().find(|b| (b.center().y - row.center().y).abs() < gpui::px(20.)).expect("its button");
        p.r.left(next.center());
        p.until("invited", |a| *a.chat.lock().unwrap() == [format!("/invite {}", four[1].0)]);
        p.r.wait("now Trade");
        p.write(&format!(": {} has joined the area.", four[1].0));
        p.write(&format!("@From {}: hey, still up?", four[1].0));
        p.r.settle();
        p.r.shot("steps");
        // Two lines right after each other are one click too many.
        std::thread::sleep(Duration::from_millis(500));
        p.r.click("replies");
        p.r.wait("menu");
        p.r.shot("replies");
        p.r.click("Busy");
        p.until("busy", |a| a.chat.lock().unwrap().last().unwrap().contains("Busy right now"));
        // Dismissed, with an Undo at the foot.
        p.r.click("dismiss");
        p.r.wait("note-undo");
        p.r.shot("dismissed");
        p.r.click("note-undo");
        p.r.settle();
        p.r.click(four[2].0);
        p.r.wait("dismiss");
        p.r.click("dismiss");
        p.r.settle();
        p.tab("Log");
        p.r.wait("Today");
        p.r.shot("log");
        let first = p.r.all("item")[0].center();
        p.r.hover(first);
        p.r.later(Duration::from_millis(900));
        p.r.shot("log-tooltip");
        p.r.press(gpui::MouseButton::Right, first, 1, gpui::Modifiers::default());
        p.r.shot("log-menu");
        p.r.click("Remove from the log");
        p.r.wait("note-undo");
        p.until("removed", |a| a.trades.lock().unwrap().len() == 3);
        p.r.click("note-undo");
        p.until("back", |a| a.trades.lock().unwrap().len() == 4);
        // The next start has what closed in its history, folded away.
        let old = p.app.offers.lock().unwrap().clone();
        assert!(!old.is_empty());
        std::mem::forget(p);
        let mut p = Play::new(out.clone(), game, tag, json!({ "stepHotkey": "F3" }), vec![], old);
        p.r.wait("history");
        p.r.click("history");
        p.told();
        p.r.wait("reopen");
        let row = p.r.at(four[2].0).center();
        p.r.hover(row);
        p.r.shot("history");
        p.r.click("reopen");
        p.r.wait("dismiss");
        p.r.shot("reopened");
        std::mem::forget(p);

        // Over the game: a line for each buyer, the card on the icon, and its buttons.
        let mut p = Play::new(out.clone(), game, tag, json!({ "closed": true }), vec![], vec![]);
        let d = p.dock();
        let look = |p: &mut Play| { let d = d.clone(); p.r.with(|_, _, cx| d.read(cx).core().look("trade").map(|l| (l.badge.clone(), l.show))) };
        let lines = |p: &mut Play| { let d = d.clone(); p.r.with(|_, _, cx| { let (l, more) = d.read(cx).core().lines(); (l.into_iter().map(|l| l.1.text).collect::<Vec<_>>(), more) }) };
        assert_eq!(look(&mut p), None);
        for (who, what) in four { p.wants(who, what); std::thread::sleep(Duration::from_millis(3)) }
        p.r.wait("shelf-close-2");
        assert_eq!(look(&mut p), Some((Some("4".into()), true)));
        let (up, more) = lines(&mut p);
        assert!(up[0].starts_with(four[3].0) && up.len() == 2 && more == 2, "{up:?}");
        p.r.shot("dock-lines");
        // Closed by its x, a line stays closed; the icon says so once all are.
        p.r.click("shelf-close-1");
        p.r.settle();
        let (up, more) = lines(&mut p);
        assert!(up.len() == 2 && more == 1 && up.iter().all(|l| !l.starts_with(four[3].0)), "{up:?}");
        for _ in 0..3 { p.r.click("shelf-close-1"); p.r.settle() }
        p.r.gone("shelf-close-1");
        assert_eq!(look(&mut p), Some((Some("!".into()), true)));
        p.mouse_on(&d, &[Spot::Icon("trade")]);
        p.r.wait("dismiss");
        assert_eq!(look(&mut p), Some((Some("4".into()), true)));
        p.mouse_on(&d, &[Spot::Card("trade")]);
        p.r.shot("dock-card");
        let row = p.r.at(four[1].0).center();
        p.r.hover(row);
        p.r.shot("dock-card-hover");
        let next = p.r.all("next").into_iter().find(|b| (b.center().y - row.y).abs() < gpui::px(20.)).expect("its button in the card");
        p.r.left(next.center());
        p.until("invited from the card", |a| *a.chat.lock().unwrap() == [format!("/invite {}", four[1].0)]);
        // An item's menu stands over the card while the mouse is on either, and goes with it.
        let menu_up = |p: &mut Play| { let d = d.clone(); p.r.with(|_, _, cx| d.read(cx).core().own_menu()) };
        let item = p.r.at("item").center();
        p.r.press(gpui::MouseButton::Right, item, 1, gpui::Modifiers::default());
        p.r.shot("dock-item-menu");
        p.r.wait("menu");
        p.mouse_on(&d, &[Spot::Popup]);
        p.r.later(Duration::from_millis(600));
        assert!(menu_up(&mut p) && p.r.find("dismiss").is_some());
        p.mouse_on(&d, &[]);
        p.r.gone("menu");
        p.r.gone("dismiss");
        p.mouse_on(&d, &[Spot::Icon("trade")]);
        p.r.wait("dismiss");
        p.mouse_on(&d, &[Spot::Card("trade")]);
        // One beside another: the second takes the first one's place. A press on the card shuts it.
        for _ in 0..2 { p.r.press(gpui::MouseButton::Right, item, 1, gpui::Modifiers::default()); p.r.wait("menu"); assert!(menu_up(&mut p)) }
        // What a line did is said by the icon.
        p.r.click("Copy name");
        p.r.gone("menu");
        p.r.settle();
        p.r.shot("dock-item-note");
        p.mouse_on(&d, &[Spot::Card("trade")]);
        p.r.wait("dismiss");
        p.r.press(gpui::MouseButton::Right, item, 1, gpui::Modifiers::default());
        p.r.wait("menu");
        let top = p.r.all("item").into_iter().map(|b| b.center()).min_by(|a, b| a.y.partial_cmp(&b.y).unwrap()).unwrap();
        p.r.left(gpui::point(top.x, top.y + gpui::px(48.)));
        p.r.gone("menu");
        assert!(!menu_up(&mut p) && p.r.find("dismiss").is_some());
        p.write(": AFK mode is now ON. Autoreply \"This player is AFK.\"");
        p.r.wait("afk");
        p.r.click(four[2].0);
        p.r.settle();
        p.r.click("dismiss");
        p.r.settle();
        p.r.shot("dock-card-afk");
        // Taken out of the card: the note by the icon has the Undo.
        let row = p.r.at(four[2].0).center();
        p.r.hover(row);
        p.r.click("remove");
        p.r.wait("button undo");
        p.r.shot("dock-note");
        assert!(p.r.find(four[2].0).is_none());
        p.r.click("button undo");
        p.r.wait("history");
        p.r.settle();
        // Kept on screen, smaller.
        p.mouse_on(&d, &[]);
        { let d = d.clone(); p.r.with(|_, _, cx| d.update(cx, |d, cx| d.with(cx, |c| { c.pin_scale = 80.; c.pin("trade", None) }))) }
        p.r.wait("pin-head");
        p.r.shot("dock-pinned");
        let item = p.r.at("item").center();
        p.r.press(gpui::MouseButton::Right, item, 1, gpui::Modifiers::default());
        p.r.wait("menu");
        // Its frame, not the list 6 in from it.
        let menu = p.r.at("item-menu");
        assert!((menu.left() - item.x).abs() < gpui::px(4.) && (menu.top() - item.y).abs() < gpui::px(4.), "{menu:?} {item:?}");
        p.r.shot("dock-pinned-menu");
        std::mem::forget(p);

        // Three ask for one ring at a price that is a mistake: a look at the like of it, one invited, the others told.
        let mut p = Play::new(out.clone(), game, tag, json!({ "stepHotkey": "F3", "lookUp": false }), vec![], vec![]);
        let ring = format!("Storm Circle Iron Ring listed for 15 {}", if poe2 { "exalted" } else { "chaos" });
        for who in ["Tarnmoor", "Kessa_Bolt", "AToBong"] { p.write(&format!("@From {who}: Hi, I would like to buy your {ring} in Mirage (stash tab \"Sale\"; position: left 1, top 16)")) }
        p.r.wait("AToBong");
        p.r.wait("rush");
        p.r.shot("one-item");
        // Nothing looked up: its tooltip is the base's, and says so.
        let tile = p.r.at("tile").center();
        p.r.hover(tile);
        p.r.later(Duration::from_millis(900));
        p.r.shot("one-item-base-tooltip");
        p.r.click("check-price");
        p.r.wait("strip");
        p.r.wait("Looks low");
        p.r.shot("one-item-checked");
        let tile = p.r.at("tile").center();
        p.r.hover(tile);
        p.r.later(Duration::from_millis(900));
        p.r.shot("one-item-tooltip");
        p.r.click("set-price");
        p.r.settle();
        p.r.shot("one-item-set");
        p.r.click("wrong-price");
        p.until("told of the mistake", |a| a.chat.lock().unwrap().last().unwrap() == "@Tarnmoor Sorry, that price was a mistake.");
        p.r.click("AToBong");
        p.r.settle();
        std::thread::sleep(Duration::from_millis(550));
        p.r.click("Invite");
        p.until("the one you picked", |a| a.chat.lock().unwrap().last().unwrap() == "/invite AToBong");
        p.write(": AToBong has joined the area.");
        p.r.wait("is in your hideout");
        p.r.shot("one-item-here");
        p.write(": Trade accepted.");
        p.r.wait("is-sold");
        p.r.wait("tell-sold");
        p.r.shot("one-item-sold");
        p.r.click("tell-sold");
        p.until("told it is sold", |a| a.chat.lock().unwrap().last().unwrap().starts_with("@Kessa_Bolt Sorry, "));
        std::mem::forget(p);

        // By the keyboard: Enter on the lit button.
        let mut p = Play::new(out.clone(), game, tag, json!({}), vec![], vec![]);
        for (who, what) in &four[..2] { p.wants(who, what) }
        p.r.wait(four[1].0);
        for i in 0..40 { p.r.key("tab"); if i % 5 == 0 { p.r.settle() } p.r.key("enter"); if p.app.chat.lock().unwrap().iter().any(|c| c.starts_with("/invite")) { break } p.r.settle(); }
        p.until("invited by the keyboard", |a| a.chat.lock().unwrap().iter().any(|c| c.starts_with("/invite")));
        std::mem::forget(p);

        let mut p = Play::new(out.clone(), game, tag, json!({ "locked": true }), vec![], vec![]);
        p.r.wait("retry");
        p.r.shot("log-unread");
        *p.app.locked.lock().unwrap() = false;
        p.r.click("retry");
        p.r.gone("retry");
        std::mem::forget(p);
        println!("{tag}: all steps");
    }
    std::thread::sleep(Duration::from_millis(10));
    std::process::exit(0);
}
}
