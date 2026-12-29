//! Everything Trades does by itself and when you ask: what WidgetTrade.vue did
//! next to drawing. One for each game. It has no clock, no files and no chat of its
//! own: `Hands` are what it does things with, so a test can be all of them.
//!
//! After whatever it heard, `settle` puts right what follows from it (saves offers
//! that closed, moves the bubble on, takes down notes that are no longer true).
use crate::book::*;
use crate::history::{History, Save};
use crate::read::{self, label, price_label};
use crate::replies;
use crate::sales::{self, Sale};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use woke_core::Game;

pub trait Hands {
    fn now(&self) -> i64;
    /// The league that's followed; empty until it's known.
    fn league(&self) -> String;
    /// Types it into the game; the number comes back when it was dropped.
    fn chat(&mut self, text: &str) -> u32;
    fn keep(&mut self, save: Save);
    fn log_sale(&mut self, sale: &Sale);
    fn unlog_sale(&mut self, sale: &Sale);
    fn ping(&mut self);
    /// Chaos for one of a name.
    fn price(&self, name: &str) -> Option<f64>;
    fn divine(&self) -> Option<f64>;
    /// Whether this line was announced before, by one that ended since. From now on it was.
    fn announced(&mut self, line: &str) -> bool;
    /// When the app started: what was written before that is no news.
    fn since(&self) -> i64;
}

/// Its settings, as in the tool's entry.
#[derive(Clone, Debug, PartialEq)]
pub struct Set {
    pub replies: Value,
    pub ping: bool,
    /// Offers you make too, not only those you get.
    pub buying: bool,
    /// How long the lines in the dock stay after the last thing that happened, in ms. 0: until no offer is open.
    pub stay: i64,
    /// The key that sends the front offer's next line.
    pub step_key: Option<String>,
    /// Its window is on the sales log, not on the offers.
    pub on_log: bool,
    pub history_open: bool,
}
impl Set {
    pub fn of(tool: &Value) -> Set {
        let on = |k: &str| tool[k] != false;
        Set { replies: tool["replies"].clone(), ping: on("ping"), buying: on("trackBuying"), stay: (tool["bubbleSeconds"].as_f64().unwrap_or(30.) * 1000.).ceil().clamp(0., 7. * 86_400_000.) as i64,
            step_key: tool["stepHotkey"].as_str().filter(|k| !k.is_empty()).map(Into::into), on_log: tool["tab"] == "log", history_open: tool["historyOpen"] == true }
    }
}

/// A press closer than this to the last is a double one: it would send the next
/// step, or write to the next buyer as the rows move up.
const GAP: i64 = 500;
/// A dropped line comes back within a second or so: it waits for the game to come to the front.
const DROP_WAIT: i64 = 5000;
/// Older than this is no news any more.
const NEWS: i64 = 60_000;
/// Who asks for a sold item this long after still asks for that one.
const SOLD_FOR: i64 = 120_000;
/// Removed within this long after another, one Undo brings all of them back.
const TOGETHER: i64 = 5000;

/// A line the icon has in the dock. The dock shows those listed, the last on top.
#[derive(Clone, Debug, PartialEq)]
pub struct DockLine { pub key: String, pub text: String, pub stays: Stays }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stays { /** Counting down to then. */ Until(i64), /** As long as it's listed. */ Listed, /** As long as any other of the dock's messages. */ Usual }

#[derive(Clone, Debug, PartialEq)]
enum Undo { Reopen(Vec<String>), Restore(Vec<Offer>), Sale(Box<Sale>) }
/// Something to say once, with Undo or without.
#[derive(Clone, Debug, PartialEq)]
pub struct Note { pub n: u32, pub text: String, undo: Option<Undo> }
impl Note { pub fn has_undo(&self) -> bool { self.undo.is_some() } }

/// A line that may still turn out never to have reached the game.
struct Waiting { chat: u32, sent: Sent, /** Its offer was one you had opened again, then. */ reopened: Option<i64>, open: Open }
#[derive(Clone, Debug, PartialEq)]
enum Open { /** The first in the queue. */ Front, /** The one you picked. */ One(String) }
#[derive(PartialEq)]
struct Unsent { state: (usize, bool, bool, Option<Closed>, Option<i64>), key: String, text: String }

