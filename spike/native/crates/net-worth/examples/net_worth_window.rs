//! The Net worth window off screen with a made-up stash, in both games: `net_worth_window <out folder>`.
//! On Linux. It's worked as a player does, and a step that does nothing fails it.
#[cfg(not(target_os = "linux"))]
fn main() {}
#[cfg(target_os = "linux")]
#[path = "../tests/common/mod.rs"]
mod common;
#[cfg(target_os = "linux")]
#[path = "../../window/examples/stage/mod.rs"]
mod stage;
#[cfg(target_os = "linux")]
fn main() { linux::main() }
#[cfg(target_os = "linux")]
mod linux {
use super::common::{data, fake::*, public};
use super::stage::Run;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering::SeqCst;
use std::time::{Duration, Instant};
use woke_base::time::{iso, now_ms};
use woke_core::data::Namespace;
use woke_feature::{Features, Handle};
use woke_net::prices::book::PriceBook;
use woke_net_worth::feature::{Do, KIND, NetWorth, State};
use woke_dock::play::{Play as Dock, PlayEvent, Spot, notes::Own};
use woke_net_worth::ui::{NetWorthIcon, NetWorthWindow};
use woke_settings::{Game, Settings};
use woke_ui::parts::{item::Named, on, popup::{Did, Entry, Popups, item, open_menu}};

const MIN: i64 = 60_000;
const HOUR: i64 = 60 * MIN;
const DAY: i64 = 24 * HOUR;
const LEAGUE: &str = "Mirage";

/// It's eight in the evening, whenever this runs: pictures have a day behind them.
fn evening() -> i64 {
    let by = (20 - now_ms() / HOUR % 24 + 36) % 24 - 12;
    unsafe { std::env::set_var("TZ", format!("MADE{}{}", if by > 0 { "-" } else { "+" }, by.abs())) }
    by * HOUR
}
/// What there is: name, more of its name, type of poe.ninja, chaos, the week behind it, tab and how it's framed.
type Thing = (&'static str, &'static str, &'static str, f64, [f64; 7], usize, u32);
const TABS: [(&str, &str); 5] = [("Money", "CurrencyStash"), ("Scarabs", "FragmentStash"), ("Cards", "DivinationCardStash"), ("Dump", "QuadStash"), ("~price sale", "PremiumStash")];
const ONE: [Thing; 24] = [
    ("Divine Orb", "", "Currency", 200., [0., 1., 1.5, 2., 2., 3., 4.], 0, 5),
    ("Chaos Orb", "", "Currency", 1., [0.; 7], 0, 5),
    ("Exalted Orb", "", "Currency", 12., [0., 1., 3., 2., 2., 1., 1.], 0, 5),
    ("Orb of Annulment", "", "Currency", 7., [0., 4., 3., 9., 8., 12., 15.], 0, 5),
    ("Ancient Orb", "", "Currency", 9., [0., -4., -3., -9., -8., -12., -15.], 0, 5),
    ("Sacred Orb", "", "Currency", 260., [0., -4., -9., -12., -18., -21., -28.], 0, 5),
    ("Chromatic Orb", "", "Currency", 0.1, [0.; 7], 0, 5),
    ("Maven's Orb", "", "Currency", 88., [0., 1., 2., 3., 4., 5., 6.], 0, 5),
    ("Ambush Scarab", "", "Scarab", 5., [0., 2., 4., 3., 5., 9., 14.], 1, 5),
    ("Ambush Scarab of Containment", "", "Scarab", 22., [0., -2., -4., -9., -11., -13., -19.], 1, 5),
    ("Bestiary Scarab of the Herd", "", "Scarab", 3.4, [0.; 7], 1, 5),
    ("Betrayal Scarab of the Allflame", "", "Scarab", 14., [0., 0., 1., 1., 2., 3., 3.], 1, 5),
    ("Awakening Fragment", "", "Fragment", 210., [0., 0., -1., -1., -2., -3., -3.], 1, 0),
    ("Blazing Fragment", "", "Fragment", 95., [0., 0., 1., 1., 2., 3., 3.], 1, 0),
    ("The Doctor", "", "DivinationCard", 1500., [0., 1., 1., 0., 2., 2., 3.], 2, 6),
    ("Abandoned Wealth", "", "DivinationCard", 420., [0., -1., -3., -2., -5., -6., -8.], 2, 6),
    ("Boundless Realms", "", "DivinationCard", 2., [0.; 7], 2, 6),
    ("Brother's Gift", "", "DivinationCard", 130., [0., 5., 9., 12., 14., 18., 24.], 2, 6),
    ("Headhunter", "Leather Belt", "UniqueAccessory", 9200., [0., -1., -2., -3., -2., -4., -5.], 3, 3),
    ("Heatshiver", "Leather Hood", "UniqueArmour", 4., [0.; 7], 3, 3),
    ("Kitava's Thirst", "Zealot Helmet", "UniqueArmour", 2., [0.; 7], 3, 3),
    ("Bloodstained Fossil", "", "Fossil", 31., [0., 1., 1., 4., 3., 5., 8.], 3, 5),
    ("Breach Ring", "", "", 0., [0.; 7], 4, 0),
    ("Azure Oil", "", "Oil", 0.6, [0.; 7], 3, 5),
];
/// How many of each, that many reads in.
fn held(name: &str, k: usize, all: usize) -> f64 {
    let (n, end) = (k as f64, k == all);
    match name {
        "Divine Orb" => 60. + (n * 1.3).floor() + if n > 30. { 14. } else { 0. }, "Chaos Orb" => 840. + n * 23. % 310., "Exalted Orb" => 40. + (n / 3.).floor(), "Orb of Annulment" => 22. + (n / 2.).floor(), "Ancient Orb" => 41., "Sacred Orb" => 3., "Chromatic Orb" => 2100. + n * 11.,
        "Maven's Orb" => 1. + (n / 20.).floor(), "Ambush Scarab" => 90. - n % 13., "Ambush Scarab of Containment" => 31., "Bestiary Scarab of the Herd" => 12. + (n / 4.).floor(), "Betrayal Scarab of the Allflame" => 8. + if end { 3. } else { 0. },
        "Awakening Fragment" => 4., "Blazing Fragment" => 6. + (n / 9.).floor(), "The Doctor" => if n > 25. { 1. } else { 0. }, "Abandoned Wealth" => 3. + (n / 12.).floor(), "Boundless Realms" => 14. + n, "Brother's Gift" => if end { 2. } else { 0. },
        "Headhunter" => if n > 40. { 1. } else { 0. }, "Azure Oil" => 60., _ => 1.,
    }
}
fn art(d: &woke_core::GameData, name: &str) -> String { [Namespace::Item, Namespace::Unique, Namespace::DivinationCard, Namespace::Gem].iter().find_map(|ns| d.items_by_ref(*ns, name)).map(|b| b[0].icon.clone()).unwrap_or_default() }
fn stash(at: i64, k: usize, all: usize) -> Value {
    let d = data(false);
    let tabs: Vec<Value> = TABS.iter().enumerate().map(|(t, (name, kind))| json!({ "id": format!("t{t}"), "name": name, "type": kind, "colour": null, "readAt": at, "items": ONE.iter().filter(|x| x.5 == t).filter_map(|x| {
        let n = held(x.0, k, all);
        let (name, base) = if x.1.is_empty() { ("", x.0) } else { (x.0, x.1) };
        (n > 0.).then(|| json!({ "name": name, "typeLine": base, "baseType": base, "frame": x.6, "stack": n, "icon": art(&d, x.0), "ilvl": if x.6 == 3 { 84 } else { 0 } }))
    }).collect::<Vec<_>>() })).collect();
    json!({ "league": LEAGUE, "account": "me#1", "skipped": 1, "tabs": tabs })
}
fn book(poe2: bool, at: i64) -> Arc<PriceBook> {
    let mut kinds: Vec<(&str, Vec<Value>)> = vec![];
    for x in ONE.iter().filter(|x| !x.2.is_empty()) {
        let line = json!({ "name": x.0, "chaos": x.3, "graph": x.4 });
        match kinds.iter_mut().find(|k| k.0 == x.2) { Some(k) => k.1.push(line), None => kinds.push((x.2, vec![line])) }
    }
    let text = Value::Array(kinds.into_iter().map(|(t, lines)| json!({ "type": t, "url": "", "lines": lines })).collect()).to_string();
    Arc::new(PriceBook::read(text, LEAGUE, poe2, at as f64).unwrap())
}
/// What sold: name, more of its name, how many, for what, minutes ago and its frame.
const SOLD: [(&str, &str, f64, f64, &str, i64, u32); 14] = [
    ("", "Divine Orb", 3., 615., "chaos", 14, 5), ("Headhunter", "Leather Belt", 1., 46., "divine", 52, 3), ("", "Ambush Scarab of Containment", 10., 240., "chaos", 96, 5), ("Grim Loop", "Breach Ring", 1., 2.5, "divine", 100, 2),
    ("", "The Doctor", 1., 7.4, "divine", 26 * 60, 6), ("Heatshiver", "Leather Hood", 1., 6., "chaos", 27 * 60, 3), ("", "Orb of Annulment", 20., 150., "chaos", 30 * 60, 5), ("", "Boundless Realms", 5., 9., "chaos", 50 * 60, 6),
    ("", "Exalted Orb", 40., 2.3, "divine", 74 * 60, 5), ("Storm Knot", "Breach Ring", 1., 300., "chaos", 75 * 60, 2), ("", "Bloodstained Fossil", 4., 118., "chaos", 98 * 60, 5), ("", "Abandoned Wealth", 1., 2., "divine", 124 * 60, 6),
    ("", "Sacred Orb", 1., 1.3, "divine", 240 * 60, 5), ("Kitava's Thirst", "Zealot Helmet", 1., 3., "chaos", 330 * 60, 3),
];
fn mods(name: &str, base: &str) -> Value { json!({ "name": name, "typeLine": base, "baseType": base, "frameType": 2, "ilvl": 84, "identified": true, "explicitMods": ["+72 to maximum Life", "+41% to Fire Resistance", "+38% to Lightning Resistance", "+29 to Dexterity"] }) }
/// As the background tells sales, of either game.
fn sales(poe2: bool, now: i64) -> Value {
    let d = data(poe2);
    let of = if poe2 { vec![("", "Divine Orb", 2., 1., "divine", 18, 5), ("Grim Loop", "Sapphire Ring", 1., 40., "exalted", 65, 2), ("", "Exalted Orb", 25., 0.4, "divine", 120, 5), ("", "Chaos Orb", 60., 0.6, "divine", 26 * 60, 5), ("Storm Knot", "Ruby Ring", 1., 3., "divine", 50 * 60, 2)] } else { SOLD.to_vec() };
    of.iter().enumerate().map(|(i, x)| {
        let mut s = json!({ "id": format!("s{i}"), "at": now - x.5 * MIN, "name": x.0, "typeLine": x.1, "baseType": x.1, "frameType": x.6, "icon": art(&d, if x.0.is_empty() || x.6 == 2 { x.1 } else { x.0 }), "stack": x.2, "price": { "amount": x.3, "currency": x.4 } });
        if x.6 == 2 { s["tip"] = mods(x.0, x.1) }
        s
    }).collect()
}
/// What is up at Faustus: name, for how much and how many days.
const UP: [(&str, &str, &str, f64, i64); 5] = [("u1", "me#1", "Maven's Orb", 95., 6), ("u2", "me#1", "Brother's Gift", 160., 1), ("u3", "me#1", "Awakening Fragment", 205., 0), ("u4", "me#1", "Betrayal Scarab of the Allflame", 30., 4), ("u5", "x#2", "Maven's Orb", 80., 0)];
struct Play { h: Handle<NetWorth>, r: Run, app: Arc<Fake>, all: Features, by: i64, id: u32 }
impl Play {
    fn new(out: &std::path::Path, game: Game, tag: &str, set: Value, by: i64) -> Play {
        let poe2 = game == Game::Poe2;
        let app = Arc::new(Fake::default());
        let mut entry = <NetWorthWindow as woke_window::Body>::first(poe2);
        for (k, v) in json!({ "wmId": 3, "wmType": KIND, "wmWants": "show" }).as_object().unwrap().iter().chain(set.as_object().unwrap()) { entry[k] = v.clone() }
        *app.settings.lock().unwrap() = json!({ "widgets": [entry] });
        (*app.sales.lock().unwrap(), *app.days.lock().unwrap(), *app.sync.lock().unwrap()) = (json!([]), json!({ "dates": [], "rows": {} }), Value::Null);
        app.now.store(now_ms(), SeqCst);
        *app.sales.lock().unwrap() = sales(poe2, now_ms());
        let site = Site::default();
        site.up.lock().unwrap().extend(UP.map(|(id, who, name, c, days)| (id, who, name, c, now_ms() - days * DAY - 3 * HOUR)));
        asks(&app, &site);
        // Every tool's calls to the trade site, as the background tells them.
        let count = |s: u32, f: u32| json!({ "searches": s, "fetches": f });
        let at = now_ms();
        app.says.lock().unwrap().insert("trade-allowance".into(), json!({ "at": at, "fetch": { "readAt": at - 4000, "blockedUntil": null, "fullest": { "hits": 21, "max": 50, "period": 60 } }, "search": { "readAt": at - 4000, "blockedUntil": null, "fullest": { "hits": 16, "max": 20, "period": 60 } },
            "usage": [{ "period": 60, "byTool": { "price-check": count(6, 9), "stash-sync": if poe2 { count(9, 12) } else { count(0, 0) }, "other": count(1, 0) },
                "byType": if poe2 { json!([{ "tool": "stash-sync", "key": "gem", "searches": 7, "fetches": 9 }, { "tool": "price-check", "key": "Rare belts", "searches": 6, "fetches": 9 }]) } else { json!([{ "tool": "price-check", "key": "Rare belts", "searches": 6, "fetches": 9 }]) } }] }));
        app.says.lock().unwrap().insert("poe2-sync-exclusions".into(), json!({ "excluded": ["card"], "options": [{ "key": "gem", "label": "Skill Gems" }, { "key": "card", "label": "Divination Cards" }] }));
        app.says.lock().unwrap().insert("poe2-stash-sync-pause".into(), json!({ "pausedUntil": null }));
        let (all, h) = begin(&app, game, LEAGUE);
        let r = Run::new(out.into(), tag, poe2, (1700., 1500.), vec![entry], { let h = h.clone(); move |a| a.add(move |at, w, cx| NetWorthWindow::new(at, h.clone(), None, w, cx)) });
        Play { h, r, app, all, by, id: 0 }
    }
    /// You went into an area.
    fn enter(&mut self, at: i64, area: &str) {
        let t = iso(at + self.by);
        self.id += 1;
        self.app.log.lock().unwrap().push(format!("{} {} 1 a [INFO Client 1] Generating level 83 area \"{area}\" with seed {}", t[..10].replace('-', "/"), &t[11..19], self.id));
    }
    /// Two weeks of evenings with a read each half hour, and tonight with one each ten minutes.
    fn play(&mut self) {
        let now = now_ms();
        let mut reads: Vec<i64> = (1..=9).rev().flat_map(|d| (0..5).map(move |k| now - d * DAY - 2 * HOUR + k * 30 * MIN)).collect();
        reads.extend((0..11).map(|k| now - 104 * MIN + k * 10 * MIN));
        const MAPS: [&str; 4] = ["MapWorldsStrand", "MapWorldsDunes", "MapWorldsCemetery", "MapWorldsToxicSewer"];
        for d in (0..=9).rev() {
            let mut at = now - d * DAY - 125 * MIN;
            for k in 0..24 { self.enter(at, MAPS[k % 4]); self.enter(at + 4 * MIN, "HideoutFelled"); at += 5 * MIN }
        }
        let all = reads.len() - 1;
        let mut was = 0;
        for (k, at) in reads.into_iter().enumerate() {
            self.app.now.store(at, SeqCst);
            let new: Vec<String> = self.app.log.lock().unwrap().iter().filter(|l| woke_clock::line_time(l).is_some_and(|t| t > was && t <= at)).cloned().collect();
            assert!(!new.is_empty(), "no lines at {at}");
            was = at;
            self.all.log_lines("Client.txt", &new, |l| woke_clock::line_time(l), 1);
            self.all.prices(book(false, at));
            *self.app.stash.lock().unwrap() = stash(at, k, all);
            self.all.told("stash-reader", &json!({ "running": false, "progress": null, "league": LEAGUE, "account": "me#1", "lastReadAt": at, "waiting": 0, "error": null }));
            let end = Instant::now() + Duration::from_secs(8);
            while self.app.doc("net-worth/Mirage-glance")["at"].as_i64() != Some(at) { assert!(Instant::now() < end, "read {k}"); std::thread::sleep(Duration::from_millis(2)) }
            self.ran(k, at);
        }
        self.app.now.store(now_ms(), SeqCst);
        println!("{}", self.app.doc("net-worth/Mirage-glance"));
    }
    /// Runs start and stop at some of the reads; the last goes on.
    fn ran(&mut self, k: usize, at: i64) {
        let runs = |p: &Self, what: &str, f: &dyn Fn(&Value) -> bool| { let end = Instant::now() + Duration::from_secs(8); while !f(&p.app.doc("net-worth/Mirage-runs")) { assert!(Instant::now() < end, "{what} at read {k}: {:?}", p.h.state().and_then(|s| s.note.clone())); std::thread::sleep(Duration::from_millis(2)) } };
        if [5, 15, 25, 35].contains(&(k + 1)) || k == 48 {
            *self.app.read.lock().unwrap() = Some(Ok(json!({ "running": false, "progress": null, "league": LEAGUE, "account": "me#1", "lastReadAt": at, "waiting": 0, "error": null }).to_string()));
            let n = self.app.doc("net-worth/Mirage-runs")["done"].as_array().map_or(0, Vec::len);
            std::thread::sleep(Duration::from_millis(60));
            self.h.act(Do::Stop);
            runs(self, "Stop", &|r| r["done"].as_array().is_some_and(|d| d.len() == n + 1));
        }
        if let Some(i) = [0, 10, 20, 30, 45, 49].iter().position(|x| *x == k) {
            std::thread::sleep(Duration::from_millis(60));
            let kit = vec![woke_net_worth::runs::Cost { name: "Ambush Scarab".into(), qty: 2., unit_chaos: 5., ..Default::default() }];
            self.h.act(Do::Start { name: ["Strand", "Strand", "Toxic Sewer", "Strand", "Dunes with Ambush", "Dunes with Ambush"][i].into(), at: None, kit: Some(kit), craft: false });
            runs(self, "Start", &|r| !r["live"].is_null());
        }
    }
    /// The icons over the game, while you play.
    fn dock(&mut self, game: Game, more: Value) -> gpui::Entity<Dock> {
        let h = self.h.clone();
        let mut entry = json!({ "wmId": 3, "wmType": KIND });
        for (k, v) in more.as_object().unwrap() { entry[k] = v.clone() }
        let mut set = Settings::new(game, json!({ "widgets": [entry] }));
        set.reader = true;
        self.r.with(|s, _, cx| {
            use gpui::AppContext as _;
            let d = cx.new(|cx| { let mut d = Dock::new(std::rc::Rc::new(std::cell::RefCell::new(set)), 0., cx); d.add(&h, |h, _| Some(Box::new(NetWorthIcon::new(h))), cx); d.state(true, false, false, cx); d });
            s.over = Some(d.clone().into());
            d
        })
    }
    fn mouse_on(&mut self, d: &gpui::Entity<Dock>, on: &[Spot]) { let all: Vec<u32> = on.iter().map(|s| s.number()).collect(); let d = d.clone(); self.r.with(|_, _, cx| d.update(cx, |d, cx| d.mouse_over(&all, cx))); std::thread::sleep(Duration::from_millis(200)); self.r.later(Duration::from_millis(600)) }
    /// Every view ends with what it's made of and how old that is.
    fn foot(&mut self, cue: &str) { let (a, b) = (self.r.at(cue), self.r.at("read-age")); assert!((a.center().y - b.center().y).abs() < gpui::px(12.), "{cue}: one line") }
    /// The trade allowance stands in it in PoE 2, on every tab.
    fn over_foot(&mut self, what: &str) { let (a, b) = (self.r.at("trade-allowance"), self.r.at("read-age")); assert!((a.center().y - b.center().y).abs() < gpui::px(12.) && a.right() < b.left(), "{what}: the meter {a:?}, how old {b:?}") }
    /// The chart where things sold, one of them left out: under the mouse, and clicked.
    fn chart(&mut self) {
        self.h.act(Do::LeaveOut { listed: false, id: "s0".into(), name: "Divine Orb".into(), out: true });
        self.until("it's out", |s| s.out.sale.iter().any(|i| i == "s0"));
        // The last three hours: a week has all of tonight's sales on one tick.
        for _ in 0..2 { self.r.key("shift-left") }
        self.r.settle();
        let line = self.r.at("line-room");
        let sold = (1..200).map(|i| gpui::point(line.right() - line.size.width * (i as f32 / 200.), line.center().y)).find(|p| { self.r.hover(*p); self.r.names().iter().any(|n| n.starts_with("reading ") && n.contains(" · left out")) }).expect("a read with a sale that is left out");
        self.r.shot("chart-hover");
        self.r.left(sold);
        self.r.settle();
        self.r.shot("chart-card");
        self.r.key("escape");
        for _ in 0..2 { self.r.key("shift-right") }
        self.h.act(Do::LeaveOut { listed: false, id: "s0".into(), name: "Divine Orb".into(), out: false });
        self.until("it's back", |s| !s.out.sale.iter().any(|i| i == "s0"));
    }
    /// The settings changed: everybody hears of it, as in the app.
    fn told(&mut self) { for _ in 0..3 { self.r.settle(); std::thread::sleep(Duration::from_millis(20)); self.all.settings(&|_| true) } self.r.settle() }
    fn set(&mut self, key: &'static str, to: Value) { self.h.act(Do::Set(key, to.clone())); self.told(); self.until(key, |s| s.set[key] == to) }
    fn until(&mut self, what: &str, f: impl Fn(&State) -> bool) { let _ = until(what, &self.h, f); self.r.settle() }
}
/// PoE 2's tabs: picked before anything counts, one of them left out from Listed, and the list again.
fn tabs(p: &mut Play) {
    let mut said = p.app.sync.lock().unwrap().clone();
    said["tabChoice"] = Value::Null;
    *p.app.sync.lock().unwrap() = said.clone();
    p.all.told("poe2-stash", &said);
    p.until("it asks which", |s| s.needs_pick && s.left.is_some());
    p.set("poe2View", "stash".into());
    p.over_foot("tabs");
    p.r.shot("tabs-first");
    p.r.click("tab ~price");
    p.r.shot("tabs-ticked");
    p.r.click("count-tabs");
    p.until("they count", |s| !s.needs_pick && s.two.is_some());
    p.r.settle();
    p.r.shot("tabs-counted");
    p.set("poe2View", "listed".into());
    p.r.shot("tabs-listed");
    // Signed out by now: the note says so, and its button signs in.
    p.app.says.lock().unwrap().extend([("no-tabs".into(), json!("sign in to pathofexile.com first")), ("stash-sign-in".into(), json!({}))]);
    let tab = p.h.state().unwrap().sync.as_ref().unwrap().tabs.iter().find(|t| t.on).unwrap().name.to_string();
    p.h.act(Do::CountTab { name: tab, on: false });
    p.until("it says to sign in", |s| s.note.as_ref().is_some_and(|n| n.sign_in));
    p.r.wait("note-door");
    p.r.shot("tabs-sign-in");
    p.r.click("note-door");
    let end = Instant::now() + Duration::from_secs(8);
    while !p.app.asked.lock().unwrap().iter().any(|a| a.0 == "stash-sign-in") { assert!(Instant::now() < end, "the button signs in"); p.r.settle() }
    assert!(!p.r.any("note-door"));
    p.app.says.lock().unwrap().remove("no-tabs");
    p.set("poe2View", "stash".into());
    p.r.click("choose-tabs");
    p.r.click("tabs-all");
    p.r.click("count-tabs");
    p.until("all of them", |s| s.sync.as_ref().is_some_and(|x| x.tabs.iter().all(|t| t.on)));
    p.r.settle();
}
/// The trade allowance at the foot: its card, and in PoE 2 leaving a kind out, taking that back and the pause.
fn meter(p: &mut Play, poe2: bool) {
    p.r.later(Duration::from_millis(400));
    p.r.wait("allowance-search");
    let on = p.r.at("allowance-search").center();
    p.r.hover(on);
    p.r.wait("allowance-card");
    p.r.shot("allowance");
    if !poe2 { assert!(!p.r.any("exclude-") && !p.r.any("pause-")); return p.r.hover(gpui::point(gpui::px(2.), gpui::px(2.))) }
    p.r.click("exclude-gem");
    p.r.settle();
    p.r.wait("note-undo");
    let asked = |p: &Play, op: &str| p.app.asked.lock().unwrap().iter().filter(|a| a.0 == op && a.1 != json!({})).map(|a| a.1.clone()).collect::<Vec<_>>();
    assert_eq!(asked(p, "poe2-sync-exclusions"), [json!({ "category": "gem", "excluded": true })]);
    p.r.shot("allowance-left-out");
    // The card lies over the note as long as the mouse is on it, with an Undo of its own.
    p.r.hover(gpui::point(gpui::px(2.), gpui::px(2.)));
    p.r.later(Duration::from_millis(400));
    p.r.click("note-undo");
    p.r.settle();
    assert_eq!(asked(p, "poe2-sync-exclusions")[1..], [json!({ "category": "gem", "excluded": false })]);
    let on = p.r.at("allowance-search").center();
    p.r.hover(on);
    p.r.wait("allowance-card");
    let pause = if p.r.any("pause-tip") { "pause-tip" } else { "pause-sync" };
    p.r.click(pause);
    p.r.settle();
    assert_eq!(asked(p, "poe2-stash-sync-pause"), [json!({ "minutes": 60 })]);
    p.r.hover(gpui::point(gpui::px(2.), gpui::px(2.)));
}
/// The foot is one line at any width: nothing over another, nothing cut off, and it all comes back with the room.
fn widths(p: &mut Play, two: bool) {
    // What a click does is told until it's known, the keys from then on.
    let b = p.r.place(3);
    let from = gpui::point(b.right() - gpui::px(2.), b.center().y);
    p.r.drag(from, gpui::point(b.left() + gpui::px(1438.), from.y));
    p.r.settle();
    let new = p.r.find("table-clicks").is_some();
    if new { widths_with(p, "table-clicks"); woke_ui::tips::retire("line-item-clicks"); p.r.settle() }
    println!("poe2 {two}, clicks new {new}");
    widths_with(p, "table-keys");
}
fn widths_with(p: &mut Play, tells: &'static str) {
    let shown = |p: &mut Play, name: &str| p.r.find(name);
    let mut seen = vec![];
    // As the screen counts: this one's text is 1.4 times as big. 986 is how wide it opens, 672 as narrow as it gets.
    for wide in [1440., 1120., 986., 800., 730., 672., 1440.] {
        let b = p.r.place(3);
        let from = gpui::point(b.right() - gpui::px(2.), b.center().y);
        p.r.drag(from, gpui::point(b.left() + gpui::px(wide - 2.), from.y));
        p.r.settle();
        let b = p.r.place(3);
        assert!((f32::from(b.size.width) - wide).abs() < 4., "{wide}: {b:?}");
        let names = ["cue-tabs", "cue-unpriced", tells, "allowance-search", "allowance-fetch", "read-age"];
        let mut all: Vec<_> = names.into_iter().filter_map(|n| Some((n, shown(p, n)?))).collect();
        all.sort_by(|a, b| a.1.left().partial_cmp(&b.1.left()).unwrap());
        for x in all.windows(2) { assert!(x[0].1.right() <= x[1].1.left(), "{wide}: {x:?}") }
        assert!(all.last().unwrap().1.right() < b.right() && all[0].1.left() > b.left(), "{wide}: {all:?} in {b:?}");
        assert!(all.iter().all(|a| (a.1.center().y - all[0].1.center().y).abs() < gpui::px(4.)), "{wide}: {all:?}");
        assert!(["allowance-search", "allowance-fetch", "read-age", "cue-tabs"].iter().all(|n| all.iter().any(|a| a.0 == *n)), "{wide}: {all:?}");
        seen.push((wide, all.iter().any(|a| a.0 == tells), f32::from(all.iter().find(|a| a.0 == "allowance-search").unwrap().1.size.width)));
        p.r.shot(&format!("wide-{wide}-{tells}"));
    }
    println!("{tells}: {seen:?}");
    assert!(seen[0] == seen[6] && seen[0].1 && !seen[5].1 && seen[5].2 <= seen[0].2, "{seen:?}");
    let b = p.r.place(3);
    let from = gpui::point(b.right() - gpui::px(2.), b.center().y);
    p.r.drag(from, gpui::point(b.left() + gpui::px(984.), from.y));
    p.r.settle();
}
/// PoE 2's window opened again while its tabs are still being read: the meter stands at the foot then too.
fn read_again(p: &mut Play) {
    p.set("poe2View", "stash".into());
    let last = p.app.sync.lock().unwrap().clone();
    p.r.with(|s, _, cx| s.all.clone().update(cx, |a, cx| a.shut(3, cx)));
    p.r.settle();
    p.all.told("poe2-stash", &last);
    p.until("the items are let go", |s| s.two_waits);
    p.app.slow.store(3000, SeqCst);
    p.r.open(0, None);
    p.r.wait("trade-allowance");
    assert!(p.h.state().unwrap().two_waits, "read before it was drawn");
    assert!(p.r.find("cue-tabs").is_none(), "how many tabs, before they are counted");
    p.over_foot("read again");
    p.r.shot("read-again");
    p.app.slow.store(0, SeqCst);
    p.until("the rows are back", |s| !s.two_waits && s.two.is_some());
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
        more.insert(0, item("Copy Name", on(move |(), _, cx| inner.update(cx, |_, cx| cx.emit(Did(format!("Copied {name}").into(), None))))).into());
        open_menu("item-menu", more, at, popups, cx)
    }
}
/// PoE 2's public tabs: name, type of poe.ninja, chaos each, tab and how many.
const TWO: [(&str, &str, f64, &str, i64); 9] = [("Divine Orb", "Currency", 60., "Money", 14), ("Exalted Orb", "Currency", 0.5, "Money", 210), ("Chaos Orb", "Currency", 1., "Money", 95), ("Orb of Annulment", "Currency", 9., "Money", 12), ("Vaal Orb", "Currency", 0.7, "Money", 40), ("Regal Orb", "Currency", 0.2, "Dump", 80), ("Orb of Chance", "Currency", 3., "Dump", 6), ("Greater Exalted Orb", "Currency", 4., "Dump", 9), ("Artificer's Orb", "Currency", 0.3, "Dump", 33)];
/// Uniques up in dump tabs: name, poe.ninja's base and chaos, their own base, tab, asked exalts, sockets.
const LISTED: [(&str, &str, f64, &str, &str, f64, usize); 5] = [("Lochtonial Caress", "Tempered Mitts", 0.45, "Tempered Mitts", "~b/o 14 exalted", 14., 1), ("Lochtonial Caress", "Tempered Mitts", 0., "Tempered Mitts", "~b/o 14 exalted", 14., 3), ("Bristleboar", "Leather Vest", 0.46, "Runemastered Leather Vest", "~b/o 22 exalted", 22., 0), ("Bristleboar", "Leather Vest", 0., "Leather Vest", "~b/o 3 exalted", 3., 0), ("Blueflame Bracers", "Goldcast Cuffs", 6.5, "Goldcast Cuffs", "~b/o 15 exalted", 15., 0)];
fn two(p: &mut Play) {
    let (now, d) = (now_ms(), data(true));
    p.app.now.store(now - 6 * DAY, SeqCst);
    for k in 0..14i64 {
        let at = if k < 9 { now - (6 * DAY - k * 16 * HOUR) } else { now - (14 - k) * 55 * MIN };
        p.app.now.store(at, SeqCst);
        let lines: Vec<Value> = TWO.iter().map(|x| json!({ "name": x.0, "chaos": if x.0 == "Vaal Orb" { x.2 + k as f64 * 0.02 } else { x.2 }, "graph": [0., 1., 2., 1., 3., 4., if x.0 == "Orb of Annulment" { -18. } else { 6. }] })).collect();
        p.all.prices(Arc::new(PriceBook::read(json!([{ "type": "Currency", "url": "", "lines": lines }, { "type": "UniqueArmour", "url": "", "lines": LISTED.iter().filter(|u| u.2 > 0.).map(|u| json!({ "name": u.0, "variant": u.1, "chaos": u.2, "graph": [0., 0., 1., 1., 0., 0., 0.] })).collect::<Vec<_>>() }]).to_string(), LEAGUE, true, at as f64).unwrap()));
        let mut items: Vec<Value> = TWO.iter().enumerate().map(|(i, x)| json!({ "id": format!("i{i}"), "name": "", "typeLine": x.0, "baseType": x.0, "frameType": 5, "category": "currency", "icon": art(&d, x.0), "stack": x.4 + k * (i as i64 % 3), "tab": x.3, "x": i, "y": 0, "ask": null, "indexed": at - HOUR, "readAt": at })).collect();
        for (i, (name, base, amount, days)) in [("Grim Loop", "Sapphire Ring", 3., 5), ("Storm Knot", "Ruby Ring", 1., 1)].into_iter().enumerate() {
            items.push(json!({ "id": format!("g{i}"), "name": name, "typeLine": base, "baseType": base, "frameType": 2, "category": "accessory.ring", "icon": art(&d, base), "stack": 1, "tab": "~price", "x": i, "y": 0, "ask": { "amount": amount, "currency": "divine" }, "indexed": now - days * DAY, "readAt": at, "tip": mods(name, base) }));
        }
        for (i, (name, base, _, own, tab, ask, sockets)) in LISTED.into_iter().enumerate() {
            items.push(json!({ "id": format!("u{i}"), "name": name, "typeLine": own, "baseType": own, "frameType": 3, "category": "armour", "icon": art(&d, base), "stack": 1, "tab": tab, "x": i, "y": 0, "ask": { "amount": ask, "currency": "exalted" }, "indexed": now - 5 * DAY, "readAt": at, "tip": { "name": name, "typeLine": own, "baseType": own, "frameType": 3, "ilvl": 80, "explicitMods": ["+50 to maximum Life"], "sockets": (0..sockets).map(|g| json!({ "group": g, "type": "rune" })).collect::<Vec<_>>() } }));
        }
        let n = p.app.points.lock().unwrap().len();
        let said = json!({ "league": LEAGUE, "readAt": at, "running": false, "phase": null, "progress": null, "waiting": 0, "unseen": 0, "error": null, "excluded": [], "nextSyncAt": null, "resumeAt": null, "readOnce": [], "items": items });
        *p.app.sync.lock().unwrap() = said.clone();
        p.all.told("poe2-stash", &said);
        let end = Instant::now() + Duration::from_secs(8);
        while p.app.points.lock().unwrap().len() == n { assert!(Instant::now() < end, "sync {k}"); std::thread::sleep(Duration::from_millis(2)) }
        // Two runs that are over, and one that goes.
        if let 9 | 11 = k { p.h.act(Do::Stop); p.until("a run stops", |s| s.stopping.is_none() && s.runs.live.is_none()) }
        if let 7 | 9 | 11 = k { p.h.act(Do::Start { name: ["Breach", "Waystones", "Waystones"][(k as usize - 7) / 2].into(), at: None, kit: None, craft: false }); p.until("a run starts", |s| s.runs.live.is_some()) }
    }
    p.app.now.store(now_ms(), SeqCst);
}
/// The icon and its card.
fn icon(out: &std::path::Path, game: Game, p: &mut Play) {
    let poe2 = game == Game::Poe2;
    p.r.with(|s, _, cx| s.all.clone().update(cx, |a, cx| a.shut(3, cx)));
    let d = p.dock(game, json!({}));
    p.r.settle();
    p.r.shot("icon");
    p.mouse_on(&d, &[Spot::Icon("net-worth")]);
    p.until("the card's numbers", |s| s.open);
    p.r.shot("card");
    let _ = out;
    if poe2 {
        let was = p.app.sync.lock().unwrap().clone();
        let mut said = was.clone();
        said["tabChoice"] = Value::Null;
        *p.app.sync.lock().unwrap() = said.clone();
        p.all.told("poe2-stash", &said);
        p.until("it asks which", |s| s.needs_pick);
        p.r.shot("card-pick");
        *p.app.sync.lock().unwrap() = was.clone();
        p.all.told("poe2-stash", &was);
        p.until("it counts again", |s| !s.needs_pick);
        // Nothing read, one that found nothing, and one under way.
        for (name, now) in [
            ("card-first", json!({ "readAt": null })),
            ("card-nothing", json!({ "nextSyncAt": woke_base::time::now_ms() + 14 * 60_000 })),
            ("card-reading", json!({ "readAt": null, "running": true, "phase": "listing", "progress": { "done": 1, "total": 11 } })),
        ] {
            let mut said = was.clone();
            (said["items"], said["tabChoice"]) = (json!([]), Value::Null);
            for (k, v) in now.as_object().unwrap() { said[k] = v.clone() }
            *p.app.sync.lock().unwrap() = said.clone();
            p.all.told("poe2-stash", &said);
            p.until(name, |s| s.sync.as_ref().is_some_and(|x| x.items.is_empty() && x.tabs.is_empty() && x.status.running == (name == "card-reading")));
            p.r.settle();
            p.r.shot(name);
        }
        return
    }
    p.mouse_on(&d, &[Spot::Card("net-worth")]);
    p.r.click("card-stop");
    p.r.shot("card-stop");
    p.r.click("card-fold");
    p.r.shot("card-worth");
    let line = p.r.at("card-spark");
    p.r.hover(line.center());
    p.r.shot("card-line");
    p.h.act(Do::Stop);
    p.until("it stops", |s| s.run.is_none());
    p.r.settle();
    p.r.click("card-start");
    p.r.shot("card-start");
    p.r.key("x");
    p.r.key("enter");
    p.until("it starts", |s| s.runs.live.as_ref().is_some_and(|r| r.name == "x"));
    p.r.shot("card-started");
}
/// How often those words are on the screen now.
fn words(p: &mut Play, what: &str) -> usize { p.r.settle(); let [_, words] = p.r.places(); words.iter().filter(|w| w.0.contains(what)).count() }
/// Said by one of them, the icon or the window, whichever opens or shuts meanwhile, and taken back once.
fn notes(out: &std::path::Path, game: Game, by: i64) {
    let poe2 = game == Game::Poe2;
    let mut p = Play::new(out, game, if poe2 { "notes-poe2" } else { "notes-poe1" }, json!({}), by);
    let d = p.dock(game, json!({}));
    // As the app does it: a window that went leaves its note at the foot, whose Undo is still the window's.
    let backs: std::rc::Rc<std::cell::RefCell<Vec<woke_ui::parts::On<()>>>> = Default::default();
    p.r.with(|s, w, cx| {
        let win = w.window_handle();
        let (d2, all, b) = (d.clone(), s.all.clone(), backs.clone());
        cx.subscribe(&all, move |_, all, e: &woke_window::Told, cx| if let woke_window::Told::Notes = e {
            for n in all.update(cx, |a, _| a.notes_left()) {
                let own = n.undo.is_some().then_some(Own::Said(1));
                if d2.update(cx, |d, cx| d.say_left(n.text.to_string(), n.stays, n.since, own, cx)) { b.borrow_mut().extend(n.undo) }
            }
        }).detach();
        let b = backs.clone();
        cx.subscribe(&d, move |_, _, e: &PlayEvent, cx| if let PlayEvent::Undo(_) = e {
            for undo in std::mem::take(&mut *b.borrow_mut()) { cx.defer(move |cx| { let _ = win.update(cx, |_, w, cx| undo((), w, cx)); }) }
        }).detach();
    });
    let overlay = |p: &mut Play, on: bool| { let d = d.clone(); p.r.with(|s, _, cx| { s.all.update(cx, |a, cx| a.see(on, cx)); d.update(cx, |d, cx| d.state(true, on, false, cx)) }); p.r.settle() };
    let shut = |p: &mut Play| { p.r.with(|s, _, cx| s.all.clone().update(cx, |a, cx| a.shut(3, cx))); p.r.settle() };
    // The icons go by the real clock.
    let over = |p: &mut Play, what: &str| { let end = Instant::now() + Duration::from_secs(20); while words(p, what) > 0 { assert!(Instant::now() < end, "\"{what}\" stayed"); std::thread::sleep(Duration::from_millis(500)); p.r.later(Duration::from_millis(500)) } };
    let left_out = |p: &Play| p.h.state().map_or(0, |s| s.out.sale.len());
    let out_with = |p: &mut Play| { p.h.act(Do::LeaveOut { listed: false, id: "s0".into(), name: "Divine Orb".into(), out: true }); p.until("it's out", |s| s.out.sale.len() == 1) };
    if !poe2 {
        let at = now_ms() - 10 * MIN;
        p.app.now.store(at, SeqCst);
        p.all.prices(book(false, at));
        *p.app.stash.lock().unwrap() = stash(at, 3, 9);
        let status = |at: i64| json!({ "running": false, "progress": null, "league": LEAGUE, "account": "me#1", "lastReadAt": at, "waiting": 0, "error": null });
        p.all.told("stash-reader", &status(at));
        p.until("the read", |s| !s.ledger.points.is_empty());
        // Which note the run ends with: the last read of the stash that fails, or your listings.
        for (what, stash_fails) in [("Stopped on the last stash read: Choose which tabs to read first.", true), ("Stopped without your Faustus listings", false)] {
            overlay(&mut p, false);
            if !stash_fails { *p.app.client.lock().unwrap() = None }
            p.h.act(Do::Start { name: "Strand".into(), at: None, kit: Some(vec![]), craft: false });
            p.until("it starts", |s| s.run.is_some());
            assert_eq!(words(&mut p, "Started without your Faustus listings"), !stash_fails as usize, "Start, by the icon");
            over(&mut p, "Started without");
            let now = p.app.now.fetch_add(MIN, SeqCst) + MIN;
            *p.app.read.lock().unwrap() = Some(Ok(if stash_fails { let mut s = status(at); s["error"] = json!({ "code": "no-tabs", "message": "Choose which tabs to read first." }); s } else { status(now) }.to_string()));
            if !stash_fails { *p.app.stash.lock().unwrap() = stash(now, 3, 9) }
            let n = p.app.opened.lock().unwrap().len();
            p.h.act(Do::Stop);
            p.until("it stops", |s| s.run.is_none() && s.summary.is_some());
            assert_eq!(p.app.opened.lock().unwrap().len(), n + 1, "its summary opens");
            // The overlay comes up with the window on the summary.
            overlay(&mut p, true);
            p.r.open(0, Some(json!({ "tab": "runs" })));
            p.until("the window is there", |s| s.open);
            assert_eq!(words(&mut p, what), 1, "{what}: with the window on its summary");
            p.r.shot(if stash_fails { "stop-window" } else { "stop-listings-window" });
            overlay(&mut p, false);
            assert_eq!(words(&mut p, what), 1, "{what}: with the overlay shut");
            p.r.shot(if stash_fails { "stop-game" } else { "stop-listings-game" });
            over(&mut p, what);
            overlay(&mut p, true);
            shut(&mut p);
        }
    }
    p.until("the sales", |s| s.sales.known && !s.sales.list.is_empty());
    // Told by the icon with no window; one that opens then, new or kept, doesn't say it too.
    for (k, whose) in ["the icon's button", "Ctrl + Z"].into_iter().enumerate() {
        overlay(&mut p, true);
        out_with(&mut p);
        assert_eq!(words(&mut p, "Left out Divine Orb"), 1, "told with no window");
        p.r.open(0, None);
        assert_eq!(words(&mut p, "Left out Divine Orb"), 1, "a window opened");
        if k == 0 { let u = p.r.at("button undo").center(); p.r.left(u) } else { p.r.with(|_, _, cx| assert!(d.update(cx, |d, cx| d.undo_note(cx)))) }
        p.until(whose, |s| s.out.sale.is_empty());
        assert_eq!(words(&mut p, "Left out Divine Orb"), 0, "taken back by {whose}");
        // Told in the window: its own, and by its Undo once.
        out_with(&mut p);
        assert_eq!(words(&mut p, "Left out Divine Orb"), 1, "told in the window");
        // Its end: the dock's icon stands over the rest of it here.
        let u = p.r.at("note-undo"); p.r.left(gpui::point(u.right() - gpui::px(4.), u.center().y));
        p.until("back by the window's Undo", |s| s.out.sale.is_empty());
        out_with(&mut p);
        // It goes on at the foot of the screen, and its Undo with it.
        overlay(&mut p, false);
        assert_eq!(words(&mut p, "Left out Divine Orb"), 1, "at the foot");
        p.r.with(|_, _, cx| assert!(d.update(cx, |d, cx| d.undo_note(cx))));
        p.until("back by the foot's Undo", |s| s.out.sale.is_empty());
        assert_eq!((words(&mut p, "Left out Divine Orb"), left_out(&p)), (0, 0), "taken back at the foot");
        p.r.with(|_, _, cx| assert!(!d.update(cx, |d, cx| d.undo_note(cx)), "taken back once"));
        overlay(&mut p, true);
        // Told while the window was shown, which went before it heard of it.
        p.r.settle();
        p.h.act(Do::LeaveOut { listed: false, id: "s0".into(), name: "Divine Orb".into(), out: true });
        let _ = until("told", &p.h, |s| s.note.is_some());
        shut(&mut p);
        assert_eq!(words(&mut p, "Left out Divine Orb"), 1, "told as the window went");
        p.r.with(|_, _, cx| assert!(d.update(cx, |d, cx| d.undo_note(cx))));
        p.until("back after the window went", |s| s.out.sale.is_empty());
    }
    std::mem::forget(p);
}
/// So many quad tabs, full: a fifth uniques, a third things that stack, the rest rares. Prices for all but the rares.
fn many(tabs: usize, at: i64) -> (Value, String) {
    let d = data(false);
    let named = |ns: &str| { let mut seen = std::collections::HashSet::new(); d.items(&format!("\"namespace\":\"{ns}\""), &[]).filter(|i| seen.insert(i.ref_name.clone())).collect::<Vec<_>>() };
    let (things, uniques) = (named("ITEM"), named("UNIQUE"));
    let mut n = 77u64;
    let mut one_of = |most: usize| { n = n.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (n >> 33) as usize % most };
    let lines = |of: &[woke_core::data::BaseType], kind: &str| json!({ "type": kind, "url": "", "lines": of.iter().enumerate().map(|(i, b)| json!({ "name": b.ref_name, "chaos": if b.ref_name == "Divine Orb" { 200. } else { 0.3 + (i * 37 % 900) as f64 / 7. }, "graph": [0, 1, 2, 3, 2, 4, 5] })).collect::<Vec<_>>() });
    let text = json!([lines(&things, "Currency"), lines(&uniques, "UniqueArmour"), { "type": "Fragment", "url": "", "lines": [] }]).to_string();
    let all: Vec<Value> = (0..tabs).map(|t| json!({ "id": format!("q{t}"), "name": format!("Dump {t}"), "type": "QuadStash", "colour": null, "readAt": at, "items": (0..576).map(|i| match one_of(15) {
        0..3 => { let u = &uniques[one_of(uniques.len())]; let base = u.unique.as_ref().map_or("Leather Belt", |u| &u.base); json!({ "name": u.ref_name, "typeLine": base, "baseType": base, "frame": 3, "stack": 1, "icon": u.icon, "ilvl": 84 }) }
        3..8 => { let b = &things[one_of(things.len())]; json!({ "name": "", "typeLine": b.ref_name, "baseType": b.ref_name, "frame": 5, "stack": 1 + one_of(40), "icon": b.icon }) }
        _ => { let base = ["Vaal Regalia", "Sapphire Ring", "Leather Belt", "Stygian Vise"][one_of(4)]; json!({ "name": format!("Doom {}", one_of(9000) + i), "typeLine": base, "baseType": base, "frame": 2, "stack": 1, "icon": "", "ilvl": 86 }) }
    }).collect::<Vec<_>>() })).collect();
    (json!({ "league": LEAGUE, "account": "me#1", "skipped": 0, "tabs": all }), text)
}
fn big(out: &std::path::Path, by: i64) {
    woke_ui::parts::item::set(Some(std::rc::Rc::new(Items(woke_panel::Names { data: Arc::new(data(false)), league: LEAGUE.into() }))));
    let tabs = std::env::var("TABS").ok().and_then(|t| t.parse().ok()).unwrap_or(40);
    let mut p = Play::new(out, Game::Poe1, "big", json!({ "detailsOpen": true, "hideDivOn": false }), by);
    let now = now_ms();
    p.enter(now - 60 * MIN, "MapWorldsStrand");
    // The stash today's app was timed with, or one made here.
    let (stash, text) = match std::env::var("BENCH") {
        Ok(dir) => {
            let read = |f: &str| std::fs::read_to_string(std::path::Path::new(&dir).join(f)).unwrap();
            let mut s: Value = serde_json::from_str(&read("stash-cache.json")).unwrap();
            s["league"] = LEAGUE.into();
            for t in s["tabs"].as_array_mut().unwrap() { t["readAt"] = now.into() }
            (s, read("prices.json"))
        }
        Err(_) => many(tabs, now),
    };
    let items: usize = stash["tabs"].as_array().unwrap().iter().map(|t| t["items"].as_array().unwrap().len()).sum();
    std::fs::write(out.join("big.json"), json!({ "stash": stash, "text": text }).to_string()).unwrap();
    p.all.prices(Arc::new(PriceBook::read(text, LEAGUE, false, now as f64).unwrap()));
    p.r.open(0, None);
    *p.app.stash.lock().unwrap() = stash;
    p.app.now.store(now, SeqCst);
    let ms = |d: Duration| d.as_secs_f64() * 1000.;
    let began = Instant::now();
    p.all.told("stash-reader", &json!({ "running": false, "progress": null, "league": LEAGUE, "account": "me#1", "lastReadAt": now, "waiting": 0, "error": null }));
    // The window is drawn all the while.
    let (mut worst, mut drawn) = (Duration::ZERO, 0);
    while p.app.doc("net-worth/Mirage-glance").is_null() { worst = worst.max(p.r.draw_time()); drawn += 1; assert!(began.elapsed().as_secs() < 120) }
    println!("{items} items: read, summed and saved in {:.0} ms; meanwhile {drawn} drawings, the slowest {:.1} ms", ms(began.elapsed()), ms(worst));
    p.until("the rows", |s| s.worth.is_some());
    println!("{} rows", p.h.state().unwrap().worth.as_ref().unwrap().lines.len());
    p.r.with(|s, _, cx| s.all.clone().update(cx, |a, cx| a.shut(3, cx)));
    let at = Instant::now();
    p.r.with(|s, w, cx| { let e = s.entries[0].clone(); s.all.update(cx, |a, cx| a.open(&e, None, w, cx)) });
    let first = p.r.draw_time();
    println!("opened and drawn in {:.1} ms (the drawing {:.1} ms)", ms(at.elapsed()), ms(first));
    for _ in 0..3 {
        p.r.with(|s, _, cx| s.all.clone().update(cx, |a, cx| a.shut(3, cx)));
        p.r.settle();
        let at = Instant::now();
        p.r.with(|s, w, cx| { let e = s.entries[0].clone(); s.all.update(cx, |a, cx| a.open(&e, None, w, cx)) });
        p.r.draw_time();
        let took = ms(at.elapsed());
        let (held, _) = steady(&mut p, Duration::from_millis(1700), |_| false);
        println!("opened again and drawn in {took:.1} ms; after that held up {:.1} ms at most", ms(held));
    }
    p.set("detailsOpen", false.into());
    p.r.shot("big");
    for by in ["sort-chaos", "sort-name"] {
        let took: Vec<String> = (0..4).map(|_| { let head = p.r.at(by).center(); let at = Instant::now(); p.r.left(head); p.r.draw_time(); format!("{:.1}", ms(at.elapsed())) }).collect();
        println!("{by}, clicked and drawn, all rows: {} ms", took.join(", "));
    }
    p.r.click("sort-chaos");
    let row = p.r.place(3).center();
    let mut all: Vec<Duration> = (0..400).map(|_| { p.r.wheel(row, -9.); p.r.draw_time() }).collect();
    p.r.shot("big-down");
    all.sort();
    println!("400 steps of the wheel: drawn in {:.1} ms, 19 of 20 under {:.1}, the slowest {:.1}", ms(all[200]), ms(all[380]), ms(all[399]));
    // Another price for one: the sums again, while it's drawn.
    let key = p.h.state().unwrap().worth.as_ref().unwrap().lines[0].key.to_string();
    let was = p.h.state().unwrap().worth.as_ref().unwrap().chaos;
    let at = Instant::now();
    p.h.act(Do::Price { key, chaos: Some(12345.) });
    let mut worst = Duration::ZERO;
    while p.h.state().unwrap().worth.as_ref().is_none_or(|w| w.chaos == was) { worst = worst.max(p.r.draw_time()); assert!(at.elapsed().as_secs() < 60) }
    println!("your own price: all summed again in {:.0} ms; the slowest drawing {:.1} ms", ms(at.elapsed()), ms(worst));
    idle(&mut p);
}
/// PoE 2's stash of /home/guy/work/networth-bench-poe2 (BENCH), as today's app was timed with it.
fn big2(out: &std::path::Path, by: i64) {
    let dir = PathBuf::from(std::env::var("BENCH").expect("BENCH: the folder with sync-items.json"));
    let read = |f: &str| -> Value { serde_json::from_slice(&std::fs::read(dir.join(f)).unwrap()).unwrap() };
    woke_ui::parts::item::set(Some(std::rc::Rc::new(Items(woke_panel::Names { data: Arc::new(data(true)), league: LEAGUE.into() }))));
    let mut p = Play::new(out, Game::Poe2, "big-poe2", json!({ "poe2": { "detailsOpen": true } }), by);
    let now = now_ms();
    let read_at = now - 5 * MIN;
    // Prices, through the code that reads poe.ninja's replies.
    {
        use woke_net::prices::poe2;
        let ninja = read("ninja.json");
        let answers: Vec<_> = poe2::sources(LEAGUE, &[]).into_iter().map(|s| { let of = s.path.rsplit('=').next().unwrap(); let r = ninja[if s.exchange { "exchange" } else { "unique" }][of].clone(); (s, Some(r).filter(|r| !r.is_null())) }).collect();
        let mut days = poe2::PriceDays { days: (0..7).map(|i| poe2::utc_day((now - (6 - i) * DAY) as f64)).collect(), prices: serde_json::from_value(read("days.json")).unwrap() };
        let text = poe2::overviews(LEAGUE, &answers, &mut Default::default(), &mut days, None, now as f64).unwrap();
        p.all.prices(Arc::new(PriceBook::read(text, LEAGUE, true, now as f64).unwrap()));
    }
    let mut items = read("sync-items.json");
    for i in items.as_array_mut().unwrap() { let ago = i["indexedAgo"].as_i64().unwrap(); i["indexed"] = (read_at - ago).into(); i["readAt"] = read_at.into(); i.as_object_mut().unwrap().remove("indexedAgo"); }
    let n = items.as_array().unwrap().len();
    let h = read("history.json");
    let shift = read_at - h["readAt"].as_i64().unwrap();
    *p.app.points.lock().unwrap() = h["points"].as_array().unwrap().iter().map(|x| { let mut x = x.clone(); x["at"] = (x["at"].as_i64().unwrap() + shift).into(); x }).collect();
    *p.app.sync.lock().unwrap() = json!({ "version": 1, "league": LEAGUE, "account": "me#1", "listedAt": read_at, "listed": n, "readAt": read_at, "running": false, "phase": null, "progress": null, "waiting": 0, "unseen": 0, "error": null, "excluded": [], "nextSyncAt": null, "resumeAt": null, "readOnce": [], "requests": {}, "items": items });
    *p.app.sales.lock().unwrap() = json!([]);
    p.app.now.store(now, SeqCst);
    std::thread::sleep(Duration::from_millis(300));
    p.r.settle();
    let ms = |d: Duration| (d.as_secs_f64() * 10000.).round() / 10.;
    let mut said = serde_json::Map::new();
    // The first time: the saved sync read, priced and drawn, with the prices already in.
    let at = Instant::now();
    p.r.open_now(0, None);
    let (mut worst, mut frame) = (Duration::ZERO, None);
    loop {
        let (there, took) = p.r.once("cue-unpriced");
        frame.get_or_insert_with(|| at.elapsed());
        worst = worst.max(took);
        if there { break }
        p.r.with(|_, _, _| ());
        std::thread::sleep(Duration::from_millis(1));
        assert!(at.elapsed().as_secs() < 120);
    }
    said.insert("first".into(), json!({ "ms": ms(at.elapsed()), "windowMs": ms(frame.unwrap()), "slowestDrawing": ms(worst) }));
    p.r.settle();
    p.until("a point for the sync", |s| s.two.is_some() && !s.points.is_empty());
    let s = p.h.state().unwrap();
    let t = s.two.as_ref().unwrap();
    said.insert("holds".into(), json!({ "items": n, "lines": t.lines.len(), "unpriced": t.unpriced, "chaos": t.chaos, "divine": s.divine, "points": s.points.len() }));
    drop(s);
    let mut later = vec![];
    let mut steps = vec![];
    // How long it stays open before the next: its own read of the saved sync takes a while.
    let wait = std::env::var("STAY").ok().and_then(|s| s.parse().ok()).unwrap_or(1700);
    for _ in 0..4 {
        let at = Instant::now();
        p.r.with(|s, _, cx| s.all.clone().update(cx, |a, cx| a.shut(3, cx)));
        let shut = at.elapsed();
        p.r.settle();
        let at = Instant::now();
        p.r.open_now(0, None);
        let opened = at.elapsed();
        p.r.draw_time();
        let drawn = at.elapsed();
        later.push(ms(drawn));
        // It reads the saved sync again behind that: how long the window is held up when the answer comes.
        let (held, _) = steady(&mut p, Duration::from_millis(wait).saturating_sub(at.elapsed()), |_| false);
        steps.push(json!({ "shut": ms(shut), "open": ms(opened), "draw": ms(opened.max(drawn) - opened), "heldAfter": ms(held) }));
        p.r.settle();
    }
    said.insert("steps".into(), json!(steps));
    said.insert("later".into(), json!(later));
    p.r.shot("open");
    let sorts = |p: &mut Play| -> Value { ["chaos", "name", "count", "unit", "change", "tab"].iter().map(|by| {
        let took: Vec<f64> = (0..4).map(|_| { let head = p.r.at(&format!("sort-{by}")).center(); let at = Instant::now(); p.r.left(head); p.r.draw_time(); ms(at.elapsed()) }).collect();
        (by.to_string(), json!(took))
    }).collect::<serde_json::Map<_, _>>().into() };
    let wheel = |p: &mut Play| -> Value {
        let row = p.r.place(3);
        let row = gpui::point(row.center().x, row.bottom() - gpui::px(220.));
        let mut all: Vec<f64> = (0..400).map(|_| { p.r.wheel(row, -9.); ms(p.r.draw_time()) }).collect();
        all.sort_by(f64::total_cmp);
        json!({ "median": all[200], "p95": all[380], "slowest": all[399] })
    };
    let types = |p: &mut Play| -> Value {
        let mut all = vec![];
        p.r.key("/");
        for word in [["s", "t", "o", "r"], ["g", "r", "e", "a"], ["s", "t", "o", "r"], ["g", "r", "e", "a"]] {
            for k in word { let at = Instant::now(); p.r.key(k); p.r.draw_time(); all.push(ms(at.elapsed())); }
            if all.len() == 4 { p.r.shot("typed") }
            p.r.key("ctrl-a");
            let at = Instant::now(); p.r.key("backspace"); p.r.draw_time(); all.push(ms(at.elapsed()));
        }
        p.r.settle();
        json!(all)
    };
    let sort = sorts(&mut p);
    while p.r.find("sort-chaos").is_none() { p.r.settle() }
    p.r.click("sort-chaos");
    let (typed, scrolled) = (types(&mut p), wheel(&mut p));
    p.r.shot("down");
    said.insert("priced".into(), json!({ "sort": sort, "typed": typed, "scroll": scrolled }));
    // With what has no price too: every row there is.
    let cue = p.r.at("cue-unpriced").center();
    let at = Instant::now();
    p.r.left(cue);
    p.r.draw_time();
    said.insert("noPrice".into(), json!(ms(at.elapsed())));
    let (sort, typed, scrolled) = (sorts(&mut p), types(&mut p), wheel(&mut p));
    p.r.shot("every");
    p.r.click("cue-unpriced");
    // A sync that ends while it's open: some items went, some came, the rest is as it was.
    let mut ends = vec![];
    for k in 1..=4i64 {
        let mut v = p.app.sync.lock().unwrap().clone();
        let at = read_at + k * MIN;
        v["readAt"] = at.into();
        let items = v["items"].as_array_mut().unwrap();
        items.drain(..40);
        for i in 0..40 { let mut x = items[i * 7].clone(); x["id"] = format!("new {k} {i}").into(); items.push(x) }
        *p.app.sync.lock().unwrap() = v.clone();
        p.app.now.store(now + k * MIN, SeqCst);
        p.all.told("poe2-stash", &v);
        drop(v);
        let (held, took) = steady(&mut p, Duration::from_secs(20), |p| p.h.state().is_some_and(|s| s.points.last().is_some_and(|x| x.at == at) && s.two.is_some() && s.sync.as_ref().is_some_and(|y| y.status.read_at == Some(at))));
        let (after, _) = steady(&mut p, Duration::from_millis(500), |_| false);
        ends.push(json!({ "shown": ms(took), "held": ms(held.max(after)) }));
    }
    said.insert("syncEnds".into(), json!(ends));
    if std::env::var("MEM").is_ok() {
        // The made-up background's own copy is counted too.
        let open = held_mb();
        p.r.with(|s, _, cx| s.all.clone().update(cx, |a, cx| a.shut(3, cx)));
        p.r.settle();
        let shut = held_mb();
        p.app.now.fetch_add(2 * MIN, SeqCst);
        std::thread::sleep(Duration::from_secs(63));
        // The window itself goes too, by its own clock.
        p.r.later(Duration::from_secs(61));
        let s = p.h.state().unwrap();
        let gone = s.two.is_none() && s.points.is_empty() && s.sync.as_ref().is_none_or(|x| x.items.is_empty());
        drop(s);
        said.insert("memory".into(), json!({ "open": open.round(), "shut": shut.round(), "aMinuteLater": held_mb().round(), "allLetGo": gone }));
    }
    said.insert("every".into(), json!({ "sort": sort, "typed": typed, "scroll": scrolled }));
    println!("RESULT {}", Value::Object(said));
}
/// The longest the window's thread is at one thing, until `done` or so long; and when that was.
fn steady(p: &mut Play, most: Duration, done: impl Fn(&Play) -> bool) -> (Duration, Duration) {
    let (at, mut worst) = (Instant::now(), Duration::ZERO);
    while at.elapsed() < most && !done(p) {
        let t = Instant::now();
        // What it was told meanwhile, and one drawing.
        p.r.with(|_, _, _| ());
        worst = worst.max(t.elapsed()).max(p.r.once("").1);
        std::thread::sleep(Duration::from_millis(1));
    }
    (worst, at.elapsed())
}
/// What the app gave back is asked of the system's allocator first, so that only what is held counts.
fn held_mb() -> f64 { unsafe extern "C" { fn malloc_trim(pad: usize) -> i32; } unsafe { malloc_trim(0) }; cost().1 }
/// Processor time of this whole program, in ms, and its memory in MB.
fn cost() -> (f64, f64) {
    let stat = std::fs::read_to_string("/proc/self/schedstat").unwrap();
    let all: f64 = std::fs::read_dir("/proc/self/task").unwrap().flatten().filter_map(|t| std::fs::read_to_string(t.path().join("schedstat")).ok()).filter_map(|s| s.split(' ').next()?.parse::<f64>().ok()).sum::<f64>().max(stat.split(' ').next().unwrap().parse().unwrap());
    let kept = std::fs::read_to_string("/proc/self/smaps_rollup").unwrap();
    // What the system put on the disk meanwhile is still held.
    (all / 1e6, ["Pss_Anon:", "SwapPss:"].iter().filter_map(|w| kept.lines().find_map(|l| l.strip_prefix(w))).map(|n| n.trim().trim_end_matches(" kB").parse::<f64>().unwrap()).sum::<f64>() / 1024.)
}
/// Closed, and nothing happens: what it still takes, before and after the bigger files are let go of.
fn idle(p: &mut Play) {
    let (worth, list) = { let s = p.h.state().unwrap(); (Arc::downgrade(s.worth.as_ref().unwrap()), Arc::downgrade(&s.sales.list)) };
    p.r.with(|s, _, cx| s.all.clone().update(cx, |a, cx| a.shut(3, cx)));
    p.r.settle();
    held_mb();
    let open = cost();
    let at = now_ms();
    p.app.now.store(at + 2 * MIN, SeqCst);
    std::thread::sleep(Duration::from_secs(63));
    // The window goes by its own clock.
    p.r.later(Duration::from_secs(61));
    std::thread::sleep(Duration::from_secs(1));
    held_mb();
    let gone = worth.upgrade().is_none() && p.h.state().is_some_and(|s| s.worth.is_none());
    let (a, begun) = (cost(), Instant::now());
    std::thread::sleep(Duration::from_secs(60));
    let b = cost();
    println!("closed for {:.0} s with nothing going on: {:.2} ms of processor time; memory {:.0} MB just closed, {:.0} MB after a minute; all let go: {gone}, sales: {}", begun.elapsed().as_secs_f64(), b.0 - a.0, open.1, b.1, list.upgrade().is_none());
}
pub fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("net_worth_window <out folder>"));
    let by = evening();
    let icons = public().join("../../testing/fixtures/icons");
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    woke_panel::item_tip::set_data_root(public());
    let only = std::env::args().nth(2).unwrap_or_default();
    if only == "big2" { big2(&out, by); std::process::exit(0) }
    if only == "notes" { for game in [Game::Poe1, Game::Poe2] { notes(&out, game, by) } std::process::exit(0) }
    if only == "big" { big(&out, by); std::process::exit(0) }
    let names = |poe2: bool| woke_ui::parts::item::set(Some(std::rc::Rc::new(Items(woke_panel::Names { data: Arc::new(data(poe2)), league: LEAGUE.into() }))));
    if only != "poe2" {
        names(false);
        // Before anything was read.
        let mut p = Play::new(&out, Game::Poe1, "new-poe1", json!({ "listedAuto": false, "view": "listed" }), by);
        p.all.told("stash-reader", &json!({ "running": false, "progress": null, "league": LEAGUE, "account": "me#1", "lastReadAt": null, "waiting": 0, "error": null }));
        p.r.open(0, None);
        p.r.wait("read-now");
        p.foot("cue-listed");
        p.r.shot("listed-unread");
        std::mem::forget(p);
        let mut p = Play::new(&out, Game::Poe1, "poe1", json!({ "detailsOpen": true }), by);
        p.play();
        p.r.open(0, None);
        p.until("the rows", |s| s.worth.is_some());
        p.r.wait("title");
        std::thread::sleep(Duration::from_millis(60));
        p.h.act(Do::ReadListed);
        p.until("the listings", |s| s.rows.len() == 4);
        p.set("view", "holdings".into());
        p.r.shot("holdings");
        meter(&mut p, false);
        widths(&mut p, false);
        p.chart();
        // The 7d column goes with its chip, and so does the order by it.
        p.r.click("worth-selling");
        p.r.click("sort-week");
        p.r.shot("falling");
        p.r.click("worth-selling");
        p.r.shot("not-falling");
        p.set("detailsOpen", false.into());
        p.r.shot("folded");
        for tab in ["sales", "listed", "runs"] { p.set("view", tab.into()); p.r.shot(tab); if tab != "runs" { p.foot(&format!("cue-{tab}")) } }
        let last = p.r.all("past-open")[0].center();
        p.r.left(last);
        p.r.settle();
        p.r.shot("details");
        let shows = p.r.at("run-shows");
        p.r.left(gpui::point(shows.left() + gpui::px(20.), shows.center().y));
        p.r.shot("summary");
        icon(&out, Game::Poe1, &mut p);
        std::mem::forget(p);
        notes(&out, Game::Poe1, by);
    }
    if only != "poe1" {
        names(true);
        // Before anything was read, and while it is: the bars and the foot are at the window's bottom.
        let mut p = Play::new(&out, Game::Poe2, "new-poe2", json!({}), by);
        let mut said = json!({ "league": LEAGUE, "readAt": null, "running": false, "phase": null, "progress": null, "waiting": 0, "unseen": 0, "error": null, "excluded": [], "nextSyncAt": null, "resumeAt": null, "readOnce": [], "items": [] });
        let at = |min: i64| json!(woke_base::time::now_ms() + min * 60_000);
        for (name, running, now) in [
            ("empty", false, json!({})),
            ("nothing", false, json!({ "readAt": at(-1), "nextSyncAt": at(14), "excluded": ["nonunique", "gem"] })),
            ("limited", false, json!({ "readAt": null, "nextSyncAt": at(9), "excluded": [], "error": { "kind": "rate-limited", "message": "The trade site asked to slow down.", "retryAt": at(9) } })),
            ("failed", false, json!({ "nextSyncAt": null, "error": { "kind": "failed", "message": "The trade site didn't answer.", "retryAt": null } })),
            ("listing", true, json!({ "error": null, "running": true, "phase": "listing", "progress": { "done": 1, "total": 11 } })),
        ] {
            for (k, v) in now.as_object().unwrap() { said[k] = v.clone() }
            *p.app.sync.lock().unwrap() = said.clone();
            p.all.told("poe2-stash", &said);
            let status: woke_net_worth::poe2::Status = serde_json::from_value(said.clone()).unwrap();
            p.until(name, |s| s.sync_on == Some(true) && s.sync.as_ref().is_some_and(|x| x.status.running == running && x.status.error == status.error && x.status.read_at == status.read_at));
            if name == "empty" { p.r.open(0, None) }
            p.r.settle();
            for (tab, page) in [("listed", "-listed"), ("stash", "")] {
                p.set("poe2View", tab.into());
                // The bars of the site's limit only where that is what it waits for.
                if name == "limited" { p.over_foot(name) } else { assert!(p.r.all("trade-allowance").is_empty(), "{name}: the meter") }
                let (foot, whole) = (p.r.at("read-age"), p.r.at("woke-net-worth"));
                assert!(whole.bottom() - foot.bottom() < gpui::px(40.), "{name}{page}: the foot {foot:?} of {whole:?}");
                p.r.shot(&format!("{name}{page}"));
            }
        }
        // Signed out: what signing in gives and risks, and no bars.
        p.all.told("stash-reader", &json!({ "running": false, "progress": null, "league": LEAGUE, "account": null, "lastReadAt": null, "waiting": 0, "error": null }));
        said["running"] = false.into();
        p.all.told("poe2-stash", &said);
        p.until("signed out", |s| s.signed_in == Some(false) && s.sync.as_ref().is_some_and(|x| !x.status.running));
        p.r.settle();
        p.r.at("sign-in");
        p.r.shot("signed-out");
        std::mem::forget(p);
        let mut p = Play::new(&out, Game::Poe2, "poe2", json!({ "poe2": { "detailsOpen": true } }), by);
        p.r.open(0, None);
        p.r.shot("no-sync");
        // Once it's known to be off, the window offers it: right over the foot.
        p.all.told("poe2-stash", &json!({ "off": true }));
        p.until("the sync is off", |s| s.sync_on == Some(false));
        p.r.settle();
        let (hint, under) = (p.r.at("sync-hint"), p.r.at("read-age"));
        assert!(p.r.all("trade-allowance").is_empty() && under.top() >= hint.bottom() && under.top() - hint.bottom() < gpui::px(24.), "the hint {hint:?}, the foot {under:?}");
        p.r.shot("sync-off");
        // Without the sync there are only sales, whichever page was open last.
        for tab in ["sales", "listed"] { p.set("poe2View", tab.into()); p.foot("cue-sales") }
        p.set("poe2View", "stash".into());
        two(&mut p);
        p.until("the rows", |s| s.two.is_some() && s.sync_on == Some(true));
        p.r.settle();
        for (tab, cue) in [("stash", "cue-tabs"), ("sales", "cue-sales"), ("listed", "cue-listed")] { p.set("poe2View", tab.into()); p.foot(cue); p.over_foot(tab); p.r.shot(tab) }
        p.set("poe2View", "runs".into());
        p.r.shot("runs");
        let last = p.r.all("past-open")[0].center();
        p.r.left(last);
        p.r.settle();
        p.r.shot("details");
        p.set("poe2View", "listed".into());
        for by in ["sort-asking", "sort-suggest", "sort-item"] { p.r.click(by); p.told(); p.until(by, |s| s.set["listedSort"]["key"] == by[5..]); p.r.shot(by) }
        tabs(&mut p);
        meter(&mut p, true);
        widths(&mut p, true);
        read_again(&mut p);
        icon(&out, Game::Poe2, &mut p);
        notes(&out, Game::Poe2, by);
        std::mem::forget(p);
    }
    std::process::exit(0)
}
}
