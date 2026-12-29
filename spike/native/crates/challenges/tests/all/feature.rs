//! Challenges inside a made-up app, with no window open.
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_challenges::KIND;
use woke_challenges::feature::{Challenges, Do, Problem, State};
use woke_challenges::pages::{PRIVACY, Told};
use woke_feature::*;
use woke_settings::Game;

#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>>, saves: Mutex<u32>, links: Mutex<Vec<String>>, opened: Mutex<u32>, signed: Mutex<Option<String>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) {
        let mut s = self.settings.lock().unwrap();
        let mut v = (**s).clone();
        f(&mut v);
        *self.saves.lock().unwrap() += 1;
        *s = Arc::new(v)
    }
    fn ask(&self, _: Option<Game>, op: &str, _: &Value) -> Asked {
        assert_eq!(op, "stash-auth-status");
        let who = self.signed.lock().unwrap().clone();
        Ok(json!({ "signedIn": who.is_some(), "account": who }).to_string())
    }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { panic!("chat") }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, kind: &str, _: Value) { assert_eq!(kind, KIND); *self.opened.lock().unwrap() += 1 }
    fn link(&self, url: &str) { self.links.lock().unwrap().push(url.into()) }
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { panic!("{line}") }
}
struct Run { app: Arc<Fake>, all: Features, h: Handle<Challenges> }
fn run(account: &str, synced: Value) -> Run { run_as(None, account, synced) }
fn run_as(signed: Option<&str>, account: &str, synced: Value) -> Run {
    let app = Arc::<Fake>::default();
    *app.signed.lock().unwrap() = signed.map(Into::into);
    *app.settings.lock().unwrap() = Arc::new(json!({ "accountName": account, "widgets": [{ "wmId": 1, "wmType": "price-check" }, { "wmId": 5, "wmType": KIND, "url": "", "lastSynced": synced, "later": "kept" }] }));
    let all = Features::new(app.clone(), Played::new(Game::Poe1, "Hardcore Mirage"));
    let h = all.add(Challenges::default);
    all.settings(&|k| k == KIND);
    let r = Run { app, all, h };
    r.until("started", |_| true);
    r
}
impl Run {
    fn until(&self, what: &str, f: impl Fn(&State) -> bool) -> Arc<State> {
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            if let Some(s) = self.h.state() && f(&s) { return s }
            assert!(Instant::now() < end, "{what}: {:?}", self.h.state());
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    /// Done, with all that was asked before it: a link is opened in turn.
    fn act(&self, what: Do) -> Arc<State> {
        self.h.act(what);
        let n = self.app.links.lock().unwrap().len();
        self.h.act(Do::Privacy);
        let end = Instant::now() + Duration::from_secs(60);
        while self.app.links.lock().unwrap().len() <= n { assert!(Instant::now() < end); std::thread::sleep(Duration::from_millis(1)) }
        std::thread::sleep(Duration::from_millis(10));
        self.h.state().unwrap()
    }
    fn entry(&self) -> Value { self.app.settings()["widgets"][1].clone() }
}
fn guide(done: &[i64]) -> Do { Do::Guide((1..).zip(["Beginner's Basics", "Deep Dive", "Last One"]).map(|(n, name)| Told { n, name: name.into(), anchor: format!("a{n}"), done: done.contains(&n) }).collect()) }
fn profile() -> Value { json!({ "rows": [{ "name": "Beginners basics", "have": 3, "need": 3, "done": true }, { "name": "Deep Dive", "have": 1, "need": 4, "done": false }], "notFound": false }) }

#[test]
fn a_sync_ticks_once_and_keeps_the_count() {
    let r = run("Name#1234", Value::Null);
    let s = r.act(Do::Opened);
    let (url, visit) = s.reads.clone().expect("the profile is read");
    assert_eq!(url, "https://www.pathofexile.com/account/view-profile/Name-1234/challenges");
    // Asked again while it's read: the same one.
    assert_eq!(r.act(Do::Sync).reads, s.reads);
    let s = r.act(Do::Profile(visit, Some(json!({ "rows": [], "notFound": false }))));
    assert!(s.reads.is_some() && r.app.saves.lock().unwrap().eq(&0));
    // The profile is there before the guide.
    let s = r.act(Do::Profile(visit, Some(profile())));
    assert!(s.reads.is_none() && s.problem.is_none() && s.synced.is_some() && s.ticks.is_none());
    let s = r.act(guide(&[]));
    let (n, all) = s.ticks.clone().expect("what the game finished is ticked");
    assert_eq!(*all, [1]);
    assert_eq!((r.entry()["summary"].clone(), r.entry()["summaryLeague"].clone(), r.entry()["later"].clone()), (json!({ "done": 0, "total": 3, "next": [{ "n": 1, "name": "Beginner's Basics", "have": 3, "need": 3 }, { "n": 2, "name": "Deep Dive", "have": 1, "need": 4 }, { "n": 3, "name": "Last One" }] }), json!("Hardcore Mirage"), json!("kept")));
    assert!(r.act(Do::Ticked(n)).ticks.is_none());
    r.act(guide(&[1]));
    assert_eq!(r.entry()["summary"]["done"], 1);
    // The same again saves nothing, and one taken away stays so.
    let saves = *r.app.saves.lock().unwrap();
    r.act(guide(&[1]));
    r.act(Do::Guide(vec![]));
    assert_eq!(*r.app.saves.lock().unwrap(), saves);
    let s = r.act(guide(&[]));
    assert!(s.ticks.is_none() && !s.merged.rows[0].done && s.known);
    // Opened again soon: your profile isn't asked for. Late news of the last read is nobody's.
    assert!(r.act(Do::Opened).reads.is_none());
    assert!(r.act(Do::Profile(visit, None)).problem.is_none());
    // By hand it is, and ticks again.
    let (_, visit) = r.act(Do::Sync).reads.clone().unwrap();
    assert!(r.act(Do::Profile(visit, Some(profile()))).ticks.is_none(), "not by what the guide showed before");
    assert_eq!(*r.act(guide(&[])).ticks.as_ref().unwrap().1, [1]);
    // Another account, or another guide: what waits to be ticked isn't theirs.
    r.app.change(&mut |s| { s["accountName"] = "Other#1".into(); s["widgets"][1]["wokeSizes"] = json!({ "guide": { "w": 1000.0, "h": 700.0 } }) });
    r.all.settings(&|k| k == KIND);
    r.until("nothing to tick", |s| s.ticks.is_none());
    assert_eq!(r.act(Do::HideDone(true)).hide_done, true);
    assert_eq!(r.entry()["wokeSizes"], json!({ "browser": { "w": 704.0, "h": 700.0 } }));
}
#[test]
fn signed_in_no_name_has_to_be_typed() {
    let r = run_as(Some("Me#1"), "", json!(1.0));
    let read = |of: &str| {
        let end = Instant::now() + Duration::from_secs(60);
        // The answer to who is signed in comes a little after the start.
        while r.act(Do::Sync).reads.as_ref().is_none_or(|(url, _)| !url.contains(of)) { assert!(Instant::now() < end, "{of}") }
    };
    read("Me");
    // One typed goes before it.
    r.app.change(&mut |s| s["accountName"] = "Typed#2".into());
    r.all.settings(&|k| k == KIND);
    read("Typed");
    // Signed out, with none typed: nobody's.
    r.app.change(&mut |s| s["accountName"] = "".into());
    r.all.settings(&|k| k == KIND);
    r.all.told("stash-reader", &json!({ "account": null }));
    r.until("nobody's", |s| s.reads.is_none());
    assert_eq!(r.act(Do::Sync).problem, Some(Problem::NoAccount));
}
#[test]
fn what_can_go_wrong() {
    let r = run(" ", json!(1.0));
    let s = r.act(Do::Opened);
    assert!(s.reads.is_none() && s.problem == Some(Problem::NoAccount));
    // A name is set: the word goes.
    r.app.change(&mut |s| s["accountName"] = "Who#1".into());
    r.all.settings(&|k| k == KIND);
    r.until("no problem", |s| s.problem.is_none());
    let read = |a: Option<Value>| { let (_, v) = r.act(Do::Sync).reads.clone().unwrap(); r.act(Do::Profile(v, a)).problem.clone() };
    assert_eq!(read(Some(json!({ "rows": [], "notFound": true }))), Some(Problem::Nobody("Who#1".into())));
    assert_eq!(read(None), Some(Problem::Failed));
    let (_, v) = r.act(Do::Sync).reads.clone().unwrap();
    for _ in 0..14 { assert!(r.act(Do::Profile(v, Some(json!({ "rows": [], "notFound": false })))).problem.is_none()) }
    assert_eq!(r.act(Do::Profile(v, Some(json!({ "rows": [], "notFound": false })))).problem, Some(Problem::Private));
    r.act(guide(&[]));
    assert_eq!(read(Some(json!({ "rows": [{ "name": "Of a league before", "have": 1, "need": 1, "done": true }], "notFound": false }))), None);
    assert_eq!(r.act(guide(&[])).problem, Some(Problem::Other));
    // Another account's progress isn't yours.
    r.app.change(&mut |s| s["accountName"] = "Other#1".into());
    r.all.settings(&|k| k == KIND);
    r.until("forgotten", |s| s.problem.is_none() && s.known);
    assert!(r.act(Do::Opened).reads.clone().unwrap().0.contains("/Other-1/"));
}
#[test]
fn the_icons_menu() {
    let r = run("Name#1", Value::Null);
    assert!(r.act(Do::OpenSync).reads.is_some());
    assert_eq!(*r.app.opened.lock().unwrap(), 1);
    r.app.change(&mut |s| s["widgets"][1]["url"] = "https://a.b/".into());
    r.all.settings(&|k| k == KIND);
    r.until("another guide", |s| s.guide == "https://a.b/");
    r.act(Do::Browser);
    let links = r.app.links.lock().unwrap();
    assert!(links.contains(&"https://a.b/".to_string()) && links.contains(&PRIVACY.to_string()));
}
