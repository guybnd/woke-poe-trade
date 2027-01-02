//! What the app draws over the game itself: what a scan found, beside the
//! thing it was found on. One [`Over`], a child of the overlay's window, that
//! never takes the mouse. It draws only when something changed. See README.md.
mod area;
mod essence;
mod expedition;
#[doc(hidden)]
pub mod look;
#[cfg(test)]
mod pictures;
mod popup;
pub mod prices;
/// Its window counts with them too (crates/reads), so the two can't disagree.
pub mod rules;
mod tree;

pub use area::AreaBox;
pub use essence::verdict;
pub use look::ItemTip;

use futures::StreamExt;
use futures::channel::mpsc;
use gpui::{Bounds, Context, Entity, EventEmitter, Pixels, SharedString, Task, Window, canvas, div, prelude::*};
use prices::Prices;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_net::prices::book::PriceBook;
use woke_net::prices::units::PriceUnit;
use woke_screen::Rect;
use woke_screen::marks::Marks;
use woke_settings::Settings;

/// An op of the app's, answered as JSON text; it may take long, so it's asked
/// off the drawing thread. None: nobody answers it.
pub type Ask = Arc<dyn Fn(&str, &Value) -> Option<Result<String, String>> + Send + Sync>;

/// What the marks need from the rest of the app.
#[derive(Clone)]
pub struct Sources {
    /// The scans' ops and `market-latest`.
    pub ask: Ask,
    pub settings: Rc<RefCell<Settings>>,
    /// poe.ninja's prices as loaded now, with their league.
    pub book: Rc<dyn Fn() -> Option<Arc<PriceBook>>>,
    /// What a unique sells for unidentified, in chaos, and whether that's old. Asked for what is on screen: it looks up what it doesn't know.
    pub unid: Rc<dyn Fn(&str) -> Option<(f64, bool)>>,
    pub unit: Rc<dyn Fn() -> PriceUnit>,
    /// An item's picture by its name.
    pub icon: Rc<dyn Fn(&str) -> Option<SharedString>>,
    /// An item's tooltip by its name.
    pub tip: Rc<dyn Fn(&str) -> Option<ItemTip>>,
    /// `Screen::marks` of the reader that looks at this game: it's told where
    /// the marks are, and asks them off the screen when it has to read there.
    pub marks: Arc<Marks>,
    /// One of the app's own data files, the newest it has, by its name. It's
    /// asked off the drawing thread.
    pub file: Arc<dyn Fn(&str) -> Option<String> + Send + Sync>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum OverEvent {
    /// Whether there's anything to draw.
    Shows(bool),
    /// A key of ours couldn't do its work: why, for the player.
    Failed(String),
    /// A note for the player. `undo`: with a button that calls [`Over::undo`].
    Say { text: String, undo: bool },
    /// A mark changed the settings: save them, and tell the page.
    Settings,
    /// How one read of the whole screen goes, for the feature that lists it: an event of that
    /// scan's topic (woke_feature::topics).
    Tell { topic: &'static str, data: Value },
    /// [`Over::area`] came or went. It's no use with the overlay shut.
    Area,
}

const ESSENCE: &str = "essence-scan";
const RUNESHAPE: &str = "runeshape-scan";

/// After the reader's grab, for what it read to get here first: old marks
/// that are about to go don't flash up again.
const NEWS: Duration = Duration::from_millis(40);
/// A window that's put away has gone from the screen by then.
const GONE: Duration = Duration::from_millis(100);

/// How old the saved prices may get while a scan runs before they're looked
/// at again. Today's page reads them after each save, about each half hour.
const PRICES_KEEP: Duration = Duration::from_secs(120);

/// As long as the reader gives a single look that finds nothing: time for its second read, and to point at another map.
const IDLE: Duration = Duration::from_secs(3);

pub struct Over {
    from: Sources,
    front: bool,
    /// The overlay has the mouse.
    open: bool,
    shows: bool,
    prices: Prices,
    /// When they were asked for, and the league.
    asked: Option<(Instant, String)>,
    essence: essence::Essence,
    popup: popup::Popup,
    trees: tree::Trees,
    expedition: expedition::Expedition,
    /// The game's place in this window; none: all of it.
    zone: Option<Bounds<Pixels>>,
    /// The reader grabs the screen: nothing is drawn. `news`: something else to draw since.
    held: bool,
    news: bool,
    /// What is drawn over the game beside the marks and goes with them for a grab (`beside`).
    beside: Vec<Rect>,
    /// The last key's work.
    asking: Option<Task<()>>,
    /// Ends a single look with nothing to say.
    idle: Option<Task<()>>,
    /// The box that sets where Expedition Solver looks.
    area: Option<Entity<AreaBox>>,
    /// The last places told, and of which drawing: one overtaken says nothing more.
    told: Rc<RefCell<(Vec<Rect>, u64)>>,
    /// In a test: what the marks last said.
    said: String,
}
impl EventEmitter<OverEvent> for Over {}

impl Over {
    pub fn new(from: Sources, cx: &mut Context<Self>) -> Over {
        let (tell, mut told) = mpsc::unbounded();
        from.marks.told(move |hide| { let _ = tell.unbounded_send(hide); });
        cx.spawn(async move |this, cx| while let Some(hide) = told.next().await {
            if !hide && !this.read_with(cx, |o, _| o.news).unwrap_or(true) { cx.background_executor().timer(NEWS).await }
            // Asked for again meanwhile.
            let mut last = hide;
            while let Ok(h) = told.try_recv() { last = h }
            if this.update(cx, |o, cx| o.hold(last, cx)).is_err() { break }
        }).detach();
        Over { from, front: true, open: false, shows: false, prices: Prices::default(), asked: None, essence: Default::default(), expedition: Default::default(), popup: Default::default(), trees: Default::default(), zone: None, held: false, news: false, beside: vec![], asking: None, idle: None, area: None, told: Rc::default(), said: String::new() }
    }

    fn hold(&mut self, hold: bool, cx: &mut Context<Self>) {
        self.news = false;
        if hold { self.essence.unpin() }
        if std::mem::replace(&mut self.held, hold) != hold && (self.shows || !self.beside.is_empty()) { cx.notify() }
    }
    /// Another part of the app draws over the game there, in real pixels from the window's corner, but not while the
    /// marks are `away`: a scan would read it too.
    pub fn beside(&mut self, places: Vec<Rect>, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.beside, places.clone()) == places { return }
        if self.shows || !places.is_empty() { cx.notify() } else { self.gone(cx) }
    }
    pub fn away(&self) -> bool { self.held }

    /// The game, or the app over it, is in front. Behind something else the
    /// marks are off the screen, and back with the game.
    pub fn front(&mut self, front: bool, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.front, front) != front { self.changed(cx) }
    }
    /// Another game or league, or none: nothing of the old one stays.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.essence.clear();
        self.popup.clear();
        self.trees.clear();
        self.expedition.clear();
        (self.prices, self.asked) = (Prices::default(), None);
        self.changed(cx);
    }

    /// Where the game is in this window, when that isn't all of it. None: all.
    pub fn placed(&mut self, zone: Option<Bounds<Pixels>>, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.zone, zone) != zone && self.shows { cx.notify() }
    }
    /// Drawn over every window, with the overlay open.
    pub fn area(&self) -> Option<&Entity<AreaBox>> { self.area.as_ref() }
    pub fn zone(&self) -> Option<Bounds<Pixels>> { self.zone }
    /// New prices, or the settings changed: what's drawn follows. Cheap, with nothing drawn.
    pub fn known(&mut self, cx: &mut Context<Self>) {
        self.expedition.work_out(&self.from);
        self.changed(cx);
    }

    /// An event of a scan, exactly as the page gets it: `{topic, data}`.
    /// False: it's done here, and the page isn't to do it too.
    pub fn heard(&mut self, event: &Value, cx: &mut Context<Self>) -> bool {
        if event["topic"] == RUNESHAPE {
            let d = &event["data"];
            if d["type"] == "right-click" { self.expedition_click(&d["at"], cx); return false }
            if d["type"] == "state" && d["running"] == true { self.want_table(cx) }
            if self.expedition.heard(d, &self.from) { self.changed(cx) }
            self.idle = self.expedition.is_idle().then(|| cx.spawn(async move |this, cx| {
                cx.background_executor().timer(IDLE).await;
                let Ok(ask) = this.read_with(cx, |o, _| o.from.ask.clone()) else { return };
                cx.background_executor().spawn(async move {
                    // Watching by now: that goes on.
                    if expedition::value(ask("runeshape-scan-status", &Value::Null)).is_ok_and(|s| s["once"] == true) { ask("runeshape-scan-stop", &Value::Null); }
                }).await;
            }));
        }
        if event["topic"] == ESSENCE {
            let d = &event["data"];
            if d["running"] == true || d["type"] == "reading" { self.want_prices(cx) }
            if self.essence.heard(d, &self.from, &self.prices) { self.changed(cx) }
        }
        if event["data"]["type"] == "reading" { woke_ui::places::say(|| format!("marks read {} {}", event["topic"].as_str().unwrap_or_default(), event["data"]["reading"])) }
        if self.trees.heard(event) { self.changed(cx) }
        true
    }

    /// What the page found and leaves to the app to draw (`woke-dock`): a big
    /// Stacked decks hit, a build or an atlas strategy on the game's tree.
    pub fn told(&mut self, what: &Value, cx: &mut Context<Self>) {
        let ours = match what["kind"].as_str() {
            Some("deck-hit") => { self.popup.hit(&what["hit"], cx); true }
            Some("tree-marks") => self.trees.told(what),
            // "Read once" pressed in the page's own window.
            Some("essence-labels") => { self.labels(what, cx); false }
            _ => false,
        };
        if ours { self.changed(cx) }
    }
    /// The overlay is open, so the popup can be dragged and the marks have tooltips, or the game has the mouse.
    pub fn open(&mut self, open: bool, cx: &mut Context<Self>) {
        if !open { self.popup.let_go() }
        if !open && self.open && self.area.take().is_some() { cx.emit(OverEvent::Area) }
        if std::mem::replace(&mut self.open, open) != open && self.shows { cx.notify() }
    }

    /// A key of the player's, by its shortcut's target. True: it was ours, and
    /// the page isn't to hear of it. Scanning essences on and off stays the
    /// page's: it remembers a stop by hand for that map.
    pub fn key(&mut self, target: &str, cx: &mut Context<Self>) -> bool {
        match target.split(':').next().unwrap_or_default() {
            "woke-essence-once" => {
                self.want_prices(cx);
                self.essence.ask();
                let ask = self.from.ask.clone();
                cx.emit(OverEvent::Tell { topic: ESSENCE, data: json!({ "type": "once", "reading": true }) });
                self.asked_for(Some(ESSENCE), cx, move || expedition::value(ask("essence-scan-once", &Value::Null)), |o, said, cx| {
                    o.labels(&said, cx);
                    cx.emit(OverEvent::Tell { topic: ESSENCE, data: json!({ "type": "once", "labels": said["labels"] }) });
                });
            }
            "woke-runeshape-read" => self.expedition_read(cx),
            "woke-runeshape-carry" => self.expedition_carry(cx),
            "woke-runeshape-reset" => self.expedition_reset(cx),
            "woke-runeshape-area" => self.area_key(cx),
            _ => return false,
        }
        true
    }
    /// `work` off the drawing thread, then `done` with what it gave. A new key
    /// drops the answer of the last one. `topic`: the scan whose window hears
    /// that it failed; none for a rune looked for under the mouse.
    fn asked_for(&mut self, topic: Option<&'static str>, cx: &mut Context<Self>, work: impl FnOnce() -> Result<Value, String> + Send + 'static, done: impl FnOnce(&mut Over, Value, &mut Context<Over>) + 'static) {
        self.asking = Some(cx.spawn(async move |this, cx| {
            let got = cx.background_executor().spawn(async move { work() }).await;
            let _ = this.update(cx, |o, cx| match got { Ok(v) => done(o, v, cx), Err(why) => {
                o.essence.not_read();
                o.changed(cx);
                if let Some(topic) = topic { cx.emit(OverEvent::Tell { topic, data: json!({ "type": "once", "failed": why }) }) }
                cx.emit(OverEvent::Failed(why));
            } });
        }));
    }
    /// What `essence-scan-once` answered, for one the page asked for.
    pub fn labels(&mut self, answer: &Value, cx: &mut Context<Self>) {
        woke_ui::places::say(|| format!("marks read essence-labels {}", answer["labels"]));
        self.want_prices(cx);
        self.essence.pin(answer, &self.from, &self.prices, cx);
        self.changed(cx);
    }

    /// Looks at the saved prices, off this thread, unless it lately did.
    fn want_prices(&mut self, cx: &mut Context<Self>) {
        let book = (self.from.book)();
        let league = book.as_ref().map(|b| b.league.clone()).unwrap_or_default();
        if self.asked.as_ref().is_some_and(|(at, l)| at.elapsed() < PRICES_KEEP && *l == league) { return }
        self.asked = Some((Instant::now(), league.clone()));
        let ask = self.from.ask.clone();
        cx.spawn(async move |this, cx| {
            let got = cx.background_executor().spawn(async move {
                let saved = ask("market-latest", &json!({ "league": league, "count": 1 })).and_then(Result::ok).and_then(|t| Prices::saved(&t));
                Prices::newest(saved, book.as_deref())
            }).await;
            let _ = this.update(cx, |o, cx| {
                let Some(p) = got else { o.asked = None; return };
                o.prices = p;
                o.essence.rate_again(&o.from, &o.prices);
                if o.essence.any() { cx.notify() }
            });
        }).detach();
    }

    /// For a test: what the marks say, each time that changes. `marks say {}`: there are none.
    fn say(&mut self) {
        if !woke_ui::places::is_on() || self.held { return }
        let now = if self.shows { json!({ "essence": self.essence.says(), "expedition": self.expedition.says(), "trees": self.trees.says() }) } else { json!({}) }.to_string();
        if now != self.said { woke_ui::places::say(|| format!("marks say {now}")); self.said = now }
    }
    /// Something to draw came, went or is another.
    fn changed(&mut self, cx: &mut Context<Self>) {
        self.news = true;
        let shows = self.front && (self.essence.any() || self.expedition.any() || self.popup.any() || self.trees.any());
        if shows || self.shows { cx.notify() }
        if std::mem::replace(&mut self.shows, shows) == shows { return }
        cx.emit(OverEvent::Shows(shows));
        // The window may be put away without being drawn once more.
        if !shows {
            self.say();
            self.gone(cx);
        }
    }
    fn gone(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(GONE).await;
            let _ = this.update(cx, |o, _| if !o.shows { Told { marks: o.from.marks.clone(), last: o.told.clone() }.now(if o.held { vec![] } else { o.beside.clone() }) });
        }).detach();
    }
}