pub struct Desk {
    pub game: Game,
    pub set: Set,
    pub book: Book,
    pub history: History,
    /// Newest first. Every league's.
    pub sales: Arc<Vec<Sale>>,
    /// The sales log couldn't be read.
    pub sales_error: Option<String>,
    pub sales_read: bool,
    open: Open,
    /// Came in while you play and not looked at.
    unseen: Vec<String>,
    /// The buyer whose line is on top in the dock. None: no buyer's line is up.
    bubble: Option<String>,
    /// When each buyer's own line is over: another's whisper doesn't bring it back. Unused with a stay of 0, where every open buyer has one.
    ends: HashMap<String, i64>,
    /// Until then the icon stays.
    lingers: Option<i64>,
    /// Lines you closed with their x, by offer and as they were: with another price it's another line. Kept until the offer is closed or asks for something else.
    put_away: HashSet<(String, String)>,
    /// Counts the times all lines have to go up again, as one read back belongs under those that are up.
    anew: u32,
    /// How many times a buyer was announced, or another price came for a line that is up.
    told: u32,
    said: Vec<DockLine>,
    unsent: HashMap<String, Unsent>,
    waiting: Vec<Waiting>,
    last_sent: i64,
    note: Option<Note>,
    notes: u32,
    removed_until: i64,
    /// The closed offers `settle` has seen to.
    kept: Vec<String>,
    /// Items that were sold, by `Offer::card`, and when: their other buyers wait for an answer.
    sold: HashMap<String, i64>,
    /// The log was read back before.
    replayed: bool,
    /// Its card in the dock is open.
    card: bool,
    /// Put in front by the open card, not by you: over with it.
    kept_front: Option<String>,
    /// Its window is on screen, and on its offers.
    window: bool,
    on_offers: bool,
}

/// An offer a line of the log brought, or whose price it changed; its line was up then.
struct Came { id: String, new: bool, up: bool }

fn state(o: &Offer) -> (usize, bool, bool, Option<Closed>, Option<i64>) { (o.step, o.traded, o.in_area, o.closed, o.skipped_at) }

/// The icon's one line of its own (`shelf::MAIN`): closed with its x, it comes back the next time.
const MAIN: &str = woke_dock::play::shelf::MAIN;

/// Whose line is on top when none is asked for: the last to come, as in today's app. Lines put up together have no other order.
fn newest(of: &[&Offer]) -> Option<String> { of.iter().max_by_key(|o| o.at).map(|o| o.id.clone()) }

impl Desk {
    pub fn new(game: Game, set: Set) -> Desk {
        Desk {
            game, set, book: Book::default(), history: History::default(), sales: Arc::default(), sales_error: None, sales_read: false, open: Open::Front, unseen: vec![], bubble: None, ends: HashMap::new(), lingers: None, put_away: HashSet::new(), anew: 0, told: 0,
            said: vec![], unsent: HashMap::new(), waiting: vec![], last_sent: 0, note: None, notes: game as u32, removed_until: 0, kept: vec![], sold: HashMap::new(), replayed: false, card: false, kept_front: None, window: false, on_offers: false,
        }
    }

    // ---- what is shown ----

