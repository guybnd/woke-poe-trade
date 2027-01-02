//! The Boss runs window off screen, in both games, with prices of a real day:
//! `boss_runs_window <out folder>`. On Linux. It's worked as a player does, and
//! a step that does nothing fails it.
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
use gpui::{Bounds, Pixels, point, px};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};
use woke_base::time::now_ms;
use woke_boss_runs::feature::{BossRuns, Do, KIND, Outside};
use woke_boss_runs::prices::Quote;
use woke_boss_runs::ui::{BossRunsIcon, BossRunsWindow};
use woke_dock::play::{Play as Dock, Spot};
use woke_feature::log::Opened;
use woke_feature::*;
use woke_net::prices::book::{PriceBook, namespace_for_type};
use woke_settings::{Game, Settings};

fn repo() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..") }

#[derive(Default)]
struct Trade { asked: Mutex<HashSet<String>>, found: Mutex<HashSet<String>> }
impl Outside for Trade {
    fn uniques(&self) -> Option<Vec<u8>> { std::fs::read(repo().join("renderer/public/data/poe2/uniques.json")).ok() }
    fn quote(&self, _: &Played, name: &str) -> Option<Quote> { self.found.lock().unwrap().contains(name).then_some(Quote { chaos: 2100., listings: 1234., at: now_ms() as f64 }) }
    fn too_few(&self, _: &Played, _: &str) -> Option<f64> { None }
    fn check(&self, _: &Played, name: &str) { self.asked.lock().unwrap().insert(name.into()); }
    fn is_asked(&self, name: &str) -> bool { self.asked.lock().unwrap().contains(name) }
    fn look_up(&self, _: &Played, names: &[String]) { *self.asked.lock().unwrap() = names.iter().cloned().collect() }
    fn stop(&self) {}
    fn unid_page(&self, _: &Played, name: &str) -> Option<String> { Some(format!("https://example.test/{name}")) }
}
#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>>, all: OnceLock<Weak<Features>>, links: Mutex<Vec<String>>, opened: Mutex<Vec<(String, Value)>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) {
        { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
        // As the app does, from another thread.
        let all = self.all.get().unwrap().clone();
        std::thread::spawn(move || if let Some(a) = all.upgrade() { a.settings(&|_| true) });
    }
    fn ask(&self, _: Option<Game>, op: &str, _: &Value) -> Asked { Err(format!("nobody asked for {op}")) }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, kind: &str, to: Value) { self.opened.lock().unwrap().push((kind.into(), to)) }
    fn link(&self, url: &str) { self.links.lock().unwrap().push(url.into()) }
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { println!("log: {line}") }
}

/// poe.ninja's rows of a real day, from the tests' own files.
fn book(poe2: bool) -> Arc<PriceBook> {
    let read = |p: &str| serde_json::from_slice::<Value>(&std::fs::read(repo().join("testing/fixtures").join(p)).unwrap()).unwrap();
    let mut by_kind: BTreeMap<String, Vec<String>> = BTreeMap::new();
    // Written by hand: the reader looks for its words in this order.
    let mut row = |kind: &str, name: &str, variant: &str, chaos: f64, gaps: usize| {
        let variant = if variant.is_empty() { String::new() } else { format!("\"variant\":{},", json!(variant)) };
        let graph: Vec<Value> = (0..7).map(|i| if i < gaps { Value::Null } else { json!(0) }).collect();
        by_kind.entry(kind.into()).or_default().push(format!("{{\"name\":{},{variant}\"chaos\":{chaos},\"graph\":{}}}", json!(name), json!(graph)));
    };
    if poe2 {
        for (k, v) in read("price-readers/poe2.json").as_object().unwrap() {
            let (ns, name) = k.split_once(' ').unwrap();
            let Some(chaos) = v.as_f64().or(v["tip"].as_f64()) else { continue };
            row(match ns { "UNIQUE" => "UniqueArmours", "GEM" => "LineageSupportGems", _ => "Currency" }, name, "", chaos, 0);
        }
    } else {
        for i in read("drops/poe1-prices.json")["items"].as_array().unwrap() {
            row(i[0].as_str().unwrap(), i[1].as_str().unwrap(), i[2].as_str().unwrap(), i[3].as_f64().unwrap(), i[4].as_u64().unwrap() as usize)
        }
    }
    assert_eq!(namespace_for_type("UniqueArmours"), "UNIQUE");
    let all: Vec<String> = by_kind.iter().map(|(k, l)| format!("{{\"type\":\"{k}\",\"lines\":[{}]}}", l.join(","))).collect();
    Arc::new(PriceBook::read(format!("{{\"live\":true,\"overviews\":[{}]}}", all.join(",")), "Mirage", poe2, now_ms() as f64).unwrap())
}

