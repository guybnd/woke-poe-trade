//! The tools that aren't native yet: one browser window over the game with
//! today's own windows in it. Its page stays loaded, unseen, with none open.
use crate::asked::{Asked, Next, OPENS};
use crate::game_actions::{self, Give, Hand, Page, Waiting, give};
use crate::held::Held;
use crate::host::{Host, NATIVE};
use crate::paths;
use crate::platform::{self, Cmd, Rect};
use futures::StreamExt;
use futures::channel::mpsc::{UnboundedSender, unbounded};
use gpui::{AppContext, Context, EventEmitter};
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};
use woke_dock::Shared;
use woke_pages::sites::Site;
use woke_pages::tell::{changed, flush};
use woke_pages::windows::Sites;
use woke_pages::{Said, tell};
use woke_web::{Browser, Event, Options, Place, page};

/// The windows whose calls are all answered. The rest say they aren't in the native app yet:
/// - campaign: an icon and its card on the dock, no window
pub const READY: [&str; 32] = ["woke-net-worth", "woke-trade", "woke-session-analytics", "woke-stacked-decks", "woke-market-tracker", "woke-essence-scan", "woke-runeshape-scan",
    "settings", "woke-regex-library", "woke-poe-re", "woke-trade-searches", "woke-boss-runs", "woke-map-mods", "woke-map-check", "woke-megalo", "woke-forbidden",
    "woke-watchers-eye", "woke-lab-gems", "woke-lab", "woke-challenges", "woke-disenchant", "woke-soul-cores", "woke-wickerman", "woke-scrying", "woke-scarab-flip", "woke-pob-builds",
    "woke-mechanics", "woke-run-timer", "woke-atlas-strategies", "woke-craft", "woke-search", "item-check"];
/// The one a kept browser draws unseen after launch.
const TRIED: &str = "woke-regex-library";
/// An item can be for a look only, with the game still in front.
fn with_overlay(words: &str) -> bool { !words.contains("\"focusOverlay\":false") }
/// `near`: the game or the overlay is in front, not another program.
fn focus(on: bool, near: bool) -> String { tell::focus(on, !on && near, false) }

thread_local! {
    /// Other sites shown inside a tool, on the browser window's own thread.
    static SITES: RefCell<Option<Rc<Sites>>> = const { RefCell::new(None) };
}
fn show_site(ask: Site) {
    let all = SITES.with(|s| {
        let mut s = s.borrow_mut();
        if s.is_none() { *s = page::stage().map(|(env, window)| Sites::new(env, window, |w| page::say(&w))) }
        s.clone()
    });
    if let Some(all) = all { all.hear(ask) }
}
fn rest_sites() { if let Some(all) = SITES.with(|s| s.borrow().clone()) { all.rest() } }
fn drop_sites() { if let Some(all) = SITES.with(|s| s.borrow_mut().take()) { all.clear() } }

pub enum ToolsEvent {
    /// Escape, or the overlay's own key.
    ToGame,
    /// The settings hold what a tool changed.
    Changed,
    /// Everything the page held is in the settings now.
    Saved,
    /// For the overlay or the game: a price check, a line of chat, a window of our own.
    Asked(Said),
    /// The dock's icons and cards that a page keeps, also with no tool open.
    Dock(Value),
    Link(String),
    /// The browser takes a while to start: what it is for. None once it's there.
    Slow(Option<String>),
    Log(String),
}
/// With no tool open for this long, memory counts for more than how fast the next one opens.
const LEAN: Duration = Duration::from_secs(30);
/// What becomes of the browser when no tool is open. Loaded, as Guy chose for
/// speed on 24 Dec: the page also writes down maps, deaths, whispers and price
/// history then, as it does in today's app. The others are for measuring.
#[derive(Clone, Copy, PartialEq)]
enum Keep { /** It ends. */ No, /** It ends after a minute. */ Minute, /** Started with the app, and stays. */ Loaded, /** The same, asleep. */ Asleep }
impl Keep {
    fn chosen() -> Keep {
        match std::env::var("WOKE_BROWSER").as_deref() { Ok("off") => Keep::No, Ok("minute") => Keep::Minute, Ok("asleep") => Keep::Asleep, _ => Keep::Loaded }
    }
}
enum Heard { /** The page loads, and asks for the settings to start with. */ Loads(Sender<String>), Said(Said), Web(Event), /** From the game, whichever page is loaded. */ Hand(Hand) }

