//! The Labyrinth in a made-up app (PoE 1; PoE 2 has none).
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_campaign::lab::Lab;
use woke_campaign::labs::{Do, LAB, Labs, Picture, Shown};
use woke_feature::log::Opened;
use woke_feature::*;
use woke_settings::Game;

struct Fake { up: std::sync::atomic::AtomicBool, opened: Mutex<Vec<String>>, settings: Mutex<Value>, asked: Mutex<Vec<String>>, links: Mutex<Vec<String>>, answer: Mutex<Result<Option<String>, String>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { Arc::new(self.settings.lock().unwrap().clone()) }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) { f(&mut self.settings.lock().unwrap()) }
    fn ask(&self, _: Option<Game>, op: &str, args: &Value) -> Asked {
        assert_eq!(op, "lab-layout-image");
        self.asked.lock().unwrap().push(args["url"].as_str().unwrap().into());
        self.answer.lock().unwrap().clone().map(|u| json!(u).to_string())
    }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, kind: &str, _: Value) { self.opened.lock().unwrap().push(kind.into()) }
    fn overlay_up(&self) -> bool { self.up.load(std::sync::atomic::Ordering::SeqCst) }
    fn link(&self, url: &str) { self.links.lock().unwrap().push(url.into()) }
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { panic!("{line}") }
}
const PIC: &str = "https://www.poelab.com/labfiles/2099-01-01_x.jpg";
struct Desk { app: Arc<Fake>, all: Features, h: Handle<Labs> }
impl Desk {
    fn new(game: Game) -> Desk {
        let app = Arc::new(Fake { up: Default::default(), opened: Mutex::default(), settings: Mutex::new(json!({ "widgets": [{ "wmId": 7, "wmType": LAB, "defaultDifficulty": "merciless", "urls": { "uber": "https://www.poelab.com/mine" } }] })), asked: Mutex::default(), links: Mutex::default(), answer: Mutex::new(Ok(Some(PIC.into()))) });
        let all = Features::new(app.clone(), Played::new(game, ""));
        let h = all.add(Labs::default);
        all.settings(&|_| true);
        all.log_opened(Opened { path: "log".into(), poe2: game == Game::Poe2, id: 1, at: 0 });
        let d = Desk { app, all, h };
        d.until("started", |_| true);
        d
    }
    fn went(&self, area: &str, level: u32, name: &str) {
        let line = |t: String| format!("2026/12/25 10:00:00 1 a [INFO Client 1] {t}");
        self.all.log_lines("log", &[line(format!("Generating level {level} area \"{area}\" with seed 5")), line(format!(": You have entered {name}."))], |_| None, 1);
        // Another batch, as the name often comes.
        self.all.log_lines("log", &[line(format!(": You have entered {name}."))], |_| None, 2);
    }
    fn until(&self, what: &str, f: impl Fn(&Shown) -> bool) -> Arc<Shown> {
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            let now = self.h.state();
            if let Some(s) = now.as_ref().filter(|s| f(s)) { return s.clone() }
            assert!(Instant::now() < end, "{what}: {now:?}");
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    fn asked(&self) -> Vec<String> { std::mem::take(&mut self.app.asked.lock().unwrap()) }
    fn last(&self) -> Value { self.app.settings()["widgets"][0]["lastDifficulty"].clone() }
}
fn here(s: &Shown, lab: Lab) -> bool { s.lab() == Some(lab) && s.layout.as_ref().is_some_and(|l| l.lab == lab && l.picture == Picture::Here(PIC.into())) }

#[test]
fn from_the_plaza_through_a_lab() {
    let d = Desk::new(Game::Poe1);
    d.went("Labyrinth_Airlock", 33, "Aspirants' Plaza");
    // Nothing is known yet: the usual one.
    let s = d.until("the guess", |s| here(s, Lab::Merciless) && s.peek.is_some());
    assert!(s.plaza && s.last_run() && s.picks() && s.shows());
    assert_eq!(d.asked(), ["https://www.poelab.com/riikv"]);
    d.h.act(Do::Pick(Lab::Cruel));
    d.until("picked", |s| here(s, Lab::Cruel));
    assert_eq!((d.last(), d.asked().len()), (json!("cruel"), 1));
    // The first room knows.
    d.went("4_Labyrinth_start", 75, "Estate Walkways");
    let s = d.until("the room", |s| here(s, Lab::Uber));
    assert!(!s.last_run() && !s.picks());
    assert_eq!((d.last(), d.asked()), (json!("uber"), vec!["https://www.poelab.com/mine".to_string()]));
    d.went("4_Labyrinth_2", 75, "Estate Path");
    d.h.act(Do::Browser(Lab::Uber));
    d.until("a room on", |s| here(s, Lab::Uber));
    d.went("1_4_town", 40, "Highgate");
    d.until("out", |s| !s.shows() && s.layout.is_none());
    assert!(d.asked().is_empty());
    assert_eq!(*d.app.links.lock().unwrap(), ["https://www.poelab.com/mine"]);
    // Next time the guess is the one you ran.
    d.went("Labyrinth_Airlock", 33, "Aspirants' Plaza");
    d.until("your last", |s| here(s, Lab::Uber) && s.last_run());
    // A trial in a map isn't the lab.
    d.went("EndGame_Labyrinth_trials_spikes", 70, "Trial");
    d.until("a trial", |s| !s.in_lab);
}

#[test]
fn the_key_holds_the_card() {
    let d = Desk::new(Game::Poe1);
    assert!(d.all.key("woke-lab:7:overlay"));
    d.until("up", |s| s.held && s.open == Some(Lab::Merciless) && here(s, Lab::Merciless));
    d.all.key("woke-lab:7:overlay");
    d.until("gone", |s| !s.held && !s.shows() && s.layout.is_none());
    // In a lab the layout stays when the card goes.
    d.went("3_Labyrinth_1", 68, "Sanitorium Halls");
    d.until("in", |s| here(s, Lab::Merciless));
    d.all.key("woke-lab:7:overlay");
    d.until("up", |s| s.held && s.open.is_none());
    d.h.act(Do::LetGo { opens: false });
    d.until("let go", |s| !s.held && here(s, Lab::Merciless));
    d.h.act(Do::Open(Lab::Normal));
    d.until("another", |s| here(s, Lab::Normal));
    d.h.act(Do::Close);
    d.until("back to the room's", |s| here(s, Lab::Merciless));
    d.all.key("woke-lab:7:external");
    d.until("the browser", |_| d.app.links.lock().unwrap().len() == 1);
}

#[test]
fn a_page_that_fails() {
    let d = Desk::new(Game::Poe1);
    *d.app.answer.lock().unwrap() = Err("poelab answered 503".into());
    d.went("Labyrinth_Airlock", 33, "Aspirants' Plaza");
    d.until("said", |s| s.layout.as_ref().is_some_and(|l| l.picture == Picture::Failed("poelab answered 503".into())) && s.peek.is_none());
    std::thread::sleep(Duration::from_millis(30));
    assert_eq!(d.asked().len(), 1);
    // What poelab's page in the window had: not another lab's, and only for the one that is open.
    for (lab, url) in [(Lab::Uber, PIC), (Lab::Merciless, "https://www.poelab.com/labfiles/2099-01-01_uber.jpg")] { d.h.act(Do::Found(lab, url.into())) }
    d.h.act(Do::Found(Lab::Merciless, PIC.into()));
    let s = d.until("from the page", |s| here(s, Lab::Merciless));
    assert!(s.peek.is_none() && s.page.as_deref() == Some(Lab::Merciless.page(None)));
    d.h.act(Do::Found(Lab::Merciless, "https://www.poelab.com/labfiles/other.jpg".into()));
    d.h.act(Do::Pick(Lab::Cruel));
    d.until("failed", |s| s.layout.as_ref().is_some_and(|l| l.lab == Lab::Cruel && matches!(l.picture, Picture::Failed(_))));
    d.h.act(Do::Pick(Lab::Merciless));
    d.until("failed too", |s| s.layout.as_ref().is_some_and(|l| l.lab == Lab::Merciless && matches!(l.picture, Picture::Failed(_))));
    d.asked();
    *d.app.answer.lock().unwrap() = Ok(None);
    d.h.act(Do::Again);
    d.until("none there", |s| s.layout.as_ref().is_some_and(|l| l.picture == Picture::Failed("no layout on the page".into())));
    *d.app.answer.lock().unwrap() = Ok(Some(PIC.into()));
    d.h.act(Do::Again);
    d.until("there", |s| here(s, Lab::Merciless));
    // Yesterday's is asked for again, today's isn't.
    d.asked();
    d.h.act(Do::Pick(Lab::Merciless));
    *d.app.answer.lock().unwrap() = Ok(Some("https://www.poelab.com/labfiles/2020-01-01_x.jpg".into()));
    d.h.act(Do::Pick(Lab::Cruel));
    d.until("old", |s| s.layout.as_ref().is_some_and(|l| l.stale(woke_base::time::now_ms()) == Some("2020-01-01")));
    d.h.act(Do::Pick(Lab::Cruel));
    d.until("again", |_| d.app.asked.lock().unwrap().len() == 2);
}

#[test]
fn not_by_itself_and_not_in_the_other_game() {
    let d = Desk::new(Game::Poe1);
    d.app.settings.lock().unwrap()["widgets"][0]["autoOpen"] = false.into();
    d.all.settings(&|_| true);
    d.went("Labyrinth_Airlock", 33, "Aspirants' Plaza");
    d.until("in, and quiet", |s| s.plaza && s.layout.is_none() && !s.picks());
    d.went("2_Labyrinth_1", 55, "Halls");
    d.until("which one is known", |s| s.lab() == Some(Lab::Cruel) && s.layout.is_none());
    d.all.played(Played::new(Game::Poe2, ""));
    d.until("nothing", |s| *s == Shown { by_itself: s.by_itself, usual: s.usual, ..Shown::default() });
    let two = Desk::new(Game::Poe2);
    two.went("Labyrinth_Airlock", 33, "Aspirants' Plaza");
    std::thread::sleep(Duration::from_millis(30));
    assert!(!two.h.state().unwrap().shows() && two.asked().is_empty());
}

#[test]
fn the_key_with_the_overlay_up_is_the_windows() {
    let d = Desk::new(Game::Poe1);
    let wants = |d: &Desk| d.app.settings()["widgets"][0]["wmWants"].clone();
    d.app.up.store(true, std::sync::atomic::Ordering::SeqCst);
    d.all.key("woke-lab:7:overlay");
    d.until("the window", |s| !s.held && here(s, Lab::Merciless));
    assert_eq!(*d.app.opened.lock().unwrap(), [LAB]);
    d.all.key("woke-lab:7:overlay");
    d.until("shut", |s| s.open.is_none() && s.layout.is_none());
    assert_eq!(wants(&d), "hide");
    // Its icon put away, no card can come: the window is there once the overlay is.
    d.app.up.store(false, std::sync::atomic::Ordering::SeqCst);
    d.app.settings.lock().unwrap()["woke"] = json!({ "dock": { "hidden": ["lab"] } });
    d.all.settings(&|_| true);
    d.all.key("woke-lab:7:overlay");
    d.until("waiting", |s| !s.held && here(s, Lab::Merciless));
    assert_eq!(wants(&d), "show");
}

/// Layout or poelab's whole page: kept, for every lab.
#[test]
fn the_whole_page_is_kept() {
    let d = Desk::new(Game::Poe1);
    d.h.act(Do::Open(Lab::Uber));
    d.until("the picture", |s| here(s, Lab::Uber) && !s.whole_page);
    d.h.act(Do::WholePage(true));
    d.until("the page", |s| s.whole_page && here(s, Lab::Uber));
    assert_eq!(d.app.settings()["widgets"][0]["fullPage"], true);
    d.h.act(Do::Open(Lab::Cruel));
    d.until("another's page", |s| s.whole_page && here(s, Lab::Cruel));
    d.h.act(Do::WholePage(false));
    d.until("the picture again", |s| !s.whole_page);
}
