//! The open offers, moved along by the game's log and by what you send.
//! After trade/book.ts. No clock: every call is told the time, in milliseconds.
use crate::read::{Asked, Event, Price, Tab};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use woke_core::js;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Dir { Sell, Buy }

/// What an offer goes through, a chat line each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Step { Invite, Trade, Thanks, Kick, Hideout }

/// Selling: ask them over, trade, thank them, send them home. Buying: go there, say thanks.
pub fn steps(dir: Dir) -> &'static [Step] {
    match dir { Dir::Sell => &[Step::Invite, Step::Trade, Step::Thanks, Step::Kick], Dir::Buy => &[Step::Hideout, Step::Thanks] }
}
const TRADE: usize = 1;
fn at_thanks(dir: Dir) -> usize { match dir { Dir::Sell => 2, Dir::Buy => 1 } }

/// Every line you can send for an offer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reply { Step(Step), Busy, Sold, Still, /** Your own whisper once more. */ Again, /** You listed it for too little. */ Wrong }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Closed { Done, Dismissed, Expired }

/// As it is in the history's file, which today's app reads too.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Offer {
    pub item: String,
    #[serde(serialize_with = "js::ser_num")]
    pub qty: f64,
    pub price: Option<Price>,
    #[serde(default)]
    pub league: String,
    pub tab: Option<Tab>,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub bulk: bool,
    pub id: String,
    pub dir: Dir,
    /// The buyer when you sell, the seller when you buy.
    pub who: String,
    /// The whisper as it was sent.
    #[serde(default)]
    pub body: String,
    pub at: i64,
    pub last_at: i64,
    /// They whispered the same again this often.
    #[serde(default)]
    pub repeats: u32,
    /// Which of `steps` comes next; past the last with none left.
    #[serde(default)]
    pub step: usize,
    /// Steps whose line never reached the game, though a later one may have.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub missed: Option<Vec<Step>>,
    #[serde(default)]
    pub in_area: bool,
    #[serde(default)]
    pub traded: bool,
    #[serde(default)]
    pub offline: bool,
    /// What else they wrote since, the last three.
    #[serde(default)]
    pub messages: Vec<String>,
    /// Behind the others, until something new happens.
    pub skipped_at: Option<i64>,
    pub acted_at: Option<i64>,
    pub closed_at: Option<i64>,
    pub closed: Option<Closed>,
    /// In the history: opened again then, so a restart brings it back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reopened_at: Option<i64>,
    /// In the history: you removed it, and it's only there so that a restart doesn't open it again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removed_at: Option<i64>,
    /// Buying: you asked them to trade. No step of the saved ones, which are the old app's.
    #[serde(skip)]
    pub asked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepState { Done, Missed, Now, Todo }