struct Window { id: u64, browser: Browser, held: Held, shown: Vec<String> }

pub struct Tools {
    settings: Shared,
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
    /// No tool is open, and the page has every setting as it is here.
    resting: bool,
    rests: u64,
    /// The tool a browser just started draws unseen: the first one you open comes as quickly as the next.
    trying: Option<i64>,
    /// The loot filter's window, in real pixels from the game's corner.
    front: Option<[i32; 4]>,
    /// When the browser broke, the last few minutes.
    ends: Vec<Instant>,
    /// The game is gone: the window ends once the page's last changes are in.
    leaving: Option<u64>,
    asked: Asked,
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
        Tools { settings, window: None, todo: vec![], hands: Waiting::default(), seen: false, near: true, rect: Rect::default(), host, tell, count: 0, keep: Keep::chosen(), resting: false, rests: 0, trying: None, front: None, ends: vec![], leaving: None, asked: Asked::default() }
    }

    /// Opens or shuts a tool's window.
    pub fn set(&mut self, id: i64, open: bool, cx: &mut Context<Self>) {
        if self.leaving.is_some() { self.shut() }
        // The overlay comes up after this, and takes the keyboard first.
        if open && !self.seen { self.asked.want_keys(Instant::now()) }
        self.seen |= open;
        if self.window.is_none() {
            self.settings.borrow_mut().set_open(id, open);
            cx.emit(ToolsEvent::Changed);
            if open {
                self.start(cx);
                self.watch_start(id, cx);
            }
            return
        }
        if self.resting && open {
            self.resting = false;
            let tried = self.trying.take();
            self.settings.borrow_mut().set_open(id, true);
            cx.emit(ToolsEvent::Changed);
            // Its last changes first, without waiting for them: `before` puts them together.
            self.ask();
            self.pass();
            if let (Some(t), Some(w)) = (tried, &self.window) { w.browser.unseen(false, t != id) }
            if let Some(w) = self.window.as_ref().filter(|_| self.seen) {
                w.browser.say(focus(true, self.near));
                w.browser.show(true);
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
    pub fn told(&self) { self.ask() }
    fn ask(&self) {
        if let Some(w) = self.window.as_ref().filter(|w| w.held.ready()) { w.browser.say(flush()) }
    }

    /// A browser starting for the first time can take seconds: the player is told.
    fn watch_start(&self, tool: i64, cx: &mut Context<Self>) {
        let Some(browser) = self.window.as_ref().map(|w| w.id) else { return };
        let name = {
            let mut s = self.settings.borrow_mut();
            let kind = s.widget_by_id(tool).and_then(|w| w["wmType"].as_str().map(str::to_string)).unwrap_or_default();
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

    /// The settings as they are now, to the page.
    fn pass(&mut self) {
        let Some(w) = self.window.as_mut() else { return };
        if let Some(text) = w.held.pass(&self.settings.borrow().value, Instant::now()) { w.browser.say(changed(&text)) }
    }
    /// The app is up: a browser that is kept starts now, unseen.
    pub fn warm(&mut self, cx: &mut Context<Self>) {
        if self.leaving.is_some() { self.shut() }
        if matches!(self.keep, Keep::Loaded | Keep::Asleep) && self.window.is_none() { self.start(cx) }
    }
    /// The browser broke: what it writes down while you play goes on. Not for
    /// ever, if it can't stay up.
    fn again(&mut self, cx: &mut Context<Self>) {
        self.ends.retain(|e| e.elapsed().as_secs() < 300);
        self.ends.push(Instant::now());
        if self.keep != Keep::Loaded || self.ends.len() > 3 { return }
        cx.emit(ToolsEvent::Log("tools: the browser ended by itself, starting it again".into()));
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(2)).await;
            let _ = this.update(cx, |this, cx| this.warm(cx));
        }).detach();
    }
    /// No tool is open.
    fn rest(&mut self, cx: &mut Context<Self>) {
        if self.keep == Keep::No { return self.shut() }
        self.pass();
        self.resting = true;
        self.rests += 1;
        if let Some(w) = self.window.as_mut() {
            w.shown = vec![];
            w.browser.rest(self.keep == Keep::Asleep);
        }
        cx.emit(ToolsEvent::Log("tools: none open, the browser window rests".into()));
        let (nap, keep) = (self.rests, self.keep);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(if keep == Keep::Minute { Duration::from_secs(60) } else { LEAN }).await;
            let still = this.update(cx, |this, _| {
                if !this.resting || this.rests != nap { return false }
                if keep == Keep::Minute { this.shut() } else if let Some(w) = &this.window { w.browser.lean() }
                true
            });
            if !still.unwrap_or(false) { return }
            cx.background_executor().timer(Duration::from_secs(30)).await;
            if !this.update(cx, |this, _| this.rests == nap && (this.resting || this.window.is_none())).unwrap_or(false) { return }
            let memory = cx.background_spawn(async { crate::memory::line() }).await;
            let _ = this.update(cx, |_, cx| cx.emit(ToolsEvent::Log(format!("memory with no tool open: {memory}"))));
        }).detach();
    }

    fn try_out(&mut self, cx: &mut Context<Self>) {
        let with_tool = {
            let mut s = self.settings.borrow_mut();
            let was = s.value.clone();
            s.widget(TRIED)["wmId"].as_i64().map(|id| { s.set_open(id, true); (id, std::mem::replace(&mut s.value, was)) })
        };
        let (Some((id, value)), Some(w)) = (with_tool, self.window.as_mut()) else { return self.rest(cx) };
        (self.resting, self.trying) = (true, Some(id));
        w.browser.unseen(true, true);
        w.browser.say(changed(&value.to_string()));
        w.held.put(value);
        w.browser.show(true);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(1500)).await;
            let _ = this.update(cx, |this, cx| if this.trying.take().is_some() {
                this.ask();
                this.rest(cx);
                if let Some(w) = &this.window { w.browser.unseen(false, true) }
            });
        }).detach();
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        let s = self.settings.borrow();
        let (pages, own) = self.host.serve(s.value["overlayKey"].as_str().filter(|k| !k.is_empty()));
        self.count += 1;
        let (id, tell, r) = (self.count, self.tell.clone(), self.rect);
        let asks = tell.clone();
        // Every load asks, on a thread of its own. Behind what an earlier page still said.
        self.host.serves(move || {
            let (give, get) = channel();
            asks.unbounded_send((id, Heard::Loads(give))).ok()?;
            get.recv_timeout(Duration::from_secs(5)).ok()
        });
        let options = Options {
            title: "Tools".into(), url: format!("{}/index.html", woke_pages::SITE), place: Place::Over { x: r.x, y: r.y, w: r.w, h: r.h },
            // Of its own: the login is only in the other one.
            data: paths::kept().join("tools"), new_windows_here: false, login: None, own: Some(own),
        };
        let browser = Browser::open(options, move |e| {
            let heard = match e {
                Event::Said(words) => match pages.hear(&words) {
                    Said::Nothing => return,
                    Said::Site(ask) => return show_site(ask),
                    said => {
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
                browser.under(self.front);
                self.host.speaks(browser.mouth());
                self.window = Some(Window { id, browser, held: Held::new(s.value.clone()), shown: vec![] })
            }
            Err(e) => cx.emit(ToolsEvent::Log(format!("tools: {e}"))),
        }
    }
    pub fn shut(&mut self) {
        (self.window, self.todo, self.hands, self.resting, self.trying, self.leaving) = (None, vec![], Waiting::default(), false, None, None);
        self.host.rest();
    }
    /// The game is gone. What the page changed in its last seconds is saved first.
    pub fn leave(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.window.as_ref().filter(|w| w.held.ready()).map(|w| w.id) else { return self.shut() };
        if self.leaving.replace(id).is_some() { return }
        self.ask();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(500)).await;
            let _ = this.update(cx, |this, _| if this.leaving == Some(id) { this.shut() });
        }).detach();
    }

    /// A native window that lies in front while it has the keyboard, or none.
    pub fn under(&mut self, front: Option<[i32; 4]>) {
        if std::mem::replace(&mut self.front, front) != front && let Some(w) = &self.window { w.browser.under(front) }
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
        let Some(w) = self.window.as_ref().filter(|w| w.held.ready()) else { return };
        // Also at rest: tools look again at what changed meanwhile (a build's file).
        w.browser.say(focus(on, self.near));
        if self.resting { return }
        cx.emit(ToolsEvent::Log(format!("tools: the browser window {}", if on { "comes back" } else { "goes, the overlay is away or a check is up" })));
        w.browser.show(on);
        // Some shut when the game is back; the last one takes the browser along.
        if !on { w.browser.say(flush()) }
        self.give_keys();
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
        self.settings.borrow().widgets().iter().any(|w| w["wmWants"] == "show" && !w["wmType"].as_str().is_some_and(|k| NATIVE.contains(&k)))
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
    /// To the tool the player asked for, once it's there and the overlay is up.
    fn give_keys(&mut self) {
        if !self.asked.wants_keys() { return }
        let open = !self.resting && self.any_open();
        if let Some(w) = self.window.as_ref().filter(|w| w.held.ready()) && self.asked.takes_keys(self.seen, open, Instant::now()) { w.browser.focus() }
    }
    /// The page opened a tool while the window rested. Over the game it stays
    /// away until the overlay is up.
    fn rise(&mut self, cx: &mut Context<Self>) {
        self.resting = false;
        let Some(w) = &self.window else { return };
        if self.seen { w.browser.say(focus(true, self.near)) }
        w.browser.show(self.seen);
        cx.emit(ToolsEvent::Log(format!("tools: the page opened one by itself, the browser window is {}", if self.seen { "shown" } else { "unseen" })));
        self.give_keys();
    }

    /// Back from its rest, on screen if the overlay is open.
    fn wake(&mut self) {
        self.resting = false;
        let tried = self.trying.take().is_some();
        self.ask();
        self.pass();
        let Some(w) = &self.window else { return };
        if tried { w.browser.unseen(false, true) }
        if self.seen {
            w.browser.say(focus(true, self.near));
            w.browser.show(true);
        } else { w.browser.show(false) }
    }
    /// The page is there and hears what it's told now ([`Give::Say`]).
    pub fn hears(&self) -> bool { self.leaving.is_none() && self.window.as_ref().is_some_and(|w| w.held.ready()) }
    /// An item or a tool's key: the page opens what it's for by itself.
    fn hand(&mut self, h: Hand, cx: &mut Context<Self>) {
        if self.leaving.is_some() { self.shut() }
        let page = match &self.window { None => Page::None, Some(w) if !w.held.ready() => Page::Starting, _ if self.resting => Page::Resting, _ => Page::Up };
        let give = give(h.wake, page);
        if h.wake { self.expect(with_overlay(&h.words), cx) }
        match give {
            Give::Drop => return,
            Give::Keep | Give::KeepAndStart => {
                self.hands.keep(h.words, Instant::now());
                if give == Give::KeepAndStart { self.start(cx) }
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
        let Some(w) = self.window.as_mut().filter(|w| w.id == id) else { return };
        match h {
            Heard::Web(Event::Opened { window }) => platform::send(Cmd::Friend(window)),
            Heard::Web(Event::Link(url)) => cx.emit(ToolsEvent::Link(url)),
            Heard::Web(Event::Failed(e)) => cx.emit(ToolsEvent::Log(format!("tools: {e}"))),
            Heard::Web(Event::Closed { .. }) => {
                // It ended by itself: nothing of it is open.
                self.shut();
                self.again(cx);
                let open: Vec<i64> = self.settings.borrow().widgets().iter().filter(|w| w["wmWants"] == "show" && !w["wmType"].as_str().is_some_and(|k| NATIVE.contains(&k))).filter_map(|w| w["wmId"].as_i64()).collect();
                for id in open { self.settings.borrow_mut().set_open(id, false) }
                cx.emit(ToolsEvent::Changed);
            }
            Heard::Web(_) | Heard::Hand(_) => {}
            Heard::Loads(give) => {
                let now = self.settings.borrow().value.clone();
                if w.held.loads(&now) {
                    // It loaded anew: what it was in the middle of is gone.
                    w.shown = vec![];
                    if self.trying.take().is_some() { w.browser.unseen(false, true) }
                    cx.emit(ToolsEvent::Log("tools: the page loads again, with the settings as they are now".into()));
                }
                let _ = give.send(now.to_string());
            }
            Heard::Said(Said::Ready) => if w.held.up() {
                if !self.any_open() && self.todo.is_empty() && !self.hands.any(Instant::now()) { return if matches!(self.keep, Keep::Loaded | Keep::Asleep) { self.try_out(cx) } else { self.rest(cx) } }
                let Some(w) = self.window.as_mut() else { return };
                w.browser.say(focus(self.seen, self.near));
                if self.seen {
                    w.browser.show(true);
                    w.browser.focus();
                }
                let hands = self.hands.take(Instant::now());
                let (any, keys) = (!hands.is_empty(), hands.iter().any(|w| with_overlay(w)));
                for words in hands { w.browser.say(words) }
                if !self.todo.is_empty() || w.held.differs(&self.settings.borrow().value) { self.ask() }
                if any { self.expect(keys, cx) }
            },
            Heard::Said(Said::Save { value, text, temporary, quiet }) => {
                if temporary { return }
                let mut s = self.settings.borrow_mut();
                let (now, owed) = w.held.saved(&s.value, value, Instant::now());
                s.value = now;
                // Sent before it heard of the last settings: a tool just opened is still shut in
                // these. The page has ours by now, so what it changed goes back to it with them.
                if owed {
                    drop(s);
                    cx.emit(ToolsEvent::Changed);
                    return self.pass()
                }
                // The unseen try catches up with the game's log too: only the tool it opened isn't yours to keep.
                if let Some(id) = self.trying { s.set_open(id, false) }
                // It waits for its own save to come back.
                if !quiet { w.browser.say(changed(&text)) }
                drop(s);
                cx.emit(ToolsEvent::Changed);
            }
            Heard::Said(Said::Flushed) => {
                if self.leaving.is_some() {
                    cx.emit(ToolsEvent::Saved);
                    return self.shut()
                }
                if self.trying.is_some() { return }
                let todo = std::mem::take(&mut self.todo);
                for (id, open) in &todo { self.settings.borrow_mut().set_open(*id, *open) }
                if !todo.is_empty() { cx.emit(ToolsEvent::Changed) }
                cx.emit(ToolsEvent::Saved);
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
                if todo.iter().any(|t| t.1) && self.seen { w.browser.focus() }
            }
            // It took the last settings in. The hotkeys are set from the settings themselves.
            Heard::Said(Said::HostConfig(_)) => w.held.taken(),
            Heard::Said(Said::Dock(what)) => cx.emit(ToolsEvent::Dock(what)),
            Heard::Said(Said::ToGame) => cx.emit(ToolsEvent::ToGame),
            Heard::Said(Said::Showing { kinds, .. }) => if self.seen && w.held.ready() && self.trying.is_none() && w.shown != kinds {
                w.shown = kinds;
                self.ask();
            },
            // Its settings follow; the window doesn't wait for them.
            Heard::Said(Said::Opened { id: tool, kind }) => {
                if !w.held.ready() || self.trying.is_some() || NATIVE.contains(&kind.as_str()) { return }
                // One opened here, that the page heard of.
                if !self.resting && self.settings.borrow_mut().widget_by_id(tool).is_some_and(|w| w["wmWants"] == "show") { return self.give_keys() }
                self.expect(false, cx);
                if self.resting { self.rise(cx) }
                if self.asked.takes_keys(self.seen, true, Instant::now()) && let Some(w) = &self.window { w.browser.focus() }
                cx.emit(ToolsEvent::Log(format!("tools: the page opened {kind} ({tool})")));
                self.ask();
            }
            // The unseen try reads the same storage.
            Heard::Said(said @ Said::Look(_)) => cx.emit(ToolsEvent::Asked(said)),
            Heard::Said(said) => if self.trying.is_none() { cx.emit(ToolsEvent::Asked(said)) }
        }
    }
}
