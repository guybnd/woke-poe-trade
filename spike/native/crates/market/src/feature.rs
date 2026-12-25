//! Market as a part of the app that works with no window open: price alerts at
//! every new price, and for its window what the shown tab needs, read only
//! while it's in sight.
use crate::alerts::{self, Side, Watched};
use crate::browse::{self, Extras, Group, Known, Price, Range, Series, Sort};
use crate::map::{self, Sizes, Tile, View, What};
use crate::moves::{self, Corrupted, Day, Line, Measure, Mover, Period, Then};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use woke_feature::facts::Facts;
use woke_feature::zone::Zone;
use woke_feature::{Asked, Cx, Feature, Lane, Log, Played};
use woke_net::prices::book::{PriceBook, Query, namespace_for_type};
use woke_net::prices::history::{Point, league_series, ninja_week};
use woke_net::prices::list::{Key, List};
use woke_net::prices::poe2::utc_day;
use woke_net::prices::units::Rates;

pub const KIND: &str = "woke-market-tracker";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab { Prices, Map, #[default] Movers, Watchlist }
impl Tab {
    pub const ALL: [Tab; 4] = [Tab::Prices, Tab::Map, Tab::Movers, Tab::Watchlist];
    pub fn id(self) -> &'static str { match self { Tab::Prices => "prices", Tab::Map => "map", Tab::Movers => "movers", Tab::Watchlist => "watchlist" } }
    pub fn of(id: &str) -> Tab { Tab::ALL.into_iter().find(|t| t.id() == id).unwrap_or_default() }
}

/// What the player picked, as it's in the settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Picks {
    pub tab: Tab,
    pub period: Period,
    /// Movers of one category.
    pub kind: Option<String>,
    pub corrupted: Corrupted,
    /// Movers with those hardly anybody trades.
    pub thin: bool,
    /// The lowest price in Movers, in divines.
    pub least: f64,
    /// The Prices tab: the category, and how its rows stand.
    pub category: Option<String>,
    pub range: Range,
    pub sort: Sort,
    pub desc: bool,
    /// Without thin ones and those with no price.
    pub sure: bool,
    /// Of the skill gems there.
    pub gems: Corrupted,
    pub map: View,
}
/// About 5 chaos or 5 exalts.
pub const LEAST: f64 = 0.03;
impl Picks {
    fn read(tool: &Value, poe2: bool) -> Picks {
        let own = alerts::game(tool, poe2);
        let word = |v: &Value| v.as_str().unwrap_or("").to_string();
        Picks {
            // A new player's opens on the prices (it has no settings yet).
            tab: if tool["view"].is_null() && tool["watchlist"].is_null() { Tab::Prices } else { Tab::of(&word(&tool["view"])) },
            period: Period::of(&word(&tool["period"])),
            kind: Some(word(&own["typeFilter"])).filter(|k| !k.is_empty()),
            corrupted: Corrupted::of(&word(&tool["corrupted"])),
            thin: tool["showThin"] == true,
            least: own["minDiv"].as_f64().filter(|m| *m >= 0.).unwrap_or(LEAST),
            category: Some(word(&own["priceCategory"])).filter(|k| !k.is_empty()),
            range: Range::of(&word(&tool["priceRange"])),
            sort: Sort::of(&word(&tool["priceSort"])),
            desc: tool["priceDesc"].as_bool().unwrap_or(true),
            sure: tool["priceSkipThin"] == true,
            gems: Corrupted::of(&word(&tool["priceCorrupted"])),
            map: View::of(&word(&tool["mapView"])),
        }
    }
    /// Those that "Clear filters" puts back.
    pub fn filtered(&self) -> bool { self.kind.is_some() || self.corrupted != Corrupted::Any || !self.thin }
}

/// The prices that are shown.
#[derive(Clone, Debug, PartialEq)]
pub struct Now { pub list: Arc<List>, /** When they were loaded. */ pub at: f64, /** From poe.ninja in this run, not the last ones the app saved. */ pub live: bool }
/// Why there are no movers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why { /** The app hasn't saved prices so far back. */ History, Filters }

