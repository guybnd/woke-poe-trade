//! Market as a part of the app that works with no window open: price alerts at
//! every new price, and for its window what the shown tab needs, read only
//! while it's in sight.
use crate::alerts::{self, Side, Watched};
use crate::moves::{self, Corrupted, Day, Line, Measure, Mover, Period, Snapshot, Then};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use woke_feature::{Asked, Cx, Feature, Lane, Played};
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
pub struct Stopped { pub n: u32, pub name: String }

#[derive(Clone, Debug)]
pub struct Shown {
    pub poe2: bool,
    pub league: Arc<str>,
    pub picks: Picks,
    pub rates: Rates,
    /// Only while its window is in sight; none yet while they load.
    pub now: Option<Now>,
    pub watched: Vec<Row>,
    /// Those past an alert that the player hasn't looked at.
    pub unseen: usize,
    /// Prices a period ago, for Movers and the search.
    pub then: Option<Arc<Then>>,
    pub movers: Arc<Vec<Mover>>,
    pub why: Option<Why>,
    pub divine_move: Option<f64>,
    pub stopped: Option<Stopped>,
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
    /// Watches it, or no longer.
    Watch(Id),
    Undo(u32),
    /// Typed in the unit shown; none: off.
    Alert(Id, Side, Option<f64>),
    /// The card opened, or "Mark alerts as seen".
    Seen,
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
    /// The last prices the app saved, until poe.ninja's are here.
    last: Read<Now>,
    watched: Vec<Watched>,
    /// Of what is watched, with no window open.
    prices: HashMap<Id, f64>,
    seen: HashSet<(Id, Side)>,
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
    stopped: Option<(Stopped, Value)>,
    count: u32,
}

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
        *self = Market { look: self.look, search: self.search, seen: std::mem::take(&mut self.seen), count: self.count, poe2: cx.played().poe2(), league: cx.played().league.clone(), ..Market::default() };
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
            return;
        }
        if self.now.is_none() { return self.last_saved(cx) }
        self.price_watched();
        if self.picks.tab == Tab::Movers || self.search { self.before(cx) }
        if self.picks.tab == Tab::Watchlist && !self.search { self.history(cx) }
        self.work();
    }
    fn league(&self) -> String { self.league.to_string() }

    /// Until poe.ninja's are here, or when it doesn't answer.
    fn last_saved(&mut self, cx: &mut Cx<Self>) {
        let of: For = (self.league.clone(), 0., Id::default());
        if self.league.is_empty() || !self.last.wants(&of) { return }
        cx.ask_later(Lane::Files, "market-latest", json!({ "league": self.league(), "count": 1 }), move |said, me, cx| {
            let snap = said.ok().and_then(|t| serde_json::from_str::<Vec<Snapshot>>(&t).ok()).and_then(|l| l.into_iter().next());
            let poe2 = me.poe2;
            let got = snap.map(|s| Now { list: Arc::new(List::new(once(s.items), poe2)), at: s.ts, live: false });
            if !me.last.answer(&of, None) || me.now.is_some() { return }
            if let Some(now) = got { me.take(now); me.again(cx) }
        });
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
/// Snapshots of before December 2026 have some rows twice.
fn once(items: Vec<woke_net::prices::list::Item>) -> Vec<woke_net::prices::list::Item> {
    let mut seen = HashSet::new();
    items.into_iter().filter(|i| seen.insert((i.kind.clone(), i.name.clone(), i.variant.clone()))).collect()
}

impl Feature for Market {
    const KINDS: &'static [&'static str] = &[KIND];
    type State = Shown;
    type Do = Do;

    fn state(&self) -> Shown {
        let watched: Vec<Row> = self.watched.iter().map(|w| { let i = id(w); Row { now: self.prices.get(&i).copied(), line: self.lines.get(&i).cloned(), watched: w.clone() } }).collect();
        Shown {
            poe2: self.poe2, league: self.league.clone(), picks: self.picks.clone(), rates: self.rates, now: self.now.clone(),
            unseen: self.watched.iter().filter(|w| w.past.is_some_and(|p| !self.seen.contains(&(id(w), p)))).count(),
            watched, then: self.compared().cloned(), movers: self.movers.clone(), why: self.why, divine_move: self.divine_move, stopped: self.stopped.as_ref().map(|s| s.0.clone()),
        }
    }
    fn start(&mut self, cx: &mut Cx<Self>) { self.place(cx) }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) { if !was.same_place(cx.played()) { self.place(cx) } }
    fn prices(&mut self, cx: &mut Cx<Self>) { self.priced(cx) }
    fn settings(&mut self, cx: &mut Cx<Self>) {
        let was = (self.picks.clone(), self.rates.pick, self.watched.clone());
        self.read(cx);
        if was == (self.picks.clone(), self.rates.pick, self.watched.clone()) { return }
        // Something starred elsewhere: its price is wanted now.
        if self.now.is_none() && self.watched.iter().any(|w| !self.prices.contains_key(&id(w))) { self.priced(cx) } else { self.again(cx) }
    }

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
            Do::Watch(i) => {
                let mut was = None;
                self.change(cx, |w| was = alerts::toggle(w, poe2, key(&i)));
                self.count += 1;
                self.stopped = was.map(|was| (Stopped { n: self.count, name: i.1 }, was));
                cx.changed();
            }
            Do::Undo(n) => if let Some((_, was)) = self.stopped.take_if(|s| s.0.n == n) { self.change(cx, |w| alerts::back(w, poe2, &was)) },
            Do::Alert(i, side, typed) => { let rates = self.rates; self.change(cx, |w| alerts::set(w, poe2, key(&i), side, typed, &rates)) }
            Do::Seen => { self.seen = self.watched.iter().filter_map(|w| Some((id(w), w.past?))).collect(); cx.changed() }
        }
    }
}
