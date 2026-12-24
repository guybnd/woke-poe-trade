//! The two browser windows and the login they give the client: signing in to
//! pathofexile.com, and the trade site beside a price check. Neither exists
//! until it's asked for.
use crate::paths;
use crate::platform::{self, Cmd, Rect};
use futures::StreamExt;
use futures::channel::mpsc::{UnboundedSender, unbounded};
use gpui::{AppContext as _, Context, EventEmitter};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use woke_net::Client;
use woke_net::cookies::{SESSION, Secret};
use woke_net::session::Account;
use woke_panel::SignIn;
use woke_web::{Browser, Event, Options, Place, vault};

const SITE: &str = "https://www.pathofexile.com";
/// A sign-in window left open this long is closed.
const PATIENCE: Duration = Duration::from_secs(30 * 60);

fn login_file() -> PathBuf { paths::kept().join("login.bin") }
/// Both windows share it, so the trade site is signed in too.
fn data_folder() -> PathBuf { paths::kept().join("web") }

/// The client's calls go with the kept login.
pub fn give_login(client: &Client) {
    if let Some(kept) = vault::load(&login_file()).and_then(Secret::new) { client.set_session(Some(&kept)) }
}
/// Forgets the login: the kept one, and all the browser window kept.
pub fn sign_out() -> std::io::Result<()> {
    vault::forget(&login_file())?;
    match std::fs::remove_dir_all(data_folder()) { Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e), _ => Ok(()) }
}

/// The player's switches, as today's app starts: the browser ones off, the circle on. There is no
/// settings screen yet: `settings.json` in the app's own folder has them.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings { pub builtin_browser: bool, pub stash_reader: bool, /** The circle on the checked item. */ pub circle: bool }
impl Default for Settings {
    fn default() -> Settings { Settings { builtin_browser: false, stash_reader: false, circle: true } }
}
impl Settings {
    pub fn read() -> Settings {
        std::fs::read(paths::kept().join("settings.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }
}

struct Window { id: u64, browser: Browser }

pub enum WebEvent {
    /// The sign-in that was asked for ended.
    SignIn(SignIn),
    Log(String),
}

pub struct Web {
    pub settings: Settings,
    client: Option<Client>,
    trade: Option<Window>,
    login: Option<Window>,
    signing_in: Arc<AtomicBool>,
    /// The site is being asked whose a cookie is, and one that came meanwhile.
    asking: bool,
    next: Option<String>,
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
        Web { settings: Settings::read(), client: None, trade: None, login: None, signing_in: Arc::default(), asking: false, next: None, tell, count: 0 }
    }
    /// What the panel draws by.
    pub fn for_panel(&self) -> woke_panel::Web {
        woke_panel::Web { builtin: self.settings.builtin_browser, signs_in: self.settings.stash_reader, signing_in: self.signing_in.clone() }
    }

    /// The game's client: from here on its calls go with the kept login.
    pub fn connected(&mut self, client: &Client) {
        give_login(client);
        self.client = Some(client.clone());
    }
    /// The game closed.
    pub fn game_gone(&mut self) {
        (self.trade, self.login, self.client) = (None, None, None);
        self.signing_in.store(false, Ordering::Relaxed);
    }

    fn open(&mut self, options: Options) -> Option<Window> {
        self.count += 1;
        let (id, tell) = (self.count, self.tell.clone());
        let browser = Browser::open(options, move |e| { let _ = tell.unbounded_send((id, e)); }).ok()?;
        Some(Window { id, browser })
    }

    // ---- the trade site beside a check ----

    pub fn browse(&mut self, url: &str, at: Rect) {
        if let Some(w) = &self.trade {
            w.browser.go(url);
            w.browser.show(true);
            return w.browser.focus();
        }
        self.trade = self.open(Options {
            title: "Trade".into(), url: url.into(), place: Place::At { x: at.x, y: at.y, w: at.w, h: at.h }, data: data_folder(), new_windows_here: false, login: None, own: None
        });
    }
    pub fn close_trade(&mut self) { self.trade = None }
    /// Out of the way while the game is played; back with the check it belongs to.
    pub fn show_trade(&self, on: bool) {
        if let Some(w) = &self.trade { w.browser.show(on) }
    }

    // ---- signing in ----

    pub fn sign_in(&mut self, cx: &mut Context<Self>) {
        if let Some(w) = &self.login { return w.browser.focus() }
        let Some(client) = self.client.clone() else { return };
        if self.signing_in.swap(true, Ordering::Relaxed) { return }
        // The login may be good, and the site just gave no pass.
        let asked = cx.background_spawn(async move { client.account().wait() });
        cx.spawn(async move |this, cx| {
            let account = asked.await;
            let _ = this.update(cx, |this, cx| {
                if matches!(account, Ok(Account::In(_))) { return this.sign_in_over(SignIn::Already, cx) }
                this.login = this.open(Options {
                    title: "Sign in to pathofexile.com".into(), url: format!("{SITE}/login"), place: Place::Middle { w: 520, h: 760 },
                    data: data_folder(), new_windows_here: true, login: Some((SITE.into(), SESSION.into())), own: None
                });
                let Some(id) = this.login.as_ref().map(|w| w.id) else { return this.sign_in_over(SignIn::No, cx) };
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(PATIENCE).await;
                    let _ = this.update(cx, |this, _| if this.login.as_ref().is_some_and(|w| w.id == id) { if let Some(w) = &this.login { w.browser.close() } });
                }).detach();
            });
        }).detach();
    }
    fn sign_in_over(&mut self, how: SignIn, cx: &mut Context<Self>) {
        self.signing_in.store(false, Ordering::Relaxed);
        cx.emit(WebEvent::SignIn(how));
    }