impl Offer {
    pub fn is_open(&self) -> bool { self.closed.is_none() }
    pub fn next(&self) -> Option<Step> { steps(self.dir).get(self.step).copied() }
    /// What the key and the lit button send next: `next`, with a trade before the thanks when you buy.
    pub fn turn(&self) -> Option<Step> { if self.dir == Dir::Buy && self.step == 1 && !self.asked && !self.traded { Some(Step::Trade) } else { self.next() } }
    /// The steps as they are drawn, and where each stands.
    pub fn bar(&self) -> Vec<(Step, StepState)> {
        if self.dir == Dir::Sell { return steps(self.dir).iter().map(|s| (*s, self.state(*s))).collect() }
        let trade = if self.asked || self.traded || self.step > 1 { StepState::Done } else if self.step == 1 { StepState::Now } else { StepState::Todo };
        let thanks = if trade == StepState::Now { StepState::Todo } else { self.state(Step::Thanks) };
        vec![(Step::Hideout, self.state(Step::Hideout)), (Step::Trade, trade), (Step::Thanks, thanks)]
    }
    /// Those with the same are buyers of one item of yours: they share a card. Anything in bulk, and what you buy, has its own.
    pub fn card(&self) -> String {
        if self.dir == Dir::Buy || self.bulk { return self.id.clone() }
        let (price, tab) = (self.price.as_ref().map(|p| format!("{} {}", p.amount, p.currency)), self.tab.as_ref().map(|t| format!("{} {} {}", t.left, t.top, t.name)));
        format!("{}|{}|{}", self.item, price.unwrap_or_default(), tab.unwrap_or_default())
    }
    /// How far the game's log alone says it is.
    fn reached(&self) -> usize {
        if self.traded { at_thanks(self.dir) } else if self.in_area && self.dir == Dir::Sell { TRADE } else { 0 }
    }
    /// What the log shows happened anyway isn't missed: the invite once they're here, all before Thanks after a trade.
    fn settle(&mut self) {
        let (reached, all) = (self.reached(), steps(self.dir));
        if let Some(m) = &mut self.missed { m.retain(|s| all.iter().position(|x| x == s).is_some_and(|i| i >= reached)) }
    }
    /// One that got lost stays undone when a later one went out, but isn't the next to do again.
    pub fn state(&self, step: Step) -> StepState {
        let i = steps(self.dir).iter().position(|s| *s == step).unwrap_or(usize::MAX);
        if i == self.step { StepState::Now } else if i > self.step { StepState::Todo } else if self.lost(step) { StepState::Missed } else { StepState::Done }
    }
    fn lost(&self, step: Step) -> bool { self.missed.as_ref().is_some_and(|m| m.contains(&step)) }
    fn close(&mut self, how: Closed, at: i64) { (self.closed, self.closed_at) = (Some(how), Some(at)) }
    fn same(&self, dir: Dir, who: &str, item: &str) -> bool { self.is_open() && self.dir == dir && self.who == who && self.item == item }
    pub fn dismiss(&mut self, at: i64) { self.close(Closed::Dismissed, at) }
    pub fn skip(&mut self, at: i64) { (self.skipped_at, self.acted_at) = (Some(at), Some(at)) }
    /// Done, by your word. Whether it's to be logged: not when the game said so before.
    pub fn mark_traded(&mut self, at: i64) -> bool {
        self.close(Closed::Done, at);
        !std::mem::replace(&mut self.traded, true)
    }
    /// Those traded are in the sales log.
    pub fn for_history(&self) -> bool { !self.is_open() && !self.traded }
    /// A restart may still read its whisper, so something has to say that it was closed.
    pub fn may_return(&self, now: i64) -> bool { self.closed_at.unwrap_or(0) >= now - REPLAY }
    pub fn touched(&self) -> i64 { self.last_at.max(self.acted_at.unwrap_or(0)) }
    fn standing(&self) -> Standing { Standing { closed: self.closed, closed_at: self.closed_at, skipped_at: self.skipped_at } }
    fn stand(&mut self, s: Standing) { (self.closed, self.closed_at, self.skipped_at) = (s.closed, s.closed_at, s.skipped_at) }
}

/// An offer nobody touched for this long runs out.
pub const OPEN_FOR: i64 = 30 * 60_000;
/// One that closed is still shown for this long.
pub const CLOSED_FOR: i64 = 90_000;
/// How far back a start reads the log.
pub const REPLAY: i64 = 30 * 60_000;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Standing { closed: Option<Closed>, closed_at: Option<i64>, skipped_at: Option<i64> }

/// A line sent for an offer, that may yet turn out never to have reached the game.
#[derive(Clone, Debug)]
pub struct Sent {
    pub offer: String,
    pub reply: Reply,
    pub at: i64,
    was: (Option<i64>, Standing, usize, bool, i64),
    target: Option<(String, i64)>,
    /// Sent before and got through: it stays done whatever becomes of this one.
    was_done: bool,
    moved: usize,
    after: Standing,
}
impl Sent {
    pub fn closed_at(&self) -> Option<i64> { self.after.closed_at }
}

