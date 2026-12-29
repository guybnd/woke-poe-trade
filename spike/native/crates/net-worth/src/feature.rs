//! Net worth as a part of the app: it counts every read of your stash, keeps
//! your run and your listings, and says what the window and the dock draw.
//! All of it works with no window open; the bigger files are only read for a
//! window or for a read to count, and let go of after.
mod count;
mod files;
mod pick;
mod run;
mod two;
mod up;

pub use files::{Against, Gains, Sales, Shared, Trouble, Two};
pub use pick::{PickDo, Picker};
pub use run::{Phase, Shown, Spent, counted_sales, kit_price};

use crate::baseline::Baseline;
use crate::basket::Basket;
use crate::glance::Glance;
use crate::history::History;
use crate::item::Uniques;
use crate::ledger::{DAY_MS, Ledger};
use crate::listed::{self, Cheapest, LineOut, Listed};
use crate::marks::{Times, Where};
use crate::offers::Found;
use crate::prefs::Prefs;
use crate::rates::{self, Rates};
use crate::runs::{self, Cost, Run, Runs};
use crate::sale::{self, Price, Sale};
use crate::value::{Stash, Worth};
use crate::{inflation, poe2};
use count::Again;
use files::{Book, Full, Key};
use indexmap::{IndexMap, IndexSet};
use run::{LOOKBACK, Stop};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;
use woke_core::GameData;
use woke_core::js::truthy;
use woke_feature::zone::{Kind, Said, Zone};
use woke_feature::{Cx, Feature, Kept, Lane, Line, Log, Played, facts::Facts, topics};
use woke_net::client::Client;
use woke_net::prices::book::PriceBook;
use woke_net::prices::units::{self, PriceUnit};
use woke_play::areas::{Rules, Table};
use woke_sessions::rates::RateTime;
use woke_sessions::saved::whole_or;
use woke_settings::Game;

pub const KIND: &str = "woke-net-worth";
/// With nothing looking, the bigger files stay this long.
const LET_GO: i64 = 60_000;
const MINUTE: i64 = 60_000;
/// A summary nobody opened by then doesn't come up by itself any more.
const SUMMARY_FOR: i64 = 60_000;

/// What it needs of the rest of the app, asked on its own threads.
pub trait Outside: Send + Sync + 'static {
    fn data(&self, game: Game) -> Option<Arc<GameData>>;
    /// PoE 2's table of areas (data/poe2/areas.json).
    fn areas(&self) -> Option<Table>;
    /// The one that asks the trade site, for all of the app: its limits are shared.
    fn client(&self, game: Game) -> Option<Client>;
    /// What an unidentified unique was looked up to sell for (`UnidPrices::get`).
    fn unid(&self, name: &str, league: &str, start: Option<i64>) -> Option<f64>;
    /// Tests have a clock of their own.
    fn now(&self) -> i64 { woke_base::time::now_ms() }
}

/// How the background's reader of your stash is doing.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Reader {
    pub running: bool,
    pub progress: Option<poe2::Progress>,
    pub league: Option<String>,
    pub account: Option<String>,
    #[serde(deserialize_with = "whole_or")]
    pub last_read_at: Option<i64>,
    #[serde(deserialize_with = "whole_or")]
    pub waiting: Option<i64>,
    /// Tabs that only give, always left out; and those there are, and that you picked.
    #[serde(deserialize_with = "whole_or")]
    pub skipped: Option<i64>,
    #[serde(deserialize_with = "whole_or")]
    pub listed: Option<i64>,
    #[serde(deserialize_with = "whole_or")]
    pub chosen: Option<i64>,
    pub error: Option<Trouble>,
}

/// Its settings, as they're used here.
#[derive(Clone, Debug, Default)]
struct Set { tool: Value, stale_days: f64, listed_auto: bool }
impl Set { fn of(tool: Value) -> Set { Set { stale_days: tool["staleDays"].as_f64().unwrap_or(listed::STALE_DAYS), listed_auto: tool["listedAuto"] != false, tool } } }

/// Where you were, from the log. `from`: the first moment it knows of.
struct Seen { at: Where, from: i64, read: bool, /** Being read from further back; what comes meanwhile. */ asked: Option<i64>, held: Vec<Line> }

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub n: u32, pub text: String, pub undo: bool,
    /// Signing in is what it takes: the window has the button for it.
    pub sign_in: bool,
    /// Who says it, settled as it's told: its window, which was shown, or else the icon. A window that opens after it doesn't say it again.
    pub in_window: bool,
}

