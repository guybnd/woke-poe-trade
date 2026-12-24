//! The trade site's window, beside a price check and inside a tool: when it may
//! open on the browser's folder, and what a sign-in on the site itself does.
//! With today's rules for such a window (crates/pages/src/signed.rs) on the
//! real service, for both games' trade sites.
mod rig;
mod site;
use rig::*;
use site::*;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_pages::signed::{Home, News, Opener, SCRIPTS, Tab, View, Where};
use woke_pages::sites::{self, Ask, Placed};
use woke_signin::*;

const TRADES: [&str; 2] = ["https://www.pathofexile.com/trade/search/L/abc/live", "https://www.pathofexile.com/trade2/search/poe2/L/abc/live"];

#[test]
fn shut_during_a_sign_out_and_open_after() {
    let r = signed_in("gate");
    let p = r.login.pass();
    assert!(p.waits() && p.is_open());
    let lock = r.dir.join("web/locked");
    std::fs::write(&lock, "").unwrap();
    let l = r.login.clone();
    let out = std::thread::spawn(move || l.sign_out());
    until("under way", || r.login.status() == Status::Out);
    assert!(!p.is_open());
    let it = p.clone();
    let waits = std::thread::spawn(move || it.waits());
    std::thread::sleep(Duration::from_millis(50));
    assert!(!waits.is_finished());
    std::fs::remove_file(&lock).unwrap();
    out.join().unwrap().unwrap();
    assert!(waits.join().unwrap() && p.is_open());
}

/// The price check's trade site asked nobody: after a sign-out that couldn't
/// finish it would have opened with the last player's login.
#[test]
fn shut_after_an_unfinished_sign_out() {
    for noted in [true, false] {
        let r = signed_in("gap");
        let (lock, note) = (r.dir.join("web/locked"), r.dir.join("sign-out-unfinished"));
        std::fs::write(&lock, "").unwrap();
        assert!(r.login.sign_out().is_err());
        // Also where it couldn't be written down.
        if !noted { std::fs::remove_file(&note).unwrap() }
        let p = r.login.pass();
        assert!(!p.is_open());
        r.events.lock().unwrap().clear();
        assert!(!p.waits());
        assert!(r.events.lock().unwrap().iter().any(|e| matches!(e, Event::Note(_))), "the player isn't told");
        assert!(matches!(r.login.sign_in(), Ended::Failed(_)));
        // Once it can be deleted, asking to open finishes it, with no new start.
        std::fs::remove_file(&lock).unwrap();
        assert!(p.waits() && p.is_open());
        assert!(!r.dir.join("web").exists() && !note.exists());
    }
}

/// The note of an earlier sign-out can't be deleted, and someone signed in since.
#[test]
fn a_note_that_stays_costs_no_good_login() {
    let r = signed_in("note");
    let (note, stuck) = (r.dir.join("sign-out-unfinished"), r.dir.join("stuck-sign-out-unfinished"));
    std::fs::create_dir_all(r.dir.join("web")).unwrap();
    std::fs::write(r.dir.join("web/Cookies"), "made-up browser cookies").unwrap();
    std::fs::write(&note, "").unwrap();
    for is_stuck in [true, false] {
        if is_stuck { std::fs::write(&stuck, "").unwrap() } else { std::fs::remove_file(&stuck).unwrap() }
        let p = r.login.pass();
        assert!(p.waits() && p.is_open());
        assert_eq!((r.login.status(), r.kept().as_deref(), r.dir.join("web/Cookies").exists(), note.exists()), (me(), Some("good"), true, is_stuck));
    }
    r.login.sign_out().unwrap();
    assert!(!r.dir.join("web").exists() && r.kept().is_none());
}

