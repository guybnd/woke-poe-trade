//! The tools that aren't native yet: one browser window over the game with
//! today's own windows in it. Its page stays loaded, unseen, with none open.
use crate::asked::{Asked, Next, OPENS};
use crate::game_actions::{self, Give, Hand, Page, Waiting, give};
use crate::held::{Due, Held};
use crate::host::{Desk, Host, NATIVE};
use crate::life::{self, Holds, Keep, Resting, Then};
use crate::paths;
use crate::platform::{self, Cmd, Rect};
use crate::renew::{self, Renew};
use futures::StreamExt;
use futures::channel::mpsc::{UnboundedSender, unbounded};
use gpui::{App, AppContext, Context, EventEmitter};
use serde_json::Value;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};
use woke_dock::Shared;
use woke_pages::signed;
use woke_pages::sites::{self, Placed, Site};
use woke_pages::tell::flush;
use woke_pages::windows::{Keys, Pressed, Sites};
use woke_pages::{Said, tell};
use woke_settings::opens::{Opens, opens};
use woke_settings::page_needs;
use woke_window::site;
use woke_signin::tool::Opener;
use woke_web::{Browser, Event, Options, page};

pub use woke_settings::opens::PAGES as READY;
/// Nothing of it is ever on the browser window: drawn here, or an icon over the game only.
fn no_window(kind: &str) -> bool { NATIVE.contains(&kind) || matches!(opens(kind), Opens::Native | Opens::Search | Opens::Settings) }
/// The one a kept browser draws unseen after launch.
const TRIED: &str = "woke-session-analytics";
/// An item can be for a look only, with the game still in front.
fn with_overlay(words: &str) -> bool { !words.contains("\"focusOverlay\":false") }
/// `near`: the game or the overlay is in front, not another program.
fn focus(on: bool, near: bool) -> String { tell::focus(on, !on && near, false) }

thread_local! {
    /// Other sites shown inside a tool, on the browser window's own thread.
    static SITES: RefCell<Option<Rc<Sites>>> = const { RefCell::new(None) };
    /// The window is on screen, as the sites on it were last told.
    static SEEN: Cell<bool> = const { Cell::new(false) };
    /// The site of a native window that has the keyboard.
    static HOLDS: Cell<Option<u64>> = const { Cell::new(None) };
}
/// The overlay's key, those the page wants, and those of each site of a native window: they work on a site too.
type SiteKeys = (String, Vec<String>, BTreeMap<u64, Vec<String>>);
static SITE_KEYS: Mutex<SiteKeys> = Mutex::new((String::new(), vec![], BTreeMap::new()));
fn site_keys() -> std::sync::MutexGuard<'static, SiteKeys> { SITE_KEYS.lock().unwrap_or_else(|e| e.into_inner()) }
fn is_ours(p: Pressed) -> Option<String> {
    use windows::Win32::UI::Input::KeyboardAndMouse::{MOD_ALT, MOD_CONTROL, MOD_SHIFT};
    let of = site_keys();
    ["Escape", "Ctrl + W", of.0.as_str()].into_iter().chain(of.1.iter().map(String::as_str))
        .chain(HOLDS.get().and_then(|id| of.2.get(&id)).into_iter().flatten().map(String::as_str))
        .find(|k| platform::parse_keys(k).is_some_and(|(m, key)| key == p.key && (m.contains(MOD_CONTROL), m.contains(MOD_SHIFT), m.contains(MOD_ALT)) == (p.ctrl, p.shift, p.alt)))
        .map(Into::into)
}
/// While one has it, native windows in front still lie over this one. One that goes says nothing of that itself.
fn holds(id: u64, on: bool) {
    if on { HOLDS.set(Some(id)) } else if HOLDS.get() == Some(id) { HOLDS.set(None) } else { return }
    page::own_keys(on)
}
/// To the native windows, from the browser window's own thread.
type Back = Arc<dyn Fn(u64, sites::Heard) + Send + Sync>;
fn show_site(ask: Site, back: &Back) {
    match &ask.ask {
        sites::Ask::Keys(keys) => { site_keys().2.insert(ask.id, keys.clone()); return }
        sites::Ask::Shut => { site_keys().2.remove(&ask.id); }
        _ => {}
    }
    if matches!(ask.ask, sites::Ask::Open(_) | sites::Ask::Shut | sites::Ask::Place(None)) { holds(ask.id, false) }
    // Made with nothing borrowed: Windows may call back meanwhile.
    let all = SITES.with(|s| s.borrow().clone()).or_else(|| {
        if ask.ask == sites::Ask::Shut { return None }
        let made = (|| {
            let keys = Keys { ours: Arc::new(is_ours), held: Arc::new(|id, on| sites::HOLDER.heard(id, on, || platform::send(Cmd::SiteKey(on.then(|| site_keys().0.clone()))))) };
            // The trade site is the only one shown signed in, by the browser that has the login.
            let signed: Box<dyn signed::Opener> = match crate::web::login() {
                Ok(login) => Box::new(Opener { closes: signed::CLOSES, login, home: stand_in().map_or_else(signed::Home::poe, |s| signed::Home::of(&[&s])), stand_in: stand_in().is_some(), site: stand_in().unwrap_or("https://www.pathofexile.com".into()), data: crate::web::data_folder(), keys: keys.clone(), mouth: page::mouth()?, log: Arc::new(|line| crate::faults::note(&line)) }),
                Err(_) => Box::new(signed::Never),
            };
            let back = back.clone();
            woke_signin::tool::sites(keys, signed, SEEN.get(), move |w| match sites::ours(&w) {
                Some((id, Some(heard))) => {
                    if let sites::Heard::Held(on) = heard { holds(id, on) }
                    back(id, heard)
                }
                Some((_, None)) => {}
                None => page::say(&w),
            })
        })();
        SITES.with(|s| s.replace(made.clone()));
        made
    });
    if let Some(all) = all { all.hear(ask) }
}
/// In a test, `WOKE_TRADE_SITE`: a page of this PC in the trade site's place, to time and try what is shown by the browser that has the login.
fn stand_in() -> Option<String> { std::env::var("WOKE_TRADE_SITE").ok().filter(|s| woke_home::is_test() && s.strip_prefix("http://127.0.0.1:").is_some_and(|port| port.parse::<u16>().is_ok())) }
/// The number a native window's site has for its tool: it counts as open with any window of that kind.
fn tool_of(site: u64) -> i64 { -(site as i64) }
/// Told in the order of the window's own commands, on its thread.
fn sites_seen(w: &Browser, on: bool) { w.mouth().later(move || { SEEN.set(on); if let Some(all) = SITES.with(|s| s.borrow().clone()) { all.seen(on) } }) }
/// A login made in a tool by an earlier build is in this browser: the site is
/// shown by the other one now, so nothing of it belongs here.
fn forget_login(w: &Browser, for_sites: bool) {
    let forget = |v: &_| {
        let told = |n| if n > 0 { crate::faults::note(&format!("tools: {n} old cookies of the trade site dropped")) };
        if let Err(e) = woke_pages::windows::forget(v, signed::Home::poe(), told) { crate::faults::note(&format!("tools: the trade site's old cookies: {}", e.message())) }
    };
    // No page of its own: a site's does it.
    if for_sites { w.mouth().later(move || woke_pages::windows::once_there(forget)) } else { w.page(move |_, v| forget(v)) }
}
fn rest_sites() { if let Some(all) = SITES.with(|s| s.borrow().clone()) { all.rest() } }
fn drop_sites() { if HOLDS.take().is_some() { page::own_keys(false) } if let Some(all) = SITES.with(|s| s.borrow_mut().take()) { all.clear() } }

