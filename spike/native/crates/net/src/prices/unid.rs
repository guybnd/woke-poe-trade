//! What a unique sells for unidentified: its price when a hidden roll sets its
//! worth. Looked up on the trade site on a click, one at a time and well
//! spaced (it spends the same rate limit as price checks), and kept a while.

use super::card::num;
use crate::table::insight::median;
use super::units::{PriceUnit, Rates, worth_a_divine};
use super::variable::{POE1, is_variable, version};
use super::worth::Worth;
use crate::client::{Client, ClientOptions, Search, trade_link};
use crate::job::{Job, lock};
use crate::trade::allowance::BAD_SHARE;
use crate::trade::listing::Listing;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;
use woke_core::{GameData, Namespace};

// ---- the search ----

/// A unique's one base. Those on several (Grand Spectrum) have none: searching
/// the first would hide the others.
fn unique_base(data: &GameData, name: &str) -> Option<String> {
    let mut bases = data.items_by_ref(Namespace::Unique, name)?.into_iter().map(|u| u.unique.as_ref().map(|x| x.base.clone()));
    let first = bases.next()??;
    bases.all(|b| b.as_ref() == Some(&first)).then_some(first)
}

/// Instant buyouts of a named unique, card or base, cheapest first. Plain
/// "online" finds next to nothing now. `identified`: None for either.
pub fn trade_query(data: &GameData, name: &str, identified: Option<bool>) -> Value {
    let poe2 = data.is_poe2();
    let listed = POE1.iter().find(|(n, _)| !poe2 && *n == name).map(|(_, b)| b.to_string());
    let broken = (name == "The Broken Elegy").then(|| "Foul Staff".to_string());
    let base = listed.or(broken).or_else(|| unique_base(data, name));
    let is_unique = is_variable(name, poe2) || data.items_by_ref(Namespace::Unique, name).is_some();
    let mut query = json!({ "status": { "option": "securable" } });
    match base {
        Some(base) => {
            query["name"] = name.into();
            query["type"] = base.into();
        }
        None => query[if is_unique { "name" } else { "type" }] = name.into(),
    }
    query["stats"] = json!([]);
    query["filters"] = match identified {
        Some(yes) => json!({ "misc_filters": { "filters": { "identified": { "option": yes.to_string() } } } }),
        None => json!({}),
    };
    json!({ "query": query, "sort": { "price": "asc" } })
}

/// Instant buyouts of that version of a unique ("Voices, 3 sockets"), cheapest first.
pub fn version_query(data: &GameData, key: &str) -> Option<Value> {
    let (name, v) = version(key, data.is_poe2())?;
    let stat = data.stat_by_ref(v.stat)?.into_stats().into_iter().find(|s| s.ref_ == v.stat)?;
    let id = stat.trade.ids.get("explicit")?.first()?.clone();
    let mut asked = trade_query(data, name, None);
    let line = match v.rolled { Some(n) => json!({ "id": id, "value": { "min": n, "max": n } }), None => json!({ "id": id }) };
    asked["query"]["stats"] = json!([{ "type": "and", "filters": [line] }]);
    Some(asked)
}

/// The trade site's page for unidentified (or identified) copies.
pub fn trade_url(client: &Client, data: &GameData, league: &str, name: &str, identified: bool) -> String {
    trade_link(&client.options(), league, &trade_query(data, name, Some(identified)), None)
}

/// The trade site's page for what a saved price is of, a version's too.
pub fn search_url(opts: &ClientOptions, data: &GameData, league: &str, name: &str) -> Option<String> {
    Some(trade_link(opts, league, &(UNIDENTIFIED.search)(data, name)?.0, None))
}