/// The price unit, as the app keeps it.
struct Unit { app: Arc<Fake>, poe2: bool }
impl woke_ui::parts::price::Units for Unit {
    fn now(&self) -> &'static str { woke_choices::unit(&self.app.settings(), self.poe2).coin(self.poe2) }
    fn poe2(&self) -> bool { self.poe2 }
    fn pick(&self, unit: &'static str, _: &mut gpui::App) { self.app.change(&mut |s| { woke_choices::keep_unit(s, self.poe2, woke_net::prices::units::PriceUnit::of_coin(unit)); }) }
}

struct Play { r: Run, app: Arc<Fake>, all: Arc<Features>, trade: Arc<Trade>, h: Handle<BossRuns>, poe2: bool }
impl Play {
    fn new(out: PathBuf, poe2: bool, screen: (f32, f32), more: Value, prices: bool) -> Play {
        let app = Arc::new(Fake::default());
        let mut entry = <BossRunsWindow as woke_window::Body>::first(poe2);
        // As an older build left it: only what it had then.
        if !more["old"].is_null() { entry = json!({ "wmTitle": "Boss runs", "wmFlags": ["invisible-on-blur"], "anchor": entry["anchor"] }) }
        for (k, v) in json!({ "wmId": 3, "wmType": KIND, "wmWants": "show" }).as_object().unwrap().iter().chain(more.as_object().unwrap()) { entry[k] = v.clone() }
        *app.settings.lock().unwrap() = Arc::new(json!({ "widgets": [entry] }));
        let all = Arc::new(Features::new(app.clone(), Played::new(if poe2 { Game::Poe2 } else { Game::Poe1 }, "Mirage")));
        app.all.set(Arc::downgrade(&all)).unwrap();
        let trade = Arc::new(Trade::default());
        let theirs = trade.clone();
        let h = all.add(move || BossRuns::new(theirs.clone()));
        all.settings(&|_| true);
        if prices { all.prices(book(poe2)) }
        let mine = h.clone();
        woke_ui::parts::price::set_units(Some(std::rc::Rc::new(Unit { app: app.clone(), poe2 })));
        let mut r = Run::new(out, if poe2 { "poe2" } else { "poe1" }, poe2, screen, vec![entry], move |a| a.add(move |at, w, cx| BossRunsWindow::new(h.clone(), at, w, cx)));
        if more["closed"].is_null() { r.open(0, None) }
        Play { r, app, all, trade, h: mine, poe2 }
    }
    /// What is saved, once it's as wanted: 5 s at most.
    fn saved(&mut self, what: &str, f: impl Fn(&Value) -> bool) {
        let end = Instant::now() + Duration::from_secs(5);
        loop {
            self.r.settle();
            let s = self.app.settings();
            let mine = &s["widgets"][0];
            let mine = if self.poe2 && !mine["poe2"].is_null() { &mine["poe2"] } else { mine };
            if f(mine) { break }
            assert!(Instant::now() < end, "{}: {what}: {mine}", self.r.tag);
        }
        self.r.settle();
    }
    /// The one in that row.
    fn beside(&mut self, name: &str, row: Bounds<Pixels>) -> Bounds<Pixels> { self.r.all(name).into_iter().find(|b| (b.center().y - row.center().y).abs() < px(8.)).unwrap_or_else(|| panic!("no {name} in the row")) }
    fn write(&mut self, text: &str) { for c in text.chars() { self.r.key(Box::leak(c.to_string().into_boxed_str())) } }
}

pub fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("boss_runs_window <out folder>"));
    let public = repo().join("renderer/public");
    let icons = repo().join("testing/fixtures/icons");
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    woke_panel::item_tip::set_data_root(public.clone());
    for poe2 in [false, true] {
        let data = Arc::new(woke_core::data::GameData::load(&public, if poe2 { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).unwrap());
        woke_ui::parts::item::set(Some(std::rc::Rc::new(woke_panel::Names { data, league: "Mirage".into() })));
        let mut p = Play::new(out.clone(), poe2, (1280., 800.), json!({}), false);
        p.r.shot("no-prices");
        std::mem::forget(p);
        let mut p = Play::new(out.clone(), poe2, (1280., 800.), json!({}), true);
        steps(&mut p);
        std::mem::forget(p);
        let old = json!({ "old": true, "selected": "uber-exarch", "sort": "hour", "kills": { "uber-exarch": [{ "drops": [{ "name": "Dawnbreaker" }] }] }, "rates": { "uber-exarch": { "Dawnbreaker": 0.5 } }, "poe2": if poe2 { json!({ "selected": "poe2-xesht", "kills": { "poe2-xesht": [{ "ts": 5, "drops": [{ "name": "Hand of Wisdom and Action" }] }] } }) } else { Value::Null } });
        let mut p = Play::new(out.join("old"), poe2, (1280., 800.), old, true);
        steps(&mut p);
        let (s, boss) = (p.app.settings()["widgets"][0].clone(), if poe2 { "poe2-xesht" } else { "uber-exarch" });
        let kept = if poe2 { &s["poe2"] } else { &s };
        assert_eq!(kept["kills"][boss].as_array().unwrap().len(), 1, "an old kill stays");
        assert!(poe2 || kept["rates"][boss]["Dawnbreaker"] == 0.5);
        std::mem::forget(p);
        let kill = json!({ "ts": now_ms(), "drops": [{ "name": if poe2 { "Hand of Wisdom and Action" } else { "Dawnbreaker" }, "qty": 1 }] });
        let mine = if poe2 { json!({ "poe2": { "kills": { "poe2-xesht": [kill] } }, "closed": true }) } else { json!({ "kills": { "uber-exarch": [kill] }, "tier": "pinnacle", "closed": true }) };
        let mut p = Play::new(out.clone(), poe2, (1280., 800.), mine, true);
        icon(&mut p);
        println!("{}: all steps", p.r.tag);
        std::mem::forget(p);
    }
    std::process::exit(0);
}

