//! Today's page in a browser tab ("Open in Browser" at the icon, `--listen`).
//! The port and who may use it: crates/tab. Here is what a tab is served with,
//! and what the overlay does with its words. Nothing of it is there until a tab
//! is opened.
use crate::host::{Host, Present, Word, lock};
use crate::{paths, updates};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};
use woke_pages::log::Goes;
use woke_pages::{Pages, Part, Said};
use woke_settings::merge::merge;
use woke_setup::Keys;
use woke_tab::settings::{Saved, Theirs, may_ask_from_afar, names_new_paths};
use woke_tab::{Answer, App, Ask, Line, Listen, Options, Say, Server};

/// How long it stays with no tab: a reload, or the PC waking up, isn't the end.
const IDLE: Duration = Duration::from_secs(60);
/// Other devices can reach it: the icon has a link for them.
static FROM_AFAR: AtomicBool = AtomicBool::new(false);
pub fn from_afar() -> bool { FROM_AFAR.load(Relaxed) }

struct Open { id: u64, /** On another device. */ afar: bool, say: Say }
#[derive(Default)]
pub struct Tabs {
    server: Mutex<Option<Server>>,
    listen: Mutex<Option<Listen>>,
    lines: Mutex<Vec<Open>>,
    theirs: Mutex<Theirs>,
    count: AtomicU64,
    /// The tab that was clicked last, if the overlay wasn't since: items go
    /// there. 0 is none.
    front: AtomicU64,
    /// When a tab last went that wasn't the one used last. It comes back by
    /// itself (a change of games), and says it's used, as every page does at first.
    behind: Mutex<Option<Instant>>,
    /// Another program had the port, so the browser takes it for another site.
    moved: AtomicBool,
}
impl Tabs {
    pub fn say(&self, words: &str) { for l in &*lock(&self.lines) { (l.say)(words.into()) } }
    /// Only to those on this PC.
    pub fn say_here(&self, words: &str) { for l in lock(&self.lines).iter().filter(|l| !l.afar) { (l.say)(words.into()) } }
    /// The settings changed in the app. As they are now, asked for here: the tabs hear of
    /// two changes in the order they were made.
    pub fn changed(&self, setup: &woke_setup::Setup) {
        let none = lock(&self.lines).is_empty();
        if none { return }
        let mut theirs = lock(&self.theirs);
        self.tell(&mut theirs, &setup.settings());
    }
    fn tell(&self, theirs: &mut Theirs, now: &Value) {
        for id in theirs.all() { if let Some(text) = theirs.news(id, now) { self.say_to(id, &woke_pages::tell::changed(&text)) } }
    }
    fn say_to(&self, id: u64, words: &str) { for l in lock(&self.lines).iter().filter(|l| l.id == id) { (l.say)(words.into()) } }
    pub fn overlay_used(&self) { self.front.store(0, Relaxed) }
    /// For the tab that was used last. False: the overlay was, or none is there.
    pub fn takes(&self, words: impl FnOnce() -> String) -> bool {
        let front = self.front.load(Relaxed);
        if front == 0 { return false }
        let lines = lock(&self.lines);
        let Some(l) = lines.iter().find(|l| l.id == front) else { return false };
        (l.say)(words());
        true
    }
    /// The game changed. Off the window's thread.
    pub fn renew(&self) { if let Some(s) = &*lock(&self.server) { s.renew() } }
    fn gone(&self, id: u64) {
        let mut lines = lock(&self.lines);
        lines.retain(|l| l.id != id);
        drop(lines);
        if self.front.compare_exchange(id, 0, Relaxed, Relaxed).is_err() { *lock(&self.behind) = Some(Instant::now()) }
        lock(&self.theirs).went(id);
    }
}

/// What a tab's calls are answered by.
struct Asked { host: Present, afar: bool }
impl Asked {
    fn refused(&self, op: &str, args: &Value) -> Option<String> {
        if !self.afar { return None }
        let known = || self.host.0.upgrade().map(|h| h.setup.settings());
        let ok = may_ask_from_afar(op) && known().is_some_and(|s| !names_new_paths(args, &s));
        (!ok).then(|| "Only on the PC that runs the app".into())
    }
}
impl Part for Asked {
    fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> { self.refused(op, args).map(Err).or_else(|| self.host.answer(op, args)) }
    fn answer_text(&self, op: &str, args: &Value) -> Option<Result<String, String>> { self.refused(op, args).map(Err).or_else(|| self.host.answer_text(op, args)) }
    fn event(&self, name: &str, payload: &Value) -> bool {
        // Which log to follow, and the keys: the overlay's own page says that.
        name == "CLIENT->MAIN::update-host-config" || self.host.event(name, payload)
    }
    fn flush(&self, within: Duration) -> bool { self.host.flush(within) }
}

