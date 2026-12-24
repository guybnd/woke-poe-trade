//! The tools that aren't native yet: one browser window over the game with
//! today's own windows in it, there only while one of them is open.
use crate::paths;
use crate::platform::{self, Cmd, Rect};
use futures::StreamExt;
use futures::channel::mpsc::{UnboundedSender, unbounded};
use gpui::{Context, EventEmitter};
use serde_json::Value;
use std::sync::{Arc, Mutex};
use woke_dock::Shared;
use woke_net::http::Transport;
use woke_settings::merge::merge;
use woke_tools::{Home, Said, changed, flush, focus};
use woke_web::{Browser, Event, Options, Place, page};

/// Drawn natively, so never in the page.
const NATIVE: [&str; 3] = ["menu", "price-check", "woke-loot-filter"];

pub enum ToolsEvent {
    /// Escape, or the overlay's own key.
    ToGame,
    /// The settings hold what a tool changed.
    Changed,
    Link(String),
    Log(String),
}
enum Heard { Said(Said), Web(Event) }

struct Window { id: u64, browser: Browser, /** The settings as the page has them. */ page: Value, ready: bool, shown: Vec<String> }

pub struct Tools {
    settings: Shared,
    window: Option<Window>,
    /// To open or shut once the page's own settings are in.
    todo: Vec<(i64, bool)>,
    seen: bool,
    rect: Rect,
    pub http: Option<Arc<dyn Transport>>,
    tell: UnboundedSender<(u64, Heard)>,
    count: u64,
}
impl EventEmitter<ToolsEvent> for Tools {}

impl Tools {
    pub fn new(settings: Shared, cx: &mut Context<Self>) -> Tools {
        let (tell, mut heard) = unbounded();
        cx.spawn(async move |this, cx| while let Some((id, h)) = heard.next().await {
            if this.update(cx, |this: &mut Tools, cx| this.heard(id, h, cx)).is_err() { break }
        }).detach();
        Tools { settings, window: None, todo: vec![], seen: false, rect: Rect::default(), http: None, tell, count: 0 }
    }

    /// Opens or shuts a tool's window.
    pub fn set(&mut self, id: i64, open: bool, cx: &mut Context<Self>) {
        self.seen |= open;
        if self.window.is_none() {
            self.settings.borrow_mut().set_open(id, open);
            cx.emit(ToolsEvent::Changed);
            return if open { self.start(cx) };
        }
        // What the page holds comes first: it would be lost under the new settings.
        self.todo.push((id, open));
        self.ask();
    }
    /// The settings changed on the native side.
    pub fn told(&self) { self.ask() }
    fn ask(&self) {
        if let Some(w) = self.window.as_ref().filter(|w| w.ready) { w.browser.say(flush()) }
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        let s = self.settings.borrow();
        let key = s.value["overlayKey"].as_str().filter(|k| !k.is_empty()).map(Into::into);
        let home = Arc::new(Home { page: paths::page(), kept: paths::kept(), poe2: s.poe2(), http: self.http.clone(), key });
        let own = woke_tools::own(home.clone(), Arc::new(Mutex::new(s.value.to_string())));
        self.count += 1;
        let (id, tell, r) = (self.count, self.tell.clone(), self.rect);
        let options = Options {
            title: "Tools".into(), url: woke_tools::address(), place: Place::Over { x: r.x, y: r.y, w: r.w, h: r.h },
            // Of its own: the login is only in the other one.
            data: paths::kept().join("tools"), new_windows_here: false, login: None, own: Some(own),
        };
        let browser = Browser::open(options, move |e| {
            let heard = match e {
                Event::Said(words) => match home.hear(&words) {
                    Said::Answer(a) => return page::say(&a),
                    Said::Nothing => return,
                    said => {
                        if let Said::Showing { spots, .. } = &said { page::spots(spots.as_deref()) }
                        Heard::Said(said)
                    }
                },
                e => Heard::Web(e),
            };
            let _ = tell.unbounded_send((id, heard));
        });
        match browser {
            Ok(browser) => self.window = Some(Window { id, browser, page: s.value.clone(), ready: false, shown: vec![] }),
            Err(e) => cx.emit(ToolsEvent::Log(format!("tools: {e}"))),
        }
    }
    pub fn shut(&mut self) { (self.window, self.todo) = (None, vec![]) }

