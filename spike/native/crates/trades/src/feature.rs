//! Trades as a part of the app that works with no window open (SHARED.md): the
//! desk of the game you play gets the log, the keys and the clicks, and what it
//! wants done is done here.
use crate::book::{Offer, Reply};
use crate::desk::{Desk, DockLine, Hands, Set};
use crate::market::{self, Ask, Own, Seen, Verdict};
use crate::history::{Save, What};
use crate::sales::{self, Sale, Totals};
use serde_json::{Value, json};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use woke_core::{Game, GameData};
use woke_feature::{Cx, Doc, Feature, Lane, Line, Log, Played, Sound, Unsent};
use woke_net::client::Client;
use woke_net::trade::allowance::WARN_SHARE;
use woke_net::prices::book::PriceBook;
use woke_net::prices::units::{PriceUnit, Rates};
use woke_net::prices::worth::Worth;

pub const KIND: &str = "woke-trade";
/// Where today's page keeps whether History is open, in what was brought over from it: "1" or "0".
pub const FOLD: &str = "woke.fold.trade.history";

/// What a price check needs of the rest of the app.
pub trait Outside: Send + Sync {
    fn data(&self, game: woke_settings::Game) -> Option<Arc<GameData>>;
    fn client(&self, poe2: bool) -> Option<Client>;
}

/// What outlasts the feature: a fault makes it anew, and nothing is announced twice.
pub struct Around {
    /// When the app started; the log has whole seconds.
    since: i64,
    announced: Mutex<HashMap<String, i64>>,
    /// What was given to the disk in the last minute, oldest first. One made anew reads the
    /// history at once, and may be there before it.
    given: Mutex<Vec<(i64, Game, What)>>,
    /// Whether History stood open in the app you had, asked once: it counts until you fold or open it here.
    open_before: OnceLock<bool>,
    ask_before: Box<dyn Fn() -> bool + Send + Sync>,
}
const ON_ITS_WAY: i64 = 60_000;
impl Around {
    pub fn new(now: i64) -> Arc<Around> { Around::after(now, || false) }
    /// `history_open`: whether it stood open in the app you had.
    pub fn after(now: i64, history_open: impl Fn() -> bool + Send + Sync + 'static) -> Arc<Around> {
        Arc::new(Around { since: now.div_euclid(1000) * 1000, announced: Mutex::default(), given: Mutex::default(), open_before: OnceLock::new(), ask_before: Box::new(history_open) })
    }
    fn set(&self, tool: &Value) -> Set {
        let mut set = Set::of(tool);
        if tool["historyOpen"].is_null() { set.history_open = *self.open_before.get_or_init(&self.ask_before) }
        set
    }
    fn give(&self, now: i64, game: Game, what: &What) {
        let mut all = self.given.lock().unwrap_or_else(|e| e.into_inner());
        all.retain(|g| now - g.0 < ON_ITS_WAY);
        all.push((now, game, what.clone()));
    }
    /// A file as it will be with all of that in it.
    fn with_given(&self, now: i64, game: Game, list: &mut Vec<Offer>) {
        let all = self.given.lock().unwrap_or_else(|e| e.into_inner());
        for (_, _, what) in all.iter().filter(|g| g.1 == game && now - g.0 < ON_ITS_WAY) {
            let id = match what { What::Keep(o) => &o.id, What::Delete(id) => id };
            list.retain(|o| o.id != *id);
            if let What::Keep(o) = what { list.insert(0, (**o).clone()) }
        }
    }
}

/// Any item is asked for by its name alone.
fn worth_of(book: &PriceBook, name: &str) -> Option<f64> {
    book.worth(name).or_else(|| ["DIVINATION_CARD", "GEM", "UNIQUE", "CAPTURED_BEAST"].iter().find_map(|ns| book.by_name(ns, name)).map(|r| r.chaos))
}

/// Its own league, or the one you play.
fn league_of(o: &Offer, played: &str) -> String { if o.league.is_empty() { played.into() } else { o.league.clone() } }

