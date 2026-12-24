//! Trades as a part of the app that works with no window open (SHARED.md): the
//! desk of the game you play gets the log, the keys and the clicks, and what it
//! wants done is done here.
use crate::book::{Offer, Reply};
use crate::desk::{Desk, DockLine, Hands, Set};
use crate::history::{Save, What};
use crate::sales::{self, Sale};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use woke_core::Game;
use woke_feature::{Cx, Feature, Lane, Log, Played, Sound, Unsent};

pub const KIND: &str = "woke-trade";

/// What the app has that `Cx` doesn't, for as long as it runs: a fault that makes the feature anew keeps it.
pub struct Around {
    pub prices: Box<dyn Prices>,
    /// The time written on a line, in milliseconds.
    pub written: fn(&str) -> Option<i64>,
    /// When the app started; the log has whole seconds.
    pub since: i64,
    announced: Mutex<HashMap<String, i64>>,
}
/// poe.ninja's, for what is played now.
pub trait Prices: Send + Sync {
    fn chaos(&self, played: &Played, name: &str) -> Option<f64>;
    fn divine(&self, played: &Played) -> Option<f64>;
    /// "120 div", in the unit the player picked.
    fn text(&self, played: &Played, chaos: f64) -> String;
    /// When they were read.
    fn at(&self, played: &Played) -> Option<i64>;
}
impl Around {
    pub fn new(prices: Box<dyn Prices>, written: fn(&str) -> Option<i64>, now: i64) -> Arc<Around> { Arc::new(Around { prices, written, since: now.div_euclid(1000) * 1000, announced: Mutex::default() }) }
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
    pub note: Option<Note>,
    /// The followed league's, newest first.
    pub sales: Arc<Vec<Sale>>,
    pub sales_read: bool,
    pub sales_error: Option<String>,
    pub divine: Option<f64>,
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
    /// A line in the dock was closed, or its time was over.
    LineClosed(String),
    /// Its card in the dock opened or closed.
    Card(bool),
    Window { shown: bool, on_offers: bool },
    /// The sales log once more, after it couldn't be read.
    ReadSales,
    /// "Sound on new offers".
    Ping(bool),
}

/// A line that waits for the files it's measured against.
struct Held { text: Arc<str>, at: i64, live: bool }
/// The desk of a game, and how far its files were read.
struct Table { desk: Desk, ready: bool, tries: u8, held: Vec<Held>, /** The log was read back meanwhile. */ back: bool, league: Arc<Vec<Sale>>, /** What `league` was made of. */ made_of: (Arc<Vec<Sale>>, String) }

pub struct Trades { around: Arc<Around>, now: Game, tables: [Option<Table>; 2], played: Played }

const TRIES: u8 = 3;
const AGAIN: Duration = Duration::from_secs(2);