/// Over the game, in a boss's arena: the icon and its card.
fn icon(p: &mut Play) {
    let h = p.h.clone();
    let mut set = Settings::new(if p.poe2 { Game::Poe2 } else { Game::Poe1 }, json!({ "widgets": [{ "wmId": 3, "wmType": KIND }] }));
    let id = set.book().modules.iter().find(|m| m.widgets.iter().any(|w| w == KIND)).unwrap().id.clone();
    set.set_module(&id, true);
    let d = p.r.with(|s, _, cx| {
        use gpui::AppContext as _;
        let d = cx.new(|cx| { let mut d = Dock::new(std::rc::Rc::new(std::cell::RefCell::new(set)), 0., cx); d.add(&h, |h, _| Some(Box::new(BossRunsIcon::new(h))), cx); d.state(true, false, false, cx); d });
        s.over = Some(d.clone().into());
        d
    });
    let look = |p: &mut Play| { let d = d.clone(); p.r.with(|_, _, cx| d.read(cx).core().look("boss-runs").map(|l| (l.badge.clone(), l.show))) };
    let line = |t: &str, n: u32| format!("2026/11/04 21:40:0{n} {n} cff94598 [DEBUG Client 21088] {t}");
    p.all.log_opened(Opened { path: "a".into(), poe2: p.poe2, id: 1, at: 0 });
    let enter = |p: &mut Play, area: &str, n: u32| p.all.log_lines("a", &[line(area, n)], |_| Some(now_ms()), n as u64);
    enter(p, "Generating level 65 area \"HideoutLuxurious\" with seed 1", 1);
    p.r.settle();
    assert_ne!(look(p).map(|l| l.1), Some(true));
    enter(p, if p.poe2 { "Generating level 82 area \"BreachDomain_01\" with seed 5" } else { "Generating level 85 area \"MapWorldsPrimordialBoss3\" with seed 5" }, 2);
    let end = Instant::now() + Duration::from_secs(5);
    while look(p) != Some((Some("1".into()), true)) { p.r.settle(); assert!(Instant::now() < end, "no icon: {:?}", look(p)) }
    let on = |p: &mut Play, s: Spot| { let (d, n) = (d.clone(), s.number()); p.r.with(|_, _, cx| d.update(cx, |d, cx| d.mouse_over(&[n], cx))); p.r.settle() };
    on(p, Spot::Icon("boss-runs"));
    p.r.wait("average");
    on(p, Spot::Card("boss-runs"));
    p.r.shot("card");
    // A price there switches the unit too.
    p.r.right(if p.poe2 { "price-Hand of Wisdom and Action" } else { "price-The Celestial Brace" });
    assert!(p.r.find("Divines").is_some(), "a price on the card has its menu");
    p.r.shot("card-units");
    p.r.click("Divines");
    let end = Instant::now() + Duration::from_secs(5);
    while p.app.settings()["woke"]["priceUnit"][if p.poe2 { "poe2" } else { "poe1" }] != "div" { p.r.settle(); assert!(Instant::now() < end, "the card's unit was never saved") }
    // "Log a kill" of its menu, and a click with the overlay up.
    let act = |p: &mut Play, act: &'static str| { let d = d.clone(); p.r.with(|_, _, cx| d.update(cx, |d, cx| d.with(cx, |c| c.act("boss-runs", act, "")))) };
    let boss = if p.poe2 { "poe2-xesht" } else { "uber-exarch" };
    // Clicked before, with the window gone since: the form comes up all the same.
    act(p, "activate");
    act(p, "log");
    p.saved("the arena's", |s| s["selected"] == boss);
    let end = Instant::now() + Duration::from_secs(5);
    while *p.app.opened.lock().unwrap() != [(KIND.to_string(), json!({ "log": boss }))] { p.r.settle(); assert!(Instant::now() < end, "its window never opened") }
    if !p.poe2 { p.saved("not hidden", |s| s["tier"] == "all") }
    p.r.with(|s, _, _| s.over = None);
    p.r.open(0, Some(json!({ "log": boss })));
    p.r.wait("save-kill");
    act(p, "activate");
    p.r.gone("save-kill");
}
fn steps(p: &mut Play) {
    let (boss, drop) = if p.poe2 { ("poe2-arbiter-of-ash", "Morior Invictus") } else { ("uber-maven", "Progenesis") };
    p.r.wait(&format!("boss-{boss}"));
    p.r.shot("list");
    p.r.click(&format!("boss-{boss}"));
    p.saved("picked", |s| s["selected"] == boss);
    p.r.shot("drops");
    // Its actions come up under the mouse.
    let row = p.r.at(&format!("drop-{drop}"));
    p.r.hover(row.center());
    p.r.shot("hover");
    let leave = p.beside("leave", row);
    p.r.left(leave.center());
    p.saved("left out", |s| s["dropToggles"][boss][drop] == false);
    p.r.shot("left-out");
    p.r.click("note-undo");
    p.saved("counts again", |s| s["dropToggles"][boss].as_object().unwrap().is_empty());
    // A price of your own, dropped with Escape, then kept with Enter.
    let price = |p: &mut Play| { let row = p.r.at(&format!("drop-{drop}")); p.beside("cost", row) };
    let at = price(p);
    p.r.left(at.center());
    p.r.at("price-box");
    p.write("77");
    assert!(p.r.back(3) && p.r.find("price-box").is_none());
    assert!(p.app.settings()["widgets"][0]["customPrices"].as_object().is_none_or(|c| c.is_empty()));
    let at = price(p);
    p.r.left(at.center());
    p.write("2");
    p.r.shot("typing");
    p.r.key("enter");
    p.saved("my price", |s| s["customPrices"][drop].as_f64().is_some_and(|c| c > 0.));
    p.r.shot("my-price");
    p.r.right(&format!("drop-{drop}"));
    p.r.shot("menu");
    p.r.click("Back to poe.ninja's price");
    p.saved("poe.ninja's", |s| s["customPrices"].as_object().unwrap().is_empty());
    // A price's right-click, on a row with a menu and off one: the unit, in the row's menu or alone.
    let unit = |p: &mut Play, now: &str, to: &str, says: &str| {
        for w in ["Chaos", "Divines"] { assert!(p.r.find(w).is_some(), "{now} offers {w}") }
        assert_eq!(p.r.find("Exalted").is_some(), p.poe2);
        p.r.click(to);
        let end = Instant::now() + Duration::from_secs(5);
        while p.app.settings()["woke"]["priceUnit"][if p.poe2 { "poe2" } else { "poe1" }] != says { p.r.settle(); assert!(Instant::now() < end, "{now}: never saved") }
        p.r.settle();
    };
    let at = price(p);
    p.r.right_at(at.center());
    assert!(p.r.find("Leave Out").is_some() && p.r.find("Hide Window").is_none(), "the row's own menu too");
    p.r.shot("units-in-row");
    unit(p, "a row's price", "Divines", "div");
    p.r.shot("units-picked");
    // Its name has no unit.
    assert!(p.r.back(3));
    let row = p.r.at(&format!("drop-{drop}"));
    p.r.right_at(point(row.left() + px(60.), row.center().y));
    assert!(p.r.find("Leave Out").is_some() && p.r.find("Divines").is_none(), "only on the price");
    assert!(p.r.back(3));
    // A drop without a price: its dash has them too, as in today's app.
    let none = { let s = p.h.state().unwrap(); s.bosses[s.open].worth.drops.iter().position(|d| d.price.chaos.is_none()) }.expect("a drop without a price");
    let (row, line) = (p.r.at(&format!("price-{none}")), p.r.at("loot"));
    assert!(row.center().y > line.center().y);
    p.r.right_at(row.center());
    assert!(p.r.find("Leave Out").is_some() && p.r.find("Divines").is_some(), "a price that isn't there");
    p.r.shot("units-no-price");
    assert!(p.r.back(3));
    let loose = p.r.at("loot");
    p.r.right_at(loose.center());
    assert!(p.r.find("Hide Window").is_none());
    p.r.shot("units-alone");
    unit(p, "a price alone", "Chaos", "chaos");
    assert!(p.r.back(3));
    // The run time by the wheel, and typed.
    let at = p.r.at("run-time");
    p.r.wheel(at.center(), 1.);
    p.r.wheel(at.center(), 1.);
    p.saved("turned", |s| s["runSeconds"][boss].as_f64().is_some_and(|n| n % 10. == 0.));
    p.r.click("run-time");
    p.write("4:35");
    p.r.key("enter");
    p.saved("typed", |s| s["runSeconds"][boss] == 275);
    // A kill.
    p.r.click("log-kill");
    p.r.click(&format!("got-{drop}"));
    if !p.poe2 {
        let box_ = p.r.at("save-kill");
        p.r.left(point(box_.left() + px(80.), box_.top() - px(20.)));
        p.write("mageb");
        p.r.shot("picker");
        p.r.key("enter");
        p.r.at("got-Mageblood");
    }
    p.r.shot("log");
    p.r.click("save-kill");
    p.saved("the kill", |s| s["kills"][boss].as_array().is_some_and(|k| k.len() == 1));
    p.r.shot("kills");
    p.r.right("kill-0");
    p.r.click("Remove Kill");
    p.saved("no kill", |s| s["kills"][boss].as_array().unwrap().is_empty());
    p.r.click("note-undo");
    p.saved("the kill again", |s| s["kills"][boss].as_array().unwrap().len() == 1);
    p.r.click("Rates & Sources");
    p.r.shot("rates");
    let row = p.r.at(&format!("rate-{drop}"));
    let at = p.beside("rate", row);
    p.r.left(at.center());
    p.write("12,5");
    p.r.key("enter");
    p.saved("my rate", |s| s["rates"][boss][drop] == 0.125);
    if !p.poe2 {
        p.r.click("Drops");
        p.r.click("search-trade");
        // Asked for on trade, then answered.
        let end = Instant::now() + Duration::from_secs(5);
        while !p.trade.asked.lock().unwrap().contains("Impossible Escape") { p.r.settle(); assert!(Instant::now() < end, "never asked on trade") }
        p.r.shot("searching");
        p.trade.found.lock().unwrap().insert("Impossible Escape".into());
        p.trade.asked.lock().unwrap().clear();
        p.h.act(Do::Quoted);
        let end = Instant::now() + Duration::from_secs(5);
        loop {
            p.r.settle();
            let row = p.r.at("drop-Impossible Escape");
            if !p.r.all("Check").into_iter().chain(p.r.all("Checking")).any(|b| row.contains(&b.center())) { break }
            assert!(Instant::now() < end, "the trade price never came");
        }
        p.r.shot("found");
        p.r.click("Nightmare");
        p.saved("nightmare", |s| s["tier"] == "nightmare");
        p.r.shot("nightmare");
    }
    let _ = &p.all;
}
}