    fn follows(&self, o: &Offer) -> bool { self.set.buying || o.dir == Dir::Sell }
    /// The open ones as they are shown and as the key takes them: selling before buying, skipped ones behind the
    /// rest, who is in your area first, then the newest whisper.
    fn queue(&self) -> Vec<&Offer> {
        let mut q: Vec<&Offer> = self.book.offers.iter().filter(|o| o.is_open()).collect();
        q.sort_by_key(|o| (o.dir == Dir::Buy, o.skipped_at.unwrap_or(0), !o.in_area, std::cmp::Reverse(o.last_at)));
        q
    }
    /// Open ones in that order, then those that just closed.
    pub fn shown(&self) -> Vec<&Offer> {
        let mut closed: Vec<&Offer> = self.book.offers.iter().filter(|o| !o.is_open() && o.closed != Some(Closed::Expired)).collect();
        closed.sort_by_key(|o| std::cmp::Reverse(o.closed_at));
        self.queue().into_iter().filter(|o| self.follows(o)).chain(closed).collect()
    }
    /// The one that shows all of itself, and that the key acts on: what is lit is what it sends.
    pub fn front(&self) -> Option<&Offer> {
        let open: Vec<&Offer> = self.shown().into_iter().filter(|o| o.is_open()).collect();
        let picked = match &self.open { Open::One(id) => open.iter().find(|o| o.id == *id), Open::Front => None };
        picked.or(open.first()).copied()
    }
    /// What the key and the lit button send to them.
    pub fn answer(&self, o: &Offer) -> Option<Reply> { if self.is_sold(o) { Some(Reply::Sold) } else { o.turn().map(Reply::Step) } }
    /// Its item went to someone else.
    pub fn is_sold(&self, o: &Offer) -> bool { !o.traded && self.sold.get(&o.card()).is_some_and(|at| o.at <= at + SOLD_FOR) }
    /// The history, without what's still shown above it.
    pub fn older(&self) -> Vec<&Offer> {
        let shown: HashSet<&str> = self.shown().iter().map(|o| o.id.as_str()).collect();
        self.history.all().filter(|o| o.for_history() && o.removed_at.is_none() && !shown.contains(o.id.as_str()) && self.follows(o)).collect()
    }
    fn buyers(&self) -> Vec<&Offer> { self.shown().into_iter().filter(|o| o.is_open() && o.dir == Dir::Sell).collect() }
    /// How many want something of yours.
    pub fn count(&self) -> usize { self.buyers().len() }
    pub fn someone_here(&self) -> bool { self.shown().iter().any(|o| o.is_open() && o.in_area) }
    /// The icon is in the dock.
    pub fn in_dock(&self) -> bool { self.lingers.is_some() || !self.shown().is_empty() }
    /// "!" on the icon: one came in, its line is gone, and you haven't looked.
    pub fn unseen(&self) -> bool { self.bubble.is_none() && self.buyers().iter().any(|o| self.unseen.contains(&o.id)) }
    pub fn unsent(&self, id: &str) -> Option<&str> { self.unsent.get(id).map(|u| u.text.as_str()) }
    pub fn note(&self) -> Option<&Note> { self.note.as_ref() }
    pub fn lines(&self) -> Vec<DockLine> {
        let stays = |o: &Offer| self.ends.get(&o.id).filter(|_| self.set.stay > 0).map_or(Stays::Listed, |t| Stays::Until(*t));
        let mut buyers = if self.bubble.is_some() { self.lined() } else { vec![] };
        buyers.sort_by_key(|o| o.at);
        // Yours that you skipped to, or that just came: on top.
        buyers.sort_by_key(|o| self.bubble.as_deref() == Some(&o.id));
        let offers = buyers.into_iter().map(|o| DockLine { key: o.id.clone(), text: self.line_of(o), stays: stays(o) });
        offers.chain(self.said.iter().cloned()).collect()
    }
    /// Another number than before: the lines go up again in their order, those that are up too.
    pub fn anew(&self) -> u32 { self.anew }
    /// More than before: the icon comes back if you put it away, for a new price too.
    pub fn told(&self) -> u32 { self.told }
    fn line_of(&self, o: &Offer) -> String { format!("{}: {} · {}", o.who, label(&o.item, o.qty, o.bulk), price_label(o.price.as_ref(), self.game)) }
    /// The buyers whose line you didn't close.
    fn unclosed(&self) -> Vec<&Offer> { self.buyers().into_iter().filter(|o| !self.put_away.contains(&(o.id.clone(), self.line_of(o)))).collect() }
    /// Those of them whose line isn't over.
    fn lined(&self) -> Vec<&Offer> { self.unclosed().into_iter().filter(|o| self.set.stay == 0 || self.ends.contains_key(&o.id)).collect() }
    /// The league's, newest first.
    pub fn league_sales(&self, league: &str) -> Vec<&Sale> { self.sales.iter().filter(|s| league.is_empty() || s.league == league).collect() }

    // ---- the game's log ----