#[derive(Clone, Debug, PartialEq)]
pub struct Row { pub watched: Watched, /** In chaos, by poe.ninja. */ pub now: Option<f64>, /** While the Watchlist is in sight. */ pub line: Option<Arc<Line>> }
/// For the note with Undo.
#[derive(Clone, Debug, PartialEq)]
pub struct Stopped { pub n: u32, pub of: Id }

/// What the Prices tab draws. Typing and its filters are the window's (`browse::filter`).
#[derive(Clone, Debug)]
pub struct Shelf {
    book: Arc<PriceBook>,
    pub groups: Arc<Vec<Group>>,
    pub extras: Arc<Extras>,
    /// The category that is open, with its rows as they are sorted.
    pub kind: Arc<str>,
    pub rows: Arc<Vec<Price>>,
    /// The saved prices for the range are being read.
    pub reading: bool,
}
impl Shelf {
    /// The row's page on poe.ninja.
    pub fn page(&self, r: &Price) -> Option<String> {
        let variant = Some(r.variant.to_string()).filter(|v| !v.is_empty());
        Some(self.book.find(&Query::new(namespace_for_type(&self.kind), &r.name, variant.as_deref()))?.url)
    }
}

/// What the Map tab draws.
#[derive(Clone, Debug, PartialEq)]
pub struct Map {
    pub tiles: Arc<Vec<Tile>>,
    /// Nothing is known yet of how much there is of each.
    pub reading: bool,
    /// poe.ninja's pages didn't all load.
    pub gaps: Option<Gaps>,
    pub picked: Option<Picked>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Gaps { /** Not one did. */ pub all: bool, /** The categories that aren't there. */ pub names: String, /** It's asked again by itself. */ pub again: bool, /** It asked to slow down: from when on, in ms. */ pub wait: Option<f64> }
impl Gaps {
    /// Under the map. `at`: that time as the player reads it.
    pub fn text(&self, at: &str) -> String {
        let next = if self.wait.is_some() { format!(" poe.ninja asked to slow down; trying again at {at}.") } else if self.again { " Trying again shortly.".into() } else { String::new() };
        format!("Some categories didn't load ({}), so they aren't on the map.{next}", self.names)
    }
}
/// The tile whose prices are shown under the map.
#[derive(Clone, Debug, PartialEq)]
pub struct Picked { pub item: Arc<map::Item>, /** By poe.ninja, of 7 days. */ pub week: Vec<Point>, /** Each day the app saved, and today; none while they're read. */ pub league: Option<Arc<Vec<Point>>> }

#[derive(Clone, Debug)]
pub struct Shown {
    pub poe2: bool,
    pub league: Arc<str>,
    pub picks: Picks,
    pub rates: Rates,
    /// Only while its window is in sight; none yet while they load.
    pub now: Option<Now>,
    /// poe.ninja's have been waited for long enough: they aren't coming by themselves.
    pub late: bool,
    /// The player is in town or in a hideout.
    pub home: bool,
    pub watched: Vec<Row>,
    /// Those past an alert that the player hasn't looked at.
    pub unseen: usize,
    /// Prices a period ago, for Movers and the search.
    pub then: Option<Arc<Then>>,
    pub movers: Arc<Vec<Mover>>,
    pub why: Option<Why>,
    pub divine_move: Option<f64>,
    pub stopped: Vec<Stopped>,
    /// While the Prices tab is in sight and poe.ninja's prices are here.
    pub shelf: Option<Shelf>,
    /// While the Map tab is.
    pub map: Option<Map>,
}
impl Shown {
    /// In town and in your hideout its icon is there while a price is past an alert.
    pub fn past(&self) -> impl Iterator<Item = &Row> { self.watched.iter().filter(|r| r.watched.past.is_some()) }
}

/// An item, by category, name and variant.
pub type Id = (String, String, String);
fn key(i: &Id) -> Key<'_> { (&i.0, &i.1, &i.2) }

#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    /// Its window came into sight, or went.
    Look(bool),
    /// Something is typed in the box that searches every price.
    Search(bool),
    Tab(Tab),
    Period(Period),
    Kind(Option<String>),
    Corrupted(Corrupted),
    Thin(bool),
    ClearFilters,
    Category(String),
    Range(Range),
    /// By this; again: the other way round.
    Sort(Sort),
    Sure(bool),
    Gems(Corrupted),
    Map(View),
    /// What didn't load of poe.ninja's pages.
    Retry,
    /// A tile's prices under the map; the same again closes them.
    Pick(Option<Id>),
    /// Watches it, or no longer.
    Watch(Id),
    Undo(u32),
    /// Typed in the unit shown; none: off.
    Alert(Id, Side, Option<f64>),
    /// The card opened, or "Mark alerts as seen".
    Seen,
    /// poe.ninja's prices, now.
    Again,
    /// Opens Settings on this page, at this setting.
    Settings(&'static str, &'static str),
}