/// The middle of the cheapest few in chaos, so a bait listing doesn't set the
/// price. None with fewer than `min` priced.
pub fn quote(listings: &[Listing], worth: &Worth, min: usize) -> Option<f64> {
    let prices: Vec<f64> = listings.iter().filter_map(|l| worth.plain(l)).collect();
    (prices.len() >= min.max(1)).then(|| median(&prices))
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Quote {
    /// None: looked, and found too few listings.
    pub chaos: Option<f64>,
    pub listings: f64,
    pub ts: f64,
}

/// What a store looks up, and where it keeps that.
#[derive(Clone, Copy)]
pub struct Wares {
    /// PoE 1's file and PoE 2's: both games have a Standard, and things of the same name.
    pub files: [&'static str; 2],
    /// A name's search, and how few listings still make a price. None: the site has no such thing.
    pub search: fn(&GameData, &str) -> Option<(Value, usize)>,
}
/// An unidentified price replaces poe.ninja's, so it needs a few listings.
const UNIDENTIFIED: Wares = Wares {
    files: ["unid-prices.json", "unid-prices-poe2.json"],
    search: |data, name| {
        // Few of the best version are ever listed.
        if version(name, data.is_poe2()).is_some() { return Some((version_query(data, name)?, 1)) }
        let unid = is_variable(name, data.is_poe2());
        Some((trade_query(data, name, unid.then_some(false)), if unid { 3 } else { 1 }))
    },
};

/// Ten listings each.
const MOST_READS: usize = 3;
/// Looks one name up.
fn look_up(client: &Client, wares: Wares, data: Arc<GameData>, league: String, name: String, worth: Worth) -> Job<Quote> {
    client.job(move |c, cancel| {
        let Some((body, min)) = (wares.search)(&data, &name) else { return Ok(Quote { chaos: None, listings: 0.0, ts: c.clock.wall() }) };
        let found = c.search(&Search { body, league, ..Default::default() }, cancel, None)?;
        let (mut read, mut chaos) = (vec![], None);
        // The cheapest are often bait in odd orbs, which have no say: then those after them are read too.
        for ids in found.result.chunks(10).take(MOST_READS) {
            read.extend(c.fetch(&found.id, ids, false, cancel, || {})?);
            // Tried again later, rather than kept without the asks in exalts.
            if data.is_poe2() && worth.rates.exalt.is_none() && read.iter().any(|l| l.price_currency == "exalted") { return Err("No exalt rate yet".into()) }
            chaos = quote(&read, &worth, min);
            if chaos.is_some() { break }
        }
        let listings = if read.is_empty() { 0.0 } else { found.total };
        Ok(Quote { chaos, listings, ts: c.clock.wall() })
    })
}

// ---- which to look up, and when ----

const HOUR: f64 = 3_600_000.0;
const DAY: f64 = 24.0 * HOUR;
/// Asked for again when older than this.
pub const FRESH_MS: f64 = HOUR;
const SHOW_MS: f64 = 7.0 * DAY;
/// In a league's first week prices move many-fold in days.
const EARLY_SHOW_MS: f64 = 2.0 * DAY;
const RETRY_MS: f64 = 5.0 * 60_000.0;
/// Past this a price is marked old, and where nobody clicks for it it's asked for again by itself.
const OLD_MS: f64 = 12.0 * HOUR;
pub fn is_old(at: f64, now: f64) -> bool { now - at >= OLD_MS }
/// The app's own look-ups in line, at most.
const MOST_AUTO: usize = 8;
/// Six searches a minute at most, against the site's limit of 15.
const GAP_MS: f64 = 10_000.0;
/// So a penalty doesn't drain the whole queue.
const FAILED_GAP_MS: f64 = 60_000.0;
const TIMEOUT: Duration = Duration::from_secs(30);

type Stored = BTreeMap<String, BTreeMap<String, Quote>>;

/// What is known of what a unique sells for unidentified.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Kept { /** Never asked, or too long ago. */ #[default] Unknown, /** In line, with no price yet. */ Asked, /** Looked up, and too few listed for a price. */ TooFew { at: f64 }, Sells { chaos: f64, listings: f64, at: f64 } }
impl Kept {
    pub fn chaos(&self) -> Option<f64> { match self { Kept::Sells { chaos, .. } => Some(*chaos), _ => None } }
}

/// How long a quote taken at `ts` stands in for poe.ninja.
fn show_ms(ts: f64, league_start: Option<f64>) -> f64 {
    if league_start.is_some_and(|s| ts < s + 7.0 * DAY) { EARLY_SHOW_MS } else { SHOW_MS }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Next {
    Nothing,
    /// Milliseconds.
    Wait(f64),
    LookUp { league: String, name: String, worth: Worth },
}

/// The saved quotes and the queue; pure, with the time passed in.
#[derive(Default)]
pub struct Quotes {
    stored: Stored,
    queue: Vec<String>,
    /// Asked for one at a time: kept when a panel replaces its own list.
    asked: Vec<String>,
    /// Asked for by the app, not the player: last in line, and dropped when the trade site's allowance runs low.
    auto: Vec<String>,
    failed: HashMap<(String, String), f64>,
    league: String,
    worth: Worth,
    busy: bool,
    next_at: f64,
}

impl Quotes {
    pub fn new(mut stored: Stored, now: f64) -> Self {
        stored.values_mut().for_each(|quotes| quotes.retain(|_, q| now - q.ts <= SHOW_MS));
        stored.retain(|_, quotes| !quotes.is_empty());
        Quotes { stored, ..Default::default() }
    }

    fn saved(&self, league: &str, name: &str) -> Option<&Quote> {
        self.stored.get(league)?.get(name)
    }

    /// The quote to show, while it's recent enough.
    pub fn get(&self, league: &str, start: Option<f64>, name: &str, now: f64) -> Option<Quote> {
        self.saved(league, name).filter(|q| q.chaos.is_some() && now - q.ts <= show_ms(q.ts, start)).copied()
    }

    /// Looked up within the hour and found too few listings to price it.
    pub fn none_listed(&self, league: &str, name: &str, now: f64) -> bool {
        self.saved(league, name).is_some_and(|q| q.chaos.is_none() && now - q.ts < FRESH_MS)
    }

    /// When it was looked up and had too few listings to price it, while that is recent enough to show.
    pub fn too_few(&self, league: &str, start: Option<f64>, name: &str, now: f64) -> Option<f64> {
        self.saved(league, name).filter(|q| q.chaos.is_none() && now - q.ts <= show_ms(q.ts, start)).map(|q| q.ts)
    }

    pub fn is_pending(&self, name: &str) -> bool {
        self.queue.iter().chain(&self.auto).any(|n| n == name)
    }

    fn is_due(&self, name: &str, now: f64) -> bool {
        let fresh = self.saved(&self.league, name).is_some_and(|q| now - q.ts < FRESH_MS);
        let failed = self.failed.get(&(self.league.clone(), name.to_string()));
        !fresh && failed.is_none_or(|at| now - at >= RETRY_MS)
    }

    /// What is asked for from here on is for this league. Another league's queue is dropped.
    fn at(&mut self, league: &str, worth: Worth) {
        if self.league != league {
            self.queue.clear();
            self.asked.clear();
            self.auto.clear();
            self.league = league.into();
        }
        self.worth = worth;
    }

    /// Replaces what's queued: the names on screen, the most wanted first.
    pub fn request(&mut self, league: &str, worth: Worth, names: &[&str], now: f64) {
        self.at(league, worth);
        let mut seen = HashSet::new();
        let all: Vec<String> = self.asked.iter().cloned().chain(names.iter().map(|n| n.to_string())).collect();
        self.queue = all.into_iter().filter(|n| seen.insert(n.clone()) && self.is_due(n, now)).collect();
    }

    /// One name, first in line. The player asked: one that just failed is tried again.
    pub fn ask(&mut self, league: &str, worth: Worth, name: &str, now: f64) {
        self.at(league, worth);
        self.failed.remove(&(league.to_string(), name.to_string()));
        if !self.is_due(name, now) {
            return;
        }
        for list in [&mut self.asked, &mut self.queue] {
            list.retain(|n| n != name);
            list.insert(0, name.into());
        }
    }

    /// Shown without a click: those with no price of the last half day, after all else in line. The newest list goes
    /// before older ones, whose last names are let go. True when one of them wasn't in line yet.
    pub fn refill(&mut self, league: &str, worth: Worth, names: &[&str], now: f64) -> bool {
        self.at(league, worth);
        let due: Vec<String> = names.iter().filter(|n| self.saved(league, n).is_none_or(|q| is_old(q.ts, now)) && self.is_due(n, now)).map(|n| n.to_string()).collect();
        let new = due.iter().any(|n| !self.is_pending(n));
        self.auto.retain(|n| !due.contains(n));
        self.auto.splice(0..0, due);
        self.auto.truncate(MOST_AUTO);
        new
    }
    /// Lets go of what the app asked for by itself. True when there was any.
    pub fn save_searches(&mut self) -> bool { !std::mem::take(&mut self.auto).is_empty() }

    /// Drops the panel's list, not the names asked for one at a time.
    pub fn stop(&mut self) {
        let asked = &self.asked;
        self.queue.retain(|n| asked.contains(n));
    }

    pub fn next(&mut self, now: f64) -> Next {
        let Some(name) = self.queue.first().or(self.auto.first()).filter(|_| !self.busy) else { return Next::Nothing };
        if self.next_at > now {
            return Next::Wait(self.next_at - now);
        }
        self.busy = true;
        self.next_at = now + GAP_MS;
        Next::LookUp { league: self.league.clone(), name: name.clone(), worth: self.worth.clone() }
    }

    pub fn done(&mut self, league: &str, name: &str, answer: Result<Quote, String>, now: f64) {
        self.busy = false;
        match answer {
            Ok(q) => {
                self.stored.entry(league.into()).or_default().insert(name.into(), q);
            }
            Err(_) => {
                self.failed.insert((league.into(), name.into()), now);
                self.next_at = now + FAILED_GAP_MS;
            }
        }
        // The same name in a league picked meanwhile still needs its own.
        if self.league == league {
            self.queue.retain(|n| n != name);
            self.asked.retain(|n| n != name);
            self.auto.retain(|n| n != name);
        }
    }
}

/// Most of the trade site's allowance is left, which the player's own searches need.
fn spare(client: &Client) -> bool {
    client.allowance().search.is_none_or(|u| u.blocked_for <= 0.0 && u.fullest.is_none_or(|w| w.share() < BAD_SHARE))
}

struct Shared {
    client: Client,
    wares: Wares,
    file: PathBuf,
    state: Mutex<(Quotes, Option<Arc<GameData>>, bool)>,
    wake: Condvar,
    changed: Box<dyn Fn() + Send + Sync>,
}

/// Where a price is asked for: said with each question, so none is asked in the league
/// played before.
#[derive(Clone)]
pub struct Shop { pub data: Arc<GameData>, pub league: String, /** What orbs are worth there. */ pub worth: Worth }
impl Shop {
    /// Without a divine's price, and an exalt's in PoE 2, most asks would be left out of a price.
    pub fn is_ready(&self) -> bool { self.worth.rates.divine.is_some() && (!self.data.is_poe2() || self.worth.rates.exalt.is_some()) }
}

/// The app's one store of unidentified prices, or of other things only the trade site
/// prices (`of`): each has a queue of its own. Dropping it stops it.
pub struct UnidPrices(Arc<Shared>);

impl UnidPrices {
    /// `changed` is called from a worker thread after each lookup.
    pub fn new(client: &Client, store_dir: PathBuf, changed: impl Fn() + Send + Sync + 'static) -> Self {
        UnidPrices::of(UNIDENTIFIED, client, store_dir, changed)
    }
    pub fn of(wares: Wares, client: &Client, store_dir: PathBuf, changed: impl Fn() + Send + Sync + 'static) -> Self {
        let file = store_dir.join(wares.files[usize::from(client.options().poe2)]);
        let stored = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let state = Mutex::new((Quotes::new(stored, client.now()), None, false));
        let shared = Arc::new(Shared { client: client.clone(), wares, file, state, wake: Condvar::new(), changed: Box::new(changed) });
        let working = shared.clone();
        let _ = std::thread::Builder::new().name("woke-unid".into()).spawn(move || work(&working));
        UnidPrices(shared)
    }

    fn with<T>(&self, f: impl FnOnce(&mut Quotes, f64) -> T) -> T {
        f(&mut lock(&self.0.state).0, self.0.client.now())
    }
    /// What the worker has to know of. `data`: what the names are looked up with, kept until the last is.
    fn tell(&self, data: Option<&Arc<GameData>>, f: impl FnOnce(&mut Quotes, f64)) {
        let mut state = lock(&self.0.state);
        if let Some(d) = data { state.1 = Some(d.clone()) }
        f(&mut state.0, self.0.client.now());
        self.0.wake.notify_all();
    }
    /// `start`: when that league opened. It says how long a saved quote counts.
    pub fn get(&self, league: &str, start: Option<f64>, name: &str) -> Option<Quote> {
        self.with(|q, now| q.get(league, start, name, now))
    }
    pub fn none_listed(&self, league: &str, name: &str) -> bool {
        self.with(|q, now| q.none_listed(league, name, now))
    }
    pub fn too_few(&self, league: &str, start: Option<f64>, name: &str) -> Option<f64> {
        self.with(|q, now| q.too_few(league, start, name, now))
    }
    pub fn is_pending(&self, name: &str) -> bool {
        self.with(|q, _| q.is_pending(name))
    }
    /// A price that is being asked for again still shows.
    pub fn kept(&self, league: &str, start: Option<f64>, name: &str) -> Kept {
        self.with(|q, now| match q.get(league, start, name, now) {
            Some(Quote { chaos: Some(chaos), listings, ts }) => Kept::Sells { chaos, listings, at: ts },
            _ if q.league == league && q.is_pending(name) => Kept::Asked,
            _ => q.too_few(league, start, name, now).map_or(Kept::Unknown, |at| Kept::TooFew { at }),
        })
    }
    /// For a list that just opened. True when one of them got in line.
    pub fn refill(&self, at: &Shop, names: &[&str]) -> bool {
        if names.is_empty() || !at.is_ready() || !spare(&self.0.client) || std::env::var_os("WOKE_NO_SEARCH").is_some() { return false }
        let mut new = false;
        self.tell(Some(&at.data), |q, now| new = q.refill(&at.league, at.worth.clone(), names, now));
        new
    }
    pub fn request(&self, at: &Shop, names: &[&str]) {
        if !names.is_empty() && !at.is_ready() { return }
        self.tell(Some(&at.data), |q, now| q.request(&at.league, at.worth.clone(), names, now));
    }
    pub fn ask(&self, at: &Shop, name: &str) {
        if !at.is_ready() { return }
        self.tell(Some(&at.data), |q, now| q.ask(&at.league, at.worth.clone(), name, now));
    }
    pub fn stop(&self) {
        self.tell(None, |q, _| q.stop());
    }
}

impl Drop for UnidPrices {
    fn drop(&mut self) {
        lock(&self.0.state).2 = true;
        self.0.wake.notify_all();
    }
}

fn work(s: &Shared) {
    let mut state = lock(&s.state);
    loop {
        if state.2 {
            return;
        }
        // The player's own searches may have used it up since these got in line.
        if !state.0.auto.is_empty() && !spare(&s.client) && state.0.save_searches() {
            drop(state);
            (s.changed)();
            state = lock(&s.state);
            continue;
        }
        let next = if state.1.is_some() { state.0.next(s.client.now()) } else { Next::Nothing };
        match (next, state.1.clone()) {
            (Next::LookUp { league, name, worth }, Some(data)) => {
                drop(state);
                // A request that never answers mustn't stop every later one.
                let answer = look_up(&s.client, s.wares, data, league.clone(), name.clone(), worth).wait_for(TIMEOUT);
                state = lock(&s.state);
                let found = answer.is_ok();
                state.0.done(&league, &name, answer, s.client.now());
                let json = serde_json::to_vec(&state.0.stored).ok().filter(|_| found);
                drop(state);
                if let Some(json) = json { let _ = woke_base::file::cache(&s.file, &json); }
                (s.changed)();
                state = lock(&s.state);
            }
            (Next::Wait(ms), _) => {
                state = s.wake.wait_timeout(state, Duration::from_secs_f64(ms / 1000.0)).unwrap_or_else(|e| e.into_inner()).0;
            }
            // Nothing left: the game's data isn't held for it.
            _ => { state.1 = None; state = s.wake.wait(state).unwrap_or_else(|e| e.into_inner()) }
        }
    }
}

// ---- identify it, or sell it unidentified ----

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Spread {
    pub low: f64,
    pub high: f64,
    /// Runs high: every version counts once, not by how often it rolls.
    pub median: f64,
    pub count: usize,
}

/// poe.ninja's identified versions of one unique.
pub fn identified_spread(prices: &[f64]) -> Option<Spread> {
    let v: Vec<f64> = prices.iter().copied().filter(|c| *c > 0.0).collect();
    let (low, high) = v.iter().fold((f64::INFINITY, 0.0f64), |(lo, hi), c| (lo.min(*c), hi.max(*c)));
    (v.len() >= 2).then(|| Spread { low, high, median: median(&v), count: v.len() })
}

/// Both ends in one unit: "0.3 to 2.5 div".
pub fn range_text(low: f64, high: f64, rates: &Rates) -> String {
    let of = |unit: f64, name: &str| format!("{} to {}{name}", num(low / unit), num(high / unit));
    match (rates.divine.filter(|d| *d > 0.0), rates.small_exalt()) {
        (Some(d), _) if rates.pick == PriceUnit::Divine || worth_a_divine(high, d) => of(d, " div"),
        (_, Some(e)) => of(e, " ex"),
        _ => of(1.0, "c"),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum UnidRead {
    Identify,
    Unid,
    Even,
}

/// Which way the numbers point, past half as much again.
pub fn unid_read(unid: f64, spread: &Spread) -> UnidRead {
    if spread.median >= unid * 1.5 {
        UnidRead::Identify
    } else if unid >= spread.median * 1.5 {
        UnidRead::Unid
    } else {
        UnidRead::Even
    }
}

impl UnidRead {
    pub fn text(self) -> &'static str {
        match self {
            UnidRead::Identify => "The identified median is higher. Rough: it ignores how often each version rolls.",
            UnidRead::Unid => "Unid sells for more than the identified median: selling unid looks better",
            UnidRead::Even => "Unid and the identified median are about the same: identify only if you want the gamble",
        }
    }
}