#[derive(Default, Debug)]
pub struct Book {
    pub offers: Vec<Offer>,
    /// Who you wrote to last: PoE 1 doesn't say who isn't online.
    target: Option<(String, i64)>,
    pub afk: bool,
}
/// What a line of the log did, by the offers' ids.
#[derive(Default, Debug, PartialEq)]
pub struct Did { pub added: Option<String>, pub finished: Option<String>, /** One you have, now for another price or number. */ pub changed: Option<String> }

/// Kept in the history, so it may not come again after a restart.
fn new_id(at: i64) -> String {
    use std::hash::{BuildHasher, Hasher};
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let n = std::hash::RandomState::new().build_hasher().finish();
    let b36 = woke_base::text::base36;
    format!("n{}-{}-{}", b36((at / 1000) as u32), b36(COUNT.fetch_add(1, Relaxed)), b36(n as u32))
}

impl Book {
    pub fn get(&self, id: &str) -> Option<&Offer> { self.offers.iter().find(|o| o.id == id) }
    pub fn get_mut(&mut self, id: &str) -> Option<&mut Offer> { self.offers.iter_mut().find(|o| o.id == id) }
    pub fn take(&mut self, id: &str) -> Option<Offer> { self.offers.iter().position(|o| o.id == id).map(|i| self.offers.remove(i)) }

    /// The open offers as the keys take them: selling before buying, skipped ones behind the
    /// rest, those in your area first, then the oldest buyer, and the newest of what you buy.
    pub fn queue(&self) -> Vec<&Offer> {
        let mut q: Vec<&Offer> = self.offers.iter().filter(|o| o.is_open()).collect();
        q.sort_by_key(|o| (o.dir == Dir::Buy, o.skipped_at.unwrap_or(0), !o.in_area, if o.dir == Dir::Sell { o.at } else { -o.at }));
        q
    }
    pub fn front(&self) -> Option<&Offer> { self.queue().first().copied() }

    pub fn hear(&mut self, e: &Event, at: i64) -> Did {
        match e {
            Event::Whisper { sent, who, body, asked } => {
                let dir = if *sent { Dir::Buy } else { Dir::Sell };
                if *sent { self.target = Some((who.clone(), at)) }
                match asked {
                    Some(a) => return self.asks(dir, who, body, a, at),
                    // It stays with what they want to buy.
                    None if dir == Dir::Sell => for o in self.offers.iter_mut().filter(|o| o.is_open() && o.who == *who) {
                        o.messages.push(body.clone());
                        if o.messages.len() > 3 { o.messages.remove(0); }
                        (o.last_at, o.skipped_at) = (at, None);
                    },
                    None => {}
                }
            }
            // Closed ones too: they can be opened again.
            Event::Joined(who) => for o in self.offers.iter_mut().filter(|o| o.who == *who) {
                o.in_area = true;
                o.settle();
                if !o.is_open() { continue }
                o.skipped_at = None;
                if o.dir == Dir::Sell { o.step = o.step.max(TRADE) }
            },
            Event::Left(who) => for o in self.offers.iter_mut().filter(|o| o.who == *who) {
                o.in_area = false;
                o.settle();
                // They have their item: nothing more to do.
                if o.is_open() && o.traded { o.close(Closed::Done, at) }
            },
            // The log says nothing of those in the area you left.
            Event::Entered => for o in &mut self.offers { o.in_area = false },
            Event::Accepted => {
                let Some(id) = self.partner(at) else { return Did::default() };
                if let Some(o) = self.get_mut(&id) {
                    o.traded = true;
                    o.settle();
                    o.step = o.step.max(at_thanks(o.dir));
                }
                return Did { finished: Some(id), ..Did::default() }
            }
            Event::Offline(who) => {
                let who = who.clone().or_else(|| self.target.as_ref().filter(|t| at - t.1 <= 15_000).map(|t| t.0.clone()));
                if let Some(who) = who { for o in self.offers.iter_mut().filter(|o| o.is_open() && o.who == who) { o.offline = true } }
            }
            Event::Afk(on) => self.afk = *on,
            Event::Cancelled => {}
        }
        Did::default()
    }