/// Read from the files, and what for. What is there stays until the new is read.
struct Read<T> { of: Option<For>, got: Option<T> }
/// League, when the prices were loaded, a period or an item.
type For = (Arc<str>, f64, Id);
impl<T> Default for Read<T> { fn default() -> Self { Read { of: None, got: None } } }
impl<T> Read<T> {
    fn wants(&mut self, of: &For) -> bool { let new = self.of.as_ref() != Some(of); if new { self.of = Some(of.clone()) } new }
    /// The answer to that question, unless another was asked since.
    fn answer(&mut self, of: &For, got: Option<T>) -> bool { let mine = self.of.as_ref() == Some(of); if mine { self.got = got } mine }
}

#[derive(Default)]
pub struct Market {
    look: bool,
    search: bool,
    poe2: bool,
    league: Arc<str>,
    picks: Picks,
    rates: Rates,
    now: Option<Now>,
    zone: Zone,
    /// From when on poe.ninja's prices are `late`, in ms; none while nobody waits for them.
    wait: Option<f64>,
    late: bool,
    /// The last prices the app saved, until poe.ninja's are here.
    last: Read<Now>,
    watched: Vec<Watched>,
    /// Of what is watched, with no window open.
    prices: HashMap<Id, f64>,
    seen: HashSet<(bool, Id, Side)>,
    /// The prices the alerts were looked at with.
    checked: Option<f64>,
    then: Read<(Period, Arc<Then>)>,
    /// 24 hours ago, for the Watchlist.
    day: Read<Arc<Then>>,
    /// The days each watched item was saved, and the Exalted Orb's (PoE 2).
    days: HashMap<Id, Read<Vec<Day>>>,
    movers: Arc<Vec<Mover>>,
    why: Option<Why>,
    divine_move: Option<f64>,
    lines: HashMap<Id, Arc<Line>>,
    stopped: Vec<(Stopped, Value)>,
    /// PoE 2: what the game has, by the data folder it's from.
    known: Option<(PathBuf, Arc<Known>)>,
    /// The categories, of the prices loaded then.
    groups: Option<(f64, Arc<Vec<Group>>, Arc<Extras>)>,
    /// What was saved of a category over a range.
    series: Read<(Id, Series)>,
    shelf: Option<Shelf>,
    /// PoE 1's sizes of the map, and the reading of newer ones.
    sizes: Option<Sizes>,
    reading: Option<Sizes>,
    /// The page that is asked for: an answer to another is for a map that isn't there any more.
    page: Option<u32>,
    map: Option<Map>,
    picked: Option<Id>,
    history: Read<Vec<Day>>,
    count: u32,
}

/// A download takes a few seconds.
const LATE_MS: f64 = 10_000.;
/// How far back in the log to look for the zone you are in.
const BACK_MS: i64 = 3 * 3_600_000;
fn id(w: &Watched) -> Id { (w.kind.clone(), w.name.clone(), w.variant.clone()) }
fn orb() -> Id { ("Currency".into(), "Exalted Orb".into(), String::new()) }

impl Market {
    /// The tool's own settings, and what is watched in this game.
    fn read(&mut self, cx: &Cx<Self>) {
        let (settings, tool) = (cx.settings(), cx.tool(KIND));
        self.picks = Picks::read(&tool, self.poe2);
        self.rates.pick = woke_choices::unit(&settings, self.poe2);
        self.watched = alerts::watchlist(&tool, self.poe2);
    }
    fn change(&mut self, cx: &mut Cx<Self>, f: impl FnOnce(&mut Value)) {
        cx.change_tool(KIND, f);
        self.read(cx);
        self.again(cx);
    }