/// For its window and card: cheap to make.
#[derive(Clone, Default)]
pub struct State {
    pub poe2: bool,
    pub league: Arc<str>,
    pub reader: Reader,
    /// Every file a window needs is read; until then it says so.
    pub open: bool,
    /// The saved history can't be read now: nothing is counted.
    pub locked: bool,
    pub prices_at: Option<i64>,
    pub divine: Option<f64>,
    /// What prices are written in.
    pub unit: units::Rates,
    pub book: Arc<PriceBook>,
    pub stash: Option<Arc<Stash>>,
    pub worth: Option<Arc<Worth>>,
    pub history: Arc<History>,
    pub ledger: Arc<Ledger>,
    pub prefs: Arc<Prefs>,
    pub gains: Arc<Gains>,
    pub today: inflation::Today,
    pub since_day: Option<String>,
    pub hours: Arc<Rates>,
    /// The same without what prices did, while that counts.
    pub loot: Option<Arc<Rates>>,
    /// PoE 2: what moving prices did in each of the hours' windows, in chaos.
    pub moved: [f64; 4],
    /// Today's price moves count too.
    pub inflation: bool,
    pub basket: Option<Arc<Basket>>,
    pub sales: Sales,
    pub rates: Arc<sale::Rates>,
    /// poe.ninja's price for one of each sale, as `sales.list` has them.
    pub asks: Arc<Vec<Option<f64>>>,
    pub listed: Arc<Listed>,
    /// Those unsold, as `listed` has them.
    pub rows: Arc<Vec<listed::Row>>,
    pub reading_listed: bool,
    pub listed_error: Option<String>,
    pub cheapest: Arc<Cheapest>,
    pub checking: Arc<HashSet<String>>,
    pub check_errors: Arc<HashMap<String, String>>,
    pub out: Arc<LineOut>,
    pub runs: Arc<Runs>,
    pub looked: Option<Arc<Shown>>,
    pub starting: bool,
    pub stopping: Option<Phase>,
    /// The run whose summary comes up.
    pub summary: Option<String>,
    // PoE 2's public tabs.
    pub sync_on: Option<bool>,
    pub sync: Option<poe2::Sync>,
    pub points: Arc<Vec<poe2::Point>>,
    /// None: not counted, for want of prices or of what `two_waits` for.
    pub two: Option<Arc<poe2::Rows>>,
    /// What the tabs left out hold.
    pub left: Option<Arc<Vec<poe2::TabSum>>>,
    pub against: Option<Arc<Against>>,
    /// The background hasn't said what it read; and couldn't, the last time.
    pub two_waits: bool,
    pub two_fails: bool,
    pub kinds: Arc<Value>,
    // The dock.
    /// Its window is on screen: its card isn't then.
    pub window: bool,
    pub glance: Option<Glance>,
    pub run: Option<runs::Glance>,
    /// Listings unsold for too long, and whether one is since you last hid them.
    pub stale: usize,
    pub stale_new: bool,
    /// What the unsold ones count for in the total; 0 with the box off.
    pub at_faustus: f64,
    /// For the search, once it was open.
    pub found: Found,
    /// Which time counts.
    pub time: RateTime,
    pub home: bool,
    pub note: Option<Note>,
    /// The list of your tabs, open to pick from; and whether it has to be.
    pub picker: Option<Picker>,
    pub needs_pick: bool,
    /// The site's own sign-in window is open.
    pub signing: bool,
    /// Whether you are signed in, once that's known.
    pub signed_in: Option<bool>,
    /// Tells an unidentified unique by its picture, as the sums do.
    pub uniques: Option<Arc<Uniques>>,
    /// Its settings, for the window.
    pub set: Arc<Value>,
    /// For what the window shows of its own: the trade allowance.
    pub site: Option<Site>,
}

/// Who asks the trade site for all of the app, and the app's own calls.
#[derive(Clone)]
pub struct Site { rest: Arc<dyn Outside>, game: Game, pub ask: woke_allowance::Ask }
impl Site { pub fn client(&self) -> Option<Client> { self.rest.client(self.game) } }