    /// The new offer's id; None when they asked for the same before.
    fn asks(&mut self, dir: Dir, who: &str, body: &str, a: &Asked, at: i64) -> Did {
        if let Some(o) = self.offers.iter_mut().find(|o| o.same(dir, who, &a.item)) {
            o.last_at = at;
            o.repeats += 1;
            (o.offline, o.skipped_at) = (false, None);
            let changed = (o.price != a.price || o.qty != a.qty).then(|| o.id.clone());
            // Listed anew since: the newest whisper says what they pay now.
            (o.price, o.qty, o.tab, o.note, o.body) = (a.price.clone(), a.qty, a.tab.clone(), a.note.clone(), body.into());
            return Did { changed, ..Did::default() }
        }
        let id = new_id(at);
        self.offers.push(Offer {
            item: a.item.clone(), qty: a.qty, price: a.price.clone(), league: a.league.clone(), tab: a.tab.clone(), note: a.note.clone(), bulk: a.bulk,
            id: id.clone(), dir, who: who.into(), body: body.into(), at, last_at: at, repeats: 0, step: 0, missed: None, in_area: false, traded: false, offline: false,
            messages: vec![], skipped_at: None, acted_at: None, closed_at: None, closed: None, reopened_at: None, removed_at: None, asked: false,
        });
        Did { added: Some(id), ..Did::default() }
    }

    /// Who "Trade accepted" was with: the log doesn't say. A buyer in your area, first
    /// the one you asked to trade; else one you asked to trade just now; else your
    /// latest purchase.
    fn partner(&self, at: i64) -> Option<String> {
        let open = |dir: Dir| self.offers.iter().filter(move |o| o.is_open() && !o.traded && o.dir == dir);
        // The first of the latest, as a stable sort leaves them.
        let latest = |list: Vec<&Offer>, when: fn(&Offer) -> i64| list.into_iter().rev().max_by_key(|o| when(o)).map(|o| o.id.clone());
        let acted = |o: &Offer| o.acted_at.unwrap_or(0);
        let here: Vec<&Offer> = open(Dir::Sell).filter(|o| o.in_area).collect();
        if !here.is_empty() {
            return latest(here.iter().copied().filter(|o| o.step > TRADE).collect(), acted).or_else(|| here.iter().min_by_key(|o| o.at).map(|o| o.id.clone()))
        }
        latest(open(Dir::Sell).filter(|o| o.step > TRADE && o.acted_at.is_some_and(|t| at - t < 5 * 60_000)).collect(), acted)
            .or_else(|| latest(open(Dir::Buy).filter(|o| at - o.touched() < 20 * 60_000).collect(), Offer::touched))
    }

    /// You sent a line for it: the offer moves on.
    pub fn sent(&mut self, id: &str, reply: Reply, at: i64) -> Option<Sent> {
        let target = self.target.clone();
        let o = self.offers.iter_mut().find(|o| o.id == id)?;
        let was = (o.acted_at, o.standing(), o.step, o.in_area, o.last_at);
        (o.acted_at, o.skipped_at) = (Some(at), None);
        self.target = Some((o.who.clone(), at));
        if reply == Reply::Step(Step::Trade) && o.dir == Dir::Buy { o.asked = true }
        let mut was_done = true;
        if let Reply::Step(step) = reply && let Some(i) = steps(o.dir).iter().position(|s| *s == step) {
            was_done = i < o.step && !o.lost(step);
            o.step = o.step.max(i + 1);
            if !was_done && let Some(m) = &mut o.missed { m.retain(|s| *s != step) }
        }
        match (reply, o.dir) {
            (Reply::Sold | Reply::Wrong, _) => o.close(Closed::Dismissed, at),
            (Reply::Step(Step::Kick), Dir::Sell) => o.close(if o.traded { Closed::Done } else { Closed::Dismissed }, at),
            (Reply::Step(Step::Thanks), Dir::Buy) => o.close(Closed::Done, at),
            _ => {}
        }
        Some(Sent { offer: id.into(), reply, at, was, target, was_done, moved: o.step, after: o.standing() })
    }