    /// Another game or league: nothing read for the last one shows in it.
    fn place(&mut self, cx: &mut Cx<Self>) {
        *self = Market { look: self.look, search: self.search, zone: std::mem::take(&mut self.zone), seen: std::mem::take(&mut self.seen), count: self.count, poe2: cx.played().poe2(), league: cx.played().league.clone(), ..Market::default() };
        self.read(cx);
        self.priced(cx);
    }

    /// The prices of the league, and what they mean for the alerts.
    fn priced(&mut self, cx: &mut Cx<Self>) {
        let book = cx.prices().clone();
        let Some(at) = book.updated_at.filter(|_| !book.not_live) else { return self.again(cx) };
        let tool = cx.tool(KIND);
        if self.look || !self.watched.is_empty() {
            let list = book.list();
            self.take(Now { list, at, live: true });
            // Once for each price: an alert just set waits for the next.
            if self.checked != Some(at) && alerts::any(&tool, self.poe2) { self.alert(cx) }
            self.checked = Some(at);
        } else { (self.rates.divine, self.rates.exalt) = (book.divine, book.exalt) }
        self.again(cx);
    }
    fn take(&mut self, now: Now) {
        (self.rates.divine, self.rates.exalt) = (now.list.divine, now.list.exalt);
        self.now = Some(now);
        self.price_watched();
    }
    fn price_watched(&mut self) {
        let Some(now) = &self.now else { return };
        self.prices = self.watched.iter().filter_map(|w| Some((id(w), now.list.find(w.key())?.chaos))).collect();
    }
    fn alert(&mut self, cx: &mut Cx<Self>) {
        let (prices, rates, poe2) = (&self.prices, self.rates, self.poe2);
        let mut fired = vec![];
        cx.change_tool(KIND, |t| fired = alerts::check(t, poe2, &rates, |k| prices.get(&(k.0.into(), k.1.into(), k.2.into())).copied()));
        self.read(cx);
        for f in fired { cx.alert(&f.title, &f.body) }
    }

    /// What is in sight, asked for and worked out anew.
    fn again(&mut self, cx: &mut Cx<Self>) {
        cx.changed();
        if !self.look {
            // Thousands of rows nobody looks at.
            (self.now, self.last, self.then, self.day, self.days, self.lines) = Default::default();
            (self.movers, self.why, self.divine_move) = Default::default();
            (self.groups, self.series, self.shelf) = Default::default();
            (self.map, self.picked, self.history) = Default::default();
            (self.wait, self.late) = Default::default();
            return;
        }
        if self.now.as_ref().is_some_and(|n| n.live) || self.league.is_empty() { (self.wait, self.late) = Default::default() } else { self.wait_for(cx, Duration::ZERO) }
        if self.now.is_none() { return self.last_saved(cx) }
        self.price_watched();
        if self.picks.tab == Tab::Movers || self.search { self.before(cx) }
        if self.picks.tab == Tab::Watchlist && !self.search { self.history(cx) }
        if self.picks.tab == Tab::Prices { self.shelve(cx) } else { (self.series, self.shelf) = Default::default() }
        if self.picks.tab == Tab::Map { self.lay(cx) } else { (self.map, self.picked, self.history) = Default::default() }
        self.work();
    }
    /// For poe.ninja's prices, after `pause`.
    fn wait_for(&mut self, cx: &mut Cx<Self>, pause: Duration) {
        let now = cx.now() as f64;
        let end = *self.wait.get_or_insert(now + pause.as_millis() as f64 + LATE_MS);
        self.late = now >= end;
        if !self.late { cx.tick_in(Duration::from_millis((end - now) as u64 + 1)) }
    }
    fn league(&self) -> String { self.league.to_string() }