pub enum ToolsEvent {
    /// Escape, or the overlay's own key.
    ToGame,
    /// Escape on the window for sites, with none of them focused.
    Escape,
    /// The settings hold what a tool changed.
    Changed,
    /// Everything the page held is in the settings now.
    Saved,
    /// For the overlay or the game: a price check, a line of chat, a window of our own.
    Asked(Said),
    /// The dock's icons and cards that a page keeps, also with no tool open.
    Dock(Value),
    /// The browser is there, for the sites of native windows.
    SitesReady,
    /// Of one of those.
    Site(u64, sites::Heard),
    Link(String),
    /// The browser takes a while to start: what it is for. None once it's there.
    Slow(Option<String>),
    /// No tool was open for a while: the page gave back what it could.
    Quiet,
    Log(String),
}
/// With no tool open for this long, memory counts for more than how fast the next one opens.
const LEAN: Duration = Duration::from_secs(30);
/// After the start, once the page has drawn its unseen tool: what loading left behind goes at once.
/// Left to itself the engine goes through all of it twice in the next half minute, and again at `LEAN`.
const LEAN_AT_START: Duration = Duration::from_secs(8);
/// A closed tool's garbage goes this long after it, with none open and with
/// another one still in use: opening one after the other isn't held up.
const TIDY: [Duration; 2] = [Duration::from_secs(3), Duration::from_secs(10)];
/// A whisper that comes while the new one loads is heard, once (testing/e2e/alert-sounds.spec.ts).
const FRESH: bool = true;
fn may_swap() -> bool { std::env::var("WOKE_FRESH").map_or(FRESH, |v| v == "1") }
/// Asked whether a new page may take its place, it had this long to answer.
const ANSWERS: Duration = Duration::from_secs(10);
/// So long the platform's thread has to give the overlay the keyboard back.
const GIVES_BACK: Duration = Duration::from_millis(150);
/// It holds something a new one couldn't know: asked again after this long.
const ASK_AGAIN: Duration = Duration::from_secs(120);
/// `life::ENDS`; `WOKE_PAGE_ENDS` in seconds, for one run.
fn ends() -> Duration { std::env::var("WOKE_PAGE_ENDS").ok().and_then(|s| s.parse().ok()).map_or(life::ENDS, Duration::from_secs) }
/// `Keep`, as `WOKE_BROWSER` says for one run.
fn keep(needed: bool) -> Keep { Keep::of(std::env::var("WOKE_BROWSER").ok().as_deref(), needed) }
enum Heard { /** The page loads, and asks for the settings to start with. */ Loads(Sender<String>), Said(Said), Site(u64, sites::Heard), Web(Event), /** From the game, whichever page is loaded. */ Hand(Hand), /** It was asked, and this much time is over. `u64`: which asking. */ Due(u64, Due) }

struct Window { id: u64, browser: Browser, desk: Arc<Desk>, held: Held, shown: Vec<String>, /** It holds sites of native windows and no page of ours: a browser runs in it once one needs that, and the trade site has its own. */ for_sites: bool }

pub struct Tools {
    settings: Shared,
    /// A live search runs: its page may not sleep, or its hits come to nobody.
    live: bool,
    window: Option<Window>,
    /// To open or shut once the page's own settings are in.
    todo: Vec<(i64, bool)>,
    /// Items and keys from the game for a page that isn't there yet.
    hands: Waiting,
    seen: bool,
    /// The game or the overlay is in front.
    near: bool,
    rect: Rect,
    host: Arc<Host>,
    tell: UnboundedSender<(u64, Heard)>,
    count: u64,
    keep: Keep,
    /// The app is up, for the game that is played: a page that is needed runs.
    up: bool,
    /// What needs the page, as it was last logged.
    said: String,
    /// The last tool shut then, or a site in a native window was last used.
    shut_at: Instant,
    /// No tool is open, and the page has every setting as it is here.
    resting: bool,
    rests: u64,
    /// How often the wait for its end began.
    ends_nth: u64,
    /// The browser's window, for Windows.
    hwnd: isize,
    /// The overlay was to take the keyboard back from it then.
    gives_back: Option<Instant>,
    /// And how often the page held something when it was to go.
    asks: u64,
    /// A tool closed whose garbage is still there, and how often the wait for it began.
    litter: bool,
    waits: u64,
    /// A tool showed since the page last gave back what it could.
    used: bool,
    /// One was opened on this page, and whether that was before it was last weighed.
    visited: bool,
    weighed: bool,
    /// This page gave back once what loading left behind.
    cleared: bool,
    /// What the page held at its start, in MB.
    at_start: Option<f64>,
    /// When a tool was opened that hasn't drawn yet.
    opened: Option<Instant>,
    /// The tool a browser just started draws unseen: the first one you open comes as quickly as the next.
    trying: Option<i64>,
    /// The loot filter's window, in real pixels from the game's corner.
    front: Vec<[i32; 4]>,
    /// What lies in front whoever has the keyboard.
    over: Vec<[i32; 4]>,
    /// Sites in native windows: where they are, and whether the page's own tools are away.
    own: (Vec<Placed>, bool),
    /// One of them is read (a live search), and goes with this page.
    /// When the browser broke, the last few minutes.
    ends: Vec<Instant>,
    /// The other game runs now: the window ends once the page's last changes are in.
    leaving: Option<u64>,
    /// And a new one starts then.
    starts: bool,
    /// The game is closed. The page stays, and works on.
    gone: bool,
    /// A box of the page's own is up, with a tool or without.
    boxed: bool,
    asked: Asked,
    /// A new page for a window that stays empty.
    renew: Renew,
    /// The page was asked for what it holds and hasn't said anything since: which asking that is.
    silent: Cell<Option<u64>>,
    askings: Cell<u64>,
    clock: gpui::BackgroundExecutor,
}
impl EventEmitter<ToolsEvent> for Tools {}

impl Tools {
    pub fn new(settings: Shared, host: Arc<Host>, cx: &mut Context<Self>) -> Tools {
        let (tell, mut heard) = unbounded();
        cx.spawn(async move |this, cx| while let Some((id, h)) = heard.next().await {
            if this.update(cx, |this: &mut Tools, cx| this.heard(id, h, cx)).is_err() { break }
        }).detach();
        let hands = tell.clone();
        game_actions::on_hand(move |h| { let _ = hands.unbounded_send((0, Heard::Hand(h))); });
        Tools { settings, live: false, window: None, todo: vec![], hands: Waiting::default(), seen: false, near: true, rect: Rect::default(), host, tell, count: 0, keep: keep(true), up: false, said: String::new(), shut_at: Instant::now(), resting: false, rests: 0, ends_nth: 0, hwnd: 0, gives_back: None, asks: 0, litter: false, waits: 0, used: true, visited: false, weighed: true, cleared: false, at_start: None, opened: None, trying: None, front: vec![], over: vec![], own: (vec![], false), ends: vec![], leaving: None, starts: false, gone: false, boxed: false, asked: Asked::default(), renew: Renew::default(), silent: Cell::new(None), askings: Cell::new(0), clock: cx.background_executor().clone() }
    }

