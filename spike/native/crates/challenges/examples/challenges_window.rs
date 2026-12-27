//! The Challenges window and its icon off screen, with a made-up guide and
//! profile: `challenges_window <out folder>`. On Linux. It's worked as a player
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
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};
use woke_challenges::KIND;
use woke_challenges::feature::Challenges;
use woke_challenges::pages::{READ_GUIDE, READ_PROFILE};
use woke_challenges::ui::{ChallengesIcon, ChallengesWindow, led};
use woke_dock::play::{Play as Dock, Spot};
use woke_feature::*;
use woke_pages::sites::{Ask, Heard};
use woke_settings::{Game, Settings};
use woke_window::site;

#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>>, all: OnceLock<Weak<Features>>, links: Mutex<Vec<String>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) {
        { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
        let all = self.all.get().unwrap().clone();
        std::thread::spawn(move || if let Some(a) = all.upgrade() { a.settings(&|_| true) });
    }
    fn ask(&self, _: Option<Game>, op: &str, _: &Value) -> Asked { Err(format!("{op}: not here")) }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, _: &str, _: Value) {}
    fn link(&self, u: &str) { self.links.lock().unwrap().push(u.into()) }
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { println!("log: {line}") }
}
/// The browser: the guide's page with its ticks, and the profile's.
#[derive(Default)]
struct Browser { asks: Vec<(u64, Ask)>, urls: Vec<(u64, String)>, ticked: Vec<i64>, ran: Vec<String>, shows: Value }
const NAMES: [&str; 40] = ["Beginner's Basics", "Deep Dive", "Peddler's Produce I", "Vanquished Villains", "Taxing Tasks", "Essence Extraction", "Breach Breakers", "Heist Highlights", "Delirious Deeds", "Ritual Rewards", "Ultimatum Upsets", "Expedition Exploits", "Blight Battles", "Legion Losses", "Harvest Hoards", "Scarab Spending of a Very Long Kind Indeed", "Map Mastery", "Unique Undertakings", "Fossil Finds", "Beast Bounty", "Tormented Trials", "Incursion Icons", "Syndicate Secrets", "Abyssal Answers", "Metamorph Memories", "Sanctum Steps", "Crucible Craft", "Kalguuran Kin", "Azurite Aims", "Pinnacle Power", "Conqueror Clears", "Elder Ends", "Shaper Shards", "Maven Moments", "Exarch Entries", "Eater Errands", "Cortex Chores", "Endless Efforts", "Grinding Gains", "Final Feats"];
impl Browser {
    fn guide(&self) -> Value { (1..).zip(NAMES).map(|(n, name)| json!({ "n": n, "name": name, "anchor": format!("a{n}"), "done": self.ticked.contains(&n) })).collect() }
    fn profile() -> Value { json!({ "notFound": false, "rows": (1..).zip(NAMES).map(|(n, name)| json!({ "name": name.replace('\'', ""), "have": if n < 14 { 4 } else if n < 18 { n - 14 } else { 0 }, "need": 4, "done": n < 14 })).collect::<Vec<_>>() }) }
    fn answer(&mut self, code: &str) -> Value {
        if code == READ_GUIDE { return self.guide() }
        if code == READ_PROFILE { return self.shows.clone() }
        self.ran.push(code.into());
        for part in code.split(";\n") {
            let Some(n) = part.split_once("data-challenge=\"").and_then(|p| p.1.split('"').next()).and_then(|n| n.parse::<i64>().ok()) else { continue };
            let on = self.ticked.contains(&n);
            if on && part.starts_with("document") { self.ticked.retain(|t| *t != n) } else if !on { self.ticked.push(n) }
        }
        Value::Null
    }
}
struct Play { r: Run, app: Arc<Fake>, all: Arc<Features>, web: Arc<Mutex<Browser>>, h: Handle<Challenges> }
impl Play {
    fn new(out: PathBuf, tag: &str, account: &str) -> Play {
        let app = Arc::<Fake>::default();
        let mut entry = <ChallengesWindow as woke_window::Body>::first(false);
        for (k, v) in json!({ "wmId": 4, "wmType": KIND, "wmWants": "show", "hotkey": "Alt + G", "dockIcon": true }).as_object().unwrap() { entry[k] = v.clone() }
        *app.settings.lock().unwrap() = Arc::new(json!({ "accountName": account, "widgets": [entry] }));
        let all = Arc::new(Features::new(app.clone(), Played::new(Game::Poe1, "Mirage")));
        app.all.set(Arc::downgrade(&all)).unwrap();
        let h = all.add(Challenges::default);
        all.settings(&|_| true);
        let (mine, page) = (h.clone(), h.clone());
        let mut r = Run::new(out, tag, false, (1920., 1080.), vec![entry], move |a| a.add(move |at, w, cx| ChallengesWindow::new(h.clone(), at, w, cx)));
        let web = Arc::new(Mutex::new(Browser { shows: json!({ "rows": [], "notFound": false }), ..Browser::default() }));
        let to = web.clone();
        r.with(|_, _, cx| { site::connect(move |id, ask, _| { to.lock().unwrap().asks.push((id, ask)); true }, cx); led(&page, cx) });
        let mut p = Play { r, app, all, web, h: mine };
        p.r.open(0, None);
        p
    }
    /// The browser does what it was asked, and time goes on.
    fn turn(&mut self) {
        self.r.later(Duration::from_millis(1600));
        let asks = std::mem::take(&mut self.web.lock().unwrap().asks);
        for (id, ask) in asks {
            let mut news = vec![];
            match ask {
                Ask::Open(u) | Ask::Go(u) => { let mut b = self.web.lock().unwrap(); b.urls.retain(|x| x.0 != id); b.urls.push((id, u.clone())); news.extend([Heard::At { url: u, title: "A page".into() }, Heard::Loads(false), Heard::Ready]) }
                Ask::Run { call, code } => news.push(Heard::Answer(call, Ok(self.web.lock().unwrap().answer(&code)))),
                Ask::Shut => self.web.lock().unwrap().urls.retain(|x| x.0 != id),
                _ => {}
            }
            for n in news { self.r.with(|_, _, cx| site::heard(id, n, cx)) }
        }
        self.r.settle();
    }
    fn until(&mut self, what: &str, f: impl Fn(&Play) -> bool) {
        let end = Instant::now() + Duration::from_secs(12);
        while !f(self) { assert!(Instant::now() < end, "{}: {what}: {:?}", self.r.tag, self.h.state()); self.turn() }
        self.r.settle();
    }
    fn entry(&self) -> Value { self.app.settings()["widgets"][0].clone() }
    fn ticked(&self) -> Vec<i64> { self.web.lock().unwrap().ticked.clone() }
    fn typed(&mut self, words: &str) { for c in words.chars() { self.r.key(if c == ' ' { "space" } else { String::leak(c.to_string()) }) } }
}