    /// Until poe.ninja's are here, or when it doesn't answer.
    fn last_saved(&mut self, cx: &mut Cx<Self>) {
        // The other game's league can have the same name.
        let of: For = (self.league.clone(), 0., (if self.poe2 { "PoE 2".into() } else { String::new() }, String::new(), String::new()));
        if self.league.is_empty() || !self.last.wants(&of) { return }
        cx.ask_later(Lane::Files, "market-latest", json!({ "league": self.league(), "count": 1 }), move |said, me, cx| {
            let got = said.ok().and_then(|t| crate::pages::last_saved(&t, me.poe2)).map(|(at, list)| Now { list: Arc::new(list), at, live: false });
            if !me.last.answer(&of, None) || me.now.is_some() { return }
            if let Some(now) = got { me.take(now); me.again(cx) }
        });
    }

    /// The Prices tab: its categories, and the open one's rows.
    fn shelve(&mut self, cx: &mut Cx<Self>) {
        let book = cx.prices().clone();
        let Some(now) = self.now.clone().filter(|n| n.live) else { self.shelf = None; return };
        if self.groups.as_ref().is_none_or(|g| g.0 != now.at) {
            let known = self.known(cx);
            let extras = known.as_ref().map(|k| Extras::new(&book, &now.list, k)).unwrap_or_default();
            self.groups = Some((now.at, Arc::new(browse::groups(&now.list, &extras, known.as_deref())), Arc::new(extras)));
        }
        let Some((_, groups, extras)) = self.groups.clone() else { return };
        let all = || groups.iter().flat_map(|g| &g.all);
        let Some(kind) = all().find(|c| Some(&*c.kind) == self.picks.category.as_deref()).or_else(|| all().next()).map(|c| c.kind.clone()) else { self.shelf = None; return };
        let range = self.picks.range;
        let what: Id = (kind.to_string(), range.id().into(), String::new());
        if range.saved() {
            let of: For = (self.league.clone(), now.at, what.clone());
            if self.series.wants(&of) {
                // New prices leave the old line there until it's read; another category or range doesn't.
                if self.series.got.as_ref().is_some_and(|g| g.0 != what) { self.series.got = None }
                let what = what.clone();
                cx.ask_later(Lane::Files, "market-series", json!({ "league": self.league(), "type": &*kind, "span": range.ms() }), move |said, me, cx| {
                    let got = said.ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
                    if me.series.answer(&of, Some((what, got))) { me.again(cx) }
                });
            }
        }
        let saved = self.series.got.as_ref().filter(|g| g.0 == what).map(|g| &g.1);
        let mut rows = browse::rows(&book, &kind, extras.of(&kind));
        browse::over(&mut rows, range, saved, now.at);
        browse::sort(&mut rows, self.picks.sort, self.picks.desc);
        self.shelf = Some(Shelf { book, reading: range.saved() && saved.is_none(), groups, extras, kind, rows: Arc::new(rows) });
    }
    /// The Map tab: its tiles, and the picked one's prices.
    fn lay(&mut self, cx: &mut Cx<Self>) {
        let view = self.picks.map;
        let Some(now) = self.now.clone().filter(|n| n.live) else { self.map = None; return };
        if !self.poe2 { self.sizes(cx, false) }
        let known = self.known(cx);
        let sizes = self.sizes.as_ref();
        let tiles = map::tiles(map::items(cx.prices(), view, sizes), known.as_deref());
        let gaps = sizes.and_then(|s| Some(Gaps { all: s.nothing(), names: s.missing()?, again: !s.failed.is_empty(), wait: s.limited.then_some(s.again) }));
        let reading = !self.poe2 && sizes.is_none();
        let picked = tiles.iter().find_map(|t| match &t.what { What::Item(i) if self.picked.as_ref().is_some_and(|p| key(p) == (&i.kind, &i.name, &i.variant)) => Some(i.clone()), _ => None });
        if picked.is_none() { (self.picked, self.history) = Default::default() }
        let picked = picked.map(|item| {
            let what: Id = (item.kind.to_string(), item.name.to_string(), item.variant.to_string());
            let of: For = (self.league.clone(), now.at, what.clone());
            if self.history.wants(&of) {
                // New prices leave the line there; another item doesn't.
                if self.history.got.as_ref().is_some_and(|d| d.first().is_some_and(|d| d.item.key() != key(&what))) { self.history.got = None }
                cx.ask_later(Lane::Files, "market-daily-item", json!({ "league": self.league(), "type": what.0, "name": what.1, "variant": what.2 }), move |said, me, cx| {
                    let days = said.ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
                    if me.history.answer(&of, Some(days)) { me.again(cx) }
                });
            }
            let league = self.history.got.as_ref().map(|d| { let days: Vec<Point> = d.iter().map(|d| Point { ts: d.ts, chaos: d.item.chaos }).collect(); Arc::new(league_series(&days, Some(Point { ts: now.at, chaos: item.chaos }))) });
            Picked { week: ninja_week(item.chaos, &item.graph, now.at), league, item }
        });
        self.map = Some(Map { reading, tiles: Arc::new(tiles), gaps, picked });
    }
    /// PoE 1: poe.ninja's pages for how much there is of each, while the map is in sight.
    fn sizes(&mut self, cx: &mut Cx<Self>, retry: bool) {
        let view = self.picks.map;
        if self.sizes.as_ref().is_some_and(|s| s.view() != view) { self.sizes = None }
        if self.reading.as_ref().is_some_and(|s| s.view() != view) { (self.reading, self.page) = (None, None) }
        let now = cx.now() as f64;
        if self.reading.is_none() {
            self.reading = match &self.sizes { None => Some(Sizes::begin(view, &self.league, now)), Some(s) => s.next(&self.league, now, retry) };
        }
        if let Some(s) = self.sizes.as_ref().filter(|s| self.reading.is_none() && !s.failed.is_empty()) { cx.tick_in(std::time::Duration::from_millis((s.again - now).max(5000.) as u64)) }
        self.ask_page(cx);
    }
    /// One after the other. Out of sight nothing more is asked for: it goes on when the map is back.
    fn ask_page(&mut self, cx: &mut Cx<Self>) {
        let Some(kind) = self.reading.as_ref().filter(|_| self.page.is_none() && !self.league.is_empty()).and_then(Sizes::asks) else { return };
        self.count += 1;
        let n = self.count;
        self.page = Some(n);
        crate::pages::ask(cx, self.picks.map.page(), &self.league(), kind, move |reply, me: &mut Self, cx| {
            if me.page != Some(n) { return }
            me.page = None;
            let Some(r) = &mut me.reading else { return };
            r.answer(reply, cx.now() as f64);
            if r.asks().is_none() { me.sizes = me.reading.take(); me.again(cx) } else if me.look && me.picks.tab == Tab::Map { me.ask_page(cx) }
        });
    }
    /// Read once for each data there is. PoE 1 lists what poe.ninja has.
    fn known(&mut self, cx: &Cx<Self>) -> Option<Arc<Known>> {
        if !self.poe2 { return None }
        let root = cx.data_root();
        if self.known.as_ref().is_none_or(|k| k.0 != root) { self.known = Some((root.clone(), Arc::new(Known::load(&root)))) }
        self.known.as_ref().map(|k| k.1.clone())
    }