    /// After a start, before any line: what is in the files.
    pub fn loaded(&mut self, offers: Vec<Offer>, h: &mut impl Hands) {
        let now = h.now();
        for s in self.history.loaded(offers, now) { h.keep(s) }
        // Those you opened again and hadn't closed come back.
        let again: Vec<Offer> = self.history.all().filter(|o| o.reopened_at.is_some()).cloned().collect();
        for o in again {
            let at = o.reopened_at.unwrap_or(0);
            if now - at < OPEN_FOR { self.book.reopen(&o, at); } else { self.history.forget_reopened(&o.id) }
        }
        self.settle(h);
    }
    pub fn sales_loaded(&mut self, mut sales: Vec<Sale>) {
        sales.retain(|s| !self.sales.iter().any(|m| m.id == s.id));
        sales.extend(self.sales.iter().cloned());
        sales.sort_by_key(|s| std::cmp::Reverse(s.at));
        (self.sales, self.sales_read, self.sales_error) = (Arc::new(sales), true, None);
    }

    /// `written`: the time on the line; a sale is named by it, so that the same line
    /// read again after a restart is the same sale. The new offer, or the one with a new price, if there is one.
    fn line(&mut self, text: &str, at: i64, written: i64, live: bool, h: &mut impl Hands) -> Option<Came> {
        let e = read::line(text, self.game)?;
        if matches!(&e, read::Event::Whisper { sent: true, asked: Some(_), .. }) && !self.set.buying { return None }
        let up: Vec<String> = if self.bubble.is_some() { self.lined().iter().map(|o| o.id.clone()).collect() } else { vec![] };
        let did = self.book.hear(&e, at);
        if let Some(id) = did.finished {
            // Opened again out of the history and traded after all: it would come back there as not traded.
            if self.history.get(&id).is_some_and(|k| k.reopened_at.is_some()) { h.keep(self.history.remove(&id)) }
            let sale = self.book.get(&id).map(|o| sales::id(o, written));
            if !live && self.sales.iter().any(|s| Some(&s.id) == sale.as_ref()) { self.book.take(&id); } else { self.log_sale(&id, written, false, h) }
        }
        if let Some(id) = did.changed { return Some(Came { up: up.contains(&id), new: false, id }) }
        let id = did.added?;
        if !live && self.book.get(&id).is_some_and(|o| self.history.closed_before(o)) { self.book.take(&id); return None }
        Some(Came { id, new: true, up: false })
    }
    /// A line just written.
    pub fn live(&mut self, text: &str, at: i64, written: i64, h: &mut impl Hands) {
        if let Some(c) = self.line(text, at, written, true, h) {
            // Whatever it said when you closed it: that's over, should it say it again.
            self.put_away.retain(|(id, _)| *id != c.id);
            // Another price counts as a new offer. In a line that is up you see it change: no sound, but the icon is there for it.
            if !h.announced(text) { if c.up { self.told += 1 } else { self.announce(&c.id, h) } }
        }
        self.settle(h);
    }
    /// Lines from before, with the time on each.
    pub fn read_back<'a>(&mut self, lines: impl IntoIterator<Item = (&'a str, i64)>, h: &mut impl Hands) {
        let now = h.now();
        let (mut news, up, mut more) = (vec![], self.bubble.is_some(), vec![]);
        for (text, at) in lines {
            if at < now - REPLAY || at > now + 60_000 { continue }
            // Written while the app ran and nobody listened: news to you, as a live one.
            let Some(Came { id, new, up }) = self.line(text, at, at, false, h) else { continue };
            if new && self.book.get(&id).is_some_and(|o| o.dir == Dir::Sell) { more.push(id.clone()) }
            if at >= h.since() && now - at < NEWS && !h.announced(text) { if up { self.told += 1 } else if !news.contains(&id) { news.push(id) } }
        }
        self.book.prune(now);
        for id in news { if self.shown().iter().any(|o| o.id == id && o.is_open()) { self.announce(&id, h) } }
        // Open since before the restart: no sound, but their lines, for as long as after a new one.
        // A later read doesn't bring back lines whose time was over.
        if self.bubble.is_none() && (!self.replayed || self.set.stay == 0) && let Some(id) = newest(&self.unclosed()) {
            let all: Vec<String> = self.unclosed().iter().map(|o| o.id.clone()).collect();
            for id in &all { self.raise(id, now) }
            self.bubble = Some(id);
            if self.set.stay > 0 { self.touched(now) }
        }
        // Out of a second log while there are lines up: with theirs, and all of them again, so that the newest is on top.
        if up && !more.is_empty() {
            for id in &more { self.raise(id, now) }
            if let Some(id) = newest(&self.lined()) { (self.bubble, self.anew) = (Some(id), self.anew + 1) }
        }
        self.replayed = true;
        self.settle(h);
    }
    fn announce(&mut self, id: &str, h: &mut impl Hands) {
        if self.book.get(id).is_none_or(|o| o.dir != Dir::Sell) { return }
        self.told += 1;
        // The newest is in front, unless you are looking at another.
        if !self.card && !(self.window && self.on_offers) { self.open = Open::Front }
        self.put_away.retain(|(i, _)| i != id);
        // In the open card or window you see it come in.
        if !self.card && !(self.window && self.on_offers) && !self.unseen.iter().any(|u| u == id) { self.unseen.push(id.into()) }
        if self.set.ping { h.ping() }
        self.touched(h.now());
        self.raise(id, h.now());
        self.bubble = Some(id.into());
    }

    // ---- the lines in the dock ----

    fn touched(&mut self, now: i64) { self.lingers = (self.set.stay > 0).then(|| now + self.set.stay) }
    /// This buyer's line is up, for its whole time from now.
    fn raise(&mut self, id: &str, now: i64) { if self.set.stay > 0 { self.ends.insert(id.into(), now + self.set.stay); } }
    fn say(&mut self, key: String, text: String, stays: Stays) {
        self.said.retain(|l| l.key != key);
        // Nobody closes them when the dock is off.
        if self.said.len() > 4 { self.said.remove(0); }
        self.said.push(DockLine { key, text, stays });
    }
    /// Closed with its x, or a line with no end the desk knows is over. `text`: what it said, which the offer may no longer.
    pub fn line_closed(&mut self, key: &str, text: &str, h: &mut impl Hands) {
        let had = self.said.len();
        self.said.retain(|l| l.key != key);
        if had == self.said.len() { self.put_away.insert((key.into(), text.into())); }
        self.settle(h);
    }

    /// What follows from anything that happened.
    fn settle(&mut self, h: &mut impl Hands) {
        // Closed ones are dealt with: opened again they bring no "!" back.
        let open: HashSet<&str> = self.book.offers.iter().filter(|o| o.is_open()).map(|o| o.id.as_str()).collect();
        self.unseen.retain(|id| open.contains(id.as_str()));
        self.put_away.retain(|(id, _)| open.contains(id.as_str()));
        self.ends.retain(|id, _| open.contains(id.as_str()));
        let cards: HashSet<String> = self.book.offers.iter().map(Offer::card).collect();
        self.sold.retain(|c, _| cards.contains(c));
        // The next one opens by itself after there was none.
        if self.front().is_none() { self.open = Open::Front }
        self.keep_front();
        // The last one's line is over: the next takes its place. None left, or you closed
        // the line of each: an offer you didn't look at gets its "!" now.
        if let Some(id) = &self.bubble {
            let lines = self.lined();
            if !lines.iter().any(|o| o.id == *id) { match newest(&lines) { Some(id) => self.bubble = Some(id), None => self.bubble = None } }
        }
        let over: Vec<String> = self.unsent.iter().filter(|(id, u)| self.book.get(id).is_none_or(|o| state(o) != u.state)).map(|(id, _)| id.clone()).collect();
        for id in over { self.clear_unsent(&id) }
        // As they close, so that a restart can't lose them. One that couldn't be saved is tried with the next that closes.
        let closed: Vec<String> = self.book.offers.iter().filter(|o| o.for_history()).map(|o| o.id.clone()).collect();
        if closed != self.kept {
            for o in self.book.offers.iter().filter(|o| o.for_history()) {
                if self.history.get(&o.id).is_none_or(|k| k.reopened_at.is_some()) { h.keep(self.history.add(o)) }
            }
            self.kept = closed;
        }
    }
    fn clear_unsent(&mut self, id: &str) { if let Some(u) = self.unsent.remove(id) { self.said.retain(|l| l.key != u.key) } }

    // ---- time ----

    /// When `tick` has something to do.
    pub fn due(&self) -> Option<i64> {
        let offers = self.book.offers.iter().map(|o| o.closed_at.map_or(o.touched() + OPEN_FOR + 1, |t| t + CLOSED_FOR));
        let said = self.said.iter().filter_map(|l| if let Stays::Until(t) = l.stays { Some(t) } else { None });
        offers.chain(said).chain(self.ends.values().copied()).chain(self.lingers).min()
    }
    pub fn tick(&mut self, h: &mut impl Hands) {
        let now = h.now();
        self.book.prune(now);
        if self.lingers.is_some_and(|t| t <= now) { self.lingers = None }
        self.ends.retain(|_, t| *t > now);
        self.said.retain(|l| !matches!(l.stays, Stays::Until(t) if t <= now));
        self.settle(h);
    }

    // ---- what you do ----

    /// While it's open what is in front stays: another whisper doesn't take the button from under the mouse.
    pub fn card(&mut self, open: bool) {
        if !open && let Some(id) = self.kept_front.take() && self.open == Open::One(id) { self.open = Open::Front }
        self.card = open;
        if open { self.unseen.clear(); self.keep_front() }
    }
    fn keep_front(&mut self) {
        let stands = matches!(&self.open, Open::One(id) if self.book.get(id).is_some_and(Offer::is_open));
        if self.card && !stands && let Some(id) = self.front().map(|o| o.id.clone()) { (self.open, self.kept_front) = (Open::One(id.clone()), Some(id)) }
    }
    pub fn window(&mut self, shown: bool, on_offers: bool) { (self.window, self.on_offers) = (shown, on_offers); if shown && on_offers { self.unseen.clear() } }
    /// Brings an offer to the front.
    pub fn pick(&mut self, id: &str) {
        if !self.book.get(id).is_some_and(Offer::is_open) { return }
        self.unseen.retain(|u| u != id);
        self.open = Open::One(id.into());
    }
    /// The next of its item's buyers stays in front once it is sold: they wait for an answer.
    fn closed_front(&mut self, card: &str) {
        let next = self.shown().into_iter().find(|o| o.is_open() && self.is_sold(o) && o.card() == card).map(|o| o.id.clone());
        self.open = next.map_or(Open::Front, Open::One);
    }
    pub fn reply(&mut self, id: &str, reply: Reply, h: &mut impl Hands) {
        let now = h.now();
        if now - self.last_sent < GAP { return }
        let Some(o) = self.book.get(id) else { return };
        let Some(text) = replies::text(&self.set.replies, o, reply, self.game) else { return self.tell("That reply has no text. Set it in Settings › Trades.", None) };
        self.last_sent = now;
        self.unseen.retain(|u| u != id);
        self.touched(now);
        if self.ends.contains_key(id) { self.raise(id, now) }
        self.clear_unsent(id);
        let chat = h.chat(&text);
        let (reopened, open) = (self.history.get(id).and_then(|o| o.reopened_at), self.open.clone());
        self.waiting.retain(|w| now - w.sent.at < DROP_WAIT);
        if let Some(sent) = self.book.sent(id, reply, now) { self.waiting.push(Waiting { chat, sent, reopened, open }) }
        if let Some(card) = self.book.get(id).filter(|o| !o.is_open()).map(Offer::card) && (self.open == Open::Front || self.open == Open::One(id.into())) { self.closed_front(&card) }
        self.settle(h);
    }
    /// A line never reached the game.
    pub fn dropped(&mut self, chat: u32, why: woke_feature::Unsent, h: &mut impl Hands) {
        let Some(at) = self.waiting.iter().position(|w| w.chat == chat) else { return };
        let id = self.waiting[at].sent.offer.clone();
        let since: Vec<usize> = (at..self.waiting.len()).filter(|i| self.waiting[*i].sent.offer == id).collect();
        let mut lines: Vec<Sent> = since.iter().map(|i| self.waiting[*i].sent.clone()).collect();
        let was_closed = self.book.get(&id).map(|o| !o.is_open());
        if was_closed.is_some() {
            self.book.take_back(&mut lines);
            for (i, l) in since.iter().zip(&lines) { self.waiting[*i].sent = l.clone() }
        }
        let line = self.waiting.remove(at);
        // It can be clicked again at once, unless a later line has just gone out.
        self.last_sent = self.waiting.last().map_or(0, |w| w.sent.at);
        let (Some(was_closed), Some(o)) = (was_closed, self.book.get(&id).cloned()) else { return };
        // A name of its own: one closed with its x doesn't silence the next.
        let key = format!("unsent:{chat}");
        use woke_feature::Unsent as Why;
        let why = match why { Why::Busy => "too many lines at once", Why::Held => "another program is using the clipboard", Why::Away => "the game wasn't in front" };
        let words = |what: &str| format!("{what} to {} wasn't sent: {why}", o.who);
        let missed = match line.sent.reply { Reply::Step(s) if o.state(s) == StepState::Missed => Some(s), _ => None };
        if !o.is_open() {
            // Closed by a later line that did go out. By hand, or by the buyer: no news.
            if lines.len() > 1 && lines.last().and_then(Sent::closed_at) == o.closed_at {
                self.say(key, words("A message"), Stays::Usual);
                // It was saved with the step as done.
                if missed.is_some() && o.for_history() { h.keep(self.history.add(&o)) }
            }
            return self.settle(h)
        }
        if was_closed {
            if self.open == Open::Front { self.open = line.open }
            self.touched(h.now());
            if o.dir == Dir::Sell { self.raise(&id, h.now()); self.bubble.get_or_insert(id.clone()); }
            // It went into the history as it closed.
            match line.reopened { Some(at) => if let Some(s) = self.history.reopened(&id, at) { h.keep(s) }, None => h.keep(self.history.remove(&id)) }
        }
        self.clear_unsent(&id);
        let text = missed.map_or(format!("Not sent: {why}. Try again"), |s| format!("{} wasn't sent: {why}", replies::name(s)));
        self.unsent.insert(id, Unsent { state: state(&o), key: key.clone(), text });
        self.say(key, words("Your message"), Stays::Usual);
        self.settle(h);
    }

    /// Done, by your word.
    pub fn traded(&mut self, id: &str, h: &mut impl Hands) {
        let now = h.now();
        let Some(o) = self.book.get_mut(id) else { return };
        let anew = o.mark_traded(now);
        let o = o.clone();
        self.touched(now);
        if anew {
            self.log_sale(id, now, true, h);
            // The log has no line to find, so this remembers it: or a restart would open
            // the whisper again, and it could be sold twice. The history doesn't show it.
            h.keep(self.history.add(&o));
        }
        self.settle(h);
    }
    pub fn dismiss(&mut self, id: &str, h: &mut impl Hands) {
        let now = h.now();
        let Some(o) = self.book.get_mut(id) else { return };
        o.dismiss(now);
        let text = format!("Removed {}'s offer", o.who);
        self.touched(now);
        // In the dock's card the row's own Reopen does this.
        if self.window { self.tell(text, Some(Undo::Reopen(vec![id.into()]))) }
        self.settle(h);
    }
    /// An item with all its buyers.
    pub fn dismiss_all(&mut self, ids: &[String], h: &mut impl Hands) {
        if let [one] = ids { return self.dismiss(one, h) }
        let now = h.now();
        for id in ids { if let Some(o) = self.book.get_mut(id) { o.dismiss(now) } }
        self.touched(now);
        self.tell(format!("Removed {} offers", ids.len()), Some(Undo::Reopen(ids.to_vec())));
        self.settle(h);
    }
    pub fn reopen(&mut self, id: &str, h: &mut impl Hands) {
        let now = h.now();
        let Some(o) = self.book.get(id).or_else(|| self.history.get(id)).cloned() else { return };
        self.touched(now);
        let open = self.book.reopen(&o, now);
        // They whispered again meanwhile, and that one stands for this.
        if open != id { h.keep(self.history.remove(id)) } else if let Some(s) = self.history.reopened(id, now) { h.keep(s) }
        if o.dir == Dir::Sell { self.raise(&open, now); self.bubble.get_or_insert(open.clone()); }
        self.open = Open::One(open);
        self.settle(h);
    }
    /// A closed offer, for good. It leaves the book too: one that ran out stays there a
    /// moment, and would be saved straight back.
    pub fn remove(&mut self, id: &str, h: &mut impl Hands) {
        let now = h.now();
        let Some(o) = self.history.get(id).or_else(|| self.book.get(id)).cloned() else { return };
        self.touched(now);
        self.book.take(id);
        h.keep(self.history.discard(&o, now));
        let mut all = match self.note.take() { Some(Note { undo: Some(Undo::Restore(all)), .. }) if now <= self.removed_until => all, _ => vec![] };
        let text = if all.is_empty() { format!("Removed {} from History", label(&o.item, o.qty, o.bulk)) } else { format!("Removed {} offers from History", all.len() + 1) };
        all.push(o);
        self.removed_until = now + TOGETHER;
        self.tell(text, Some(Undo::Restore(all)));
        self.settle(h);
    }
    pub fn clear_all(&mut self, h: &mut impl Hands) {
        let now = h.now();
        let open: Vec<String> = self.shown().iter().filter(|o| o.is_open()).map(|o| o.id.clone()).collect();
        if open.is_empty() { return }
        self.touched(now);
        for id in &open { if let Some(o) = self.book.get_mut(id) { o.dismiss(now) } }
        self.tell(if open.len() > 1 { format!("Cleared {} offers", open.len()) } else { "Cleared the offer".into() }, Some(Undo::Reopen(open)));
        self.settle(h);
    }
    /// One key walks the front offer through its steps.
    pub fn key(&mut self, what: &str, h: &mut impl Hands) {
        let Some(o) = self.front() else { return };
        let (id, dir, next) = (o.id.clone(), o.dir, self.answer(o));
        match what {
            "step" => if let Some(r) = next { self.reply(&id, r, h) },
            "busy" => if dir == Dir::Sell { self.reply(&id, Reply::Busy, h) },
            "skip" => {
                let now = h.now();
                if let Some(o) = self.book.get_mut(&id) { o.skip(now) }
                self.open = Open::Front;
                self.touched(now);
                if let Some(o) = self.front().filter(|o| o.id != id).cloned() {
                    if self.bubble.is_some() && o.dir == Dir::Sell { self.put_away.retain(|(id, _)| *id != o.id); self.raise(&o.id, now); self.bubble = Some(o.id) }
                    else { self.say(MAIN.into(), format!("Next: {}, {}", o.who, label(&o.item, o.qty, o.bulk)), Stays::Until(now + 2500)) }
                }
                self.settle(h);
            }
            _ => {}
        }
    }

    // ---- the sales log ----

    fn log_sale(&mut self, id: &str, at: i64, manual: bool, h: &mut impl Hands) {
        let Some(o) = self.book.get(id) else { return };
        if o.dir == Dir::Sell && !o.bulk { self.sold.insert(o.card(), h.now()); }
        let Some(o) = self.book.get(id) else { return };
        let mut sale = Sale::of(o, at, sales::chaos(o.price.as_ref(), &|n| h.price(n)), h.divine(), manual);
        // Under the league you follow, as farming sessions are.
        let league = h.league();
        if !league.is_empty() { sale.league = league }
        self.add_sale(sale, h);
    }
    fn add_sale(&mut self, sale: Sale, h: &mut impl Hands) {
        h.log_sale(&sale);
        let list = Arc::make_mut(&mut self.sales);
        list.retain(|s| s.id != sale.id);
        list.insert(0, sale);
        list.sort_by_key(|s| std::cmp::Reverse(s.at));
    }
    pub fn remove_sale(&mut self, id: &str, h: &mut impl Hands) {
        let Some(at) = self.sales.iter().position(|s| s.id == id) else { return };
        let sale = Arc::make_mut(&mut self.sales).remove(at);
        h.unlog_sale(&sale);
        self.tell("Removed from the log", Some(Undo::Sale(Box::new(sale))));
    }

    // ---- notes ----

    /// A new one takes the last one's place.
    fn tell(&mut self, text: impl Into<String>, undo: Option<Undo>) {
        // By twos: the two games' desks never use the same number.
        self.notes += 2;
        self.note = Some(Note { n: self.notes, text: text.into(), undo });
    }
    pub fn trouble(&mut self, text: String) { self.tell(text, None) }
    /// Its time was over, or its x. One that was replaced since is no longer meant.
    pub fn no_note(&mut self) { self.note = None }
    pub fn note_over(&mut self, n: u32) { self.note.take_if(|m| m.n == n); }
    pub fn undo(&mut self, n: u32, h: &mut impl Hands) {
        let Some(Note { undo: Some(undo), .. }) = self.note.take_if(|m| m.n == n) else { return };
        match undo {
            Undo::Reopen(ids) => for id in ids { self.reopen(&id, h) },
            // Opened again meanwhile: that one stands, and saves itself when it closes.
            Undo::Restore(all) => for o in all { if self.book.get(&o.id).is_none() { h.keep(self.history.add(&o)) } },
            Undo::Sale(s) => self.add_sale(*s, h),
        }
    }
}