    pub fn placed(&mut self, r: Rect) {
        self.rect = r;
        if let Some(w) = &self.window { w.browser.place(r.x, r.y, r.w, r.h) }
    }
    /// On screen while the overlay has the keyboard and no price check is up.
    pub fn show(&mut self, on: bool) {
        if std::mem::replace(&mut self.seen, on) == on { return }
        let Some(w) = self.window.as_ref().filter(|w| w.ready) else { return };
        w.browser.say(focus(on));
        w.browser.show(on);
        // Some shut when the game is back; the last one takes the browser along.
        if !on { w.browser.say(flush()) }
    }
    fn any_open(&self) -> bool {
        self.settings.borrow().widgets().iter().any(|w| w["wmWants"] == "show" && !w["wmType"].as_str().is_some_and(|k| NATIVE.contains(&k)))
    }

    fn heard(&mut self, id: u64, h: Heard, cx: &mut Context<Self>) {
        let Some(w) = self.window.as_mut().filter(|w| w.id == id) else { return };
        match h {
            Heard::Web(Event::Opened { window }) => platform::send(Cmd::Friend(window)),
            Heard::Web(Event::Link(url)) => cx.emit(ToolsEvent::Link(url)),
            Heard::Web(Event::Failed(e)) => cx.emit(ToolsEvent::Log(format!("tools: {e}"))),
            Heard::Web(Event::Closed { .. }) => {
                // It ended by itself: nothing of it is open.
                self.shut();
                let open: Vec<i64> = self.settings.borrow().widgets().iter().filter(|w| w["wmWants"] == "show").filter_map(|w| w["wmId"].as_i64()).collect();
                for id in open { self.settings.borrow_mut().set_open(id, false) }
                cx.emit(ToolsEvent::Changed);
            }
            Heard::Web(_) => {}
            Heard::Said(Said::Ready) => if !std::mem::replace(&mut w.ready, true) {
                w.browser.say(focus(self.seen));
                if self.seen {
                    w.browser.show(true);
                    w.browser.focus();
                }
                if !self.todo.is_empty() || *self.settings.borrow().value.as_object().unwrap() != *w.page.as_object().unwrap() { self.ask() }
            },
            Heard::Said(Said::Save { value, text, temporary, quiet }) => {
                if temporary { return }
                let mut s = self.settings.borrow_mut();
                s.value = merge(&w.page, &s.value, &value);
                w.page = value;
                // It waits for its own save to come back.
                if !quiet { w.browser.say(changed(&text)) }
                drop(s);
                cx.emit(ToolsEvent::Changed);
            }
            Heard::Said(Said::Flushed) => {
                let todo = std::mem::take(&mut self.todo);
                for (id, open) in &todo { self.settings.borrow_mut().set_open(*id, *open) }
                if !todo.is_empty() { cx.emit(ToolsEvent::Changed) }
                if !self.any_open() { return self.shut() }
                let Some(w) = self.window.as_mut() else { return };
                let now = self.settings.borrow().value.clone();
                if now != w.page {
                    w.browser.say(changed(&now.to_string()));
                    w.page = now;
                }
                if todo.iter().any(|t| t.1) && self.seen { w.browser.focus() }
            }
            Heard::Said(Said::ToGame) => cx.emit(ToolsEvent::ToGame),
            Heard::Said(Said::Showing { kinds, .. }) => if self.seen && w.ready && w.shown != kinds {
                w.shown = kinds;
                self.ask();
            },
            Heard::Said(Said::Answer(_) | Said::Nothing) => {}
        }
    }
}