    fn before(&mut self, cx: &mut Cx<Self>) {
        let (Some(now), period) = (self.now.clone(), self.picks.period) else { return };
        let of: For = (self.league.clone(), now.at, (period.id().into(), String::new(), String::new()));
        if !self.then.wants(&of) { return }
        self.ask_then(cx, now, period, move |me, then| me.then.answer(&of, Some((period, Arc::new(then)))));
    }
    /// Every price a period before these.
    fn ask_then(&self, cx: &mut Cx<Self>, now: Now, period: Period, put: impl FnOnce(&mut Self, Then) -> bool + Send + 'static) {
        let (from, poe2) = (now.at - period.ms(), self.poe2);
        let (op, args) = if period == Period::D7 { ("market-daily-date", json!({ "league": self.league(), "date": utc_day(from) })) } else { ("market-at", json!({ "league": self.league(), "ts": from })) };
        cx.ask_later(Lane::Files, op, args, move |said: Asked, me: &mut Self, cx| {
            let saved = said.ok().and_then(|t| if period == Period::D7 { Then::day(&t, poe2) } else { Then::saved(&t, from, period, poe2) });
            let then = saved.unwrap_or_else(|| Then::by_line(&now.list, period, poe2));
            if put(me, then) { me.work(); cx.changed() }
        });
    }