/// What the tabs are served with.
struct Page { host: Weak<Host>, files: Arc<Pages> }
impl App for Page {
    fn ask(&self, ask: Ask) -> Answer {
        if ask.path == "/config" && let Some(host) = self.host.upgrade() {
            let now = host.setup.settings();
            let mut theirs = lock(&host.tabs().theirs);
            // The other tabs may not have heard of the last change yet.
            host.tabs().tell(&mut theirs, &now);
            theirs.load(now.clone());
            drop(theirs);
            let notice = host.setup.notice().or(host.tabs().moved.load(Relaxed).then_some("port-busy"));
            let body = json!({ "version": updates::version(), "updater": updates::state(), "contents": now.to_string(), "configNotice": notice });
            return Answer { status: 200, headers: vec!["content-type: application/json".into()], body: body.to_string().into_bytes() }
        }
        let got = self.files.ask(&woke_pages::Ask { method: ask.method, path: ask.path, headers: ask.headers, body: ask.body });
        Answer { status: got.status, headers: got.headers, body: got.body }
    }
    fn line(&self, say: Say, afar: bool) -> Box<dyn Line> {
        let Some(host) = self.host.upgrade() else { return Box::new(Nobody) };
        let id = host.tabs().count.fetch_add(1, Relaxed) + 1;
        // Its own calls: two tabs count theirs from the same number.
        let to = say.clone();
        let pages = served(&host, afar, move |words| to(words));
        say(pages.log.so_far(if afar { Goes::Anywhere } else { Goes::ThisPc }));
        lock(&host.tabs().theirs).came(id);
        lock(&host.tabs().lines).push(Open { id, afar, say });
        let behind = lock(&host.tabs().behind).take().is_some_and(|t| t.elapsed() < Duration::from_secs(10));
        Box::new(Tab { id, host: self.host.clone(), pages, afar, behind })
    }
}
/// The last tab went a while ago.
impl Drop for Page { fn drop(&mut self) { if let Some(h) = self.host.upgrade() { h.tabs_gone() } } }
struct Nobody;
impl Line for Nobody { fn hear(&mut self, _: &str) {} }
struct Tab { id: u64, host: Weak<Host>, pages: Arc<Pages>, /** On another device. */ afar: bool, /** It came back, and wasn't the one used last. */ behind: bool }
impl Line for Tab {
    fn hear(&mut self, words: &str) {
        // Only the page inside the app speaks through the script put before it.
        if !words.starts_with('{') { return }
        let Some(host) = self.host.upgrade() else { return };
        let said = self.pages.hear(words);
        // It came back by itself, so it holds older settings, and nobody knows which.
        if matches!(said, Said::Ready) { self.catch_up(&host) }
        match said {
            Said::Ready if std::mem::take(&mut self.behind) => {}
            Said::Ready => host.tabs().front.store(self.id, Relaxed),
            Said::Save { value, text, temporary, quiet, had, from, .. } => {
                let now = host.setup.settings();
                // What would be saved: a path that changed here meanwhile is still in its copy, and no change of its own.
                let asks = had.as_ref().filter(|had| **had != *now).map(|had| merge(from.as_ref().unwrap_or(had), &value, &now));
                if self.afar && names_new_paths(asks.as_ref().unwrap_or(&value), &now) {
                    host.tell(Word::Log("tab: another device may not change a file or program in the settings".into()));
                    return self.bring_up(&host, &mut lock(&host.tabs().theirs))
                }
                let mut theirs = lock(&host.tabs().theirs);
                let keys = if self.afar { Keys::Stay("another device may not turn it on") } else if !theirs.is_current(self.id) { Keys::Stay("this tab is from before the app started again") } else { Keys::AsSaid };
                // Settings of its own that it couldn't bring up to date: they don't go over the real ones.
                if temporary {
                    drop(theirs);
                    if let Some(saved) = host.setup.save_from(&text, true, quiet, keys) && quiet { host.tabs().say(&woke_pages::tell::changed(&saved.to_string())) }
                    return
                }
                let Some(had) = had.map(Arc::new).or_else(|| theirs.last(self.id)) else {
                    self.bring_up(&host, &mut theirs);
                    return host.tell(Word::Log("tab: it didn't say what its settings were made from. It has the ones of now, its change wasn't saved.".into()))
                };
                let (value, text, altered) = match host.setup.allowed(&value, keys) { Some(v) => { let t = v.to_string(); (v, t, true) } None => (value, text, false) };
                // Nothing crossed it: as it is. `from` differs from `had` only until its first save.
                let since = from.filter(|_| *had != *host.setup.settings()).map_or_else(|| had.clone(), Arc::new);
                host.setup.save_since(&since, &value);
                // Then every tab hears what it lacks of them, this one first.
                let now = host.setup.settings();
                if let Some(back) = theirs.saved(self.id, Saved { value, text: &text, had: &had, quiet, altered }, &now) { host.tabs().say_to(self.id, &woke_pages::tell::changed(&back)) }
                host.tabs().tell(&mut theirs, &now);
                drop(theirs);
                host.tell_setup();
            }
            said @ (Said::StashSearch(_) | Said::Chat { .. } | Said::Quit | Said::Restart) => host.tell(Word::Page(said)),
            _ => {}
        }
    }
}
impl Tab {
    /// Not one that loaded the settings in this run: it gets them as they are now.
    fn catch_up(&self, host: &Host) {
        let mut theirs = lock(&host.tabs().theirs);
        if !theirs.is_current(self.id) { self.bring_up(host, &mut theirs) }
    }
    fn bring_up(&self, host: &Host, theirs: &mut Theirs) {
        let now = host.setup.settings();
        host.tabs().tell(theirs, &now);
        theirs.catch_up(self.id, now.clone());
        host.tabs().say_to(self.id, &woke_pages::tell::changed(&now.to_string()));
    }
}
impl Drop for Tab { fn drop(&mut self) { if let Some(h) = self.host.upgrade() { h.tabs().gone(self.id) } } }