/// Says where the marks are: before a drawing shows the old places too, and
/// once it's on the screen only its own.
struct Told { marks: Arc<Marks>, last: Rc<RefCell<(Vec<Rect>, u64)>> }
impl Told {
    fn now(self, places: Vec<Rect>) {
        let mut l = self.last.borrow_mut();
        if l.0 != places { woke_ui::places::marks(places.iter().map(|r| [r.x, r.y, r.w, r.h])) }
        *l = (places.clone(), l.1 + 1);
        self.marks.at(places);
    }
    fn drawing(self, places: Vec<Rect>, window: &Window) {
        let mut l = self.last.borrow_mut();
        if l.0 == places { return }
        woke_ui::places::marks(places.iter().map(|r| [r.x, r.y, r.w, r.h]));
        self.marks.at(l.0.iter().chain(&places).copied().collect());
        *l = (places.clone(), l.1 + 1);
        let of = l.1;
        drop(l);
        // The first is when it's handed to the screen, the second when that has shown it.
        window.on_next_frame(move |window, _| window.on_next_frame(move |_, _| if self.last.borrow().1 == of { self.marks.at(places) }));
    }
}
fn pixels(b: &Bounds<Pixels>, from: &Bounds<Pixels>, scale: f32) -> Rect {
    let (a, z) = (b.origin - from.origin, b.bottom_right() - from.origin);
    let (x, y) = ((a.x.as_f32() * scale).floor() as i32, (a.y.as_f32() * scale).floor() as i32);
    Rect { x, y, w: (z.x.as_f32() * scale).ceil() as i32 - x, h: (z.y.as_f32() * scale).ceil() as i32 - y }
}

