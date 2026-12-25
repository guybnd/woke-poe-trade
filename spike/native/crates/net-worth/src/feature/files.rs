//! A league's saved files: the small ones the dock needs are always there, the
//! rest is read when a window asks for it or a read of your stash is counted.
use crate::away::Away;
use crate::baseline::Baseline;
use crate::glance::Glance;
use crate::history::History;
use crate::item::Uniques;
use crate::ledger::Ledger;
use crate::listed::{self, Cheapest, Counted, LineOut, Listed};
use crate::poe2;
use crate::prefs::Prefs;
use crate::price::Saved;
use crate::runs::{self, Runs};
use crate::sale::Sale;
use crate::value::{Stash, Worth};
use indexmap::{IndexMap, IndexSet};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use woke_feature::{Doc, Kept};
use woke_net::prices::book::PriceBook;
use woke_sessions::saved::each;
use woke_sessions::spend::Gain;

/// What a file has, cheap to hand to a window.
#[derive(Debug, Default)]
pub struct Shared<T>(pub Arc<T>);
impl<T> Clone for Shared<T> { fn clone(&self) -> Self { Shared(self.0.clone()) } }
impl<T: Serialize> Serialize for Shared<T> { fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> { self.0.serialize(s) } }
impl<'de, T: DeserializeOwned> Deserialize<'de> for Shared<T> { fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> { T::deserialize(d).map(|t| Shared(Arc::new(t))) } }
impl<T> std::ops::Deref for Shared<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
impl<T: Clone> Shared<T> { pub fn edit(&mut self) -> &mut T { Arc::make_mut(&mut self.0) } }
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Gains(#[serde(deserialize_with = "each")] pub Vec<Gain>);

pub fn collection(poe2: bool) -> &'static str { if poe2 { "net-worth-poe2" } else { "net-worth" } }

/// What the dock's icon and card go by.
pub struct Small {
    pub glance: Doc<Option<Glance>>,
    pub run: Doc<Option<runs::Glance>>,
    pub up: Doc<Option<listed::Glance>>,
    /// What each listing counts for.
    pub each: Doc<Option<Counted>>,
    pub out: Doc<Shared<LineOut>>,
}
impl Small {
    pub fn new(league: &str, poe2: bool) -> Small {
        let c = collection(poe2);
        Small { glance: Doc::new(c, &format!("{league}-glance")), run: Doc::new(c, &format!("{league}-run-glance")), up: Doc::new(c, &format!("{league}-pending-glance")), each: Doc::new(c, &format!("{league}-listed-worth")), out: Doc::new(c, &format!("line-out:{league}")) }
    }
    pub fn docs(&mut self) -> Vec<&mut dyn Kept> { vec![&mut self.glance, &mut self.run, &mut self.up, &mut self.each, &mut self.out] }
}

/// What the windows show and a read is counted against. Let go of when nothing asks for it.
pub struct Full {
    pub number: u64,
    pub history: Doc<Shared<History>>,
    pub ledger: Doc<Shared<Ledger>>,
    pub gains: Doc<Shared<Gains>>,
    pub prefs: Doc<Shared<Prefs>>,
    /// What the last counted read had, and in which tabs.
    pub base: Doc<Option<Baseline>>,
    pub tabs: Doc<Option<String>>,
    pub listed: Doc<Shared<Listed>>,
    pub cheapest: Doc<Shared<Cheapest>>,
    pub runs: Doc<Shared<Runs>>,
    pub stash: Option<Arc<Stash>>,
    /// The read the stash was asked for with: a later one asks again.
    pub stash_of: Option<i64>,
    /// What was typed under older names went along to that stash's.
    pub moved: bool,
    pub saved: Arc<Saved>,
    /// The day, league and names those were asked for.
    pub saved_of: Option<(String, String, Vec<String>)>,
    /// How many answers are on their way: nothing is counted until they're in.
    pub waiting: usize,
    pub worth: Option<Arc<Worth>>,
    pub rows: Arc<Vec<listed::Row>>,
    pub two: Two,
}
/// PoE 2's public tabs.
#[derive(Default)]
pub struct Two {
    /// None: not asked yet.
    pub on: Option<bool>,
    pub sync: Option<poe2::Sync>,
    pub points: Option<Arc<Vec<poe2::Point>>>,
    pub rows: Option<Arc<poe2::Rows>>,
    /// What the tabs that don't count hold, by poe.ninja; and what that was summed from.
    pub left: Option<LeftOut>,
    /// What those were summed from.
    pub of: Option<Summed>,
    pub against: Option<Arc<Against>>,
    /// The background said what it has. Not so before its first answer, and after the items were let go:
    /// nothing is counted meanwhile, and `again` is when it's asked once more after it couldn't say.
    pub heard: bool,
    pub again: Option<i64>,
    /// The sync whose point is being saved.
    pub adding: Option<i64>,
    pub asked_points: bool,
    /// What it leaves out, and the names of what it can: `{ excluded, options }`.
    pub kinds: Arc<serde_json::Value>,
}
pub struct LeftOut { pub items: Arc<Away<poe2::Held>>, pub book: Arc<PriceBook>, pub tabs: Arc<Vec<poe2::TabSum>> }
/// Everything PoE 2's rows are made from: while all of it stays, so do they.
pub struct Summed {
    pub items: Arc<Away<poe2::Held>>, pub book: Arc<PriceBook>, pub uniques: Arc<Uniques>, pub mine: IndexMap<String, f64>, pub out: IndexSet<String>,
    /// What unidentified uniques were looked up for: another window may look one up later.
    pub unids: HashMap<String, Option<f64>>,
}
/// What the last sync comes to against those before it, and of what. Worked out here: with a big stash the window would stand still for it.
pub struct Against { pub rows: Arc<poe2::Rows>, pub points: Arc<Vec<poe2::Point>>, pub scope: poe2::Scope, pub read_at: Option<i64>, /** When the day began. */ pub day: i64, pub since: Option<poe2::Since>, pub today: Option<f64> }
impl Against {
    pub fn is_of(&self, rows: &Arc<poe2::Rows>, points: &Arc<Vec<poe2::Point>>, scope: &poe2::Scope, read_at: Option<i64>, day: i64) -> bool { Arc::ptr_eq(&self.rows, rows) && Arc::ptr_eq(&self.points, points) && (&self.scope, self.read_at, self.day) == (scope, read_at, day) }
    pub fn of(rows: &Arc<poe2::Rows>, points: &Arc<Vec<poe2::Point>>, scope: poe2::Scope, read_at: Option<i64>, day: i64) -> Against {
        let now = poe2::Point::of(0, rows, None, scope.clone(), None);
        Against { since: poe2::since_last(points, rows, read_at), today: poe2::gain_today(points, &now, day), rows: rows.clone(), points: points.clone(), scope, read_at, day }
    }
}
impl Two {
    /// When the sync that is over was read, while its items are here.
    pub fn done(&self) -> Option<i64> { self.sync.as_ref().filter(|s| !s.status.running && !s.items.is_empty())?.status.read_at }
    /// It isn't a point of the chart yet: it came before the prices, or couldn't be saved.
    pub fn owes_point(&self) -> bool { self.done().is_some_and(|at| self.points.as_ref().is_none_or(|p| !p.iter().any(|p| p.at == at))) }
}
/// A new number for each: an answer meant for one that was let go isn't another's.
static NUMBER: AtomicU64 = AtomicU64::new(0);
impl Full {
    pub fn new(league: &str, poe2: bool) -> Full {
        let c = collection(poe2);
        let d = |what: &str| format!("{league}{what}");
        Full {
            number: NUMBER.fetch_add(1, Relaxed),
            history: Doc::new(c, league), ledger: Doc::new(c, &d("-ledger")), gains: Doc::new(c, &d("-gains")), prefs: Doc::new(c, &d("-prices")), base: Doc::new(c, &d("-baseline")), tabs: Doc::new(c, &d("-baseline-tabs")),
            listed: Doc::new(c, &d("-pending")), cheapest: Doc::new(c, &d("-cheapest")), runs: Doc::new(c, &d("-runs")),
            stash: None, stash_of: None, moved: false, saved: Arc::default(), saved_of: None, waiting: 0, worth: None, rows: Arc::default(), two: Two::default(),
        }
    }
    pub fn docs(&mut self) -> Vec<&mut dyn Kept> { vec![&mut self.history, &mut self.ledger, &mut self.gains, &mut self.prefs, &mut self.base, &mut self.tabs, &mut self.listed, &mut self.cheapest, &mut self.runs] }
    /// A file couldn't be read or written: its changes are only here.
    pub fn owes(&mut self) -> bool { self.docs().iter().any(|d| d.due().is_some()) }
}

/// Your sales, as the background's reader has them.
#[derive(Clone, Debug, Default)]
pub struct Sales {
    pub list: Arc<Away<Sale>>,
    pub read_at: Option<i64>,
    /// They were read from the file at least.
    pub known: bool,
    pub reading: bool,
    /// What the site answered, or that nobody did.
    pub error: Option<Trouble>,
}
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Trouble { pub kind: String, pub message: String, #[serde(deserialize_with = "woke_sessions::saved::whole_or")] pub retry_at: Option<i64> }

pub struct Book {
    pub league: Arc<str>,
    pub poe2: bool,
    pub small: Small,
    pub full: Option<Full>,
    pub sales: Sales,
    /// A read of your stash that isn't counted yet.
    pub want: Option<i64>,
    /// One that couldn't be: some tab was never read. Not tried again.
    pub skipped: Option<i64>,
}
impl Book {
    pub fn new(league: Arc<str>, poe2: bool) -> Book { Book { small: Small::new(&league, poe2), full: None, sales: Sales::default(), want: None, skipped: None, league, poe2 } }
    pub fn is(&self, k: &Key) -> bool { self.poe2 == k.0 && self.league == k.1 }
    pub fn key(&self) -> Key { (self.poe2, self.league.clone()) }
}
pub type Key = (bool, Arc<str>);