pub enum Do {
    /// Its window is on screen, or its card in the dock is open.
    Shown(bool),
    Card(bool),
    /// The Ctrl + Space search opens: what only it shows is read.
    Search,
    /// A page of Settings.
    Settings(&'static str),
    /// Its window, on that tab.
    Open { tab: &'static str, spot: Option<&'static str> },
    /// From the site, on a click.
    ReadStash,
    ReadSales,
    ReadListed,
    /// Your price for one, in chaos; none: poe.ninja's again. PoE 2's go by its own rows' keys.
    Price { key: String, chaos: Option<f64> },
    Ignore { key: String, name: String, on: bool },
    /// A sale or a listing out of its total, or back in.
    LeaveOut { listed: bool, id: String, name: String, out: bool },
    /// Your word on a read: "spend", with how much of it, or "counted"; none: as it was guessed.
    Spend { at: i64, mark: Option<&'static str>, chaos: Option<f64> },
    Check(String),
    Target(String, Option<Price>),
    /// `at`: a read; none: the last one.
    Start { name: String, at: Option<i64>, kit: Option<Vec<Cost>>, craft: bool },
    Stop,
    /// `keep`: it moves no number.
    Edit { id: String, keep: bool, with: Box<dyn Fn(&mut Run) + Send> },
    Delete(String),
    /// The run the Runs tab shows.
    Look(Option<String>),
    SummarySeen,
    /// Your listings into this run: what it has up now, and what sold.
    ReadRun(String),
    /// A line at the foot of the window, with what does it back.
    Say(String, Option<Box<Do>>),
    /// One of its settings; null takes it out.
    Set(&'static str, Value),
    /// What every tool counts: which time, and what prices did.
    Count(RateTime),
    Inflation(bool),
    Tabs(PickDo),
    /// What PoE 2's sync leaves out was changed elsewhere.
    KindsAgain,
    SignIn,
    SignOut,
    /// PoE 2's public tabs are read, or not.
    Sync(bool),
    LeaveKinds(Vec<String>),
    /// Which of them count, from the list; with what the note says, if one is due.
    CountTabs(poe2::Choice, Option<String>),
    /// One of them.
    CountTab { name: String, on: bool },
    /// The stale count goes from the icon until another one is.
    HideStale,
    Undo(u32),
    NoteOver(u32),
}

pub struct NetWorth {
    rest: Arc<dyn Outside>,
    /// The league played now first; after it those with something still to be saved.
    books: Vec<Book>,
    /// The app's own calls, about the game played now.
    calls: Option<woke_allowance::Ask>,
    uniques: [Option<Arc<Uniques>>; 2],
    rules: [Rules; 2],
    seen: [Seen; 2],
    zone: Zone,
    /// Home since then: your listings are read in a moment.
    home_at: Option<i64>,
    last_home: i64,
    set: Set,
    inflation: bool,
    time: RateTime,
    account: Value,
    reader: Reader,
    prices: Arc<PriceBook>,
    unit: units::Rates,
    pick: PriceUnit,
    sale_rates: Arc<sale::Rates>,
    shown: bool,
    card: bool,
    left_at: Option<i64>,
    /// The dock's "what to sell" waits for the stash.
    sell_again: bool,
    reading_up: bool,
    up_error: Option<String>,
    checking: HashSet<String>,
    check_errors: HashMap<String, String>,
    two_off: bool,
    starting: bool,
    stop: Option<Stop>,
    summary: Option<(String, i64)>,
    looked: Option<Arc<Shown>>,
    board: Value,
    ids: i64,
    note: Option<(Note, Option<Do>)>,
    notes: u32,
    undoing: bool,
    picker: Option<Picker>,
    /// You picked tabs since this league was opened.
    picked: bool,
    signing: bool,
    signed_in: Option<bool>,
    basket: Option<Arc<Basket>>,
    basket_of: pick::BasketOf,
    last: Value,
    // Worked out for `state`.
    hours: Arc<Rates>,
    loot: Option<Arc<Rates>>,
    moved: [f64; 4],
    asks: Arc<Vec<Option<f64>>>,
    today: (inflation::Today, Option<String>),
    stale: (usize, bool),
    at_faustus: f64,
    found: Found,
}

/// The lines of an answer to "game-log-range". None: there is no log.
fn read_log(text: &str, poe2: bool) -> Option<Vec<Line>> {
    let v: Value = serde_json::from_str(text).ok()?;
    v["path"].as_str().filter(|p| !p.is_empty())?;
    Some(v["lines"].as_array()?.iter().filter_map(Value::as_str).map(|t| { let at = woke_clock::line_time(t); Line::new(t, at.unwrap_or(0), at, poe2) }).collect())
}

impl NetWorth {
    pub fn new(rest: Arc<dyn Outside>) -> NetWorth {
        let rules = [Rules::poe1(), Rules::poe2(rest.areas())];
        let seen = || Seen { at: Where::new(0), from: i64::MAX, read: false, asked: None, held: vec![] };
        NetWorth {
            rest, calls: None, books: vec![], uniques: [None, None], rules, seen: [seen(), seen()], zone: Zone::default(), home_at: None, last_home: 0, set: Set::default(), inflation: false, time: RateTime::Play, account: Value::Null, reader: Reader::default(), prices: Arc::default(), unit: Default::default(), pick: PriceUnit::default(), sale_rates: Arc::default(),
            signed_in: None, shown: false, card: false, left_at: None, sell_again: false, reading_up: false, up_error: None, checking: HashSet::new(), check_errors: HashMap::new(), two_off: false, starting: false, stop: None, summary: None, looked: None, board: Value::Null, ids: 0, note: None, notes: 0, undoing: false, picker: None, picked: false, signing: false, basket: None, basket_of: None, last: Value::Null,
            hours: Arc::default(), loot: None, moved: [0.; 4], asks: Arc::default(), today: Default::default(), stale: (0, false), at_faustus: 0., found: Found::default(),
        }
    }
    fn whose(&self, cx: &Cx<Self>) -> Key { (cx.played().poe2(), cx.played().league.clone()) }
    fn now(&self) -> i64 { self.rest.now() }
    fn at(&mut self, k: &Key) -> Option<&mut Book> { self.books.iter_mut().find(|b| b.is(k)) }
    fn full(&mut self) -> Option<&mut Full> { self.books.first_mut()?.full.as_mut() }
    fn looked_at(&self) -> bool { self.shown || self.card }
    fn in_field(&self) -> bool { self.zone.live && self.zone.kind.is_some() && !self.zone.at_home() }
    fn uniques(&mut self, cx: &Cx<Self>) -> Option<Arc<Uniques>> {
        let game = cx.played().game;
        let slot = &mut self.uniques[cx.played().poe2() as usize];
        if slot.is_none() { *slot = self.rest.data(game).map(|d| Arc::new(Uniques::read(&d))) }
        slot.clone()
    }
    fn change(&self, cx: &Cx<Self>, f: impl FnOnce(&mut Value)) { cx.change_tool(KIND, f) }

    /// Says it at the foot of the window, or by the icon. `undo` does it back.
    fn tell(&mut self, text: &str, undo: Option<Do>, cx: &mut Cx<Self>) {
        self.notes += 1;
        self.note = Some((Note { n: self.notes, text: text.into(), undo: undo.is_some(), sign_in: false, in_window: self.shown }, undo));
        cx.changed();
    }
    /// The background said no to a change of yours.
    fn refused(&mut self, why: &str, cx: &mut Cx<Self>) {
        self.tell(&format!("Couldn't change that: {why}"), None, cx);
        if let Some((n, _)) = &mut self.note { n.sign_in = why.to_lowercase().starts_with("sign in to pathofexile.com") }
    }

    fn tell_out(&mut self, out: bool, name: &str, back: Do, cx: &mut Cx<Self>) {
        if !self.undoing { self.tell(&if out { format!("Left out {name}") } else { format!("{name} counts again") }, Some(back), cx) }
    }

    /// The league played now: its small files at once, the rest when it's needed.
    fn turn(&mut self, cx: &mut Cx<Self>) {
        let ask = cx.asker(cx.played().game);
        self.calls = Some(Arc::new(move |op, args| serde_json::from_str(&ask(op, args).ok()?).ok()));
        let key = self.whose(cx);
        let mut b = self.books.iter().position(|b| b.is(&key)).map_or_else(|| Book::new(key.1.clone(), key.0), |i| self.books.remove(i));
        self.books.retain_mut(|b| b.full.as_mut().is_some_and(Full::owes) || b.small.docs().iter().any(|d| d.due().is_some()));
        if !key.1.is_empty() {
            b.small.out.load(cx);
            if key.0 { self.old_picks(&mut b, cx); b.small.glance.load(cx); b.small.up.load(cx); }
            else {
                b.small.glance.load(cx); b.small.run.load(cx); b.small.up.load(cx); b.small.each.load(cx);
                // A league read before the dock had its own file: the chart's last point.
                if b.small.glance.ready() && b.small.glance.get().is_none() {
                    let full = b.full.get_or_insert_with(|| Full::new(&key.1, false));
                    full.ledger.load(cx);
                    if let Some(g) = Glance::of_points(&key.1, &full.ledger.get().points) { b.small.glance.update(cx, move |x| *x = Some(g.clone())); }
                }
            }
        }
        self.books.insert(0, b);
        (self.sale_rates, self.prices) = (Arc::default(), cx.prices().clone());
        (self.reader, self.stop, self.starting, self.looked, self.summary, self.up_error, self.reading_up) = (Reader::default(), None, false, None, None, None, false);
        (self.picker, self.picked, self.asks, self.last) = (None, false, Arc::default(), Value::Null);
        self.sell_again = false;
        self.checking.clear();
        self.check_errors.clear();
        (self.board, self.found) = (Value::Null, Found::default());
        self.left_at = Some(self.now());
        if key.1.is_empty() { return self.show(cx) }
        self.ask_reader(cx);
        // From here on the background reads new sales by itself as you come home.
        self.ask_sales(false, cx);
        if key.0 { self.ask_two(false, cx); self.kinds_of_two(None, cx) }
        self.feed(cx);
    }
    /// PoE 2's were kept with PoE 1's until 1.330.26.
    fn old_picks(&self, b: &mut Book, cx: &mut Cx<Self>) {
        if !b.small.out.ready() || !b.small.out.get().league.is_empty() { return }
        let old = cx.ask("doc-get", &json!({ "collection": "net-worth", "key": format!("line-out:{}", b.league) })).ok().and_then(|t| serde_json::from_str::<Option<LineOut>>(&t).ok().flatten());
        if let Some(old) = old.filter(|o| o.league == *b.league) { let old = Shared(Arc::new(old)); b.small.out.update(cx, move |x| *x = old.clone()); }
    }
    fn ask_reader(&mut self, cx: &mut Cx<Self>) {
        let key = self.whose(cx);
        if key.0 { return }
        self.account = cx.settings()["accountName"].clone();
        cx.ask_later(Lane::Files, "stash-reader-config", json!({ "league": *key.1, "accountName": self.account }), move |said, me, cx| {
            if me.whose(cx) == key && let Some(r) = said.ok().and_then(|t| serde_json::from_str::<Reader>(&t).ok()) { me.heard_reader(r, cx) }
        });
    }
    fn heard_reader(&mut self, r: Reader, cx: &mut Cx<Self>) {
        let Some(b) = self.books.first_mut().filter(|b| !b.poe2) else { return };
        let read = r.last_read_at.filter(|_| !r.running && r.league.as_deref() == Some(&*b.league));
        self.signed_in.get_or_insert(r.account.is_some());
        self.reader = r;
        // A read that ended, now or while the app was closed.
        if let Some(at) = read && b.skipped.is_none_or(|s| at > s) && b.small.glance.get().as_ref().is_none_or(|g| at > g.at) && b.want.is_none_or(|w| at > w) { b.want = Some(at); return self.feed(cx) }
        self.show(cx);
    }

    // ---- where you were ----

    /// How far back the log is wanted.
    fn needs_from(&self, now: i64) -> i64 {
        let Some(b) = self.books.first() else { return rates::log_from(now, [].into_iter()) };
        let run = b.small.run.get().as_ref().map(|r| r.start_at).into_iter().chain(b.full.as_ref().and_then(|f| f.runs.get().live.as_ref()).map(|r| r.start_at)).min();
        let from = match &b.full {
            Some(f) if b.poe2 => rates::log_from(now, f.two.points.iter().flat_map(|p| p.iter()).map(|p| p.at)),
            Some(f) => rates::log_from(now, f.ledger.get().points.iter().map(|p| p.at)),
            // Not read yet: as far as it can be.
            None => rates::log_from(now, [].into_iter()) - DAY_MS,
        };
        run.map_or(from, |r| from.min(r - LOOKBACK))
    }
    /// The log once more, when it's wanted from further back than it was read.
    fn mark_back(&mut self, cx: &mut Cx<Self>) {
        let (now, poe2) = (self.now(), cx.played().poe2());
        let from = self.needs_from(now);
        let seen = &mut self.seen[poe2 as usize];
        if seen.from <= from || seen.asked.is_some_and(|a| a <= from) { return }
        seen.asked = Some(from);
        cx.ask_later(Lane::Files, "game-log-range", json!({ "from": from, "to": now, "sessions": true }), move |said, me, cx| {
            let seen = &mut me.seen[poe2 as usize];
            if seen.asked != Some(from) { return }
            seen.asked = None;
            let held = std::mem::take(&mut seen.held);
            let Some(lines) = said.ok().and_then(|t| read_log(&t, poe2)) else { return };
            let mut w = Where::new(from);
            for l in lines.iter().chain(&held) { w.hear(&me.rules[poe2 as usize], l) }
            (seen.at, seen.from, seen.read) = (w, from, true);
            if cx.played().poe2() != poe2 { return }
            // The dock's Per hour was counted without it.
            if me.books.first().is_some_and(|b| b.full.as_ref().is_some_and(|f| if poe2 { f.two.points.is_some() } else { f.ledger.ready() })) { me.glance_again(Again::Hours, cx); if me.has_points() { me.run_glance(cx) } }
            me.show(cx);
        });
    }
    /// What nothing asks for any more.
    fn trim(&mut self, cx: &Cx<Self>) {
        let from = self.needs_from(self.now());
        let seen = &mut self.seen[cx.played().poe2() as usize];
        if seen.read && from > seen.from { seen.at.trim(from); seen.from = from }
    }

    // ---- what is drawn ----

    fn show(&mut self, cx: &mut Cx<Self>) {
        let now = self.now();
        let divine = truthy(cx.prices().divine);
        self.prices = cx.prices().clone();
        self.set_against(now);
        self.unit = self.prices.rates(self.pick);
        if let Some(b) = self.books.first() {
            if self.looked_at() && b.full.is_some() { self.hours = Arc::new(self.hours_at(now, self.inflation, cx)); self.loot = self.inflation.then(|| Arc::new(self.hours_at(now, false, cx))); self.moved = self.moved_two(now, cx) }
            if let Some(f) = &b.full && let Some(w) = &f.worth { self.today = count::today_of(f.history.get(), f.ledger.get(), w.chaos, divine, now, self.inflation) }
            if let Some(a) = b.full.as_ref().filter(|_| b.poe2).and_then(|f| f.two.against.as_ref()) { self.today = (inflation::Today { div: a.today.map(|t| divine.map_or(t, |d| t / d)), split: None }, None) }
            let glance_divine = b.small.glance.get().as_ref().and_then(|g| g.divine);
            self.at_faustus = if self.set.tool["countListed"] == false || self.books.first().is_some_and(|b| b.poe2) { 0. } else { self.listed_total(divine.or(glance_divine)) };
            self.stale = self.stale_now(now);
        }
        self.ask_basket(cx);
        self.keep_last(cx);
        self.wake(now, cx);
        cx.changed();
    }
    fn stale_now(&self, now: i64) -> (usize, bool) {
        let Some(b) = self.books.first() else { return (0, false) };
        let Some(up) = b.small.up.get().as_ref().filter(|u| u.league == *b.league) else { return (0, false) };
        let out = self.out_of(true);
        let ids = up.stale_ids(&b.sales.list, now, self.set.stale_days, &out);
        let hidden = self.set.tool["staleHidden"].as_array();
        (ids.len(), hidden.is_none_or(|h| ids.iter().any(|id| !h.iter().any(|x| x == id))))
    }
    /// The next thing that comes by itself.
    fn wake(&mut self, now: i64, cx: &mut Cx<Self>) {
        let minute = self.looked_at().then_some(now + MINUTE);
        // Something is still owed or on its way: what brings it wakes this itself, and else it's looked at again a while later.
        let held = !self.can_go();
        let go = self.left_at.filter(|_| self.books.first().is_some_and(|b| b.full.is_some())).map(|l| l + LET_GO).map(|g| if held { g.max(now + LET_GO) } else { g });
        let summary = self.summary.as_ref().map(|s| s.1 + SUMMARY_FOR);
        match [minute, go, summary, self.home_at.map(|h| h + up::HOME_WAIT), self.end_due(), self.due_two()].into_iter().flatten().min() {
            Some(at) => cx.tick_in(Duration::from_millis((at - now).max(1) as u64)),
            None => cx.no_tick(),
        }
    }
    fn looks(&mut self, cx: &mut Cx<Self>) {
        self.left_at = if self.looked_at() { None } else { self.left_at.or(Some(self.now())) };
        if !self.looked_at() { return self.show(cx) }
        // Read without the items' own words while nothing looked.
        self.ask_sales(false, cx);
        if cx.played().poe2() { self.ask_two(false, cx) }
        self.feed(cx);
        self.save_board(cx);
    }
    /// Nothing is under way in the bigger files, or only in them.
    fn can_go(&mut self) -> bool {
        if self.stop.is_some() || self.starting || self.reading_up || !self.checking.is_empty() { return false }
        self.books.first_mut().filter(|b| b.want.is_none()).and_then(|b| b.full.as_mut()).is_some_and(|f| f.waiting == 0 && f.two.adding.is_none() && !f.two.owes_point() && !f.owes())
    }
    /// Nothing looks and nothing is under way: the bigger files go.
    fn let_go(&mut self, now: i64) {
        if self.looked_at() || self.left_at.is_none_or(|l| now - l < LET_GO) || !self.can_go() { return }
        let Some(b) = self.books.first_mut() else { return };
        b.full = None;
        (self.uniques, self.looked) = ([None, None], None);
        if b.sales.list.iter().any(|s| s.tip.is_some()) { b.sales.list = Arc::new(b.sales.list.iter().map(|s| Sale { tip: None, ..s.clone() }).collect()) }
    }
}

impl Feature for NetWorth {
    const KINDS: &'static [&'static str] = &[KIND];
    type State = State;
    type Do = Do;

    fn state(&self) -> State {
        let Some(b) = self.books.first() else { return State::default() };
        let mut s = State {
            poe2: b.poe2, window: self.shown, league: b.league.clone(), reader: self.reader.clone(), prices_at: self.prices.updated_at.map(|t| t as i64), divine: truthy(self.prices.divine), unit: self.unit, book: self.prices.clone(),
            signed_in: self.signed_in, uniques: self.uniques[b.poe2 as usize].clone(), today: self.today.0, since_day: self.today.1.clone(), hours: self.hours.clone(), loot: self.loot.clone(), moved: self.moved, inflation: self.inflation, basket: self.basket.clone().filter(|_| !b.poe2), asks: self.asks.clone(), picker: self.picker.clone(), needs_pick: if b.poe2 { b.full.as_ref().and_then(|f| f.two.sync.as_ref()).is_some_and(|s| s.needs_pick()) } else { self.needs_pick() }, signing: self.signing, sales: b.sales.clone(), rates: self.sale_rates.clone(), reading_listed: self.reading_up, listed_error: self.up_error.clone(),
            checking: Arc::new(self.checking.clone()), check_errors: Arc::new(self.check_errors.clone()), out: b.small.out.get().0.clone(), looked: self.looked.clone(), starting: self.starting, stopping: self.stop.as_ref().map(|s| s.phase), summary: self.summary.as_ref().map(|s| s.0.clone()),
            sync_on: if self.two_off { Some(false) } else { None }, glance: b.small.glance.get().clone().filter(|g| g.league == *b.league), run: b.small.run.get().clone().filter(|g| g.league == *b.league),
            stale: self.stale.0, stale_new: self.stale.1, at_faustus: self.at_faustus, found: self.found.clone(), time: self.time, home: self.zone.kind == Some(Kind::Hideout), note: self.note.as_ref().map(|n| n.0.clone()), site: self.calls.clone().map(|ask| Site { rest: self.rest.clone(), game: if b.poe2 { Game::Poe2 } else { Game::Poe1 }, ask }), set: Arc::new(self.set.tool.clone()), ..State::default()
        };
        let Some(f) = &b.full else { return s };
        s.open = if b.poe2 { f.two.points.is_some() } else { f.history.ready() && f.ledger.ready() && f.runs.ready() && f.stash_of.is_some() && (f.stash.is_some() || f.waiting == 0) };
        s.locked = !b.poe2 && [f.history.error(), f.ledger.error()].iter().any(Option::is_some) && !(f.history.ready() && f.ledger.ready());
        (s.stash, s.worth, s.history, s.ledger, s.prefs, s.gains) = (f.stash.clone(), f.worth.clone(), f.history.get().0.clone(), f.ledger.get().0.clone(), f.prefs.get().0.clone(), f.gains.get().0.clone());
        (s.rows, s.cheapest, s.runs) = (f.rows.clone(), f.cheapest.get().0.clone(), f.runs.get().0.clone());
        if f.listed.get().league == *b.league { s.listed = f.listed.get().0.clone() }
        (s.sync_on, s.sync, s.points, s.two, s.kinds) = (f.two.on.or(s.sync_on), f.two.sync.clone(), f.two.points.clone().unwrap_or_default(), f.two.rows.clone(), f.two.kinds.clone());
        (s.against, s.left) = (f.two.against.clone(), f.two.left.as_ref().map(|l| l.tabs.clone()));
        if let Some(x) = &f.two.shown { (s.worth, s.stash, s.ledger) = (x.worth.clone(), x.stash.clone(), x.ledger.clone()) }
        (s.two_waits, s.two_fails) = (b.poe2 && !f.two.heard, f.two.again.is_some());
        s
    }

    fn start(&mut self, cx: &mut Cx<Self>) {
        (self.set, self.inflation, self.time) = (Set::of(cx.tool(KIND)), inflation::counts(&cx.settings()), RateTime::of(&cx.settings()));
        self.pick = woke_choices::unit(&cx.settings(), cx.played().poe2());
        self.turn(cx);
    }
    fn back_to(&self, _cx: &Cx<Self>) -> Option<i64> { Some(self.needs_from(self.now())) }
    fn log(&mut self, log: Log<'_>, cx: &mut Cx<Self>) {
        let (now, poe2) = (self.now(), cx.played().poe2());
        let i = poe2 as usize;
        let from = self.needs_from(now);
        let seen = &mut self.seen[i];
        if let Log::Back { anew, .. } = log {
            // The same log, or one that begins where the last one ended, goes on; what was read from further back stays.
            if !seen.read || anew { (seen.at, seen.from, seen.asked) = (Where::new(from), from, None); seen.held.clear() }
            seen.read = true;
        }
        for l in log.lines() { seen.at.hear(&self.rules[i], l) }
        if seen.asked.is_some() { seen.held.extend(log.lines().iter().filter(|l| l.said.is_some()).cloned()) }
        let was = (self.zone.kind, self.zone.seed.clone());
        let facts = Facts::of(cx.played().game);
        for said in log.lines().iter().filter_map(|l| l.said.as_ref()) { self.zone.hear(facts, said, log.live()); }
        let home = self.zone.kind == Some(Kind::Hideout);
        if log.live() && home && (was.0 != Some(Kind::Hideout) || log.lines().iter().any(|l| matches!(l.said, Some(Said::Area { .. })))) { self.home_at = Some(now) }
        else if !home { self.home_at = None }
        if !log.live() || was.0 != self.zone.kind { self.show(cx) }
    }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) {
        if was.game == cx.played().game && was.league == cx.played().league { return }
        if self.stop.is_some() { self.tell("League changed: the run was not stopped", None, cx) }
        self.pick = woke_choices::unit(&cx.settings(), cx.played().poe2());
        if was.game != cx.played().game { (self.zone, self.home_at) = (Zone::default(), None) }
        self.turn(cx);
    }
    fn prices(&mut self, cx: &mut Cx<Self>) {
        self.feed(cx);
        self.glance_again(Again::Prices, cx);
    }
    fn settings(&mut self, cx: &mut Cx<Self>) {
        let all = cx.settings();
        let (set, inflation, time) = (Set::of(cx.tool(KIND)), inflation::counts(&all), RateTime::of(&all));
        let pick = woke_choices::unit(&all, cx.played().poe2());
        let moved = (self.inflation != inflation, self.time != time, set.stale_days != self.set.stale_days || set.tool["poe2Prices"] != self.set.tool["poe2Prices"] || set.tool["poe2Ignored"] != self.set.tool["poe2Ignored"]);
        if set.tool == self.set.tool && !moved.0 && !moved.1 && pick == self.pick && all["accountName"] == self.account { return }
        self.pick = pick;
        (self.set, self.inflation, self.time) = (set, inflation, time);
        if all["accountName"] != self.account { self.ask_reader(cx) }
        if moved.2 { self.value(cx) }
        // The saved number follows now, not at the next read.
        if (moved.0 || moved.1) && !cx.played().poe2() && self.open(cx).is_some() {
            if !self.looked_at() { self.left_at = Some(self.now()) }
            self.glance_again(if moved.0 { Again::Today } else { Again::Hours }, cx);
        }
        self.show(cx);
    }
    fn key(&mut self, _: &str, _: i64, what: &str, cx: &mut Cx<Self>) {
        let to = if what == "listed" { json!({ "tab": "listed", "toggle": true }) } else { json!({ "toggle": true }) };
        cx.open(KIND, to);
    }
    fn told(&mut self, topic: &str, data: &Value, cx: &mut Cx<Self>) {
        match topic {
            "stash-reader" => if let Ok(r) = Reader::deserialize(data) { self.account_is(r.account.is_some(), cx); self.heard_reader(r, cx) },
            "trade-history" => self.heard_sales(data.clone(), cx),
            "poe2-stash" if cx.played().poe2() => self.heard_two(data.clone(), cx),
            topics::DOC => {
                let Some(b) = self.books.first() else { return };
                if data["collection"] == files::collection(b.poe2) && data["key"] == format!("{}-cheapest", b.league) { self.cheapest_again(cx); cx.changed() }
            }
            topics::DATA => { self.uniques = [None, None]; self.feed(cx) }
            _ => {}
        }
    }
    fn tick(&mut self, cx: &mut Cx<Self>) {
        let now = self.now();
        self.end_waited(now, cx);
        self.again_two(now, cx);
        if self.home_at.is_some_and(|h| h + up::HOME_WAIT <= now) { self.home_at = None; self.home_read(cx) }
        if self.summary.as_ref().is_some_and(|s| s.1 + SUMMARY_FOR <= now) { self.summary = None }
        self.let_go(now);
        self.show(cx);
    }
    fn docs(&mut self) -> Vec<&mut dyn Kept> {
        self.books.iter_mut().flat_map(|b| { let mut all = b.small.docs(); if let Some(f) = &mut b.full { all.extend(f.docs()) } all }).collect()
    }

    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        let poe2 = cx.played().poe2();
        if matches!(what, Do::Check(_) | Do::Target(..) | Do::Edit { .. } | Do::Delete(_) | Do::ReadRun(_) | Do::Look(Some(_))) { self.need(cx); }
        match what {
            Do::Shown(on) => { self.shown = on; if on { self.ask_signed(cx) } return self.looks(cx) }
            Do::Card(on) => { self.card = on; return self.looks(cx) }
            Do::Search => return self.find(cx),
            Do::KindsAgain => { if poe2 { self.kinds_of_two(None, cx) } return }
            Do::ReadStash if poe2 => self.ask_two(true, cx),
            Do::ReadStash => self.read_stash(cx),
            Do::ReadSales => self.ask_sales(true, cx),
            Do::ReadListed => self.ask_listed(false, cx),
            Do::Price { key, chaos } if poe2 => self.prefer_two(cx, "poe2Prices", move |v| match chaos { Some(c) => v[key.as_str()] = json!(c), None => { if let Some(o) = v.as_object_mut() { o.remove(&key); } } }, json!({})),
            Do::Price { key, chaos } => self.prefer(move |p| p.price(&key, chaos), cx),
            Do::Ignore { key, name, on } => {
                self.tell_out(on, &name, Do::Ignore { key: key.clone(), name: name.clone(), on: !on }, cx);
                if poe2 { self.prefer_two(cx, "poe2Ignored", move |v| if let Some(l) = v.as_array_mut() { l.retain(|k| *k != key.as_str()); if on { l.push(key.into()) } }, json!([])) }
                else { self.prefer(move |p| p.ignore(&key, on), cx) }
            }
            Do::LeaveOut { listed, id, name, out } => {
                self.tell_out(out, &name, Do::LeaveOut { listed, id: id.clone(), name: name.clone(), out: !out }, cx);
                self.leave_out(listed, id, out, cx);
            }
            Do::Spend { at, mark, chaos } => self.spend(at, mark, chaos, cx),
            Do::Check(id) => self.check(id, cx),
            Do::Target(id, price) => { let at = self.now(); self.keep_cheapest(cx, move |d, league| d.set(league, &id, price.clone().map(|price| listed::Target { price, at }))) }
            Do::Start { name, at, kit, craft } => self.begin(name, at, kit, craft, cx),
            Do::Stop => self.end(cx),
            Do::Edit { id, keep, with } => { self.edit_run(&id, keep, &*with, cx); if self.looked.as_ref().is_some_and(|l| l.id == id) { self.look_run(Some(id), cx) } }
            Do::Delete(id) => self.delete_run(&id, cx),
            Do::Look(id) => self.look_run(id, cx),
            Do::SummarySeen => self.summary = None,
            Do::ReadRun(id) => self.read_run(id, cx),
            Do::Settings(page) => cx.open("settings", json!({ "page": page })),
            Do::Open { tab, spot } => cx.open(KIND, json!({ "tab": tab, "spot": spot })),
            Do::Say(text, back) => if !self.undoing { self.tell(&text, back.map(|b| *b), cx) },
            Do::Set(key, v) => self.change(cx, |w| if v.is_null() { if let Some(o) = w.as_object_mut() { o.remove(key); } } else { w[key] = v }),
            Do::Count(t) => cx.change(|v| own(v)["rateTime"] = t.id().into()),
            Do::Inflation(on) => cx.change(|v| if on { own(v)["inflation"] = true.into() } else if let Some(o) = own(v).as_object_mut() { o.remove("inflation"); }),
            Do::Tabs(p) => return self.pick(p, cx),
            // Answered once its window is shut.
            Do::SignIn => {
                if self.signing { return }
                self.signing = true;
                cx.ask_later(Lane::Aside, "stash-sign-in", json!({}), |said, me, cx| { me.signing = false; if let Err(e) = said { me.tell(&e, None, cx) } me.show(cx) });
            }
            Do::SignOut => cx.ask_later(Lane::Aside, "stash-sign-out", json!({}), |said, me, cx| if let Err(e) = said { me.tell(&e, None, cx) }),
            Do::Sync(on) => self.sync_on(on, cx),
            Do::LeaveKinds(k) => self.kinds_of_two(Some(k), cx),
            Do::CountTabs(to, says) => self.pick_two(to, says, cx),
            Do::CountTab { name, on } => {
                let Some(now) = self.full().and_then(|f| f.two.sync.as_ref()?.choice.clone().flatten()) else { return };
                self.pick_two(now.turned(&name, on), Some(if on { format!("“{name}” counts again") } else { format!("Left out the tab “{name}”") }), cx)
            }
            Do::HideStale => {
                let Some(b) = self.books.first() else { return };
                let ids = b.small.up.get().as_ref().map_or(vec![], |u| u.stale_ids(&b.sales.list, self.now(), self.set.stale_days, &self.out_of(true)).into_iter().map(String::from).collect::<Vec<_>>());
                self.change(cx, |w| w["staleHidden"] = json!(ids));
            }
            Do::Undo(n) => if let Some((_, Some(back))) = self.note.take_if(|x| x.0.n == n) {
                // The row shows it: no second note.
                self.undoing = true;
                self.act(back, cx);
                self.undoing = false;
                return
            },
            Do::NoteOver(n) => { self.note.take_if(|x| x.0.n == n); }
        }
        self.show(cx);
    }
}
/// What every tool shares in the settings.
fn own(v: &mut Value) -> &mut Value { if !v["woke"].is_object() { v["woke"] = json!({}) } &mut v["woke"] }
impl NetWorth {
    /// PoE 1's reader says it; PoE 2 has none.
    fn ask_signed(&mut self, cx: &mut Cx<Self>) {
        if !cx.played().poe2() || self.signed_in.is_some() { return }
        cx.ask_later(Lane::Files, "stash-auth-status", json!({}), |said, me, cx| if me.signed_in.is_none() && let Some(v) = said.ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) { me.signed_in = Some(v["signedIn"] == true); cx.changed() });
    }
    /// Signed in while the sales waited for it: they are read.
    fn account_is(&mut self, now: bool, cx: &mut Cx<Self>) {
        let was = self.signed_in.replace(now);
        if was == Some(false) && now && self.shown && (cx.played().poe2() || self.set.tool["view"] == "sales") && self.books.first().is_some_and(|b| b.sales.list.is_empty()) { self.ask_sales(true, cx) }
    }
    fn read_stash(&mut self, cx: &mut Cx<Self>) {
        let key = self.whose(cx);
        cx.ask_later(Lane::Aside, "stash-reader-read", Value::Null, move |said, me, cx| if me.whose(cx) == key && let Some(r) = said.ok().and_then(|t| serde_json::from_str::<Reader>(&t).ok()) { me.heard_reader(r, cx) });
    }
    /// PoE 2's own prices and what you left out are in the settings, by league.
    fn prefer_two(&mut self, cx: &mut Cx<Self>, what: &'static str, f: impl FnOnce(&mut Value), empty: Value) {
        let league = self.whose(cx).1;
        self.change(cx, |w| {
            if !w[what].is_object() { w[what] = json!({}) }
            let v = &mut w[what][&*league];
            if v.is_null() { *v = empty }
            f(v);
        });
        self.set = Set::of(cx.tool(KIND));
        self.value(cx);
    }
}