impl Render for Over {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.say();
        let live = (self.from.book)().and_then(|b| b.divine);
        let rates = self.prices.rates(live, (self.from.unit)());
        let live_rates = (self.from.book)().map(|b| b.rates((self.from.unit)())).unwrap_or_default();
        let places = look::Places::default();
        let tips = look::Tips { open: self.open, item: &*self.from.tip };
        let told = Told { marks: self.from.marks.clone(), last: self.told.clone() };
        let beside = if self.held { vec![] } else { self.beside.clone() };
        let all = self.zone.map_or(window.viewport_size(), |z| z.size);
        div().absolute().map(|d| match self.zone { Some(z) => d.left(z.origin.x).top(z.origin.y).w(z.size.width).h(z.size.height), None => d.top_0().left_0().size_full() }).overflow_hidden()
            .when(self.shows && !self.held, |d| d.children(self.trees.draw(&places, all.width)).children(self.essence.draw(&self.from, &self.prices, &rates, &places, tips)).children(self.expedition.draw(&self.from, &live_rates, all, &places, tips)).children(self.popup.draw(&self.from, &places, tips, cx)))
            // Last: the marks' places are known by now.
            .child(canvas(move |all, window, _| {
                let scale = window.scale_factor();
                told.drawing(places.0.borrow().iter().map(|b| pixels(b, &all, scale)).chain(beside.iter().copied()).collect(), window)
            }, |_, _, _, _| {}).absolute().top_0().left_0().size_full())
    }
}