    /// The site's cookie on one of its pages. A visitor has one too, so the site is asked whose it is.
    fn try_login(&mut self, id: u64, value: String, cx: &mut Context<Self>) {
        if self.asking { self.next = Some(value); return }
        let (Some(client), Some(secret)) = (self.client.clone(), Secret::new(value)) else { return };
        self.asking = true;
        let before = client.session();
        client.set_session(Some(&secret));
        let asked = { let c = client.clone(); cx.background_spawn(async move { c.account().wait() }) };
        cx.spawn(async move |this, cx| {
            let account = asked.await;
            let _ = this.update(cx, |this, cx| {
                this.asking = false;
                let next = this.next.take();
                if !matches!(account, Ok(Account::In(_))) {
                    client.set_session(before.as_ref());
                    if let Some(value) = next { this.try_login(id, value, cx) }
                    return;
                }
                // The site may have given a newer one with its answer.
                let kept = client.session().unwrap_or(secret);
                if let Err(e) = vault::save(&login_file(), kept.expose()) { cx.emit(WebEvent::Log(format!("the login isn't kept: {e}"))) }
                if this.login.as_ref().is_some_and(|w| w.id == id) {
                    this.login = None;
                    this.sign_in_over(SignIn::Done, cx);
                }
            });
        }).detach();
    }

    fn heard(&mut self, id: u64, e: Event, cx: &mut Context<Self>) {
        let mine = |w: &Option<Window>| w.as_ref().is_some_and(|w| w.id == id);
        let is_login = mine(&self.login);
        match e {
            Event::Opened { window } => {
                // Ours, so having it in front doesn't put the overlay away.
                let slot = if is_login { &self.login } else { &self.trade };
                if let Some(w) = slot.as_ref().filter(|w| w.id == id) {
                    platform::send(Cmd::Friend(window));
                    w.browser.focus();
                }
            }
            Event::Started { .. } | Event::Said(_) | Event::Link(_) => {}
            Event::Login(value) => if is_login { self.try_login(id, value, cx) },
            Event::Failed(e) => cx.emit(WebEvent::Log(format!("browser window: {e}"))),
            Event::Closed { cleanly } => {
                if !cleanly { cx.emit(WebEvent::Log("a browser window had to be ended".into())) }
                if is_login {
                    self.login = None;
                    self.sign_in_over(SignIn::No, cx);
                } else if mine(&self.trade) { self.trade = None }
            }
        }
    }
}
