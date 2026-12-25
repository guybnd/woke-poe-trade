//! The trade site beside a price check, and the app's one login: crates/signin
//! keeps it, and what is here passes its news to the overlay.
use crate::paths;
use crate::platform::{self, Cmd, Rect};
use futures::StreamExt;
use futures::channel::mpsc::{UnboundedSender, unbounded};
use gpui::{Context, EventEmitter};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, Ordering};
use woke_net::Client;
use woke_net::http::Transport;
use woke_panel::SignIn;
use woke_signin::{Ended, Signin, Status};
use woke_web::{Browser, Event, Extra, Options, Place};

/// The sign-in window has it too, so the trade site is signed in as well.
pub fn data_folder() -> PathBuf { paths::kept().join("web") }

/// A browser an earlier run left behind would hold the login: it ends with this start.
pub fn end_left() {
    woke_base::spawn("last run's browsers", || for data in [paths::kept().join("tools"), data_folder()] {
        let n = woke_web::end_left(&data);
        if n > 0 { crate::faults::note(&format!("{n} browser processes of an earlier run had stayed behind, ended")) }
    });
}

static NEWS: Mutex<Vec<UnboundedSender<woke_signin::Event>>> = Mutex::new(vec![]);
/// The login, one for the whole run: every client and page gets its connection
/// from here. Made when first asked for.
pub fn login() -> Result<Signin, String> {
    static LOGIN: OnceLock<Result<Signin, String>> = OnceLock::new();
    LOGIN.get_or_init(|| woke_signin::pc(paths::kept(), |e| {
        NEWS.lock().unwrap_or_else(|e| e.into_inner()).retain(|to| to.unbounded_send(e.clone()).is_ok())
    })).clone()
}
/// A note about the login that waited is still true.
pub fn still_so(note: &str) -> bool { note == woke_signin::FINISHES_LATER || login().is_ok_and(|l| if note == woke_signin::NOT_DELETED { l.status() == Status::Out } else { l.status().note() == Some(note) }) }
pub fn connection() -> Result<Arc<dyn Transport>, String> { login().map(|l| l.transport()) }

/// The player's switches (`Overlay::apply_settings` keeps them), as today's app starts: the browser off, the circle on.
#[derive(Clone, Copy)]
pub struct Settings { pub builtin_browser: bool, pub stash_reader: bool, /** The circle on the checked item. */ pub circle: bool }
impl Default for Settings {
    fn default() -> Settings { Settings { builtin_browser: false, stash_reader: false, circle: true } }
}

struct Window { id: u64, browser: Browser }

pub enum WebEvent {
    /// The sign-in that was asked for ended.
    SignIn(SignIn),
    /// Words for the player: the site has ended the login, or a sign-out isn't finished.
    Note(&'static str),
    /// Nobody is signed in: the tools' browser drops what it has of the site too.
    SignedOut,
    Log(String),
}

pub struct Web {
    pub settings: Settings,
    client: Option<Client>,
    trade: Option<Window>,
    /// Asked for while something of ours has to stay on top: it opens after that.
    waits: Option<(String, Rect)>,
    signing_in: Arc<AtomicBool>,
    tell: UnboundedSender<(u64, Event)>,
    count: u64,
}
impl EventEmitter<WebEvent> for Web {}

impl Web {
    pub fn new(cx: &mut Context<Self>) -> Web {
        let (tell, mut heard) = unbounded();
        cx.spawn(async move |this, cx| while let Some((id, e)) = heard.next().await {
            if this.update(cx, |this: &mut Web, cx| this.heard(id, e, cx)).is_err() { break }
        }).detach();
        let (to, mut news) = unbounded();
        NEWS.lock().unwrap_or_else(|e| e.into_inner()).push(to);
        cx.spawn(async move |this, cx| while let Some(e) = news.next().await {
            if this.update(cx, |this: &mut Web, cx| this.news(e, cx)).is_err() { break }
        }).detach();
        Web { settings: Settings::default(), client: None, trade: None, waits: None, signing_in: Arc::default(), tell, count: 0 }
    }
    /// What the panel draws by.
    pub fn for_panel(&self) -> woke_panel::Web {
        woke_panel::Web { builtin: self.settings.builtin_browser, signs_in: self.settings.stash_reader, signing_in: self.signing_in.clone() }
    }

    /// The game's client, made on `connection()`. The kept login is looked at once.
    pub fn connected(&mut self, client: &Client) {
        self.client = Some(client.clone());
        if let Ok(login) = login() && login.status() == Status::Kept { woke_base::spawn("sign-in", move || login.check()); }
    }
    /// The game closed.
    pub fn game_gone(&mut self) {
        (self.trade, self.waits, self.client) = (None, None, None);
        if self.signing_in.load(Ordering::Relaxed) && let Ok(login) = login() { login.close() }
    }