    /// Opens or shuts a tool's window.
    pub fn set(&mut self, id: i64, open: bool, cx: &mut Context<Self>) {
        // With the game in front the overlay comes up after this, and takes the keyboard first.
        if open { self.asked.want_keys(Instant::now()) }
        self.seen |= open;
        self.used |= open;
        if open { self.visit() }
        self.opened = open.then(Instant::now);
        if self.leaving.is_some() {
            self.settings.borrow_mut().set_open(id, open);
            self.starts |= open;
            return cx.emit(ToolsEvent::Changed)
        }
        if open { self.make_room(cx) }
        if self.page_is_none() {
            self.settings.borrow_mut().set_open(id, open);
            cx.emit(ToolsEvent::Changed);
            if open {
                self.start(cx);
                self.watch_start(Some(id), cx);
            }
            return
        }
        // On its way up: it starts with this, and has nothing of its own to lose yet.
        if self.window.as_ref().is_some_and(|w| !w.held.ready()) {
            self.settings.borrow_mut().set_open(id, open);
            return cx.emit(ToolsEvent::Changed)
        }
        if self.resting && open {
            self.resting = false;
            let tried = self.trying.take();
            self.settings.borrow_mut().set_open(id, true);
            cx.emit(ToolsEvent::Changed);
            // Its last changes first, without waiting for them: `before` puts them together.
            self.ask();
            self.pass();
            if let Some(w) = &self.window { w.browser.unseen(false, tried.is_some_and(|t| t != id)) }
            if let Some(w) = self.window.as_ref().filter(|_| self.seen) {
                w.browser.say(focus(true, self.near));
                w.browser.show(true);
                sites_seen(&w.browser, true);
                w.browser.focus();
            }
            cx.emit(ToolsEvent::Log(format!("tools: {id} opens the browser window, {}", if self.seen { "shown" } else { "unseen" })));
            return
        }
        // What the page holds comes first: it would be lost under the new settings.
        self.todo.push((id, open));
        self.ask();
    }
    /// The settings changed on the native side. A page at rest works on (the
    /// league, a tool switched off), so it hears of it too. What it holds itself
    /// comes first; the new ones follow once that is in (`Said::Flushed`).
    pub fn told(&self) { if self.window.as_ref().is_some_and(|w| w.for_sites) { self.sites_key() } else { self.ask() } }
    fn ask(&self) {
        // One for sites holds nothing of ours.
        let Some(w) = self.window.as_ref().filter(|w| !w.for_sites) else { return };
        if w.held.ready() { w.browser.say(flush()) } else if self.todo.is_empty() { return }
        if self.silent.get().is_some() { return }
        self.askings.set(self.askings.get() + 1);
        self.silent.set(Some(self.askings.get()));
        self.wait(w.id, self.askings.get(), Due::GoOn);
    }
    /// Nothing waits for ever for a page that hangs.
    fn wait(&self, window: u64, asking: u64, due: Due) {
        let (tell, over) = (self.tell.clone(), self.clock.timer(due.after()));
        self.clock.spawn(async move { over.await; let _ = tell.unbounded_send((window, Heard::Due(asking, due))); }).detach();
    }
    fn overdue(&mut self, asking: u64, due: Due, cx: &mut Context<Self>) {
        if self.silent.get() != Some(asking) || self.leaving.is_some() { return }
        let Some(w) = &self.window else { return };
        let (id, up) = (w.id, w.held.ready());
        match due {
            Due::GoOn => {
                // What it holds is put together with these when it says it.
                let todo = std::mem::take(&mut self.todo);
                if !todo.is_empty() {
                    for (id, open) in todo { self.settings.borrow_mut().set_open(id, open) }
                    cx.emit(ToolsEvent::Changed);
                    cx.emit(ToolsEvent::Log("tools: the page is slow to say what it holds, going on without".into()));
                    self.pass();
                }
            }
            // Asleep it can't answer, and one that still loads was asked nothing.
            _ if !up || self.keep == Keep::Asleep && self.resting => return self.silent.set(None),
            Due::AskAgain => w.browser.say(flush()),
            Due::End => {
                cx.emit(ToolsEvent::Log("tools: the page has said nothing for 40 s, ending it".into()));
                return self.ended(cx)
            }
        }
        if let Some(next) = due.next() { self.wait(id, asking, next) }
    }
    /// The page is gone without having been shut: nothing of it is open, and none of its icons
    /// are true any more (a live search's). Its next one starts with the settings as they are.
    fn ended(&mut self, cx: &mut Context<Self>) {
        self.shut(cx);
        cx.emit(ToolsEvent::Dock(serde_json::json!({ "icons": [] })));
        self.again(cx);
        let open: Vec<i64> = self.settings.borrow().widgets().iter().filter(|w| w["wmWants"] == "show" && !w["wmType"].as_str().is_some_and(no_window)).filter_map(|w| w["wmId"].as_i64()).collect();
        for id in open { self.settings.borrow_mut().set_open(id, false) }
        cx.emit(ToolsEvent::Changed);
    }

    /// A browser starting for the first time can take seconds: the player is told.
    fn watch_start(&self, tool: Option<i64>, cx: &mut Context<Self>) {
        let Some(browser) = self.window.as_ref().map(|w| w.id) else { return };
        let name = {
            let mut s = self.settings.borrow_mut();
            let kind = tool.and_then(|id| s.widget_by_id(id)).and_then(|w| w["wmType"].as_str().map(str::to_string)).unwrap_or_default();
            s.book().tool(&kind).map_or("the tool".to_string(), |t| t.name.to_string())
        };
        cx.spawn(async move |this, cx| {
            let mut wait = Duration::from_millis(700);
            let mut told = false;
            loop {
                cx.background_executor().timer(wait).await;
                wait = Duration::from_millis(100);
                let Ok(over) = this.update(cx, |this, cx| {
                    let over = this.window.as_ref().is_none_or(|w| w.id != browser || w.held.ready());
                    if over && told { cx.emit(ToolsEvent::Slow(None)) }
                    if !over && this.seen { cx.emit(ToolsEvent::Slow(Some(name.clone()))); told = true }
                    over
                }) else { return };
                if over { return }
            }
        }).detach();
    }

