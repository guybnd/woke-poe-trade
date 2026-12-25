//! pathofexile.com inside a tool, in the browser that has the login: a window
//! of that browser in the tool's own frame. The rules are in crates/pages
//! (`signed.rs`); this does them with the real browser. The tool's page gets
//! the site's news and the answers of three scripts, and never the login.
use crate::{Pass, Signin};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_net::cookies::SESSION;
use woke_pages::signed::{self, Flow, Goes, Home, News};
use woke_pages::windows::{Keys, Sites, Ways, dress, heard, run, scroll_to, scrolled, sleep, wake};
use woke_web::{Browser, Event, Extra, Mouth, Options, Place, is_asleep, is_visible, page, read_login};

/// The sites in the tools' window, on its thread.
pub fn sites(keys: Keys, signed: Box<dyn signed::Opener>, seen: bool, say: impl Fn(String) + 'static) -> Option<Rc<Sites>> {
    let all = Sites::new(page::stage()?, keys, signed, seen, say);
    let it = Rc::downgrade(&all);
    page::follow(Some(Rc::new(move || if let Some(all) = it.upgrade() { all.moved() })));
    Some(all)
}

thread_local! {
    /// Of this thread's window.
    static FLOW: RefCell<Option<Rc<RefCell<Flow>>>> = const { RefCell::new(None) };
}

/// Opens them for one tools' window.
pub struct Opener {
    pub login: Signin,
    pub home: Home,
    /// Whose cookie it is, "https://www.pathofexile.com".
    pub site: String,
    /// The browser's folder, `Disk::browser`.
    pub data: PathBuf,
    pub keys: Keys,
    /// The tools' own window: all news goes over its thread.
    pub mouth: Mouth,
    pub log: Arc<dyn Fn(String) + Send + Sync>,
    /// `signed::CLOSES`, but for a test.
    pub closes: Duration,
    /// `site` is a page of this PC in a test, which nobody has a login for.
    pub stand_in: bool,
}
impl signed::Opener for Opener {
    fn closes(&self) -> Duration { self.closes }
    fn home(&self) -> Home { self.home.clone() }
    fn later(&self, what: Box<dyn FnOnce() + Send>) { self.mouth.later(what) }
    fn open(&self, id: u64, turn: u64, frame: isize, url: &str) -> Option<Box<dyn signed::View>> {
        let mouth = self.mouth.clone();
        let tell = move |news: News| mouth.later(move || heard(id, turn, news));
        let pass = self.login.pass();
        let options = Options { title: String::new(), url: url.into(), place: Place::Inside { parent: frame }, data: self.data.clone(), new_windows_here: false, login: None, own: None };
        let (held, on_it) = (self.keys.held.clone(), tell.clone());
        let keys = Keys { ours: self.keys.ours.clone(), held: Arc::new(move |id, on| { held(id, on); on_it(News::Held(on)) }) };
        let (home, site, words) = (self.home.clone(), self.site.clone(), tell.clone());
        let gate: Arc<dyn woke_web::Gate> = if self.stand_in { Arc::new(Open) } else { Arc::new(Door { pass: pass.clone(), site: self.site.clone() }) };
        let fill = move |c: &_, v: &_| {
            let flow = Rc::new(RefCell::new(Flow::new(home.clone())));
            FLOW.with(|f| *f.borrow_mut() = Some(flow.clone()));
            let (steps, links) = (flow.clone(), words.clone());
            let goes = move |chain, url: &str| {
                let mut flow = steps.borrow_mut();
                let to = flow.step(chain, url, Instant::now());
                if to == Goes::Away { links(News::Away(flow.leaves(url))) }
                to == Goes::Here
            };
            let (at, tells, readable) = (words.clone(), home.clone(), words.clone());
            let arrived = move |v: &_, url: &str, new| {
                let told = tells.told(url);
                at(News::Abroad(!tells.has(url) && told != url));
                if told == url { at(News::At(told)) }
                if !flow.borrow_mut().arrived(url, new) { return }
                let pass = pass.clone();
                // Whose it is only the site can say, and that takes a while.
                let _ = read_login(v, &site, SESSION, move |value| {
                    let pass = pass.clone();
                    std::thread::spawn(move || pass.offer(value));
                });
            };
            let say: woke_pages::windows::Say = Rc::new(move |w| words(News::Say(w)));
            dress(c, v, &keys, Ways { id, say, goes: Box::new(goes), arrived: Box::new(arrived), ready: Box::new(move || readable(News::Ready)), told: Box::new(move |url| home.told(url)) })
        };
        let log = self.log.clone();
        let news = tell.clone();
        let opened = Browser::open_with(options, Extra { gate: Some(gate), fill: Some(Box::new(fill)) }, move |e| match e {
            Event::Failed(why) => {
                log(format!("the trade site in a tool: {why}"));
                news(if why == woke_web::PAGE_ENDED { News::Again } else { News::Failed })
            }
            Event::Uneasy(why) => log(format!("the trade site in a tool: {why}")),
            Event::Closed { cleanly } => {
                FLOW.with(|f| f.borrow_mut().take());
                if !cleanly { log("the trade site in a tool had to be ended".into()) }
                news(News::Closed)
            }
            _ => {}
        });
        match opened {
            Ok(browser) => Some(Box::new(View { id, browser, tell: Arc::new(tell), home: self.home.clone(), log: self.log.clone() })),
            Err(e) => { (self.log)(format!("the trade site in a tool: {e}")); None }
        }
    }
}