pub fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("challenges_window <out folder>"));
    woke_panel::item_tip::set_data_root(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public"));
    // No account: the guide and ticks by hand.
    let mut p = Play::new(out.clone(), "poe1", "");
    p.r.wait("problem");
    p.r.shot("loading");
    p.until("the guide", |p| p.h.state().unwrap().known);
    p.r.wait("challenge-1");
    p.r.shot("no-account");
    assert_eq!(p.web.lock().unwrap().urls.len(), 1, "no profile is asked for");
    std::mem::forget(p);

    let mut p = Play::new(out.clone(), "poe1", "Name#1234");
    p.until("both pages", |p| p.web.lock().unwrap().urls.len() == 2 && p.h.state().unwrap().known);
    p.r.shot("syncing");
    let page = p.r.wait("beside");
    assert!(page.left() >= p.r.at("list").right() - gpui::px(1.) && page.right() > gpui::px(1300.), "{page:?}");
    p.until("the site's look is left out", |p| p.web.lock().unwrap().ran.first().is_some_and(|c| c.contains("#navigation")));
    p.web.lock().unwrap().shows = Browser::profile();
    p.until("ticked", |p| p.ticked() == (1..14).collect::<Vec<_>>() && p.entry()["summary"]["done"] == 13);
    p.until("its page is gone", |p| p.web.lock().unwrap().urls.len() == 1);
    assert!(p.h.state().unwrap().ticks.is_none());
    p.r.wait("next");
    p.r.shot("synced");
    let bar = p.r.at("reward-24");
    p.r.hover(bar.center());
    p.r.later(Duration::from_secs(1));
    p.r.shot("reward");
    // The next one leads; the others follow in the guide's order.
    assert!(p.r.at("challenge-14").top() < p.r.at("challenge-1").top());
    p.r.click("challenge-16");
    p.until("scrolled", |p| p.web.lock().unwrap().ran.iter().any(|c| c.contains("getElementById(\"a16\")")));
    // By hand, on and off; a click on the tick doesn't go there.
    p.r.click("tick-14");
    p.until("by hand", |p| p.ticked().contains(&14) && p.entry()["summary"]["done"] == 14);
    p.r.click("tick-1");
    p.until("taken away", |p| !p.ticked().contains(&1) && p.entry()["summary"]["done"] == 13);
    for _ in 0..3 { p.turn() }
    assert!(!p.ticked().contains(&1) && !p.web.lock().unwrap().ran.iter().any(|c| c.contains("getElementById(\"a14\")")), "it stays so");
    p.r.click("hide-done");
    p.r.settle();
    assert!(p.r.find("challenge-2").is_none() && p.r.find("challenge-1").is_some());
    p.r.shot("done-hidden");
    p.r.key("/");
    p.typed("deep");
    p.r.wait("all-hidden");
    p.typed("q");
    p.r.wait("clear-search");
    p.r.shot("nothing-found");
    p.r.click("clear-search");
    p.r.wait("challenge-1");
    // Synced by hand from a profile that shows nothing.
    p.web.lock().unwrap().shows = json!({ "rows": [], "notFound": false });
    p.r.click("sync");
    p.until("private", |p| p.h.state().unwrap().problem.is_some());
    p.r.wait("privacy");
    p.r.shot("private");
    p.r.click("privacy");
    p.until("its settings", |p| p.app.links.lock().unwrap().iter().any(|l| l.ends_with("/my-account/privacy")));
    p.web.lock().unwrap().shows = Browser::profile();
    p.r.click("again");
    p.until("read again", |p| p.ticked().contains(&1) && p.h.state().unwrap().problem.is_none());
    p.r.gone("problem");
    icon(&mut p);
    println!("all steps");
    std::process::exit(0);
}
fn icon(p: &mut Play) {
    let h = p.h.clone();
    let mut set = Settings::new(Game::Poe1, (*p.app.settings()).clone());
    let id = set.book().modules.iter().find(|m| m.widgets.iter().any(|w| w == KIND)).unwrap().id.clone();
    set.set_module(&id, true);
    let set = std::rc::Rc::new(std::cell::RefCell::new(set));
    let shared = set.clone();
    let d = p.r.with(|s, _, cx| {
        use gpui::AppContext as _;
        let d = cx.new(|cx| { let mut d = Dock::new(shared, 0., cx); d.add(&h, |h, game| (game == Game::Poe1).then(|| Box::new(ChallengesIcon::new(h)) as _), cx); d.state(true, false, false, cx); d });
        s.over = Some(d.clone().into());
        d
    });
    let look = p.r.with(|_, _, cx| d.read(cx).core().look("challenges").map(|l| (l.show, l.badge.clone())));
    assert_eq!(look, Some((true, Some("14".into()))));
    let on = |p: &mut Play, s: Spot| { let n = s.number(); let d = d.clone(); p.r.with(|_, _, cx| d.update(cx, |d, cx| d.mouse_over(&[n], cx))); p.r.settle() };
    on(p, Spot::Icon("challenges"));
    p.r.wait("synced");
    on(p, Spot::Card("challenges"));
    p.r.shot("card");
    p.r.with(|_, _, cx| d.update(cx, |d, cx| d.with(cx, |c| c.act("challenges", "sync", ""))));
    p.until("synced from the icon", |p| p.h.state().unwrap().reads.is_some());
    let _ = &p.all;
}
}