fn served(host: &Arc<Host>, afar: bool, say: impl Fn(String) + Send + Sync + 'static) -> Arc<Pages> {
    let kept = host.setup.clone();
    let parts: [Arc<dyn Part>; 1] = [Arc::new(Asked { host: Present(Arc::downgrade(host)), afar })];
    let (poe2, client) = host.played();
    host.pages(poe2, client, move || kept.settings().to_string(), &parts, say)
}

fn start(host: &Arc<Host>) -> Result<Server, String> {
    let listen = lock(&host.tabs().listen).clone();
    let of = Arc::downgrade(host);
    let make = move || -> Arc<dyn App> {
        match of.upgrade() { Some(h) => Arc::new(Page { host: of.clone(), files: served(&h, false, |_| {}) }), None => Arc::new(Closed) }
    };
    let s = Server::start(Options { listen, key_file: paths::kept().join("browser-tab.key"), make: Arc::new(make), idle: IDLE }).map_err(|e| e.to_string())?;
    host.tabs().moved.store(s.moved, Relaxed);
    if s.moved { host.tell(Word::Log(format!("tab: port {} is in use, so a tab's looks start anew", woke_tab::PORT))) }
    host.tell(Word::Log(format!("tab: listening on port {}", s.port())));
    Ok(s)
}
struct Closed;
impl App for Closed {
    fn ask(&self, _: Ask) -> Answer { Answer { status: 503, ..Default::default() } }
    fn line(&self, _: Say, _: bool) -> Box<dyn Line> { Box::new(Nobody) }
}

/// None of these on the window's thread.
impl Host {
    pub fn open_tab(self: &Arc<Self>) {
        let mut now = lock(&self.tabs().server);
        let mut link = now.as_ref().and_then(Server::link);
        if link.is_none() {
            // Its port is free once it's gone.
            drop(now.take());
            match start(self) {
                Ok(s) => { link = s.link(); *now = Some(s) }
                Err(e) => { self.tell(Word::Log(format!("tab: {e}"))); return crate::tray::say("Can't open it in the browser", &format!("Windows gave no port for it: {e}")) }
            }
        }
        if let Some(link) = link && let Err(e) = woke_pages::desk::Desk::open_link(&woke_pages::desk::Windows, &link) { crate::tray::say("Can't open the browser", &e) }
    }
    /// `--listen`: from the start on, and as long as the app runs.
    pub fn listen(self: &Arc<Self>, args: &[String]) {
        let Some(asked) = Listen::of(args) else { return };
        let failed = |e: String| { self.tell(Word::Log(format!("tab: {e}"))); crate::tray::say("The browser tab can't be reached", &e) };
        let listen = match asked { Ok(l) => l, Err(e) => return failed(e) };
        FROM_AFAR.store(!listen.ip.is_loopback(), Relaxed);
        let mut now = lock(&self.tabs().server);
        let port = listen.port;
        *lock(&self.tabs().listen) = Some(listen);
        match start(self) { Ok(s) => *now = Some(s), Err(e) => failed(format!("Port {port}: {e}")) }
    }
    /// A link for a phone or another PC, to the clipboard.
    pub fn copy_tab_link(&self) {
        let link = lock(&self.tabs().server).as_ref().and_then(Server::link_from_afar);
        let copied = link.ok_or("No other device can reach this PC.".to_string()).and_then(|l| woke_pages::desk::Desk::copy(&woke_pages::desk::Windows, &l));
        match copied {
            Ok(()) => crate::tray::say("Link copied", "Open it on the other device in the next 10 minutes. Whoever opens it sees your settings, and can search, trade and chat as you."),
            Err(e) => crate::tray::say("No link", &e),
        }
    }
}