    fn history(&mut self, cx: &mut Cx<Self>) {
        let Some(now) = self.now.clone().filter(|_| !self.watched.is_empty()) else { return };
        let of: For = (self.league.clone(), now.at, Id::default());
        if self.day.wants(&of) {
            let of = of.clone();
            self.ask_then(cx, now.clone(), Period::H24, move |me, then| me.day.answer(&of, Some(Arc::new(then))));
        }
        let mut ids: Vec<Id> = self.watched.iter().map(id).collect();
        self.days.retain(|k, _| ids.contains(k) || *k == orb());
        if self.poe2 { ids.push(orb()) }
        for i in ids {
            let of = of.clone();
            if !self.days.entry(i.clone()).or_default().wants(&of) { continue }
            cx.ask_later(Lane::Files, "market-daily-item", json!({ "league": self.league(), "type": i.0, "name": i.1, "variant": i.2 }), move |said, me, cx| {
                let days = said.ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
                if me.days.get_mut(&i).is_some_and(|d| d.answer(&of, Some(days))) { me.work(); cx.changed() }
            });
        }
    }

    /// From what is there, with no file read.
    fn work(&mut self) {
        let Some(now) = &self.now else { return };
        (self.movers, self.why, self.divine_move) = Default::default();
        if let Some(then) = self.compared().cloned() {
            self.divine_move = moves::divine_move(&self.rates, &then);
            if self.picks.tab == Tab::Movers {
                let want = moves::Want { least: self.rates.divine.map_or(0., |d| self.picks.least * d), kind: self.picks.kind.as_deref(), thin: self.picks.thin, corrupted: self.picks.corrupted };
                self.movers = Arc::new(moves::movers(&now.list, &then, &Measure::new(&self.rates, &then), want, self.poe2));
                self.why = if then.is_empty() { Some(Why::History) } else if self.movers.is_empty() { Some(Why::Filters) } else { None };
            }
        }
        let Some(day) = &self.day.got else { return };
        let orbs: HashMap<String, f64> = self.days.get(&orb()).and_then(|d| d.got.as_ref()).into_iter().flatten().map(|d| (d.date.clone(), d.item.chaos)).collect();
        self.lines = self.watched.iter().filter_map(|w| {
            let days = self.days.get(&id(w))?.got.as_ref()?;
            Some((id(w), Arc::new(moves::line(now.list.find(w.key()).map(|i| (i, now.at)), &w.name, days, &orbs, &self.rates, day))))
        }).collect();
    }
    /// Of the period picked, not one that was before.
    fn compared(&self) -> Option<&Arc<Then>> { self.then.got.as_ref().filter(|t| t.0 == self.picks.period).map(|t| &t.1) }
}