    /// The overlay's key, for while the window for sites is in front.
    fn sites_key(&self) {
        site_keys().0 = self.settings.borrow().value["overlayKey"].as_str().unwrap_or_default().into();
        platform::send(Cmd::Sites(self.hwnd, site_keys().0.clone()))
    }
    /// The settings as they are now, to the page.
    fn pass(&mut self) {
        let Some(w) = self.window.as_mut() else { return };
        // All it needs of them: the key that a site hands back.
        if w.for_sites { return self.sites_key() }
        if let Some(t) = w.held.pass(&self.settings.borrow().value) { w.browser.say(tell::changed_after(&t.contents, t.had, t.nth, t.from.as_deref())) }
    }
    /// The app is up: a browser that is kept starts now, unseen.
    pub fn warm(&mut self, cx: &mut Context<Self>) {
        self.gone = false;
        self.up = true;
        if !self.keep.starts(self.any_open()) { return }
        if self.leaving.is_some() { self.starts = true } else if self.page_is_none() { self.make_room(cx); self.start(cx) }
    }
    /// No page of today's app: no window, or one for sites alone.
    fn page_is_none(&self) -> bool { self.window.as_ref().is_none_or(|w| w.for_sites) }
    /// Today's page is wanted where only the one for sites is: that one goes. Its sites open again on the new one.
    fn make_room(&mut self, cx: &mut Context<Self>) {
        if self.window.as_ref().is_some_and(|w| w.for_sites) {
            cx.emit(ToolsEvent::Log("tools: the window for sites goes, a tool of today's page is wanted".into()));
            self.shut(cx)
        }
    }
    /// What is switched on may need the page now with no tool open, or nothing does any more. After
    /// every change of the settings, or of the game.
    pub fn needs(&mut self, cx: &mut Context<Self>) {
        let left = {
            let s = self.settings.borrow();
            page_needs::left(s.game, |k| s.widget_on(k), |id| s.module_on(id), no_window, std::env::var("WOKE_PAGE_DONE").as_deref().unwrap_or(""))
        };
        let now = keep(!left.is_empty());
        let line = match now {
            Keep::Used => "tools: nothing needs the page with no tool open".into(),
            _ => format!("tools: the page is needed with no tool open: {}", left.iter().map(|n| n.id).collect::<Vec<_>>().join(", ")),
        };
        if line != self.said { cx.emit(ToolsEvent::Log(line.clone())); self.said = line }
        if std::mem::replace(&mut self.keep, now) == now {
            // One left open was switched on again: it's there, as its icon says.
            if self.up && now == Keep::Used && self.any_open() {
                if self.leaving.is_some() { self.starts = true } else if self.page_is_none() && !self.worn() { self.make_room(cx); self.start(cx) }
            }
            return
        }
        match now {
            Keep::Loaded if self.up && self.leaving.is_some() => self.starts = true,
            Keep::Loaded if self.up && self.page_is_none() && !self.worn() => { self.make_room(cx); self.start(cx) }
            Keep::Used if self.resting => { self.shut_at = Instant::now(); self.end_soon(cx) }
            _ => {}
        }
    }
    /// No game was found yet: the page starts all the same, as large as the
    /// screen until the game says where it is.
    pub fn before_game(&mut self, cx: &mut Context<Self>) {
        if self.rect.w == 0 { self.rect = crate::platform::screen() }
        self.warm(cx);
        (self.gone, self.near) = (true, false);
    }
    /// It broke too often in the last minutes to be started by itself.
    fn worn(&mut self) -> bool {
        self.ends.retain(|e| e.elapsed().as_secs() < 300);
        self.ends.len() > 3
    }
    /// The browser broke: what it writes down while you play goes on. Not for
    /// ever, if it can't stay up.
    fn again(&mut self, cx: &mut Context<Self>) {
        self.ends.push(Instant::now());
        if self.keep != Keep::Loaded || self.worn() { return }
        cx.emit(ToolsEvent::Log("tools: the browser ended by itself, starting it again".into()));
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(2)).await;
            let _ = this.update(cx, |this, cx| this.warm(cx));
        }).detach();
    }
    /// No tool is open.
    fn rest(&mut self, cx: &mut Context<Self>) {
        if self.keep == Keep::No && !site::any_read(cx) { return self.shut(cx) }
        self.pass();
        (self.resting, self.shut_at) = (true, Instant::now());
        if let Some(w) = self.window.as_mut() { w.shown = vec![] }
        if self.seen && self.keep.waits() {
            self.litter = true;
            self.tidy_soon(cx);
            if let Some(w) = &self.window {
                w.browser.unseen(true, true);
                // The overlay may have come up before this page did: nothing has shown the window yet then, and a
                // native window's site in it would load unseen, with its clicks and keys going to the overlay.
                w.browser.show(true);
                // With the overlay up nothing else tells them.
                sites_seen(&w.browser, !self.own.0.is_empty());
                platform::send(Cmd::Lift)
            }
            if self.keep == Keep::Used { self.end_soon(cx) }
            return cx.emit(ToolsEvent::Log("tools: none open, the browser window waits".into()))
        }
        self.put_away(cx)
    }
    /// The page is used one tool after the other, and its engine collects only
    /// when it runs short: 60 MB lie there on Linux after each tool was open once. Away from the
    /// screen `put_away` sees to it.
    fn tidy_soon(&mut self, cx: &mut Context<Self>) {
        self.waits += 1;
        if !self.litter { return }
        let (nth, open) = (self.waits, self.window.as_ref().is_some_and(|w| !w.shown.is_empty()));
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(TIDY[usize::from(open)]).await;
            let _ = this.update(cx, |this, _| if this.waits == nth && this.seen && let Some(w) = &this.window {
                w.browser.tidy();
                this.litter = false;
            });
        }).detach();
    }
    /// The page is off the screen, and after a while it gives back what it can.
    fn put_away(&mut self, cx: &mut Context<Self>) {
        self.rests += 1;
        if let Some(w) = &self.window {
            w.browser.unseen(false, true);
            w.browser.rest(self.keep == Keep::Asleep && !self.live && !site::any_read(cx));
            sites_seen(&w.browser, false);
        }
        if self.keep == Keep::Used { self.end_soon(cx) }
        if !self.used && self.weighed {
            // Only the overlay was open. Low memory again, with nothing to clear.
            if let Some(w) = &self.window { w.browser.lean(false) }
            return self.quiet_soon(cx)
        }
        cx.emit(ToolsEvent::Log("tools: none open, the browser window rests".into()));
        let (nap, keep, at_start) = (self.rests, self.keep, !std::mem::replace(&mut self.cleared, true) && !self.visited);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(if keep == Keep::Minute { Duration::from_secs(60) } else if at_start { LEAN_AT_START } else { LEAN }).await;
            let still = |this: &gpui::WeakEntity<Self>, cx: &mut gpui::AsyncApp| this.update(cx, |this, _| (this.resting && this.rests == nap).then_some(this.count)).ok().flatten();
            let Some(page) = still(&this, cx) else { return };
            // Which of the ways it goes depends on what it holds.
            let holds = if keep == Keep::Loaded { cx.background_spawn(async { crate::memory::page() }).await } else { 0. };
            if still(&this, cx) != Some(page) { return }
            let asked = this.update(cx, |this, cx| {
                this.used = false;
                cx.emit(ToolsEvent::Quiet);
                if keep == Keep::Minute && !site::any_read(cx) { this.shut(cx); return false }
                match life::resting(this.keep, this.visited, holds, this.at_start, may_swap()) {
                    Resting::Swap => { this.weighed = false; this.ask_fresh(); true }
                    Resting::Leave => { if let Some(w) = &this.window { w.browser.lean(false) } false }
                    Resting::Clear => { this.clear(); false }
                }
            });
            if asked.unwrap_or(true) {
                // It holds something, or doesn't answer: it stays, so it is cleared after all.
                cx.background_executor().timer(ANSWERS).await;
                if still(&this, cx) != Some(page) { return }
                let _ = this.update(cx, |this, _| if this.leaving.is_none() { this.clear() });
            }
            // A page that took a used one's place is as new as the first was, whose weight is known: nothing to
            // find out, and that would be over a minute into the game.
            if this.update(cx, |this, _| { let known = !this.visited && this.at_start.is_some(); if known { this.weighed = true } known }).unwrap_or(true) { return }
            cx.background_executor().timer(Duration::from_secs(30)).await;
            if !this.update(cx, |this, _| this.rests == nap && (this.resting || this.window.is_none())).unwrap_or(false) { return }
            let (memory, page) = cx.background_spawn(async { crate::memory::weigh() }).await;
            let _ = this.update(cx, |this, cx| {
                cx.emit(ToolsEvent::Log(format!("memory with no tool open: {memory}")));
                if this.rests == nap && this.resting { this.weigh(page) }
            });
        }).detach();
    }
    /// Native windows may have been used all the same: what the app itself holds for them goes.
    fn quiet_soon(&self, cx: &mut Context<Self>) {
        let nap = self.rests;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(LEAN).await;
            let _ = this.update(cx, |this, cx| if this.rests == nap && !this.seen { cx.emit(ToolsEvent::Quiet) });
        }).detach();
    }
    /// The page lets go of all it can.
    fn clear(&self) {
        gpui::wakes::count("the page gives back memory");
        if let Some(w) = &self.window { w.browser.lean(true) }
    }
    /// Nothing needs the page: it goes some time after its last use, once it holds nothing. The overlay
    /// may stay open all the while; opening it is no use of the page.
    fn end_soon(&mut self, cx: &mut Context<Self>) {
        self.ends_nth += 1;
        let (nth, wait) = (self.ends_nth, life::ends_in(ends(), self.shut_at.elapsed()));
        cx.spawn(async move |this, cx| {
            let mut wait = wait;
            loop {
                cx.background_executor().timer(wait).await;
                let Ok(Some(next)) = this.update(cx, |this, cx| (this.ends_nth == nth && this.ends()).then(|| match life::then(ends(), this.shut_at.elapsed()) {
                    Then::Wait(left) => left,
                    // With no page there is nobody to ask, and nothing it could hold.
                    Then::Ask(again) => { if this.page_is_none() { this.fresh(None, cx) } else { this.ask_fresh() } again }
                })) else { return };
                wait = next;
            }
        }).detach();
    }
    /// Nothing is in the way of its end but what it may hold.
    fn ends(&self) -> bool { self.keep == Keep::Used && self.resting && self.leaving.is_none() }
    fn may_end(&self) -> bool { self.ends() && matches!(life::then(ends(), self.shut_at.elapsed()), Then::Ask(_)) }
    /// A site stands in a native window, or waits in one that is open. One that was left in a tool since shut counts for nothing: it loads again.
    fn site_open(&self, cx: &App) -> bool {
        let s = self.settings.borrow();
        !self.own.0.is_empty() || site::there(cx).into_iter().any(|kind| s.widget_on(kind) && s.widgets().iter().any(|w| w["wmType"] == kind && w["wmWants"] == "show"))
    }
    fn visit(&mut self) { (self.visited, self.weighed) = (true, false) }
    /// What the tools of this page left in it stays in it. A new page holds a
    /// third, so with none open it takes the old one's place, in a browser of
    /// its own: a page loaded again would get the same process back. `WOKE_FRESH=1`
    /// or 0 says so for one run, to measure.
    fn weigh(&mut self, page: f64) {
        if !self.visited { self.at_start = Some(self.at_start.map_or(page, |m| m.min(page))) }
        self.weighed = !self.visited || self.keep != Keep::Loaded || !life::worth_a_new_one(page, self.at_start) || !may_swap();
        if !self.weighed { self.ask_fresh() }
    }
    fn ask_fresh(&self) {
        if let Some(w) = self.window.as_ref().filter(|w| w.held.ready()) { w.browser.say(tell::fresh()) }
    }
    /// The page's answer. The way of [`Self::change_game`]: its last changes are
    /// saved first, and a tool opened meanwhile opens on the new one.
    fn fresh(&mut self, holds: Option<String>, cx: &mut Context<Self>) {
        if let Some(kind) = self.renew.waits().map(str::to_string) { return self.stuck(&kind, holds, cx) }
        if !self.resting || self.trying.is_some() || self.leaving.is_some() { return }
        let ends = self.may_end();
        // A new page only takes the old one's place out of sight.
        if !ends && (self.seen || self.weighed || self.keep != Keep::Loaded) { return }
        let holds = Holds { page: holds, live: self.live || site::any_read(cx), boxed: self.boxed, site: ends && self.site_open(cx) };
        let Some(why) = holds.why() else {
            cx.emit(ToolsEvent::Log(if ends { "tools: nothing needs the page any more, it ends" } else { "tools: a new page takes this one's place" }.into()));
            self.starts = !ends;
            // If the keyboard is still on it, Windows would pick who has it next: the game, under an open overlay.
            if ends && self.seen { platform::send(Cmd::FrontFrom(self.hwnd)) }
            return self.change_game(cx)
        };
        cx.emit(ToolsEvent::Log(format!("tools: {}, this one holds {why}", if ends { "the page doesn't end yet" } else { "no new page yet" })));
        // `end_soon` asks again. What holds it uses it: its time counts from there.
        if ends { self.shut_at = Instant::now(); return }
        self.asks += 1;
        let (nap, nth) = (self.rests, self.asks);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(ASK_AGAIN).await;
            let _ = this.update(cx, |this, _| if this.resting && this.rests == nap && this.asks == nth { this.ask_fresh() });
        }).detach();
    }

    /// A tool's window stays empty, and the page tried what it can. A new page is the
    /// last step, with what is open now open again on it: not while this one holds
    /// something, and not again soon after ([`Renew`]).
    fn stuck(&mut self, kind: &str, holds: Option<String>, cx: &mut Context<Self>) {
        if !self.seen || self.resting || self.trying.is_some() || self.leaving.is_some() || !self.is_open(kind) { return self.renew.over(kind) }
        let holds = Holds { page: holds, live: self.live || site::any_read(cx), boxed: self.boxed, site: !self.own.0.is_empty() };
        match self.renew.stuck(kind, holds.why(), Instant::now()) {
            renew::Do::NewPage => {
                cx.emit(ToolsEvent::Log(format!("tools: the page is loaded anew, {kind} stayed empty")));
                self.starts = true;
                self.change_game(cx)
            }
            renew::Do::AskAgain => cx.spawn(async move |this, cx| {
                cx.background_executor().timer(renew::ASK_AGAIN).await;
                let _ = this.update(cx, |this, _| if this.renew.waits().is_some() { this.ask_fresh() });
            }).detach(),
            renew::Do::No(why) => cx.emit(ToolsEvent::Log(format!("tools: {kind} stays empty, no new page: {why}"))),
        }
    }
    fn is_open(&self, kind: &str) -> bool { self.settings.borrow().widgets().iter().any(|w| w["wmType"] == kind && w["wmWants"] == "show") }

    fn try_out(&mut self, cx: &mut Context<Self>) {
        let with_tool = {
            let mut s = self.settings.borrow_mut();
            let was = s.value.clone();
            s.widget(TRIED)["wmId"].as_i64().filter(|_| !no_window(TRIED)).map(|id| { s.set_open(id, true); (id, std::mem::replace(&mut s.value, was)) })
        };
        let (Some((id, value)), Some(w)) = (with_tool, self.window.as_mut()) else { return self.rest(cx) };
        (self.resting, self.used, self.trying) = (true, true, Some(id));
        w.browser.unseen(true, true);
        let t = w.held.put(value);
        w.browser.say(tell::changed_after(&t.contents, t.had, t.nth, t.from.as_deref()));
        w.browser.show(true);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(1500)).await;
            let _ = this.update(cx, |this, cx| if this.trying.take().is_some() {
                this.ask();
                this.rest(cx);
            });
        }).detach();
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        self.cleared = false;
        woke_pages::desk::changed();
        let s = self.settings.borrow();
        let key = s.value["overlayKey"].as_str().filter(|k| !k.is_empty());
        let (desk, own) = self.host.serve(key);
        let pages = desk.pages.clone();
        *site_keys() = (key.unwrap_or_default().into(), vec![], BTreeMap::new());
        (self.boxed, self.used) = (false, true);
        // One opened while the browser before this one was ending.
        self.visited = self.any_open();
        self.weighed = !self.visited;
        let for_sites = self.keep.for_sites(self.visited, self.hands.any(Instant::now()));
        self.count += 1;
        let (id, tell, r) = (self.count, self.tell.clone(), self.rect);
        let asks = tell.clone();
        // Every load asks, on a thread of its own. Behind what an earlier page still said.
        self.host.serves(move || {
            let (give, get) = channel();
            asks.unbounded_send((id, Heard::Loads(give))).ok()?;
            get.recv_timeout(Duration::from_secs(5)).ok()
        });
        let sites_say = tell.clone();
        let back: Back = Arc::new(move |site, heard| { let _ = sites_say.unbounded_send((id, Heard::Site(site, heard))); });
        let options = Options::tools(&paths::kept(), [r.x, r.y, r.w, r.h], own);
        let options = if for_sites { options.alone() } else { options };
        let browser = Browser::open(options, move |e| {
            let heard = match e {
                // Its first word: one that loaded anew, by itself or after a crash, knows none of its sites.
                Event::Said(words) if words == r#"!{"line":true}"# => { drop_sites(); pages.hear(&words); return }
                Event::Said(words) => match pages.hear(&words) {
                    Said::Nothing => return,
                    // At once: what a page asked for before the overlay hung is too late once it answers.
                    Said::OpenOverlay => return crate::platform::open_overlay_now(),
                    Said::Site(ask) => return show_site(ask, &back),
                    Said::PanelKeys(keys) => { site_keys().1 = keys; return }
                    said => {
                        if let Said::HostConfig(c) = &said { site_keys().0 = c["overlayKey"].as_str().unwrap_or_default().into() }
                        if let Said::Showing { spots, .. } = &said { page::spots(spots.as_deref()) }
                        Heard::Said(said)
                    }
                },
                Event::Lean => return rest_sites(),
                Event::Ending => return drop_sites(),
                e => Heard::Web(e),
            };
            let _ = tell.unbounded_send((id, heard));
        });
        match browser {
            Ok(browser) => {
                forget_login(&browser, for_sites);
                browser.under(self.front.clone());
                browser.under_always(self.over.clone());
                self.stand_own(&browser);
                if !for_sites { self.host.speaks(browser.mouth()) }
                self.window = Some(Window { id, browser, desk, held: Held::new(s.value.clone()), shown: vec![], for_sites });
                drop(s);
                if for_sites { self.up_for_sites(cx) }
            }
            Err(e) => cx.emit(ToolsEvent::Log(format!("tools: {e}"))),
        }
    }
    /// There is no page to wait for: what a site asks of the window from here on, it does once it is there.
    fn up_for_sites(&mut self, cx: &mut Context<Self>) {
        cx.emit(ToolsEvent::Log("tools: a window for sites opens, without today's page".into()));
        if let Some(w) = self.window.as_mut() { w.held.up(); }
        cx.emit(ToolsEvent::SitesReady);
        self.rest(cx)
    }
    /// Without a browser now, the next one does it as it starts.
    pub fn signed_out(&self) { if let Some(w) = &self.window { forget_login(&w.browser, w.for_sites) } }
    pub fn shut(&mut self, cx: &mut Context<Self>) {
        if let Some(w) = self.window.take() { self.host.rest(&w.desk); site::gone_all(cx) }
        self.silent.set(None);
        (self.todo, self.hands, self.resting, self.trying, self.leaving, self.starts, self.boxed) = (vec![], Waiting::default(), false, None, None, false, false);
    }
    /// The game closed. The page works on, as in today's app: price history and
    /// its alerts, whispers and live searches, a session that ends. What it
    /// changed so far is saved now.
    pub fn leave(&mut self, cx: &mut Context<Self>) {
        (self.gone, self.near) = (true, false);
        self.show(false, cx);
        self.ask();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            let _ = this.update(cx, |this, _| if this.gone && let Some(w) = &this.window { w.browser.lean(true) });
        }).detach();
    }
    /// The other game runs: the page is for one. What it changed in its last
    /// seconds is saved first; `warm` starts the new one, after this one ended.
    pub fn other_game(&mut self, cx: &mut Context<Self>) {
        self.up = false;
        self.change_game(cx)
    }
    /// This page goes, its last changes saved; a new one starts if one is wanted (`starts`).
    fn change_game(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.window.as_ref().filter(|w| w.held.ready()).map(|w| w.id) else { return self.shut(cx) };
        if self.leaving.replace(id).is_some() { return }
        // Nothing of ours to save.
        if self.page_is_none() { return self.changed_game(cx) }
        self.ask();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(500)).await;
            let _ = this.update(cx, |this, cx| if this.leaving == Some(id) { this.changed_game(cx) });
        }).detach();
    }
    fn changed_game(&mut self, cx: &mut Context<Self>) {
        let (starts, hands) = (self.starts, std::mem::take(&mut self.hands));
        self.shut(cx);
        self.hands = hands;
        if starts { return self.start(cx) }
        // It ended, and no other game's took its place: its icons aren't true any more.
        if self.up { cx.emit(ToolsEvent::Dock(serde_json::json!({ "icons": [] }))) }
    }

    /// The native windows that lie in front while the overlay has the keyboard.
    pub fn under(&mut self, front: Vec<[i32; 4]>) {
        if self.front == front { return }
        if let Some(w) = &self.window { w.browser.under(front.clone()) }
        self.front = front;
    }
    /// What lies in front of them with the keyboard on the page too.
    pub fn under_always(&mut self, over: Vec<[i32; 4]>) {
        if self.over == over { return }
        if let Some(w) = &self.window { w.browser.under_always(over.clone()) }
        self.over = over;
    }
    /// The sites of native windows, where those are drawn: this window shows there too.
    /// `away`: the page's own tools aren't on screen, a price check is up.
    pub fn own(&mut self, at: Vec<Placed>, away: bool) {
        let now = (at, away);
        if self.own == now { return }
        let first = self.own.0.is_empty() && !now.0.is_empty();
        // Until now one was looked at.
        if !self.own.0.is_empty() { self.shut_at = Instant::now() }
        // The last site went with the keyboard on it: nothing in that window hears Escape any more.
        if self.seen && self.resting && !self.own.0.is_empty() && now.0.is_empty() {
            platform::send(Cmd::FrontFrom(self.hwnd));
            self.gives_back = Some(Instant::now())
        }
        self.own = now;
        let Some(w) = &self.window else { return };
        self.stand_own(&w.browser);
        // At rest it was told that nothing on it is.
        if self.seen && !self.own.0.is_empty() {
            // The overlay opened with a site in it: its place takes clicks from here on, not after `stand_by`'s wait.
            if first && self.resting && self.keep.waits() && self.trying.is_none() { return self.stand_up() }
            sites_seen(&w.browser, true);
            self.on_top(first)
        }
    }
    /// Its window is on screen, or has a site in a native window now: it belongs over the overlay's.
    /// `tell`: to the log, once it had time to, whether the site is really there.
    fn on_top(&self, tell: bool) {
        platform::send(Cmd::Lift);
        let Some(w) = self.window.as_ref().filter(|_| tell && !self.own.0.is_empty()) else { return };
        let (clock, mouth) = (self.clock.clone(), w.browser.mouth());
        self.clock.spawn(async move {
            clock.timer(Duration::from_secs(1)).await;
            mouth.later(|| if let Some(line) = page::told(platform::overlay()) { platform::log(format!("a site in a native window: the overlay is {}, {line}", if platform::now().open { "open" } else { "shut" })) });
        }).detach();
    }
    fn stand_own(&self, browser: &Browser) {
        let (at, away) = self.own.clone();
        browser.mouth().later(move || page::own(at.into_iter().map(|p| (p.at, p.cuts)).collect(), away))
    }
    /// One of them wants something. False: there is no browser for it yet; `SitesReady` says when.
    pub fn site(&mut self, id: u64, ask: sites::Ask, cx: &mut Context<Self>) -> bool {
        // Only one that opens needs a page: what else is asked goes with the one that ended.
        let opens = matches!(ask, sites::Ask::Open(_));
        // Used just now. Not by its end: a shut window lets go of its site a minute later, and one that was in sight is counted by `own`.
        if !matches!(ask, sites::Ask::Run { .. } | sites::Ask::Keys(_) | sites::Ask::Shut) { self.shut_at = Instant::now() }
        if self.leaving.is_some() { self.starts |= opens; return false }
        if self.window.is_none() {
            if !opens { return false }
            // After this: the one that asks is in the middle of something.
            if self.worn() { cx.defer(|cx| site::fail_all(cx)); return false }
            self.start(cx)
        }
        let Some(w) = self.window.as_ref().filter(|w| w.held.ready()) else { return false };
        let (tell, at) = (self.tell.clone(), w.id);
        let back: Back = Arc::new(move |site, heard| { let _ = tell.unbounded_send((at, Heard::Site(site, heard))); });
        w.browser.mouth().later(move || show_site(Site { id, ask, tool: Some(tool_of(id)) }, &back));
        true
    }
    /// The page hears when you go to another program and come back: what it has
    /// to say waits for you.
    pub fn near(&mut self, near: bool) {
        if std::mem::replace(&mut self.near, near) == near || self.seen { return }
        if let Some(w) = self.window.as_ref().filter(|w| w.held.ready()) { w.browser.say(focus(false, near)) }
    }
    pub fn placed(&mut self, r: Rect) {
        self.rect = r;
        if let Some(w) = &self.window { w.browser.place(r.x, r.y, r.w, r.h) }
    }
    /// On screen while the overlay has the keyboard and no price check is up.
    pub fn show(&mut self, on: bool, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.seen, on) == on { return self.give_keys() }
        // Back in the game before the page was there: what was pressed doesn't open any more.
        if !on && !self.hears() { self.hands = Waiting::default() }
        if self.window.is_none() {
            self.rests += 1;
            if !on { self.quiet_soon(cx) }
            return
        }
        let Some(w) = self.window.as_ref().filter(|w| w.held.ready()) else { return };
        // Also at rest: tools look again at what changed meanwhile (a build's file).
        w.browser.say(focus(on, self.near));
        if self.resting { return self.stand_by(on, cx) }
        cx.emit(ToolsEvent::Log(format!("tools: the browser window {}", if on { "comes back" } else { "goes, the overlay is away or a check is up" })));
        w.browser.show(on);
        sites_seen(&w.browser, on);
        if on { self.on_top(true) }
        // Some shut when the game is back; the last one takes the browser along.
        if !on { w.browser.say(flush()) }
        self.give_keys();
    }
    /// The overlay opened or shut with no tool open. A browser brought back from
    /// hiding needs a while for its first picture: it is on screen from here on,
    /// with nothing on it, so that a tool you open only has itself to draw.
    fn stand_by(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.trying.is_some() || !self.keep.waits() { return }
        self.rests += 1;
        let nap = self.rests;
        if !on {
            // Hidden before the overlay has the keyboard back, the window would leave it to whom Windows picks: the game.
            let Some(left) = self.gives_back.take().filter(|_| platform::now().open).and_then(|t| GIVES_BACK.checked_sub(t.elapsed())) else { return self.put_away(cx) };
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(left).await;
                let _ = this.update(cx, |this, cx| if this.resting && !this.seen && this.rests == nap { this.put_away(cx) });
            }).detach();
            return
        }
        if !self.own.0.is_empty() { return self.stand_up() }
        cx.spawn(async move |this, cx| {
            // After the overlay's own first picture.
            cx.background_executor().timer(Duration::from_millis(100)).await;
            let _ = this.update(cx, |this, _| if this.resting && this.seen && this.rests == nap && this.own.0.is_empty() { this.stand_up() });
        }).detach();
    }
    /// Its window at rest, on screen under an open overlay's mouse: nothing of the page, and the sites of native windows.
    fn stand_up(&self) {
        let Some(w) = &self.window else { return };
        w.browser.unseen(true, true);
        w.browser.show(true);
        if !self.own.0.is_empty() { sites_seen(&w.browser, true) }
        self.on_top(true)
    }
    /// Something was clicked on a dock card that the page wrote.
    pub fn to_dock(&self, what: &Value) {
        if let Some(w) = self.window.as_ref().filter(|w| w.held.ready()) { w.browser.say(woke_pages::event("MAIN->OVERLAY::woke-dock", what.clone())) }
    }
    /// The same, for what must not get lost: `wake` brings the page back for a
    /// window it opens, or starts it.
    pub fn ask_page(&mut self, what: &Value, wake: bool, cx: &mut Context<Self>) {
        self.hand(Hand { words: woke_pages::event("MAIN->OVERLAY::woke-dock", what.clone()), wake }, cx)
    }
    fn any_open(&self) -> bool {
        let s = self.settings.borrow();
        // The page draws nothing of one that is switched off, though it may be left open.
        self.boxed || s.widgets().iter().any(|w| w["wmWants"] == "show" && !w["wmType"].as_str().is_some_and(|k| no_window(k) || !s.widget_on(k)))
    }

    /// The tools that are open now: the trade site in one ends with it.
    fn sites_open(&self, cx: &App) {
        let Some(w) = &self.window else { return };
        let s = self.settings.borrow();
        let shown = || s.widgets().iter().filter(|w| w["wmWants"] == "show");
        let own = woke_window::site::kinds(cx).into_iter().filter(|(_, kind)| shown().any(|w| w["wmType"] == *kind)).map(|(id, _)| tool_of(id));
        let open: Vec<i64> = shown().filter_map(|w| w["wmId"].as_i64()).chain(own).collect();
        w.browser.mouth().later(move || if let Some(all) = SITES.with(|s| s.borrow().clone()) { all.open(&open) });
    }

    /// The page is to open a tool by itself. It is asked again when it had its
    /// time: with none open, the window rests.
    fn expect(&mut self, keys: bool, cx: &mut Context<Self>) {
        self.asked.ask(keys, Instant::now());
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(OPENS + Duration::from_millis(50)).await;
            let _ = this.update(cx, |this, _| if !this.resting { this.ask() });
        }).detach();
    }
    /// The player clicked or typed in a window of our own.
    pub fn went_elsewhere(&mut self) { self.asked.went_elsewhere() }
    /// To the tool the player asked for, once it's there and the overlay is up.
    fn give_keys(&mut self) {
        if !self.asked.wants_keys() { return }
        let open = !self.resting && self.any_open();
        if let Some(w) = self.window.as_ref().filter(|w| w.held.ready()) && self.asked.takes_keys(self.seen, open, Instant::now()) { w.browser.focus() }
    }
    /// The page opened a tool while the window rested. Over the game it stays
    /// away until the overlay is up.
    fn rise(&mut self, cx: &mut Context<Self>) {
        (self.resting, self.used) = (false, true);
        self.visit();
        let Some(w) = &self.window else { return };
        if self.seen { w.browser.say(focus(true, self.near)) }
        w.browser.unseen(false, false);
        w.browser.show(self.seen);
        sites_seen(&w.browser, self.seen);
        if self.seen { self.on_top(true) }
        cx.emit(ToolsEvent::Log(format!("tools: the page opened one by itself, the browser window is {}", if self.seen { "shown" } else { "unseen" })));
        self.give_keys();
    }

    /// Back from its rest, on screen if the overlay is open.
    fn wake(&mut self) {
        (self.resting, self.used) = (false, true);
        self.visit();
        // One is about to open: not now.
        self.waits += 1;
        let tried = self.trying.take().is_some();
        self.ask();
        self.pass();
        let Some(w) = &self.window else { return };
        w.browser.unseen(false, tried);
        if self.seen {
            w.browser.say(focus(true, self.near));
            w.browser.show(true);
        } else { w.browser.show(false) }
        sites_seen(&w.browser, self.seen);
        if self.seen { self.on_top(true) }
    }
    /// The page is there and hears what it's told now ([`Give::Say`]).
    pub fn hears(&self) -> bool { self.leaving.is_none() && self.window.as_ref().is_some_and(|w| w.held.ready() && !w.for_sites) }
    /// An item or a tool's key: the page opens what it's for by itself.
    fn hand(&mut self, h: Hand, cx: &mut Context<Self>) {
        if self.leaving.is_some() {
            if h.wake { self.starts = true; self.hands.keep(h.words, Instant::now()) }
            return
        }
        if h.wake { self.make_room(cx) }
        let page = match &self.window { None => Page::None, Some(w) if !w.held.ready() => Page::Starting, _ if self.resting => Page::Resting, _ => Page::Up };
        let give = give(h.wake, page);
        if h.wake { self.expect(with_overlay(&h.words), cx) }
        match give {
            Give::Drop => return,
            Give::Keep | Give::KeepAndStart => {
                self.hands.keep(h.words, Instant::now());
                if give == Give::KeepAndStart { self.start(cx); self.watch_start(None, cx) }
                return
            }
            Give::WakeAndSay => self.wake(),
            Give::Say => {}
        }
        if let Some(w) = &self.window { w.browser.say(h.words) }
        self.give_keys();
    }

    fn heard(&mut self, id: u64, h: Heard, cx: &mut Context<Self>) {
        let h = match h { Heard::Hand(h) => return self.hand(h, cx), h => h };
        if self.window.as_ref().is_none_or(|w| w.id != id) { return }
        // Whatever it says, it goes on. A tool still waits for the answer itself.
        if matches!(h, Heard::Loads(_) | Heard::Said(Said::Flushed)) || matches!(h, Heard::Said(_)) && self.todo.is_empty() { self.silent.set(None) }
        let Some(w) = self.window.as_mut() else { return };
        match h {
            Heard::Due(asking, due) => self.overdue(asking, due, cx),
            Heard::Site(id, heard) => cx.emit(ToolsEvent::Site(id, heard)),
            Heard::Web(Event::Opened { window }) => {
                self.hwnd = window;
                if self.window.as_ref().is_some_and(|w| w.for_sites) { self.sites_key() }
                platform::send(Cmd::Friend(window));
                // One for sites was asked up before it was there.
                if self.seen { self.on_top(false) }
            }
            // Its own window has the keyboard, no site in it.
            Heard::Web(Event::Escape) => cx.emit(ToolsEvent::Escape),
            Heard::Web(Event::Link(url)) => cx.emit(ToolsEvent::Link(url)),
            Heard::Web(Event::Failed(e)) => {
                if e.ends_with(woke_web::BY_ITSELF) { crate::faults::tools_ended(&e) }
                cx.emit(ToolsEvent::Log(format!("tools: {e}")))
            }
            Heard::Web(Event::Closed { .. }) => self.ended(cx),
            Heard::Web(Event::Uneasy(e)) => cx.emit(ToolsEvent::Log(format!("tools: {e}"))),
            Heard::Web(_) | Heard::Hand(_) => {}
            Heard::Loads(give) => {
                let now = self.settings.borrow().value.clone();
                if w.held.loads(&now) {
                    // It loaded anew: what it was in the middle of is gone.
                    w.shown = vec![];
                    self.boxed = false;
                    if self.trying.take().is_some() { w.browser.unseen(false, true) }
                    cx.emit(ToolsEvent::Log("tools: the page loads again, with the settings as they are now".into()));
                }
                let _ = give.send(now.to_string());
                if !self.todo.is_empty() { self.ask() }
            }
            Heard::Said(Said::Ready) => if w.held.up() {
                cx.emit(ToolsEvent::SitesReady);
                if self.seen { self.on_top(true) }
                if !self.any_open() && self.todo.is_empty() && !self.hands.any(Instant::now()) { return if self.keep.starts(false) { self.try_out(cx) } else { self.rest(cx) } }
                let Some(w) = self.window.as_mut() else { return };
                w.browser.say(focus(self.seen, self.near));
                w.browser.unseen(false, false);
                if self.seen {
                    w.browser.show(true);
                    sites_seen(&w.browser, true);
                    if self.asked.may_take() { w.browser.focus() }
                }
                let hands = self.hands.take(Instant::now());
                let (any, keys) = (!hands.is_empty(), hands.iter().any(|w| with_overlay(w)));
                for words in hands { w.browser.say(words) }
                // Not on screen any more: it shuts what goes with the overlay, and says so when asked.
                if !self.todo.is_empty() || !self.seen || w.held.differs(&self.settings.borrow().value) { self.ask() }
                if any { self.expect(keys && self.asked.may_take(), cx) }
            },
            Heard::Said(Said::Save { value, text, temporary, quiet, seen, .. }) => {
                if temporary { return }
                let mut s = self.settings.borrow_mut();
                let (now, owed) = w.held.saved(&s.value, value, seen);
                s.value = now;
                // Sent before it heard of the last settings: a tool just opened is still shut in
                // these. The page puts them together with its save itself, once it knows we have that.
                if owed { w.browser.say(tell::has(w.held.heard())) }
                if owed && self.trying.is_none() {
                    drop(s);
                    cx.emit(ToolsEvent::Changed);
                    return self.pass()
                }
                // The unseen try catches up with the game's log too: only the tool it opened isn't yours to keep.
                if let Some(id) = self.trying { s.set_open(id, false) }
                // It waits for its own save to come back.
                if !owed { w.browser.say(if quiet { tell::has(w.held.heard()) } else { tell::echo(&text, w.held.heard()) }) }
                drop(s);
                cx.emit(ToolsEvent::Changed);
            }
            Heard::Said(Said::Flushed) => {
                if self.leaving.is_some() {
                    cx.emit(ToolsEvent::Saved);
                    return self.changed_game(cx)
                }
                if self.trying.is_some() { return }
                let todo = std::mem::take(&mut self.todo);
                for (id, open) in &todo { self.settings.borrow_mut().set_open(*id, *open) }
                if !todo.is_empty() { cx.emit(ToolsEvent::Changed) }
                cx.emit(ToolsEvent::Saved);
                self.sites_open(cx);
                // At rest already: its new settings, and no new rest.
                match self.asked.flushed(self.resting, self.any_open(), Instant::now()) {
                    Next::Resting => return self.pass(),
                    Next::Rest => return self.rest(cx),
                    // Nothing goes to the page now: it would shut what is just opening.
                    Next::Wait => if todo.is_empty() { return },
                    Next::Rise => self.rise(cx),
                    Next::Stay => {}
                }
                self.pass();
                let Some(w) = self.window.as_mut() else { return };
                if todo.iter().any(|t| t.1) && self.seen && self.asked.may_take() {
                    w.browser.focus();
                    // That was it: none is owed.
                    self.asked.takes_keys(true, true, Instant::now());
                }
            }
            // The other game's page has nothing more to show or ask.
            Heard::Said(Said::Dock(_) | Said::Showing { .. } | Said::Opened { .. } | Said::Box(_) | Said::ToGame) if self.leaving.is_some() => {}
            Heard::Said(Said::Fresh { holds }) => self.fresh(holds, cx),
            // It took the last settings in. The hotkeys are set from the settings themselves.
            Heard::Said(Said::HostConfig(p)) => {
                let behind = w.held.behind();
                w.held.taken(p["seen"].as_u64().unwrap_or(0) as u32);
                // It goes on: the newest were held back.
                if behind && self.leaving.is_none() && self.trying.is_none() { self.pass() }
            }
            Heard::Said(Said::Dock(what)) => {
                if let Some(all) = what["icons"].as_array() { self.live = all.iter().any(|i| i["id"] == "trade-live" && i["show"] == true) }
                cx.emit(ToolsEvent::Dock(what))
            }
            Heard::Said(Said::ToGame) => cx.emit(ToolsEvent::ToGame),
            Heard::Said(Said::Showing { kinds, .. }) => if self.seen && w.held.ready() && self.trying.is_none() && w.shown != kinds {
                self.litter |= w.shown.iter().any(|k| !kinds.contains(k));
                w.shown = kinds;
                self.tidy_soon(cx);
                self.ask();
            },
            Heard::Said(Said::Filled { kind, took }) => {
                self.renew.over(&kind);
                if self.trying.is_some() || no_window(&kind) { return }
                let Some(t) = self.opened.take() else { return };
                cx.emit(ToolsEvent::Log(format!("tools: drawn {} ms after it was opened ({kind}), {took}", t.elapsed().as_millis())));
            }
            // With the overlay away nobody sees it, and the page draws again once it's back.
            Heard::Said(Said::Empty { kind, took, why, after }) => if self.trying.is_none() && self.seen && !no_window(&kind) {
                let line = if after.is_empty() { format!("tools: still empty 2 s after it came up ({kind}), {took}; {why}") } else { format!("tools: still empty ({kind}) after {after}; {why}") };
                cx.emit(ToolsEvent::Log(line));
            },
            Heard::Said(Said::Helped { kind, step }) => cx.emit(ToolsEvent::Log(format!("tools: {kind} was empty and draws again, by {step}"))),
            Heard::Said(Said::ShowAgain { kind }) => if self.seen && !self.resting && self.trying.is_none() {
                w.browser.show(false);
                w.browser.unseen(false, false);
                w.browser.show(true);
                cx.emit(ToolsEvent::Log(format!("tools: the browser window is shown again, {kind} is empty")));
                if self.asked.may_take() && let Some(w) = &self.window { w.browser.focus() }
            },
            Heard::Said(Said::Stuck { kind, holds }) => self.stuck(&kind, holds, cx),
            // Its settings follow; the window doesn't wait for them.
            Heard::Said(Said::Opened { id: tool, kind }) => {
                if !w.held.ready() || self.trying.is_some() || no_window(&kind) { return }
                // One opened here, that the page heard of.
                if !self.resting && self.settings.borrow_mut().widget_by_id(tool).is_some_and(|w| w["wmWants"] == "show") { return self.give_keys() }
                self.expect(false, cx);
                if self.resting { self.rise(cx) }
                if self.asked.takes_keys(self.seen, true, Instant::now()) && let Some(w) = &self.window { w.browser.focus() }
                cx.emit(ToolsEvent::Log(format!("tools: the page opened {kind} ({tool})")));
                self.ask();
            }
            Heard::Said(Said::Box(on)) => {
                self.boxed = on;
                if !w.held.ready() || self.trying.is_some() { return }
                if !on { return self.ask() }
                // Someone clicked for it: Escape and typing go to it.
                self.expect(self.asked.may_take(), cx);
                if self.resting { self.rise(cx) } else { self.give_keys() }
            }
            // The unseen try reads the same storage, and an alert says itself once.
            Heard::Said(said @ (Said::Look(..) | Said::Alert { .. })) => cx.emit(ToolsEvent::Asked(said)),
            Heard::Said(said) => if self.trying.is_none() { cx.emit(ToolsEvent::Asked(said)) }
        }
    }
}
