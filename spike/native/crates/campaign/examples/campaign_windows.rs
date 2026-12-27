//! The run timer and Lab windows off screen, on an evening of the comparison with
//! today's app: `campaign_windows <out folder>`. On Linux. They're worked as a
//! player does, and a step that does nothing fails it.
#[cfg(not(target_os = "linux"))]
fn main() {}
#[cfg(target_os = "linux")]
#[path = "../../window/examples/stage/mod.rs"]
mod stage;
#[cfg(target_os = "linux")]
mod made;
#[cfg(target_os = "linux")]
fn main() { linux::main() }
#[cfg(target_os = "linux")]
mod linux {
use super::made::{Fake, evening, Lines};
use super::stage::Run;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_base::time::now_ms;
use woke_campaign::feature::{GUIDE, Levelling, Shown, TIMER};
use woke_campaign::labs::{LAB, Labs, Picture};
use woke_campaign::ui::lab::LabWindow;
use woke_campaign::ui::timer::TimerWindow;
use woke_feature::log::Opened;
use woke_feature::*;
use woke_settings::Game;
use woke_pages::sites::{Ask, Heard};
use woke_window::{Body as _, site};

struct Play { r: Run, app: Arc<Fake>, all: Features, runs: Handle<Levelling>, labs: Handle<Labs> }
impl Play {
    fn new(out: &std::path::Path, tag: &str, game: Game, lines: Lines) -> Play {
        let poe2 = game == Game::Poe2;
        let since = lines.first().map_or(now_ms(), |l| l.1) - 2000;
        let entry = |id: i64, kind: &str, first: Value| {
            let part = json!({ "route": { "leagueStart": true, "library": true, "bandit": "kill" }, "state": { "updatedAt": since }, "lastLogAt": since });
            let mut e = first;
            for (k, v) in part.as_object().unwrap() { e[k] = v.clone() }
            (e["wmId"], e["wmType"], e["wmWants"], e["poe2"]) = (id.into(), kind.into(), "show".into(), part);
            e
        };
        let mut lab = entry(20, LAB, LabWindow::first(poe2));
        lab["hotkeyOverlay"] = "Alt + L".into();
        lab["notes"] = "Izaro's fountain first, then the font.".into();
        let entries = vec![entry(19, TIMER, TimerWindow::first(poe2)), lab];
        let app = Arc::new(Fake { settings: Mutex::new(json!({ "widgets": [entry(18, GUIDE, json!({})), entries[0], entries[1]] })), docs: Mutex::default(), links: Mutex::default(), build: String::new(), layout: Mutex::new(Ok(format!("https://www.poelab.com/labfiles/{}_uber.jpg", woke_base::time::utc_date(now_ms() as f64)))), lines });
        let all = Features::new(app.clone(), Played::new(game, "Mirage"));
        let (runs, labs) = (all.add(Levelling::default), all.add(Labs::default));
        all.settings(&|_| true);
        all.log_opened(Opened { path: "log".into(), poe2, id: 1, at: app.lines.len() as u64 });
        let (a, b) = (runs.clone(), labs.clone());
        let mut r = Run::new(out.into(), tag, poe2, (1280., 1080.), entries, move |w| { w.add(move |at, w, cx| TimerWindow::new(a.clone(), at, w, cx)); w.add(move |at, w, cx| LabWindow::new(b.clone(), at, w, cx)) });
        r.with(|_, _, cx| woke_ui::look::set(woke_ui::look::Look::from_env(), cx));
        Play { r, app, all, runs, labs }
    }
    fn until(&mut self, what: &str, f: impl Fn(&Shown) -> bool) -> Arc<Shown> {
        let end = Instant::now() + Duration::from_secs(10);
        loop { if let Some(s) = self.runs.state().filter(|s| f(s)) { self.r.settle(); return s } assert!(Instant::now() < end, "{}: {what}", self.r.tag); self.r.settle() }
    }
}
fn timer(out: &std::path::Path, tag: &str, game: Game, scene: i64, part: f64) {
    let lines = evening(if game == Game::Poe2 { "poe2" } else { "poe1" }, scene, part);
    let last = lines.last().unwrap().1;
    let mut p = Play::new(out, tag, game, lines);
    let s = p.until("heard", |s| s.timer.as_ref().is_some_and(|t| t.st.last_log_at == last));
    let st = &s.timer.as_ref().unwrap().st;
    println!("{tag}: {} past runs, one goes: {:?}", st.history.len(), st.run.as_ref().map(|r| (r.char_name.clone(), r.splits.len())));
    p.r.open(0, None);
    p.r.wait("Splits");
    p.r.shot("splits");
    p.r.click("town");
    p.until("no town", |s| s.timer.as_ref().unwrap().st.skip_town);
    p.r.shot("splits-no-town");
    p.r.click("town");
    p.until("town", |s| !s.timer.as_ref().unwrap().st.skip_town);
    if st.run.as_ref().is_some_and(|r| !r.finished) {
        p.r.click("pause");
        p.until("paused", |s| !s.timer.as_ref().unwrap().st.run.as_ref().unwrap().going());
        p.r.shot("paused");
        p.r.click("pause");
        p.until("on again", |s| s.timer.as_ref().unwrap().st.run.as_ref().unwrap().going());
        p.r.click("Timeline");
        p.until("its timeline", |s| s.timer.as_ref().unwrap().looking.is_some());
        p.r.settle();
        p.r.shot("timeline");
        let view = p.r.at("view");
        p.r.left(gpui::point(view.right() - gpui::px(12.), view.center().y));
        p.r.shot("steps");
        let view = p.r.at("view");
        p.r.left(gpui::point(view.left() + gpui::px(12.), view.center().y));
    }
    // Held against a run that was played to its end.
    p.app.change(&mut |s| {
        let w = &mut s["widgets"][1];
        let t = if game == Game::Poe2 { &mut w["poe2"] } else { w };
        let acts = if game == Game::Poe2 { 6 } else { 10 };
        let mut r = t["history"][1].clone();
        (r["finished"], r["act"], r["charName"]) = (true.into(), acts.into(), "WokeTester".into());
        r["splits"] = (1..=acts).map(|a| json!({ "act": a, "totalMs": a * 1_700_000 + 11_000, "level": a * 7, "townMs": a * 60_000, "afkMs": 0, "bothMs": 0 })).collect();
        t["history"][1] = r;
    });
    p.all.settings(&|_| true);
    p.r.settle();
    p.r.click("Splits");
    p.r.shot("raced");
    if p.r.find("Timeline").is_some() { p.r.click("Timeline"); p.r.settle(); p.r.shot("raced-timeline") }
    p.r.click("Past runs");
    p.r.shot("past");
    if p.r.find("quits").is_some() { p.r.click("quits"); p.r.shot("past-quits") }
    let id = st.history[0].id;
    let row = format!("run-{id}");
    p.r.right(&row);
    p.r.shot("past-menu");
    p.r.click("Remove");
    p.until("removed", |s| s.timer.as_ref().unwrap().removed == Some(id));
    p.r.wait("note-undo");
    p.r.click("note-undo");
    p.until("back", |s| s.timer.as_ref().unwrap().removed.is_none());
    p.r.click(&row);
    p.until("that timeline", |s| s.timer.as_ref().unwrap().looking.as_ref().is_some_and(|l| l.run == id));
    p.r.settle();
    p.r.shot("review");
    assert!(p.r.back(19));
    p.r.wait(&row);
    assert!(!p.r.back(19));
    std::mem::forget(p);
}
fn lab(out: &std::path::Path, tag: &str) {
    let mut p = Play::new(out, tag, Game::Poe1, vec![]);
    p.r.open(1, None);
    p.r.shot("lab-none");
    p.r.click("uber");
    let end = Instant::now() + Duration::from_secs(10);
    while !p.labs.state().is_some_and(|s| s.layout.as_ref().is_some_and(|l| matches!(l.picture, Picture::Here(_)))) { assert!(Instant::now() < end); p.r.settle() }
    std::thread::sleep(Duration::from_millis(500));
    p.r.settle();
    p.r.shot("lab");
    p.r.click("picture");
    p.r.shot("lab-big");
    assert!(p.r.back(20));
    *p.app.layout.lock().unwrap() = Err("poelab answered 503".into());
    let asks = Arc::<Mutex<Vec<Ask>>>::default();
    let to = asks.clone();
    p.r.with(|_, _, cx| site::connect(move |_, ask, _| { to.lock().unwrap().push(ask); true }, cx));
    let hears = |p: &mut Play, what: Vec<Heard>| { p.r.with(|_, _, cx| { let id = site::kinds(cx).last().unwrap().0; for h in what { site::heard(id, h, cx) } }); p.r.settle() };
    p.r.click("merciless");
    p.r.wait("site-out");
    p.r.settle();
    assert!(asks.lock().unwrap().iter().any(|a| matches!(a, Ask::Open(u) if u == woke_campaign::lab::Lab::Merciless.page(None))), "{:?}", asks.lock().unwrap());
    p.r.shot("lab-page");
    // poelab's check: nothing to find yet, and the page stays.
    let find = |p: &mut Play, answer: Value| {
        asks.lock().unwrap().clear();
        hears(p, vec![Heard::Loads(true), Heard::Ready, Heard::Loads(false)]);
        let call = asks.lock().unwrap().iter().find_map(|a| if let Ask::Run { call, .. } = a { Some(*call) } else { None }).expect("the page is read");
        hears(p, vec![Heard::Answer(call, Ok(answer))]);
    };
    find(&mut p, Value::Null);
    assert!(p.r.find("site-out").is_some() && p.r.find("again").is_none());
    find(&mut p, "https://www.poelab.com/labfiles/2099-01-01_merciless.jpg".into());
    p.r.wait("picture");
    p.r.gone("site-out");
    assert!(p.r.with(|_, _, cx| site::kinds(cx).is_empty()), "the page is let go");
    // A picture that can't be had leaves the page where it is.
    p.r.click("cruel");
    p.r.wait("site-out");
    p.r.settle();
    find(&mut p, "https://elsewhere.example/x.jpg".into());
    p.r.wait("site-out");
    // No page either.
    hears(&mut p, vec![Heard::Failed]);
    p.r.wait("again");
    p.r.shot("lab-failed");
    *p.app.layout.lock().unwrap() = Ok("https://www.poelab.com/labfiles/2020-01-01_old.jpg".into());
    p.r.click("again");
    p.r.gone("again");
    std::thread::sleep(Duration::from_millis(500));
    p.r.shot("lab-old");
    p.r.click("browser");
    p.r.settle();
    assert_eq!(p.app.links.lock().unwrap().len(), 1);
    let _ = &p.all;
    std::mem::forget(p);
}
pub fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("campaign_windows <out folder>"));
    let picture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../testing/fixtures/lab-layout.jpg");
    woke_ui::art::set_fetch(move |url| url.contains("poelab.com").then(|| std::fs::read(&picture).ok()).flatten());
    timer(&out, "poe1", Game::Poe1, 8, 0.75);
    timer(&out, "poe2", Game::Poe2, 4, 0.75);
    lab(&out, "poe1");
    println!("all steps");
    std::process::exit(0);
}
}