struct Here<'a, 'b> { cx: &'a mut Cx<Trades>, around: &'b Around, game: Game }
fn game_of(p: &Played) -> Game { if p.poe2() { Game::Poe2 } else { Game::Poe1 } }
fn name(g: Game) -> &'static str { if g == Game::Poe2 { "poe2" } else { "poe1" } }
/// A file of this game's, whatever is played by the time it's written.
fn save(cx: &mut Cx<Trades>, game: Game, op: &'static str, mut args: Value, failed: impl FnOnce(String, &mut Desk) + Send + 'static) {
    args["game"] = name(game).into();
    cx.ask_later(Lane::Files, op, args, move |said, f, cx| if let (Err(e), Some(t)) = (said, &mut f.tables[game as usize]) { failed(e, &mut t.desk); cx.changed() });
}
impl Hands for Here<'_, '_> {
    fn now(&self) -> i64 { self.cx.now() }
    fn league(&self) -> String { self.cx.played().league.to_string() }
    fn chat(&mut self, text: &str) -> u32 { self.cx.chat(text) }
    fn keep(&mut self, s: Save) {
        let (op, args, why) = match &s.what {
            What::Keep(o) => ("offer-history-add", json!({ "offer": o }), "save the offer history"),
            What::Delete(id) => ("offer-history-delete", json!({ "id": id }), "remove the offer"),
        };
        save(self.cx, self.game, op, args, move |e, d| { d.history.failed(s); d.trouble(format!("Couldn't {why}: {e}")) })
    }
    fn log_sale(&mut self, s: &Sale) { save(self.cx, self.game, "trades-add", json!({ "trade": s }), |e, d| d.trouble(format!("Couldn't save the trade: {e}"))) }
    fn unlog_sale(&mut self, s: &Sale) { save(self.cx, self.game, "trades-delete", json!({ "id": s.id, "league": s.league }), |e, d| d.trouble(format!("Couldn't remove the trade: {e}"))) }
    fn ping(&mut self) { self.cx.sound(Sound::Whisper { volume: 1. }) }
    fn price(&self, name: &str) -> Option<f64> { self.around.prices.chaos(self.cx.played(), name) }
    fn divine(&self) -> Option<f64> { self.around.prices.divine(self.cx.played()) }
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
    pub fn new(around: Arc<Around>, played: Played) -> Trades { Trades { around, now: game_of(&played), tables: [None, None], played } }
    fn table(&self) -> Option<&Table> { self.tables[self.now as usize].as_ref() }
    /// Something the desk of the game you play does.
    fn at_desk(&mut self, cx: &mut Cx<Self>, f: impl FnOnce(&mut Desk, &mut Here)) {
        let game = self.now;
        if let Some(t) = &mut self.tables[game as usize] { f(&mut t.desk, &mut Here { cx, around: &self.around, game }) }
        self.done(cx);
    }
    /// What is drawn, and when to look again.
    fn done(&mut self, cx: &mut Cx<Self>) {
        self.played = cx.played().clone();
        let league = self.played.league.to_string();
        let now = cx.now();
        for t in self.tables.iter_mut().flatten().filter(|t| t.desk.game == self.now) {
            if !Arc::ptr_eq(&t.made_of.0, &t.desk.sales) || t.made_of.1 != league {
                t.league = Arc::new(t.desk.league_sales(&league).into_iter().cloned().collect());
                t.made_of = (t.desk.sales.clone(), league.clone());
            }
        }
        // The other game's desk waits until it's played again.
        match self.table() {
            Some(t) if !t.ready => cx.tick_in(AGAIN),
            Some(t) => match t.desk.due() { Some(at) => cx.tick_in(Duration::from_millis((at - now).max(1) as u64)), None => cx.no_tick() },
            None => cx.no_tick(),
        }
        cx.changed();
    }
    /// The files of the game you play. The offers closed before come first: a line read
    /// back is measured against them.
    fn read(&mut self, cx: &mut Cx<Self>) {
        let game = self.now;
        let set = Set::of(&cx.tool(KIND));
        let t = self.tables[game as usize].get_or_insert_with(|| Table { desk: Desk::new(game, set.clone()), ready: false, tries: 0, held: vec![], back: false, league: Arc::default(), made_of: (Arc::default(), String::new()) });
        t.desk.set = set;
        if t.ready { return }
        let args = json!({ "game": name(game) });
        if !t.desk.sales_read { Self::read_sales(&mut t.desk, cx) }
        let said = cx.ask("offer-history-list", &args).and_then(|s| records::<Offer>(&s));
        let mut here = Here { cx, around: &self.around, game };
        t.tries += 1;
        match said {
            Ok(list) => t.desk.loaded(list, &mut here),
            // Held by another program for a moment: once more.
            Err(_) if t.tries < TRIES => return,
            Err(e) => t.desk.trouble(format!("Couldn't read the offer history: {e}")),
        }
        t.ready = true;
        let held = std::mem::take(&mut t.held);
        let written = self.around.written;
        if std::mem::take(&mut t.back) { t.desk.read_back(held.iter().filter(|l| !l.live).map(|l| (&*l.text, l.at)), &mut here) }
        for l in held.iter().filter(|l| l.live) { t.desk.live(&l.text, l.at, written(&l.text).unwrap_or(l.at), &mut here) }
    }
    fn read_sales(desk: &mut Desk, cx: &mut Cx<Self>) {
        match cx.ask("trades-list", &json!({ "game": name(desk.game) })).and_then(|s| records::<Sale>(&s)) { Ok(list) => desk.sales_loaded(list), Err(e) => desk.sales_error = Some(e) }
    }
}