struct View { id: u64, browser: Browser, tell: Arc<dyn Fn(News) + Send + Sync>, home: Home, log: Arc<dyn Fn(String) + Send + Sync> }
impl signed::View for View {
    fn go(&self, url: &str) {
        self.browser.page(|_, v| { sent(); wake(v) });
        self.browser.go(url)
    }
    fn reload(&self) { self.browser.page(|_, v| { wake(v); let _ = unsafe { v.Reload() }; }) }
    fn back(&self) { self.browser.page(|_, v| { wake(v); let _ = unsafe { v.GoBack() }; }) }
    fn forward(&self) { self.browser.page(|_, v| { wake(v); let _ = unsafe { v.GoForward() }; }) }
    fn place(&self, size: Option<(i32, i32)>) {
        if let Some((w, h)) = size { self.browser.size(w, h) }
        let log = self.log.clone();
        self.browser.page(move |c, v| {
            if size.is_some() {
                if !is_visible(c) && is_asleep(v) { log(format!("{IT}, back in sight: it slept until now")) }
                wake(v)
            }
            let _ = unsafe { c.SetIsVisible(size.is_some()) };
        })
    }
    fn scroll(&self, to: [i32; 2]) { self.browser.page(move |_, v| scroll_to(v, to)) }
    fn run(&self, call: u64, code: &str) {
        let (id, code, tell, home) = (self.id, code.to_string(), self.tell.clone(), self.home.clone());
        self.browser.page(move |_, v| {
            wake(v);
            // On the way of a sign-in it is someone else's page.
            let there = woke_web::address(v).is_ok_and(|url| home.has(&url));
            let say = move |w| tell(News::Answer(call, w));
            if !there { return say(woke_pages::sites::failed(id, call, "Not on this page")) }
            let say: woke_pages::windows::Say = Rc::new(say);
            if let Err(e) = unsafe { run(id, call, v, &code, say.clone()) } { say(woke_pages::sites::failed(id, call, &e.message())) }
        })
    }
    fn sleep(&self) {
        let (log, tell) = (self.log.clone(), self.tell.clone());
        self.browser.page(move |c, v| {
            // Only a hidden page may.
            let was = is_visible(c);
            if was { let _ = unsafe { c.SetIsVisible(false) }; }
            log(format!("{IT}, out of sight: asked to sleep{}", if was { ", though it still counted as shown" } else { "" }));
            // Asked first: a script wakes a page that sleeps.
            let page = v.clone();
            scrolled(v, move |at| {
                if let Some(at) = at { tell(News::Scrolled(at)) }
                sleep(&page, move |r| {
                    log(format!("{IT}, out of sight: {}", match &r { Ok(true) => "asleep".into(), Ok(false) => "the browser won't let it sleep".into(), Err(e) => format!("it can't sleep: {e}") }));
                    tell(News::Slept(r == Ok(true)))
                })
            })
        })
    }
    fn moved(&self) { self.browser.page(|c, _| { let _ = unsafe { c.NotifyParentWindowPositionChanged() }; }) }
}
/// In the app's log.
const IT: &str = "the trade site in a tool";
fn sent() { if let Some(f) = FLOW.with(|f| f.borrow().clone()) { f.borrow_mut().sent() } }

/// No login is ever behind it.
struct Open;
impl woke_web::Gate for Open {
    fn waits(&self) -> bool { true }
    fn is_open(&self) -> bool { true }
}

/// A `Pass` for windows on this site, "https://www.pathofexile.com": the browser has the app's login there.
pub struct Door { pub pass: Pass, pub site: String }
impl woke_web::Gate for Door {
    fn waits(&self) -> bool { self.pass.waits() }
    fn is_open(&self) -> bool { self.pass.is_open() }
    fn kept(&self) -> Option<woke_web::Kept> { self.pass.kept().map(|s| woke_web::Kept { site: self.site.clone(), domain: crate::wide(&self.site), name: SESSION.into(), value: s.expose().into() }) }
    fn is_nobodys(&self, value: String) -> bool { self.pass.is_nobodys(value) }
}
