//! What the app draws over the game itself: what a scan found, beside the
//! thing it was found on. One [`Over`], a child of the overlay's window, that
//! never takes the mouse. It draws only when something changed. See README.md.
mod essence;
#[doc(hidden)]
pub mod look;
mod popup;
pub mod prices;
#[doc(hidden)]
pub mod rules;
mod tree;

use gpui::{Context, EventEmitter, SharedString, Window, div, prelude::*};
use prices::Prices;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_net::prices::book::PriceBook;
use woke_net::prices::units::PriceUnit;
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
    pub unit: Rc<dyn Fn() -> PriceUnit>,
    /// An item's picture by its name.
    pub icon: Rc<dyn Fn(&str) -> Option<SharedString>>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum OverEvent {
    /// Whether there's anything to draw.
    Shows(bool),
    /// A key of ours couldn't do its work: why, for the player.
    Failed(String),
    /// A setting was changed here (the popup's place): to be saved.
    Changed,
}

/// How old the saved prices may get while a scan runs before they're looked
/// at again. Today's page reads them after each save, about each half hour.
const PRICES_KEEP: Duration = Duration::from_secs(120);

pub struct Over {
    from: Sources,
    front: bool,
    shows: bool,
    prices: Prices,
    /// When they were asked for, and the league.
    asked: Option<(Instant, String)>,
    essence: essence::Essence,
    popup: popup::Popup,
    trees: tree::Trees,
}
impl EventEmitter<OverEvent> for Over {}

impl Over {
    pub fn new(from: Sources) -> Over { Over { from, front: true, shows: false, prices: Prices::default(), asked: None, essence: Default::default(), popup: Default::default(), trees: Default::default() } }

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
        (self.prices, self.asked) = (Prices::default(), None);
        self.changed(cx);
    }

    /// An event of a scan, exactly as the page gets it: `{topic, data}`.
    pub fn heard(&mut self, event: &Value, cx: &mut Context<Self>) {
        if event["topic"] == "essence-scan" {
            let d = &event["data"];
            if d["running"] == true || d["type"] == "reading" { self.want_prices(cx) }
            if self.essence.heard(d, &self.from, &self.prices) { self.changed(cx) }
        }
        if self.trees.heard(event) { self.changed(cx) }
    }

    /// What the page found and leaves to the app to draw (`woke-dock`): a big
    /// Stacked decks hit, a build or an atlas strategy on the game's tree.
    pub fn told(&mut self, what: &Value, cx: &mut Context<Self>) {
        let ours = match what["kind"].as_str() {
            Some("deck-hit") => { self.popup.hit(&what["hit"], cx); true }
            Some("tree-marks") => self.trees.told(what),
            _ => false,
        };
        if ours { self.changed(cx) }
    }
    /// The overlay is open, so the popup can be dragged, or the game has the mouse.
    pub fn open(&mut self, open: bool, cx: &mut Context<Self>) {
        if self.popup.open(open) { self.changed(cx) }
    }

    /// A key of the player's, by its shortcut's target. True: it was ours, and
    /// the page isn't to hear of it. Scanning essences on and off stays the
    /// page's: it remembers a stop by hand for that map.
    pub fn key(&mut self, target: &str, cx: &mut Context<Self>) -> bool {
        if !target.starts_with("woke-essence-once:") { return false }
        self.want_prices(cx);
        let ask = self.from.ask.clone();
        let task = cx.spawn(async move |this, cx| {
            let said = cx.background_executor().spawn(async move { ask("essence-scan-once", &Value::Null) }).await;
            let _ = this.update(cx, |o, cx| match said {
                Some(Ok(text)) => o.labels(&serde_json::from_str(&text).unwrap_or_default(), cx),
                Some(Err(why)) => cx.emit(OverEvent::Failed(why)),
                None => {}
            });
        });
        self.essence.read(task);
        true
    }
    /// What `essence-scan-once` answered, for one the page asked for.
    pub fn labels(&mut self, answer: &Value, cx: &mut Context<Self>) {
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
                saved.or_else(|| book.map(|b| Prices::live(&b)))
            }).await;
            let _ = this.update(cx, |o, cx| {
                let Some(p) = got else { o.asked = None; return };
                o.prices = p;
                o.essence.rate_again(&o.from, &o.prices);
                if o.essence.any() { cx.notify() }
            });
        }).detach();
    }

    /// Something to draw came, went or is another.
    fn changed(&mut self, cx: &mut Context<Self>) {
        let shows = self.front && (self.essence.any() || self.popup.any() || self.trees.any());
        if shows || self.shows { cx.notify() }
        if std::mem::replace(&mut self.shows, shows) != shows { cx.emit(OverEvent::Shows(shows)) }
    }
}

impl Render for Over {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let live = (self.from.book)().and_then(|b| b.divine);
        let rates = self.prices.rates(live, (self.from.unit)());
        div().absolute().top_0().left_0().size_full().overflow_hidden().when(self.shows, |d| d.children(self.trees.draw()).children(self.essence.draw(&self.from, &self.prices, &rates)).children(self.popup.draw(&self.from, cx)))
    }
}