/// An offer with what is said next to it.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub offer: Offer,
    /// What the price is worth, when that says more than the price.
    pub value: Option<String>,
    /// Why your last line to them isn't there.
    pub unsent: Option<String>,
}
/// What others ask for the like, once you asked.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Check { #[default] None, Asking, Failed(String), Done(Arc<Seen>) }
/// An item with the buyers that ask for it, or one you buy.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    /// Its open offers, by their place in `offers`.
    pub rows: Vec<usize>,
    /// The one its buttons are for, by its place there too.
    pub picked: usize,
    /// What they send next.
    pub next: Option<Reply>,
    /// It went to one of them: the others wait for an answer.
    pub is_sold: bool,
    pub own: Option<Own>,
    /// Your listing of it is being looked up on the trade site.
    pub looking: bool,
    /// What it's asked for in the whisper, in chaos.
    pub chaos: Option<f64>,
    /// Against poe.ninja's price: -0.09 is 9% under.
    pub ninja: Option<f64>,
    /// The whisper says less than your listing does: that price.
    pub listed: Option<String>,
    pub check: Check,
    pub verdict: Option<Verdict>,
    /// One step under the cheapest, for a price that is too low, and whether you took it.
    pub better: Option<(f64, &'static str)>,
    pub is_set: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Note { pub n: u32, pub text: String, pub undo: bool }

#[derive(Clone, Debug)]
pub struct Shown {
    pub game: Game,
    /// The open ones as the key takes them, then those that just closed.
    pub offers: Vec<Row>,
    /// The open ones by their item, the one in front first.
    pub cards: Vec<Card>,
    pub older: Vec<Offer>,
    /// The one that is open, which the key acts on.
    pub front: Option<String>,
    /// Your own words for each reply, as the settings have them.
    pub replies: Value,
    pub afk: bool,
    /// The icon in the dock: whether it's there, its number, "!" for one you haven't looked at, someone is with you.
    pub in_dock: bool,
    pub count: usize,
    pub unseen: bool,
    pub here: bool,
    pub lines: Vec<DockLine>,
    /// Another number: the offers' lines go up again, those that are up too.
    pub anew: u32,
    /// More than before: a buyer came or has another price, and you were told.
    pub told: u32,
    pub note: Option<Note>,
    /// The window is on screen: the note is at its foot, else by the icon.
    pub window: bool,
    /// The followed league's, newest first.
    pub sales: Arc<Vec<Sale>>,
    /// Of all of them, added up as they change.
    pub totals: Totals,
    pub sales_read: bool,
    pub sales_error: Option<String>,
    /// What sums are written with.
    pub rates: Rates,
    pub step_key: Option<String>,
    pub on_log: bool,
    pub history_open: bool,
    pub prices_at: Option<i64>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    Reply(String, Reply),
    /// Done, by your word.
    Traded(String),
    Dismiss(String),
    Reopen(String),
    /// A closed one, for good.
    Remove(String),
    ClearAll,
    /// Brings it to the front.
    Pick(String),
    /// An item with all its buyers.
    DismissAll(Vec<String>),
    /// What others ask for the like of its item: a search on the trade site.
    Check(String),
    /// Its better price goes to Net worth, or out of it again.
    SetPrice(String),
    /// The Trades window.
    RemoveSale(String),
    Undo(u32),
    NoteOver(u32),
    /// A line in the dock was closed, by its key and what it said.
    LineClosed(String, String),
    /// Its card in the dock opened or closed.
    Card(bool),
    Window { shown: bool, on_offers: bool },
    /// The sales log once more, after it couldn't be read.
    ReadSales,
    /// "Sound on new offers".
    Ping(bool),
    /// The window's tab: the sales log, or the offers.
    OnLog(bool),
    HistoryOpen(bool),
    /// Settings, at Trades.
    Settings,
}

/// A line that waits for the files it's measured against.
struct Held { line: Line, live: bool }
/// The desk of a game, and how far its files were read.
struct Table { desk: Desk, ready: bool, tries: u8, held: Vec<Held>, /** The log was read back meanwhile. */ back: bool, league: Arc<Vec<Sale>>, totals: Totals, /** What both were made of. */ made_of: (Arc<Vec<Sale>>, String), /** By `Offer::card`. */ known: HashMap<String, Known>, mine: Mine }
/// What is known of an offer's item.
#[derive(Default)]
struct Known { own: Option<Own>, ninja: Option<f64>, check: Check, set: Option<(f64, &'static str)>, looking: bool, /** Check price was clicked meanwhile, on this offer. */ then: Option<String> }
/// Your listings as the trade site had them, and what still has to be looked up: one at a time.
#[derive(Default)]
struct Mine { read: Vec<(String, Own)>, /** By league and base. */ asked: HashMap<String, i64>, line: VecDeque<Offer>, busy: bool }
/// The like of an item isn't looked up again within this long, found or not.
const LOOK_AGAIN: i64 = 10 * 60_000;
/// A listing read longer ago may be another item by now.
const READ_FOR: i64 = 60 * 60_000;
/// A whisper older than this was read back from the log: nothing is looked up for it.
const JUST_IN: i64 = 60_000;
impl Mine {
    fn keep(&mut self, league: &str, all: Vec<Own>, now: i64) {
        self.read.retain(|(_, w)| w.read.is_some_and(|t| now - t < READ_FOR) && !all.iter().any(|n| n.id == w.id));
        self.read.extend(all.into_iter().map(|w| (league.to_string(), w)));
    }
    fn find(&self, o: &Offer, league: &str, now: i64) -> Option<Own> {
        let all: Vec<Own> = self.read.iter().filter(|(l, w)| l == league && w.read.is_some_and(|t| now - t < READ_FOR)).map(|r| r.1.clone()).collect();
        market::find(o, &all)
    }
    /// Whether the like of it may be asked for now. From then on it was.
    fn may_ask(&mut self, league: &str, kind: &str, now: i64) -> bool {
        self.asked.retain(|_, at| now - *at < LOOK_AGAIN);
        let key = format!("{league}|{kind}");
        !self.asked.contains_key(&key) && self.asked.insert(key, now).is_none()
    }
}

impl Table {
    /// Listings of yours the trade site gave: every open offer that means one of them knows it now.
    fn read_mine(&mut self, league: &str, all: Vec<Own>, now: i64) {
        self.mine.keep(league, all, now);
        for o in self.desk.book.offers.iter().filter(|o| o.is_open() && o.dir == crate::book::Dir::Sell && !o.bulk && (o.league.is_empty() || o.league == league)) {
            if let Some(k) = self.known.get_mut(&o.card()).filter(|k| k.own.is_none()) { k.own = self.mine.find(o, league, now) }
        }
    }
}

pub struct Trades { around: Arc<Around>, now: Game, tables: [Option<Table>; 2], prices: Arc<PriceBook>, unit: PriceUnit, league: String, rest: Option<Arc<dyn Outside>>, look: Look, /** The wait before a file held by another program is tried again. */ pub again: Duration }
/// What of it is on screen, whichever game is played.
#[derive(Clone, Copy, Default)]
struct Look { card: bool, window: bool, on_offers: bool }
impl Look { fn tell(self, d: &mut Desk) { d.card(self.card); d.window(self.window, self.on_offers) } }

const TRIES: u8 = 3;
const AGAIN: Duration = Duration::from_secs(2);

struct Here<'a, 'b> { cx: &'a mut Cx<Trades>, around: &'b Around, game: Game }
fn game_of(p: &Played) -> Game { if p.poe2() { Game::Poe2 } else { Game::Poe1 } }
fn files_of(g: Game) -> woke_settings::Game { if g == Game::Poe2 { woke_settings::Game::Poe2 } else { woke_settings::Game::Poe1 } }
/// A file of this game's, whatever is played by the time it's written.
fn save(cx: &mut Cx<Trades>, game: Game, op: &'static str, args: Value, failed: impl FnOnce(String, &mut Desk) + Send + 'static) {
    cx.ask_later_in(files_of(game), Lane::Files, op, args, move |said, f, cx| match said {
        // Sessions sums them up, on today's page.
        Ok(_) => if op.starts_with("trades-") { cx.tell_page("trades-changed", Value::Null) },
        Err(e) => if let Some(t) = &mut f.tables[game as usize] { failed(e, &mut t.desk); cx.changed() },
    });
}
impl Hands for Here<'_, '_> {
    fn now(&self) -> i64 { self.cx.now() }
    fn league(&self) -> String { self.cx.played().league.to_string() }
    fn chat(&mut self, text: &str) -> u32 { self.cx.chat(text) }
    fn keep(&mut self, s: Save) {
        self.around.give(self.cx.now(), self.game, &s.what);
        let (op, args, why) = match &s.what {
            What::Keep(o) => ("offer-history-add", json!({ "offer": o }), "save the offer history"),
            What::Delete(id) => ("offer-history-delete", json!({ "id": id }), "remove the offer"),
        };
        save(self.cx, self.game, op, args, move |e, d| { d.history.failed(s); d.trouble(format!("Couldn't {why}: {e}")) })
    }
    fn log_sale(&mut self, s: &Sale) { save(self.cx, self.game, "trades-add", json!({ "trade": s }), |e, d| d.trouble(format!("Couldn't save the trade: {e}"))) }
    fn unlog_sale(&mut self, s: &Sale) { save(self.cx, self.game, "trades-delete", json!({ "id": s.id, "league": s.league }), |e, d| d.trouble(format!("Couldn't remove the trade: {e}"))) }
    fn ping(&mut self) { self.cx.sound(Sound::Whisper) }
    fn price(&self, name: &str) -> Option<f64> { worth_of(self.cx.prices(), name) }
    fn divine(&self) -> Option<f64> { self.cx.prices().divine }
    fn announced(&mut self, line: &str) -> bool {
        let now = self.cx.now();
        let mut all = self.around.announced.lock().unwrap_or_else(|e| e.into_inner());
        all.retain(|_, at| now - *at < 120_000);
        all.insert(line.into(), now).is_some()
    }
    fn since(&self) -> i64 { self.around.since }
}

/// Every record that can be read; one of another shape is left where it is, in the file.
fn records<T: serde::de::DeserializeOwned>(text: &str) -> Result<Vec<T>, String> {
    Ok(serde_json::from_str::<Vec<Value>>(text).map_err(|e| e.to_string())?.into_iter().filter_map(|v| serde_json::from_value(v).ok()).collect())
}

impl Trades {
    pub fn new(around: Arc<Around>) -> Trades { Trades { around, now: Game::Poe1, tables: [None, None], prices: Arc::default(), unit: PriceUnit::default(), league: String::new(), rest: None, look: Look::default(), again: AGAIN } }
    /// With what a price check needs.
    pub fn with(self, rest: Arc<dyn Outside>) -> Trades { Trades { rest: Some(rest), ..self } }
    fn table(&self) -> Option<&Table> { self.tables[self.now as usize].as_ref() }
    /// Something the desk of the game you play does.
    fn at_desk(&mut self, cx: &mut Cx<Self>, f: impl FnOnce(&mut Desk, &mut Here)) {
        let game = self.now;
        if let Some(t) = &mut self.tables[game as usize] { f(&mut t.desk, &mut Here { cx, around: &self.around, game }) }
        self.done(cx);
    }
    /// What is drawn, and when to look again.
    fn done(&mut self, cx: &mut Cx<Self>) {
        let other_prices = !Arc::ptr_eq(&self.prices, cx.prices());
        self.prices = cx.prices().clone();
        self.league = cx.played().league.to_string();
        self.look_at_new(other_prices, cx);
        self.unit = woke_choices::unit(&cx.settings(), cx.played().poe2());
        let league = cx.played().league.to_string();
        let now = cx.now();
        for t in self.tables.iter_mut().flatten().filter(|t| t.desk.game == self.now) {
            if !Arc::ptr_eq(&t.made_of.0, &t.desk.sales) || t.made_of.1 != league {
                t.league = Arc::new(t.desk.league_sales(&league).into_iter().cloned().collect());
                t.totals = Totals::of(t.league.iter());
                t.made_of = (t.desk.sales.clone(), league.clone());
            }
        }
        // The other game's desk waits until it's played again.
        match self.table() {
            Some(t) if !t.ready => cx.tick_in(self.again),
            Some(t) => match t.desk.due() { Some(at) => cx.tick_in(Duration::from_millis((at - now).max(1) as u64)), None => cx.no_tick() },
            None => cx.no_tick(),
        }
        cx.changed();
    }
    /// What the files know of an item that is new here: your listing of it, and poe.ninja's price.
    fn look_at_new(&mut self, other_prices: bool, cx: &mut Cx<Self>) {
        let (game, prices, league) = (self.now, &self.prices, &self.league);
        let Some(t) = &mut self.tables[game as usize] else { return };
        let open: Vec<&Offer> = t.desk.book.offers.iter().filter(|o| o.is_open()).collect();
        let cards: std::collections::HashSet<String> = t.desk.book.offers.iter().map(Offer::card).collect();
        t.known.retain(|k, _| cards.contains(k));
        let mut anew: Vec<Offer> = vec![];
        for o in open {
            let is_new = !t.known.contains_key(&o.card());
            let k = t.known.entry(o.card()).or_default();
            if is_new || other_prices { k.ninja = sales::delta_of_any(o, prices) }
            if is_new && o.dir == crate::book::Dir::Sell && !o.bulk { anew.push(o.clone()) }
        }
        if anew.is_empty() { return }
        let (ask, league) = (cx.asker(files_of(game)), league.clone());
        cx.later(Lane::Aside, move || {
            let ask = |op: &str, args: &Value| ask(op, args).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok());
            let mut read: HashMap<String, Vec<Own>> = HashMap::new();
            anew.into_iter().map(|o| { let of = league_of(&o, &league); let all = read.entry(of.clone()).or_insert_with(|| market::saved(&ask, game == Game::Poe2, &of)); let own = market::find(&o, all); (o, own) }).collect::<Vec<_>>()
        }, move |found, f, cx| {
            let Some(t) = &mut f.tables[game as usize] else { return };
            for (o, own) in found {
                let Some(k) = t.known.get_mut(&o.card()).filter(|k| k.own.is_none()) else { continue };
                match own { Some(w) => { k.own = Some(w); cx.changed() } None => t.mine.line.push_back(o) }
            }
            f.look_up(game, cx);
        });
    }
    /// Your listing of what was just whispered for, so that its tooltip is the item's own: one search on the
    /// trade site, unless one like it was looked up lately, price checks need the room, or it's off in Settings.
    fn look_up(&mut self, game: Game, cx: &mut Cx<Self>) {
        let now = cx.now();
        let site = self.rest.as_ref().and_then(|r| Some((r.client(game == Game::Poe2)?, r.data(files_of(game))?)));
        let Some(t) = &mut self.tables[game as usize] else { return };
        while !t.mine.busy && let Some(o) = t.mine.line.pop_front() {
            let league = league_of(&o, &self.league);
            let Some(k) = t.known.get_mut(&o.card()).filter(|k| k.own.is_none() && k.check != Check::Asking) else { continue };
            if let Some(w) = t.mine.find(&o, &league, now) { k.own = Some(w); cx.changed(); continue }
            if !t.desk.set.look_up || now - o.last_at > JUST_IN { continue }
            let Some((client, data)) = site.clone() else { continue };
            if client.options().account_name.trim().is_empty() || client.search_wait() > 0. || client.allowance().top_share() >= WARN_SHARE { continue }
            let Some(kind) = market::kind_of(&data, &o.item) else { continue };
            if !t.mine.may_ask(&league, &kind, now) { continue }
            (k.looking, t.mine.busy) = (true, true);
            cx.changed();
            let (root, worth, options) = (cx.data_root(), Worth::of_listings(&self.prices, self.unit, &league), woke_choices::Choices::read(&cx.settings(), game == Game::Poe2).options(&league, None));
            let (card, of) = (o.card(), league.clone());
            cx.later(Lane::Aside, move || {
                let ask = || Ask { client: &client, data: &data, root: &root, league: &league, options, worth: &worth }.listings(&o);
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(ask)).unwrap_or_else(|_| Err("The lookup failed".into()))
            }, move |said, f, cx| {
                let Some(t) = &mut f.tables[game as usize] else { return };
                t.mine.busy = false;
                match said { Ok(all) => t.read_mine(&of, all, cx.now()), Err(why) => cx.log(&format!("trades: your listing wasn't found: {why}")) }
                let then = t.known.get_mut(&card).and_then(|k| { k.looking = false; k.then.take().inspect(|_| k.check = Check::None) });
                cx.changed();
                if let Some(id) = then { f.check_of(game, &id, cx) }
                f.look_up(game, cx);
            });
        }
    }
    fn check(&mut self, id: &str, cx: &mut Cx<Self>) { self.check_of(self.now, id, cx) }
    fn check_of(&mut self, game: Game, id: &str, cx: &mut Cx<Self>) {
        let Some(t) = &mut self.tables[game as usize] else { return };
        let Some(o) = t.desk.book.get(id).cloned() else { return };
        let k = t.known.entry(o.card()).or_default();
        if k.check == Check::Asking { return }
        // Its own listing is on its way: the check goes on from there, and doesn't ask for it twice.
        if k.looking { (k.check, k.then) = (Check::Asking, Some(id.into())); return cx.changed() }
        let site = self.rest.as_ref().and_then(|r| Some((r.client(game == Game::Poe2)?, r.data(files_of(game))?)));
        let Some((client, data)) = site else { k.check = Check::Failed("The trade site can't be asked now".into()); return cx.changed() };
        k.check = Check::Asking;
        let (own, root, league, card) = (k.own.clone(), cx.data_root(), league_of(&o, &self.league), o.card());
        let worth = Worth::of_listings(&self.prices, self.unit, &league);
        let options = woke_choices::Choices::read(&cx.settings(), game == Game::Poe2).options(&league, None);
        let (of, sells) = (league.clone(), o.dir == crate::book::Dir::Sell);
        cx.later(Lane::Aside, move || {
            let mut read = vec![];
            let ask = || Ask { client: &client, data: &data, root: &root, league: &league, options, worth: &worth }.check(&o, own, &mut read);
            let said = std::panic::catch_unwind(std::panic::AssertUnwindSafe(ask)).unwrap_or_else(|_| Err("The price check failed".into()));
            (said, read)
        }, move |(said, read), f, cx| {
            let Some(t) = f.tables[game as usize].as_mut() else { return };
            if sells { t.read_mine(&of, read, cx.now()) }
            let Some(k) = t.known.get_mut(&card) else { return };
            k.check = match said { Ok(seen) => { if seen.own.is_some() { k.own = seen.own.clone() } Check::Done(Arc::new(seen)) }, Err(e) => Check::Failed(e) };
            cx.changed();
        });
        cx.changed();
    }
    /// Net worth reads the same file (its `Cheapest`), as the price check's own button writes it.
    fn set_price(&mut self, id: &str, cx: &mut Cx<Self>) {
        let (game, now) = (self.now, cx.now());
        let rates = self.prices.rates(self.unit);
        let Some(t) = &mut self.tables[game as usize] else { return };
        let Some(o) = t.desk.book.get(id) else { return };
        let league = league_of(o, &self.league);
        let Some(k) = t.known.get_mut(&o.card()) else { return };
        let (Check::Done(seen), Some(own)) = (&k.check, &k.own) else { return };
        let to = if k.set.is_some() { None } else { seen.floor().map(|f| market::under(f, &rates)) };
        let (listing, of) = (own.id.clone(), league.clone());
        let mut file = Doc::<Value>::new(if game == Game::Poe2 { "net-worth-poe2" } else { "net-worth" }, &format!("{league}-cheapest"));
        let is_in = file.update(cx, move |doc| *doc = market::with_target(doc, &of, &listing, to, now));
        if is_in { k.set = to } else { t.desk.trouble("Couldn't save the price".into()) }
        self.done(cx);
    }
    /// The open offers by their item.
    fn cards(&self, t: &Table, rows: &[Row], rates: &Rates) -> Vec<Card> {
        let front = t.desk.front().map(|o| o.id.as_str());
        let mut by: Vec<(String, Vec<usize>)> = vec![];
        for (i, r) in rows.iter().enumerate().filter(|(_, r)| r.offer.is_open()) {
            let card = r.offer.card();
            match by.iter_mut().find(|b| b.0 == card) { Some(b) => b.1.push(i), None => by.push((card, vec![i])) }
        }
        let worth = Worth::of_listings(&self.prices, self.unit, &self.league);
        let nothing = Known::default();
        let mut all: Vec<Card> = by.into_iter().map(|(card, rows_of)| {
            let k = t.known.get(&card).unwrap_or(&nothing);
            let picked = rows_of.iter().copied().find(|i| Some(rows[*i].offer.id.as_str()) == front).unwrap_or(rows_of[0]);
            let o = &rows[picked].offer;
            let chaos = sales::chaos(o.price.as_ref(), &|n| worth_of(&self.prices, n));
            // What you listed it for when it was last read, against what the whisper says: people do change theirs.
            let listed = k.own.as_ref().filter(|_| o.dir == crate::book::Dir::Sell).and_then(|w| w.price.as_ref()).and_then(|(amount, tag)| {
                let name = crate::currency::name(tag, t.desk.game);
                let price = o.price.as_ref()?;
                let less = if name == price.currency { price.amount < amount * 0.999 } else { chaos? < worth.chaos(*amount, tag)? * 0.9 };
                less.then(|| crate::read::price_label(Some(&crate::read::Price { amount: *amount, currency: name }), t.desk.game))
            });
            let seen = if let Check::Done(s) = &k.check { Some(s) } else { None };
            let verdict = seen.map(|s| s.verdict(chaos));
            Card {
                next: t.desk.answer(o), is_sold: t.desk.is_sold(o), own: k.own.clone(), looking: k.looking, chaos, ninja: k.ninja, listed, check: k.check.clone(), verdict,
                better: k.set.or_else(|| seen.filter(|_| verdict == Some(Verdict::Low) && k.own.is_some() && o.dir == crate::book::Dir::Sell).and_then(|s| Some(market::under(s.floor()?, rates)))),
                is_set: k.set.is_some(), rows: rows_of, picked,
            }
        }).collect();
        all.sort_by_key(|c| Some(rows[c.picked].offer.id.as_str()) != front);
        all
    }
    /// The files of the game you play. The offers closed before come first: a line read
    /// back is measured against them. `again`: the wait after a failed try is over.
    fn read(&mut self, again: bool, cx: &mut Cx<Self>) {
        let game = self.now;
        let set = self.around.set(&cx.tool(KIND));
        let t = self.tables[game as usize].get_or_insert_with(|| Table { desk: Desk::new(game, set.clone()), ready: false, tries: 0, held: vec![], back: false, league: Arc::default(), totals: Totals::default(), made_of: (Arc::default(), String::new()), known: HashMap::new(), mine: Mine::default() });
        t.desk.set = set;
        self.look.tell(&mut t.desk);
        if t.ready || (t.tries > 0 && !again) { return }
        if !t.desk.sales_read { Self::read_sales(&mut t.desk, cx) }
        let said = cx.ask("offer-history-list", &json!({})).and_then(|s| records::<Offer>(&s));
        let mut here = Here { cx, around: &self.around, game };
        t.tries += 1;
        match said {
            Ok(mut list) => { here.around.with_given(here.cx.now(), game, &mut list); t.desk.loaded(list, &mut here) }
            // Held by another program for a moment: once more.
            Err(_) if t.tries < TRIES => return,
            Err(e) => t.desk.trouble(format!("Couldn't read the offer history: {e}")),
        }
        t.ready = true;
        let held = std::mem::take(&mut t.held);
        if std::mem::take(&mut t.back) { t.desk.read_back(held.iter().filter(|l| !l.live).map(|l| (&*l.line.text, l.line.at)), &mut here) }
        for l in held.iter().filter(|l| l.live) { t.desk.live(&l.line.text, l.line.at, l.line.written.unwrap_or(l.line.at), &mut here) }
    }
    fn read_sales(desk: &mut Desk, cx: &mut Cx<Self>) {
        match cx.ask("trades-list", &json!({})).and_then(|s| records::<Sale>(&s)) { Ok(list) => desk.sales_loaded(list), Err(e) => desk.sales_error = Some(e) }
    }
}

impl Feature for Trades {
    const KINDS: &'static [&'static str] = &[KIND];
    type State = Shown;
    type Do = Do;

    fn state(&self) -> Shown {
        let price = |n: &str| worth_of(&self.prices, n);
        let rates = self.prices.rates(self.unit);
        let Some(t) = self.table() else { return Shown { game: self.now, offers: vec![], cards: vec![], older: vec![], front: None, replies: Value::Null, afk: false, in_dock: false, count: 0, unseen: false, here: false, lines: vec![], anew: 0, told: 0, note: None, window: false, sales: Arc::default(), totals: Totals::default(), sales_read: false, sales_error: None, rates, step_key: None, on_log: false, history_open: false, prices_at: None } };
        let d = &t.desk;
        let row = |o: &Offer| Row {
            value: sales::chaos(o.price.as_ref(), &price).map(|c| rates.price(c)).filter(|v| *v != crate::read::price_label(o.price.as_ref(), d.game)),
            unsent: d.unsent(&o.id).map(Into::into),
            offer: o.clone(),
        };
        let offers: Vec<Row> = d.shown().into_iter().map(row).collect();
        Shown {
            game: d.game,
            cards: self.cards(t, &offers, &rates),
            offers,
            older: d.older().into_iter().cloned().collect(),
            front: d.front().map(|o| o.id.clone()),
            replies: d.set.replies.clone(),
            afk: d.book.afk,
            in_dock: d.in_dock(),
            count: d.count(),
            unseen: d.unseen(),
            here: d.someone_here(),
            lines: d.lines(),
            anew: d.anew(),
            told: d.told(),
            note: d.note().map(|n| Note { n: n.n, text: n.text.clone(), undo: n.has_undo() }),
            window: self.look.window,
            sales: t.league.clone(),
            totals: t.totals,
            sales_read: d.sales_read,
            sales_error: d.sales_error.clone(),
            rates,
            step_key: d.set.step_key.clone(),
            on_log: d.set.on_log,
            history_open: d.set.history_open,
            prices_at: self.prices.updated_at.map(|t| t as i64),
        }
    }
    fn start(&mut self, cx: &mut Cx<Self>) { self.now = game_of(cx.played()); self.read(false, cx); self.done(cx) }
    fn back_to(&self, cx: &Cx<Self>) -> Option<i64> { Some(cx.now() - crate::book::REPLAY) }
    fn log(&mut self, log: Log<'_>, cx: &mut Cx<Self>) {
        if let Some(t) = &mut self.tables[self.now as usize] && !t.ready { t.back |= !log.live(); t.held.extend(log.lines().iter().map(|l| Held { line: l.clone(), live: log.live() })); return }
        // Nearly every line is about nothing here: nothing is drawn anew for those.
        if log.live() && !log.lines().iter().any(|l| crate::read::line(&l.text, self.now).is_some()) { return }
        self.at_desk(cx, |d, h| match log {
            Log::Back { lines, .. } => d.read_back(lines.iter().map(|l| (&*l.text, l.at)), h),
            Log::Live(lines) => for l in lines { d.live(&l.text, l.at, l.written.unwrap_or(l.at), h) },
        });
    }
    fn played(&mut self, _was: &Played, cx: &mut Cx<Self>) {
        // The other game's desk stays as it is: back there, the log says what it missed.
        let now = game_of(cx.played());
        if now != self.now && let Some(t) = &mut self.tables[self.now as usize] { t.desk.no_note() }
        self.now = now;
        self.read(false, cx);
        self.done(cx);
    }
    fn settings(&mut self, cx: &mut Cx<Self>) {
        let set = self.around.set(&cx.tool(KIND));
        self.at_desk(cx, |d, _| d.set = set);
    }
    fn key(&mut self, _: &str, _: i64, what: &str, cx: &mut Cx<Self>) { self.at_desk(cx, |d, h| d.key(what, h)) }
    fn sent(&mut self, id: u32, how: Result<(), Unsent>, cx: &mut Cx<Self>) {
        let Err(why) = how else { return };
        // You may have gone to the other game since; only one desk knows the number.
        for t in self.tables.iter_mut().flatten() { let game = t.desk.game; t.desk.dropped(id, why, &mut Here { cx, around: &self.around, game }) }
        self.done(cx);
    }
    fn prices(&mut self, cx: &mut Cx<Self>) { self.done(cx) }
    fn tick(&mut self, cx: &mut Cx<Self>) {
        if self.table().is_some_and(|t| !t.ready) { self.read(true, cx) }
        self.at_desk(cx, |d, h| d.tick(h));
    }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        match what.clone() {
            Do::Ping(on) => return cx.set_tool(KIND, |w| w["ping"] = on.into()),
            Do::OnLog(on) => return cx.set_tool(KIND, |w| w["tab"] = if on { "log" } else { "offers" }.into()),
            Do::HistoryOpen(on) => return cx.set_tool(KIND, |w| w["historyOpen"] = on.into()),
            Do::Settings => return cx.open("settings", json!({ "page": "Trades" })),
            Do::Check(id) => return self.check(&id, cx),
            Do::SetPrice(id) => return self.set_price(&id, cx),
            _ => {}
        }
        if what == Do::ReadSales && let Some(t) = &mut self.tables[self.now as usize] { Self::read_sales(&mut t.desk, cx) }
        match what { Do::Card(open) => self.look.card = open, Do::Window { shown, on_offers } => (self.look.window, self.look.on_offers) = (shown, on_offers), _ => {} }
        let look = self.look;
        self.at_desk(cx, |d, h| match what {
            Do::Reply(id, r) => d.reply(&id, r, h),
            Do::Traded(id) => d.traded(&id, h),
            Do::Dismiss(id) => d.dismiss(&id, h),
            Do::Reopen(id) => d.reopen(&id, h),
            Do::Remove(id) => d.remove(&id, h),
            Do::ClearAll => d.clear_all(h),
            Do::Pick(id) => d.pick(&id),
            Do::DismissAll(ids) => d.dismiss_all(&ids, h),
            Do::RemoveSale(id) => d.remove_sale(&id, h),
            Do::Undo(n) => d.undo(n, h),
            Do::NoteOver(n) => d.note_over(n),
            Do::LineClosed(key, text) => d.line_closed(&key, &text, h),
            Do::Card(_) | Do::Window { .. } => look.tell(d),
            Do::ReadSales | Do::Ping(_) | Do::OnLog(_) | Do::HistoryOpen(_) | Do::Settings | Do::Check(_) | Do::SetPrice(_) => {}
        })
    }
}
