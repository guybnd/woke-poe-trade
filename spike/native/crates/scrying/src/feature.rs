//! Scrying as a part of the app that works with no window open: the maps by what their
//! orb adds, worked out only while somebody looks, and the look-ups of orbs on trade.
use crate::KIND;
use crate::scry::{self, Quote, Ranked, Row, Sort, label};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;
use woke_feature::{Cx, Feature, Lane, Played, topics};
use woke_net::prices::book::PriceBook;
use woke_net::prices::cards::CardDrops;
use woke_net::prices::list::List;
use woke_net::prices::units::{PriceUnit, Rates};
use woke_window::place::move_size;

/// "Price orbs" looks up so many of the best maps.
const TOP: usize = 8;
const HOUR: f64 = 3_600_000.;

/// What the app does for it: the trade site, and the game's items.
pub trait Outside: Send + Sync {
    /// The trade site's id of each of these areas that has a Scrying Orb. None: the game's items couldn't be read.
    fn areas(&self, played: &Played, names: &[String]) -> Option<HashMap<String, String>>;
    /// The price of a map's orb as last looked up.
    fn quote(&self, played: &Played, map: &str) -> Option<Quote>;
    /// Looked up within the hour, and nothing was for sale.
    fn is_none_listed(&self, played: &Played, map: &str) -> bool;
    /// It waits for its look-up.
    fn is_asked(&self, map: &str) -> bool;
    /// Looks these up one by one, in place of the list asked for before.
    fn look_up(&self, played: &Played, maps: &[String]);
    /// Looks this one up first; it's still done when the window shuts.
    fn ask(&self, played: &Played, map: &str);
    /// Nothing more of the list is looked up.
    fn stop(&self);
    /// The trade site's page of an area's orbs.
    fn page(&self, played: &Played, area: &str) -> Option<String>;
}

/// What the maps are worth now. Empty until somebody looks.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// The maps' cards are read.
    pub ready: bool,
    pub prices_at: Option<f64>,
    pub rates: Rates,
    pub sort: Sort,
    pub per_map: f64,
    /// The map you run, and every one it can be.
    pub from: Option<String>,
    pub all: Arc<Vec<String>>,
    /// What its own cards make in a run. None: none of them has a price, so every gain reads high.
    pub baseline: Option<f64>,
    pub rows: Arc<Vec<Row>>,
    pub ranked: Ranked,
    /// The row that is open.
    pub open: Option<usize>,
    /// Maps whose orb is being looked up, and those of which none was for sale.
    pub asked: HashSet<String>,
    pub none_listed: HashSet<String>,
    /// The trade site can be searched: its league and a Divine Orb's price are known.
    pub trades: bool,
    pub hotkey: Option<String>,
    pub title: Option<String>,
    /// The player has the tool: what they pick is kept.
    pub kept: bool,
    /// It works for a window. Not after a fault: the window says so again.
    pub looked_at: bool,
}
impl State {
    /// What "Price orbs" looks up: the open one first, then the best that poe.ninja has no price of. Or why there is nothing to.
    pub fn to_price(&self, now: f64) -> Result<Vec<String>, &'static str> {
        let left = |i: &usize| !self.rows[*i].orb.is_some_and(|o| o.ninja);
        let mut unpriced: Vec<usize> = self.ranked.good.iter().copied().filter(left).collect();
        let first = self.open.filter(|i| unpriced.contains(i));
        unpriced.sort_by(|a, b| self.rows[*b].gain.partial_cmp(&self.rows[*a].gain).unwrap_or(std::cmp::Ordering::Equal));
        let all: Vec<&Row> = first.into_iter().chain(unpriced.into_iter().take(TOP).filter(|i| Some(*i) != first)).map(|i| &self.rows[i]).collect();
        if all.is_empty() { return Err(if self.ranked.good.is_empty() { "No map to price" } else { "poe.ninja prices them all" }) }
        if all.iter().all(|r| self.none_listed.contains(&r.map) || r.orb.is_some_and(|o| now - o.at < HOUR)) { return Err("Looked up within the hour") }
        Ok(all.into_iter().map(|r| r.map.clone()).collect())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    /// Its window came into sight, or went.
    Open(bool),
    Pick(String),
    Sort(Sort),
    /// How many of its own cards a map drops.
    PerMap(f64),
    From(Option<String>),
    /// These on trade, or this one.
    Price(Vec<String>),
    PriceOne(String),
    /// Its orbs on the trade site, in the browser.
    Buy(String),
    /// A price came from the trade site.
    Quoted,
}