impl Feature for Market {
    const KINDS: &'static [&'static str] = &[KIND];
    const OWN_COPY: bool = true;
    type State = Shown;
    type Do = Do;

    fn state(&self) -> Shown {
        let watched: Vec<Row> = self.watched.iter().map(|w| { let i = id(w); Row { now: self.prices.get(&i).copied(), line: self.lines.get(&i).cloned(), watched: w.clone() } }).collect();
        Shown {
            poe2: self.poe2, league: self.league.clone(), picks: self.picks.clone(), rates: self.rates, now: self.now.clone(), late: self.late, home: self.zone.at_home(),
            unseen: self.watched.iter().filter(|w| w.past.is_some_and(|p| !self.seen.contains(&(self.poe2, id(w), p)))).count(),
            watched, then: self.compared().cloned(), movers: self.movers.clone(), why: self.why, divine_move: self.divine_move, stopped: self.stopped.iter().map(|s| s.0.clone()).collect(), shelf: self.shelf.clone(), map: self.map.clone(),
        }
    }
    fn start(&mut self, cx: &mut Cx<Self>) { self.place(cx) }
    fn back_to(&self, cx: &Cx<Self>) -> Option<i64> { Some(cx.now() - BACK_MS) }
    fn log(&mut self, log: Log<'_>, cx: &mut Cx<Self>) {
        let was = self.zone.at_home();
        for l in log.lines() { if let Some(said) = &l.said { self.zone.hear(Facts::of(cx.played().game), said, log.live()); } }
        if was != self.zone.at_home() { cx.changed() }
    }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) { if !was.same_place(cx.played()) { self.place(cx) } }
    fn prices(&mut self, cx: &mut Cx<Self>) { self.priced(cx) }
    fn settings(&mut self, cx: &mut Cx<Self>) {
        let was = (self.picks.clone(), self.rates.pick, self.watched.clone());
        self.read(cx);
        if was == (self.picks.clone(), self.rates.pick, self.watched.clone()) { return }
        // Something starred elsewhere: its price is wanted now.
        if self.now.is_none() && self.watched.iter().any(|w| !self.prices.contains_key(&id(w))) { self.priced(cx) } else { self.again(cx) }
    }

    fn tick(&mut self, cx: &mut Cx<Self>) { if self.look { self.again(cx) } }
    fn told(&mut self, topic: &str, _: &Value, cx: &mut Cx<Self>) { if topic == woke_feature::topics::DATA && self.look { self.groups = None; self.again(cx) } }

    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        let poe2 = self.poe2;
        match what {
            Do::Look(on) => if self.look != on { self.look = on; if on { self.priced(cx) } else { self.search = false; self.again(cx) } },
            Do::Search(on) => if self.search != on { self.search = on; self.again(cx) },
            Do::Tab(t) => self.change(cx, |w| w["view"] = t.id().into()),
            Do::Period(p) => self.change(cx, |w| w["period"] = p.id().into()),
            Do::Kind(k) => self.change(cx, |w| alerts::game_mut(w, poe2)["typeFilter"] = k.unwrap_or_default().into()),
            Do::Corrupted(c) => self.change(cx, |w| w["corrupted"] = c.id().into()),
            Do::Thin(on) => self.change(cx, |w| w["showThin"] = on.into()),
            Do::ClearFilters => self.change(cx, |w| { alerts::game_mut(w, poe2)["typeFilter"] = "".into(); w["corrupted"] = "any".into(); w["showThin"] = true.into() }),
            Do::Category(k) => self.change(cx, |w| alerts::game_mut(w, poe2)["priceCategory"] = k.into()),
            Do::Range(r) => self.change(cx, |w| w["priceRange"] = r.id().into()),
            Do::Sort(by) => { let desc = if by == self.picks.sort { !self.picks.desc } else { by != Sort::Name }; self.change(cx, |w| { w["priceSort"] = by.id().into(); w["priceDesc"] = desc.into() }) }
            Do::Sure(on) => self.change(cx, |w| w["priceSkipThin"] = on.into()),
            Do::Gems(c) => self.change(cx, |w| w["priceCorrupted"] = c.id().into()),
            Do::Map(v) => self.change(cx, |w| w["mapView"] = v.id().into()),
            Do::Retry => if self.look && self.picks.tab == Tab::Map && !self.poe2 { self.sizes(cx, true); self.again(cx) },
            Do::Pick(i) => { self.picked = i.filter(|i| self.picked.as_ref() != Some(i)); self.again(cx) }
            Do::Watch(i) => {
                let mut was = None;
                self.change(cx, |w| was = alerts::toggle(w, poe2, key(&i)));
                self.count += 1;
                // Each can be brought back as long as its note is up, whatever was starred since.
                if let Some(was) = was { self.stopped.push((Stopped { n: self.count, of: i }, was)); if self.stopped.len() > 8 { self.stopped.remove(0); } }
                cx.changed();
            }
            Do::Undo(n) => if let Some(at) = self.stopped.iter().position(|s| s.0.n == n) { let (_, was) = self.stopped.remove(at); self.change(cx, |w| alerts::back(w, poe2, &was)) },
            Do::Alert(i, side, typed) => { let rates = self.rates; self.change(cx, |w| alerts::set(w, poe2, key(&i), side, typed, &rates)) }
            Do::Seen => { let two = self.poe2; self.seen.retain(|s| s.0 != two); self.seen.extend(self.watched.iter().filter_map(|w| Some((two, id(w), w.past?)))); cx.changed() }
            Do::Again => {
                (self.wait, self.late) = Default::default();
                let pause = cx.prices_again();
                self.wait_for(cx, pause);
                cx.changed();
            }
            Do::Settings(page, find) => cx.open("settings", json!({ "page": page, "find": find })),
        }
    }
}