impl Feature for Trades {
    const KINDS: &'static [&'static str] = &[KIND];
    type State = Shown;
    type Do = Do;

    fn state(&self) -> Shown {
        let p = &self.around.prices;
        let price = |n: &str| p.chaos(&self.played, n);
        let Some(t) = self.table() else { return Shown { game: self.now, offers: vec![], older: vec![], front: None, expanded: None, afk: false, in_dock: false, count: 0, unseen: false, here: false, lines: vec![], note: None, sales: Arc::default(), sales_read: false, sales_error: None, divine: None, prices_at: None } };
        let d = &t.desk;
        let row = |o: &Offer| Row {
            value: sales::chaos(o.price.as_ref(), &price).map(|c| p.text(&self.played, c)).filter(|v| *v != crate::read::price_label(o.price.as_ref(), d.game)),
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
            note: d.note().map(|n| Note { n: n.n, text: n.text.clone(), undo: n.has_undo() }),
            sales: t.league.clone(),
            sales_read: d.sales_read,
            sales_error: d.sales_error.clone(),
            divine: p.divine(&self.played),
            prices_at: p.at(&self.played),
        }
    }
    fn start(&mut self, cx: &mut Cx<Self>) { self.now = game_of(cx.played()); self.read(cx); self.done(cx) }
    fn back_to(&self, cx: &Cx<Self>) -> Option<i64> { Some(cx.now() - crate::book::REPLAY) }
    fn log(&mut self, log: Log<'_>, cx: &mut Cx<Self>) {
        let written = self.around.written;
        if let Some(t) = &mut self.tables[self.now as usize] && !t.ready { t.back |= !log.live(); t.held.extend(log.lines().iter().map(|l| Held { text: l.text.clone(), at: l.at, live: log.live() })); return }
        // Nearly every line is about nothing here: nothing is drawn anew for those.
        if log.live() && !log.lines().iter().any(|l| crate::read::line(&l.text, self.now).is_some()) { return }
        self.at_desk(cx, |d, h| match log {
            Log::Back { lines, .. } => d.read_back(lines.iter().map(|l| (&*l.text, l.at)), h),
            Log::Live(lines) => for l in lines { d.live(&l.text, l.at, written(&l.text).unwrap_or(l.at), h) },
        });
    }
    fn played(&mut self, _was: &Played, cx: &mut Cx<Self>) {
        // The other game's desk stays as it is: back there, the log says what it missed.
        self.now = game_of(cx.played());
        self.read(cx);
        self.done(cx);
    }
    fn settings(&mut self, cx: &mut Cx<Self>) {
        let set = Set::of(&cx.tool(KIND));
        self.at_desk(cx, |d, _| d.set = set);
    }
    fn key(&mut self, _: &str, _: i64, what: &str, cx: &mut Cx<Self>) { self.at_desk(cx, |d, h| d.key(what, h)) }
    fn sent(&mut self, id: u32, how: Result<(), Unsent>, cx: &mut Cx<Self>) {
        if let Err(why) = how { self.at_desk(cx, |d, h| d.dropped(id, why == Unsent::Busy, h)) }
    }
    fn told(&mut self, topic: &str, _: &Value, cx: &mut Cx<Self>) { if topic == "prices" { self.done(cx) } }
    fn tick(&mut self, cx: &mut Cx<Self>) {
        if self.table().is_some_and(|t| !t.ready) { self.read(cx) }
        self.at_desk(cx, |d, h| d.tick(h));
    }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        if let Do::Ping(on) = what { return cx.change_tool(KIND, |w| w["ping"] = on.into()) }
        if what == Do::ReadSales && let Some(t) = &mut self.tables[self.now as usize] { Self::read_sales(&mut t.desk, cx) }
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
            Do::LineClosed(key) => d.line_closed(&key, h),
            Do::Card(open) => d.card(open),
            Do::Window { shown, on_offers } => d.window(shown, on_offers),
            Do::ReadSales | Do::Ping(_) => {}
        })
    }
}