/// The maps' cards, the maps an orb can name, and the trade site's id of each one's area.
struct Known { drops: CardDrops, all: Arc<Vec<String>>, areas: HashMap<String, String> }

pub struct Scrying {
    out: Arc<dyn Outside>,
    /// Of the settings, to tell whether it's this tool that changed.
    tool: Value,
    unit: PriceUnit,
    /// Somebody looks at it.
    open: bool,
    known: Option<Known>,
    /// It's being read; the number is another for each read, so a late one is nobody's.
    reads: Option<u32>,
    count: u32,
    book: Option<(Arc<PriceBook>, Arc<List>)>,
    now: State,
}
impl Scrying {
    pub fn new(out: Arc<dyn Outside>) -> Scrying { Scrying { out, tool: Value::Null, unit: PriceUnit::default(), open: false, known: None, reads: None, count: 0, book: None, now: State::default() } }
    fn word(&self, key: &str) -> Option<String> { self.tool[key].as_str().filter(|t| !t.is_empty()).map(Into::into) }

    /// Reads which cards each map has, once somebody looks.
    fn learn(&mut self, cx: &mut Cx<Self>) {
        if self.known.is_some() || self.reads.is_some() { return }
        self.count += 1;
        let (count, out, played, file) = (self.count, self.out.clone(), cx.played().clone(), cx.data_root().join("data/card-drops.json"));
        self.reads = Some(count);
        cx.later(Lane::Aside, move || {
            let drops: CardDrops = serde_json::from_slice(&std::fs::read(file).ok()?).ok()?;
            let areas = out.areas(&played, &drops.maps().map(|m| label(m.0).to_string()).collect::<Vec<_>>())?;
            Some(Known { all: Arc::new(scry::scryable(&drops, |m| areas.contains_key(label(m)))), drops, areas })
        }, move |known, me, cx| {
            if me.reads != Some(count) { return }
            me.reads = None;
            if known.is_none() { cx.log("scrying: the maps' cards couldn't be read") }
            me.known = known;
            me.work(cx);
        });
    }
    /// Works out what is looked at; nothing when nobody does.
    fn work(&mut self, cx: &mut Cx<Self>) {
        cx.changed();
        let poe2 = cx.played().poe2();
        let per_map = self.tool["cardsPerMap"].as_f64().unwrap_or(3.);
        let sort = if self.tool["sort"] == "payback" { Sort::Payback } else { Sort::Gain };
        self.now = State { hotkey: self.word("hotkey"), title: self.word("wmTitle"), kept: !self.tool.is_null(), looked_at: self.open, sort, per_map, ..State::default() };
        if !self.open || poe2 { self.book = None; return }
        let book = cx.prices();
        self.now.prices_at = book.updated_at.filter(|_| !book.is_empty());
        self.now.rates = book.rates(self.unit);
        self.now.trades = self.now.rates.divine.is_some() && !cx.played().league.is_empty();
        let Some(known) = &self.known else { return };
        // A map saved before the list was only those that can be scried counts as not set.
        let from = self.word("fromMap").filter(|m| known.all.contains(m));
        (self.now.ready, self.now.all) = (true, known.all.clone());
        if self.now.prices_at.is_some() {
            if self.book.as_ref().is_none_or(|b| !Arc::ptr_eq(&b.0, book)) { self.book = Some((book.clone(), book.list())) }
            let list = &self.book.as_ref().expect("read just now").1;
            let mut of: [HashMap<&str, f64>; 2] = Default::default();
            for (i, chaos) in list.counted() {
                let kind = match &*i.kind { "DivinationCard" => 0, "ScryingOrb" if i.variant.is_empty() => 1, _ => continue };
                of[kind].entry(&i.name).or_insert(chaos);
            }
            let price = |n: &str| of[0].get(n).copied();
            let played = cx.played();
            let rows = scry::rows(&known.drops, &known.all, price, per_map, from.as_deref(), |m| scry::quote(of[1].get(label(m)).copied(), || self.out.quote(played, m)));
            self.now.baseline = scry::baseline(&known.drops, from.as_deref(), price, per_map);
            self.now.ranked = scry::rank(&rows, sort);
            self.now.open = rows.iter().position(|r| self.tool["selected"] == r.map.as_str()).or(self.now.ranked.good.first().copied()).or((!rows.is_empty()).then_some(0));
            let those = |is: &dyn Fn(&str) -> bool| rows.iter().filter(|r| is(&r.map)).map(|r| r.map.clone()).collect();
            self.now.asked = those(&|m| self.out.is_asked(m));
            self.now.none_listed = those(&|m| self.out.is_none_listed(played, m));
            // That holds for an hour.
            if !self.now.none_listed.is_empty() { cx.tick_in(Duration::from_secs(60)) }
            self.now.rows = Arc::new(rows);
        }
        self.now.from = from;
    }
    /// The settings as they are now. True: something of its own is other than before.
    fn look(&mut self, cx: &mut Cx<Self>) -> bool {
        if !cx.tool(KIND)["wokeSizes"]["scrying"].is_null() { cx.change_tool(KIND, |w| { move_size(w, "scrying", None); }) }
        let now = (cx.tool(KIND), woke_choices::unit(&cx.settings(), false));
        // Shut: nothing more of the list is looked up. It goes on while you play with the window left open.
        if is_up(&self.tool) && !is_up(&now.0) { self.out.stop() }
        let other = now.0 != self.tool || now.1 != self.unit;
        (self.tool, self.unit) = now;
        other
    }
    fn set(&self, key: &'static str, v: Value, cx: &Cx<Self>) {
        // Nobody has the tool: nothing is kept for it.
        if !cx.tool(KIND).is_null() { cx.change_tool(KIND, |w| w[key] = v) }
    }
    /// With no game running it reads the game's items first.
    fn ask(&self, cx: &mut Cx<Self>, f: impl FnOnce(&dyn Outside, &Played) + Send + 'static) {
        if !self.now.trades { return }
        let (out, played) = (self.out.clone(), cx.played().clone());
        cx.later(Lane::Aside, move || f(&*out, &played), |(), me, cx| {
            if !is_up(&me.tool) { me.out.stop() }
            me.work(cx);
        });
    }
}