/// A crash right after a sign-in, before Edge wrote the cookie down: the app is
/// signed in and its browser isn't. It gets the app's, and only while that counts.
#[test]
fn the_browser_gets_a_lost_login_back() {
    let r = signed_in("back");
    // The next start, with what is on the disk.
    let r = start(&r.site, r.dir.clone(), QUICK);
    let p = r.login.pass();
    assert!(p.waits() && p.is_open());
    let kept = |p: &Pass| p.kept().map(|s| s.expose().to_string());
    assert_eq!((r.login.status(), kept(&p).as_deref()), (Status::Kept, Some("good")));
    r.login.check();
    assert_eq!((r.login.status(), kept(&p).as_deref()), (me(), Some("good")));
    // Another cookie in there: a visitor's makes room, someone's doesn't, nor one the site says nothing about.
    r.site.session("visitor", None);
    r.site.session("other", Some("Next#0002"));
    assert!(p.is_nobodys("visitor".into()) && p.is_nobodys("unknown".into()) && !p.is_nobodys("other".into()));
    r.site.set(|w| w.mood = Mood::Down);
    assert!(!p.is_nobodys("visitor".into()));
    r.site.set(|w| w.mood = Mood::Fine);
    assert_eq!((r.login.status(), r.kept().as_deref()), (me(), Some("good")));
    // Ended by the site: not given.
    r.site.end("good");
    r.login.check();
    assert_eq!((r.login.status(), kept(&p), p.is_nobodys("visitor".into())), (Status::Expired, None, false));
}
#[test]
fn never_after_a_sign_out() {
    for noted in [true, false] {
        let r = signed_in("back-out");
        let p = r.login.pass();
        assert!(p.is_open() && p.kept().is_some());
        r.site.session("visitor", None);
        let lock = r.dir.join("web/locked");
        if noted { std::fs::write(&lock, "").unwrap() }
        // It comes while the site is asked about another cookie.
        r.site.set(|w| w.holds = Some("/my-account".into()));
        let it = p.clone();
        let asks = std::thread::spawn(move || it.is_nobodys("visitor".into()));
        r.site.until_held();
        assert_eq!(r.login.sign_out().is_err(), noted);
        r.site.set(|w| w.holds = None);
        assert!(!asks.join().unwrap() && p.kept().is_none());
        if noted { std::fs::remove_file(&lock).unwrap() }
        // Someone signed in after it: the old window still gets nothing, a new one does.
        assert!(p.waits());
        assert_eq!(r.login.sign_out(), Ok(()));
        r.site.session("new", Some("Made#0001"));
        let new = r.login.pass();
        assert!(new.waits() && new.is_open() && new.kept().is_none());
        new.offer("new".into());
        assert_eq!((new.kept().map(|s| s.expose().to_string()).as_deref(), p.kept().is_none()), (Some("new"), true));
    }
}
#[test]
fn the_cookies_domain() {
    for (site, domain) in [("https://www.pathofexile.com", ".pathofexile.com"), ("https://pathofexile.com", ".pathofexile.com"), ("http://127.0.0.1:81", "127.0.0.1")] { assert_eq!(wide(site), domain) }
}

#[test]
fn a_sign_in_on_the_site_is_the_apps() {
    let site = Site::new();
    site.session("new", Some("Made#0001"));
    site.session("visitor", None);
    let r = start(&site, folder("offer"), QUICK);
    let p = r.login.pass();
    assert!(p.is_open());
    p.offer("visitor".into());
    assert_eq!((r.login.status(), r.kept()), (Status::Out, None));
    p.offer("new".into());
    assert_eq!((r.login.status(), r.kept().as_deref(), r.carries().as_deref()), (me(), Some("new"), Some("new")));
    // Someone else, then back to a visitor's: only the site's word counts.
    site.session("other", Some("Next#0002"));
    p.offer("other".into());
    assert_eq!((r.login.status(), r.kept().as_deref()), (Status::In("Next#0002".into()), Some("other")));
    p.offer("visitor".into());
    assert_eq!(r.login.status(), Status::In("Next#0002".into()));
    // The one held, ended and good again.
    site.end("other");
    r.login.check();
    assert_eq!(r.login.status(), Status::Expired);
    site.session("other", Some("Next#0002"));
    p.offer("other".into());
    assert_eq!(r.login.status(), Status::In("Next#0002".into()));
    for e in r.events.lock().unwrap().iter() { let e = format!("{e:?}"); assert!(!["new", "other", "visitor"].iter().any(|c| e.contains(c)), "a login in the news: {e}") }
}

#[test]
fn a_page_from_before_a_sign_out_brings_nothing_back() {
    let r = signed_in("late");
    let p = r.login.pass();
    assert!(p.is_open());
    r.login.sign_out().unwrap();
    p.offer("good".into());
    assert_eq!((r.login.status(), r.kept(), r.carries()), (Status::Out, None, None));
    // Signed out while the site is being asked.
    r.site.session("new", Some("Made#0001"));
    assert!(p.is_open());
    r.site.set(|w| w.holds = Some("/my-account".into()));
    let it = p.clone();
    let asks = std::thread::spawn(move || it.offer("new".into()));
    r.site.until_held();
    r.login.sign_out().unwrap();
    r.site.set(|w| w.holds = None);
    asks.join().unwrap();
    assert_eq!((r.login.status(), r.kept(), r.carries()), (Status::Out, None, None));
}

