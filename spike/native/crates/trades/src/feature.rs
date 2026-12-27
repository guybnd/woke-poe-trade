//! Trades as a part of the app that works with no window open (SHARED.md): the
//! desk of the game you play gets the log, the keys and the clicks, and what it
//! wants done is done here.
use crate::book::{Offer, Reply};
use crate::desk::{Desk, DockLine, Hands, Rows, Set};
use crate::history::{Save, What};
use crate::sales::{self, Sale, Totals};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use woke_core::Game;
use woke_feature::{Cx, Feature, Lane, Line, Log, Played, Sound, Unsent};
use woke_net::prices::book::PriceBook;
use woke_net::prices::units::{PriceUnit, Rates};

pub const KIND: &str = "woke-trade";
/// Where today's page keeps whether History is open, in what was brought over from it: "1" or "0".
pub const FOLD: &str = "woke.fold.trade.history";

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
fn worth(book: &PriceBook, name: &str) -> Option<f64> {
    book.worth(name).or_else(|| ["DIVINATION_CARD", "GEM", "UNIQUE", "CAPTURED_BEAST"].iter().find_map(|ns| book.by_name(ns, name)).map(|r| r.chaos))
}

/// An offer with what is said next to it.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub offer: Offer,
    /// What the price is worth, when that says more than the price.
    pub value: Option<String>,
    /// Against poe.ninja's price for the same items: -0.09 is 9% under.
    pub delta: Option<f64>,
    /// Why your last line to them isn't there.
    pub unsent: Option<String>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Note { pub n: u32, pub text: String, pub undo: bool }

#[derive(Clone, Debug)]
pub struct Shown {
    pub game: Game,
    /// The open ones as the key takes them, then those that just closed.
    pub offers: Vec<Row>,
    pub older: Vec<Offer>,
    /// The one the key acts on.
    pub front: Option<String>,
    /// The one that shows all of itself.
    pub expanded: Option<String>,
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
    pub rows: Rows,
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
    /// Opens or closes its row.
    Expand(String),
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
struct Table { desk: Desk, ready: bool, tries: u8, held: Vec<Held>, /** The log was read back meanwhile. */ back: bool, league: Arc<Vec<Sale>>, totals: Totals, /** What both were made of. */ made_of: (Arc<Vec<Sale>>, String) }

pub struct Trades { around: Arc<Around>, now: Game, tables: [Option<Table>; 2], prices: Arc<PriceBook>, unit: PriceUnit, look: Look, /** The wait before a file held by another program is tried again. */ pub again: Duration }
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
    fn price(&self, name: &str) -> Option<f64> { worth(self.cx.prices(), name) }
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
    pub fn new(around: Arc<Around>) -> Trades { Trades { around, now: Game::Poe1, tables: [None, None], prices: Arc::default(), unit: PriceUnit::default(), look: Look::default(), again: AGAIN } }
    fn table(&self) -> Option<&Table> { self.tables[self.now as usize].as_ref() }
    /// Something the desk of the game you play does.
    fn at_desk(&mut self, cx: &mut Cx<Self>, f: impl FnOnce(&mut Desk, &mut Here)) {
        let game = self.now;
        if let Some(t) = &mut self.tables[game as usize] { f(&mut t.desk, &mut Here { cx, around: &self.around, game }) }
        self.done(cx);
    }
    /// What is drawn, and when to look again.
    fn done(&mut self, cx: &mut Cx<Self>) {
        self.prices = cx.prices().clone();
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
    /// The files of the game you play. The offers closed before come first: a line read
    /// back is measured against them. `again`: the wait after a failed try is over.
    fn read(&mut self, again: bool, cx: &mut Cx<Self>) {
        let game = self.now;
        let set = self.around.set(&cx.tool(KIND));
        let t = self.tables[game as usize].get_or_insert_with(|| Table { desk: Desk::new(game, set.clone()), ready: false, tries: 0, held: vec![], back: false, league: Arc::default(), totals: Totals::default(), made_of: (Arc::default(), String::new()) });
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
        let price = |n: &str| worth(&self.prices, n);
        let rates = self.prices.rates(self.unit);
        let Some(t) = self.table() else { return Shown { game: self.now, offers: vec![], older: vec![], front: None, expanded: None, afk: false, in_dock: false, count: 0, unseen: false, here: false, lines: vec![], anew: 0, told: 0, note: None, window: false, sales: Arc::default(), totals: Totals::default(), sales_read: false, sales_error: None, rates, rows: Rows::default(), step_key: None, on_log: false, history_open: false, prices_at: None } };
        let d = &t.desk;
        let row = |o: &Offer| Row {
            value: sales::chaos(o.price.as_ref(), &price).map(|c| rates.price(c)).filter(|v| *v != crate::read::price_label(o.price.as_ref(), d.game)),
            delta: sales::delta(o, &price),
            unsent: d.unsent(&o.id).map(Into::into),
            offer: o.clone(),
        };
        Shown {
            game: d.game,
            offers: d.shown().into_iter().map(row).collect(),
            older: d.older().into_iter().cloned().collect(),
            front: d.front().map(|o| o.id.clone()),
            expanded: d.expanded().map(Into::into),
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
            rows: d.set.rows,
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
        match what {
            Do::Ping(on) => return cx.change_tool(KIND, |w| w["ping"] = on.into()),
            Do::OnLog(on) => return cx.change_tool(KIND, |w| w["tab"] = if on { "log" } else { "offers" }.into()),
            Do::HistoryOpen(on) => return cx.change_tool(KIND, |w| w["historyOpen"] = on.into()),
            Do::Settings => return cx.open("settings", json!({ "page": "Trades" })),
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
            Do::Expand(id) => d.expand(&id),
            Do::RemoveSale(id) => d.remove_sale(&id, h),
            Do::Undo(n) => d.undo(n, h),
            Do::NoteOver(n) => d.note_over(n),
            Do::LineClosed(key, text) => d.line_closed(&key, &text, h),
            Do::Card(_) | Do::Window { .. } => look.tell(d),
            Do::ReadSales | Do::Ping(_) | Do::OnLog(_) | Do::HistoryOpen(_) | Do::Settings => {}
        })
    }
}