impl Feature for Scrying {
    const KINDS: &'static [&'static str] = &[KIND];
    type State = State;
    type Do = Do;

    fn state(&self) -> State { self.now.clone() }
    fn start(&mut self, cx: &mut Cx<Self>) {
        self.look(cx);
        self.work(cx);
    }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        match what {
            Do::Open(on) => {
                self.open = on;
                if on && !cx.played().poe2() { self.learn(cx) }
                self.work(cx);
            }
            // The settings come back changed, and with them the numbers.
            Do::Pick(map) => self.set("selected", map.into(), cx),
            Do::Sort(s) => self.set("sort", (if s == Sort::Payback { "payback" } else { "gain" }).into(), cx),
            Do::PerMap(n) => self.set("cardsPerMap", if n.fract() == 0. { json!(n as i64) } else { json!(n) }, cx),
            Do::From(map) => self.set("fromMap", map.into(), cx),
            Do::Price(maps) => self.ask(cx, move |out, played| out.look_up(played, &maps)),
            Do::PriceOne(map) => self.ask(cx, move |out, played| out.ask(played, &map)),
            Do::Buy(map) => {
                let Some(area) = self.known.as_ref().and_then(|k| k.areas.get(label(&map))) else { return };
                if let Some(url) = self.out.page(cx.played(), area) { cx.link(&url) }
            }
            Do::Quoted => if self.open { self.work(cx) },
        }
    }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) {
        if was.same_place(cx.played()) { return }
        self.out.stop();
        self.look(cx);
        if self.open && !cx.played().poe2() { self.learn(cx) }
        self.work(cx);
    }
    fn tick(&mut self, cx: &mut Cx<Self>) { if self.open { self.work(cx) } }
    fn prices(&mut self, cx: &mut Cx<Self>) { if self.open { self.work(cx) } }
    /// New maps and cards; or they can be read now.
    fn told(&mut self, topic: &str, _: &Value, cx: &mut Cx<Self>) {
        if topic != topics::DATA || cx.played().poe2() { return }
        (self.known, self.reads) = (None, None);
        if self.open { self.learn(cx) }
    }
    fn settings(&mut self, cx: &mut Cx<Self>) {
        if self.look(cx) { self.work(cx) }
    }
    fn stop(&mut self, _: &mut Cx<Self>) { self.out.stop() }
}
/// Its window is open, minimized too, whether or not the overlay is.
fn is_up(tool: &Value) -> bool { tool["wmWants"] == "show" }
/// What a new entry of the tool in the settings has.
pub fn first() -> Value {
    json!({ "wmFlags": ["invisible-on-blur"], "wmTitle": "Scrying", "anchor": { "pos": "tl", "x": 10, "y": 12 }, "selected": null, "sort": "gain", "cardsPerMap": 3, "fromMap": null })
}