    fn open(&mut self, options: Options) -> Option<Window> {
        self.count += 1;
        let (id, tell) = (self.count, self.tell.clone());
        // Not onto what an unfinished sign-out left: it would open with the last login.
        let gate = login().inspect_err(|e| crate::faults::note(&format!("browser window: {e}"))).ok()?.pass();
        let gate = woke_signin::tool::Door { pass: gate, site: "https://www.pathofexile.com".into() };
        let browser = Browser::open_with(options, Extra { gate: Some(Arc::new(gate)), fill: None }, move |e| { let _ = tell.unbounded_send((id, e)); }).ok()?;
        Some(Window { id, browser })
    }

    // ---- the trade site beside a check ----

    /// `seen`: nothing has to stay over it. Else it waits for `show_trade`.
    pub fn browse(&mut self, url: &str, at: Rect, seen: bool) {
        self.waits = None;
        if !seen { self.waits = Some((url.into(), at)); return }
        if let Some(w) = &self.trade {
            w.browser.go(url);
            w.browser.show(true);
            return w.browser.focus();
        }
        self.trade = self.open(Options {
            title: "Trade".into(), url: url.into(), place: Place::At { x: at.x, y: at.y, w: at.w, h: at.h }, data: data_folder(), new_windows_here: false, login: None, own: None
        });
    }
    pub fn close_trade(&mut self) { (self.trade, self.waits) = (None, None) }
    pub fn has_trade(&self) -> bool { self.trade.is_some() || self.waits.is_some() }
    /// Out of the way while the game is played; back with the check it belongs to.
    pub fn show_trade(&mut self, on: bool) {
        if on && let Some((url, at)) = self.waits.take() { return self.browse(&url, at, true) }
        if let Some(w) = &self.trade { w.browser.show(on) }
    }

    // ---- signing in ----

    pub fn sign_in(&mut self, cx: &mut Context<Self>) {
        let login = match login() { Ok(l) => l, Err(e) => { cx.emit(WebEvent::Log(format!("sign in: {e}"))); return cx.emit(WebEvent::SignIn(SignIn::No)) } };
        // Asked again: only the window comes to the front.
        if self.signing_in.swap(true, Ordering::Relaxed) { return login.start(|_| ()) }
        let (tell, over) = futures::channel::oneshot::channel();
        login.start(move |how| { let _ = tell.send(how); });
        cx.spawn(async move |this, cx| {
            let how = over.await;
            let _ = this.update(cx, |this, cx| {
                this.signing_in.store(false, Ordering::Relaxed);
                if let Ok(Ended::Failed(e)) = &how { cx.emit(WebEvent::Log(format!("sign in: {e}"))) }
                cx.emit(WebEvent::SignIn(match how { Ok(Ended::Already(_)) => SignIn::Already, Ok(Ended::Done(_) | Ended::Unsure) => SignIn::Done, _ => SignIn::No }));
            });
        }).detach();
    }
    fn news(&mut self, e: woke_signin::Event, cx: &mut Context<Self>) {
        match e {
            // Ours, so having it in front doesn't put the overlay away.
            woke_signin::Event::Window(window) => platform::send(Cmd::Friend(window)),
            woke_signin::Event::Note(words) => cx.emit(WebEvent::Note(words)),
            woke_signin::Event::Log(line) => cx.emit(WebEvent::Log(line)),
            woke_signin::Event::Changed => {
                // Listings kept from before have the travel passes of before.
                if let Some(c) = &self.client { c.clear_trade_cache() }
                let Ok(status) = login().map(|l| l.status()) else { return };
                if let Some(words) = status.note() { cx.emit(WebEvent::Note(words)) }
                if status == woke_signin::Status::Out { cx.emit(WebEvent::SignedOut) }
            }
        }
    }

    fn heard(&mut self, id: u64, e: Event, cx: &mut Context<Self>) {
        let Some(w) = self.trade.as_ref().filter(|w| w.id == id) else { return };
        match e {
            Event::Opened { window } => {
                platform::send(Cmd::Friend(window));
                w.browser.focus();
            }
            Event::Link(url) => { let _ = woke_pages::desk::Desk::open_link(&woke_pages::desk::Windows, &url); }
            Event::Failed(e) | Event::Uneasy(e) => cx.emit(WebEvent::Log(format!("browser window: {e}"))),
            Event::Closed { cleanly } => {
                self.trade = None;
                if !cleanly { cx.emit(WebEvent::Log("a browser window had to be ended".into())) }
            }
            _ => {}
        }
    }
}