/// The browser with the login, made up: it writes into its folder while it has
/// a page, as a real one does, and opens by the real gate.
#[derive(Clone)]
struct Browser { pass: Pass, dir: PathBuf, news: Arc<Mutex<Vec<(u64, News)>>>, open: Arc<Mutex<Vec<u64>>>, opened: Rc<RefCell<Vec<String>>> }
struct Page { turn: u64, of: Browser }
impl View for Page {
    fn go(&self, _: &str) {}
    fn reload(&self) {}
    fn place(&self, _: Option<(i32, i32)>) {}
    fn run(&self, _: u64, _: &str) {}
    fn sleep(&self) {}
    fn scroll(&self, _: [i32; 2]) {}
}
impl Drop for Page { fn drop(&mut self) { self.of.open.lock().unwrap().retain(|t| *t != self.turn) } }
impl Opener for Browser {
    fn home(&self) -> Home { Home::poe() }
    fn open(&self, _: u64, turn: u64, _: isize, url: &str) -> Option<Box<dyn View>> {
        self.opened.borrow_mut().push(url.into());
        // As crates/web does, on its own thread there.
        if !(self.pass.waits() && self.pass.is_open()) {
            self.news.lock().unwrap().extend([(turn, News::Failed), (turn, News::Closed)]);
        } else {
            std::fs::create_dir_all(self.dir.join("web")).unwrap();
            std::fs::write(self.dir.join("web/Cookies"), "made-up browser cookies").unwrap();
            self.open.lock().unwrap().push(turn);
        }
        Some(Box::new(Page { turn, of: self.clone() }))
    }
    fn later(&self, what: Box<dyn FnOnce() + Send>) { what() }
}
impl Browser {
    fn new(r: &Rig) -> Browser { Browser { pass: r.login.pass(), dir: r.dir.clone(), news: Arc::default(), open: Arc::default(), opened: Rc::default() } }
    /// What a sign-out does to the windows on the folder: each says it closed.
    fn swept(&self) { for t in self.open.lock().unwrap().drain(..) { self.news.lock().unwrap().push((t, News::Closed)) } }
    fn hear(&self, t: &mut Tab, now: Instant) {
        let news = std::mem::take(&mut *self.news.lock().unwrap());
        for (turn, n) in news { t.heard(self, turn, n, now); }
    }
}
type Said = Rc<RefCell<Vec<String>>>;
fn tab(b: &Browser, url: &str, now: Instant, said: &Said) -> Tab {
    let said = said.clone();
    Tab::new(b, Where { id: 1, turns: 0, frame: 9, seen: true, open: true }, url, Rc::new(move |w| said.borrow_mut().push(w)), now)
}
fn shown() -> Ask { Ask::Place(Some(Placed { at: [0, 0, 8, 6], cuts: vec![] })) }

#[test]
fn a_sign_out_with_the_tool_open_leaves_nothing() {
    for url in TRADES {
        for live in [false, true] {
            let r = signed_in("tool");
            let (b, now, said) = (Browser::new(&r), Instant::now(), Said::default());
            let mut t = tab(&b, url, now, &said);
            t.ask(&b, shown(), now);
            // The tool is closed and its live search goes on.
            if live {
                t.ask(&b, Ask::Run { call: 1, code: SCRIPTS[0].into() }, now);
                t.ask(&b, Ask::Place(None), now);
                t.tool(&b, false, now);
                assert!(t.page().is_some());
            }
            r.login.sign_out().unwrap();
            b.swept();
            assert!(!r.dir.join("web").exists() && !r.dir.join("login.bin").exists());
            b.hear(&mut t, now);
            // Looked at, it is a visitor's page. A live search is over, and its icon with it.
            assert_eq!((t.page().is_some(), b.opened.borrow().len()), (!live, if live { 1 } else { 2 }));
            // On screen too: the icon says it runs from the moment it is opened.
            assert_eq!(said.borrow().iter().filter(|w| w.contains(sites::OVER)).count(), 1);
            assert_eq!((r.login.status(), r.kept(), r.carries(), r.dir.join("web").exists()), (Status::Out, None, None, !live));
        }
    }
}
#[test]
fn an_unfinished_sign_out_keeps_the_tool_shut() {
    for url in TRADES {
        let r = signed_in("tool-stuck");
        let (b, now, said) = (Browser::new(&r), Instant::now(), Said::default());
        let mut t = tab(&b, url, now, &said);
        t.ask(&b, shown(), now);
        let lock = r.dir.join("web/locked");
        std::fs::write(&lock, "").unwrap();
        assert!(r.login.sign_out().is_err());
        b.swept();
        b.hear(&mut t, now);
        b.hear(&mut t, now);
        assert!(!t.page().is_some() && said.borrow().iter().any(|w| w.contains("did-fail-load")));
        // "Reload" in the tool once the file is free.
        std::fs::remove_file(&lock).unwrap();
        t.ask(&b, Ask::Reload, now);
        assert!(t.page().is_some() && b.news.lock().unwrap().is_empty());
        assert_eq!(r.login.status(), Status::Out);
    }
}