    /// It never reached the game. What the log said since then stands.
    fn undo(&mut self, l: &Sent) {
        let Some(at) = self.offers.iter().position(|o| o.id == l.offer) else { return };
        let again = { let o = &self.offers[at]; self.offers.iter().any(|x| x.id != o.id && x.same(o.dir, &o.who, &o.item)) };
        let o = &mut self.offers[at];
        let (acted, stood, step, in_area, last) = l.was;
        if o.step == l.moved { o.step = step.max(o.reached()) }
        if !l.was_done && let Reply::Step(s) = l.reply {
            let m = o.missed.get_or_insert_default();
            m.retain(|x| *x != s);
            m.push(s);
        }
        if l.reply == Reply::Step(Step::Trade) && o.dir == Dir::Buy { o.asked = false }
        o.settle();
        // They left with their item, or asked for the same again: it stays closed.
        let over = o.traded && in_area && !o.in_area || again;
        if (o.closed, o.closed_at) == (l.after.closed, l.after.closed_at) && !(l.after.closed.is_some() && over) { (o.closed, o.closed_at) = (stood.closed, stood.closed_at) }
        // A skip ends once they do something.
        let quiet = o.last_at == last && o.in_area == in_area;
        if o.acted_at == Some(l.at) { (o.acted_at, o.skipped_at) = (acted, stood.skipped_at.filter(|_| quiet)) }
        if self.target.as_ref().is_some_and(|t| t.1 == l.at) { self.target = l.target.clone() }
    }

    /// The first of these lines, all to one offer, never reached the game. The later
    /// ones still count, and so does what you did with the offer after them.
    pub fn take_back(&mut self, lines: &mut [Sent]) {
        let Some(last) = lines.last() else { return };
        let (id, after) = (last.offer.clone(), last.after);
        let Some(now) = self.get(&id).map(Offer::standing) else { return };
        for l in lines.iter().rev() { self.undo(l) }
        for l in lines.iter_mut().skip(1) { if let Some(again) = self.sent(&id, l.reply, l.at) { *l = again } }
        if now != after && let Some(o) = self.get_mut(&id) { o.stand(now) }
    }

    /// Opens a closed offer where it was left, from the book or only from the history.
    /// When they asked for the same again meanwhile, that one stands. Which is open now.
    pub fn reopen(&mut self, o: &Offer, at: i64) -> String {
        if let Some(same) = self.offers.iter().find(|x| x.id != o.id && x.same(o.dir, &o.who, &o.item)) { return same.id.clone() }
        if self.get(&o.id).is_none() { self.offers.push(Offer { in_area: false, reopened_at: None, removed_at: None, ..o.clone() }) }
        if let Some(o) = self.get_mut(&o.id) {
            o.stand(Standing { closed: None, closed_at: None, skipped_at: None });
            // Or it would run out at once.
            o.last_at = at;
            // Kick and Thanks close it past its last step, and the key needs one to do.
            o.step = o.step.max(o.reached()).min(steps(o.dir).len() - 1);
        }
        o.id.clone()
    }

    /// Offers nobody touched run out, and closed ones go after a moment.
    pub fn prune(&mut self, now: i64) -> bool {
        let mut changed = false;
        for o in self.offers.iter_mut().filter(|o| o.is_open() && now - o.touched() > OPEN_FOR) {
            o.close(Closed::Expired, now);
            changed = true;
        }
        let had = self.offers.len();
        self.offers.retain(|o| o.closed_at.is_none_or(|t| now - t < CLOSED_FOR));
        changed || had != self.offers.len()
    }
}
