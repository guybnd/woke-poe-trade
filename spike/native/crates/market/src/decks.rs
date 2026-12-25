//! Stacked Decks: the cards the game's log names as you open them, by session,
//! at poe.ninja's prices, and what the community's drop weights say of them.
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};
use std::borrow::Cow;
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, LazyLock};
use woke_net::js;
use woke_net::prices::book::{PriceBook, Query};
use woke_net::prices::cards::{DeckCard, DeckSession, STACKED_DECK, own_average};
use woke_net::prices::units::{Rates, Show, format_amount};
use woke_net::prices::trust::{Category, Held, held_price, with_drop_rate};
use woke_net::related::locale_cmp;

/// A session ends after so long without a card.
pub const QUIET_MS: i64 = 15 * 60_000;
/// Its icon glows while cards keep coming.
pub const GLOW_MS: i64 = 60_000;
/// Cards drawn while the app was closed count, but not from long ago: a tool
/// switched on again weeks later brings no old decks into today's league.
const BACK_MS: i64 = 12 * 3_600_000;

/// "… [INFO Client 4567] : Card drawn from the deck: <divination>{The Doctor}"
pub fn card(line: &str) -> Option<&str> {
    const SAID: &str = "] : Card drawn from the deck: ";
    let t = &line[line.find(SAID)? + SAID.len()..];
    let t = t.trim_end();
    let t = if t.starts_with('<') { t.split_once('>').map_or(t, |t| t.1) } else { t };
    let t = t.strip_prefix('{').unwrap_or(t);
    let t = t.strip_suffix('}').unwrap_or(t).trim();
    (!t.is_empty() && !t.contains(['{', '}'])).then_some(t)
}

// ---- What is saved ----

/// The player's own word on a card: a price, or left out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Edit {
    /// One card, in chaos.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub each: Option<f64>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub out: bool,
}
pub type Edits = BTreeMap<String, Edit>;
/// One that says nothing any more goes.
pub fn edit(edits: &mut Edits, name: &str, f: impl FnOnce(&mut Edit)) {
    let mut e = edits.get(name).copied().unwrap_or_default();
    f(&mut e);
    if e == Edit::default() { edits.remove(name); } else { edits.insert(name.into(), e); }
}

fn whole<'de, D: Deserializer<'de>>(d: D) -> Result<i64, D::Error> { f64::deserialize(d).map(|n| n as i64) }
fn there<'de, T: Deserialize<'de> + Default, D: Deserializer<'de>>(d: D) -> Result<T, D::Error> { Ok(Option::deserialize(d)?.unwrap_or_default()) }

/// The session that goes on, in the tool's settings.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Live {
    pub id: String,
    #[serde(default)]
    pub league: String,
    #[serde(deserialize_with = "whole")]
    pub started_at: i64,
    #[serde(deserialize_with = "whole")]
    pub last_at: i64,
    /// In the order they came: deck number N is `draws[N - 1]`.
    pub draws: Vec<String>,
    /// A deck and a divine in chaos as it started.
    #[serde(default)]
    pub deck_chaos: Option<f64>,
    #[serde(default)]
    pub divine: Option<f64>,
    #[serde(default, deserialize_with = "there", skip_serializing_if = "Edits::is_empty")]
    pub edits: Edits,
}
impl Live {
    pub fn begin(at: i64, league: &str, deck: Option<f64>, divine: Option<f64>) -> Live {
        // Told apart within one millisecond by the clock's finer part.
        let odd = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos() / 1000);
        Live { id: format!("deck-{}-{}", base36(at.unsigned_abs()), base36(u64::from(odd))), league: league.into(), started_at: at, last_at: at, deck_chaos: deck, divine, ..Live::default() }
    }
    pub fn over(&self, now: i64) -> bool { now - self.last_at >= QUIET_MS }
    /// As it's kept, at the prices as it ended.
    pub fn record(&self, league: &str, prices: &Prices) -> Record {
        let cards = counts(&self.draws).into_iter().map(|(name, qty)| Card { name: name.into(), qty, chaos: prices.price(name) }).collect();
        Record {
            id: self.id.clone(), league: if self.league.is_empty() { league.into() } else { self.league.clone() }, started_at: self.started_at, ended_at: self.last_at, decks: self.draws.len() as i64,
            deck_chaos: self.deck_chaos.or(prices.deck), divine: self.divine.or(prices.divine), cards, draws: self.draws.clone(), edits: self.edits.clone(), rest: Map::new(),
        }
    }
}
fn base36(mut n: u64) -> String {
    let mut out = vec![];
    loop { out.push(char::from_digit((n % 36) as u32, 36).unwrap_or('0')); n /= 36; if n == 0 { break } }
    out.iter().rev().collect()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Card { pub name: String, #[serde(deserialize_with = "whole")] pub qty: i64, /** None: no price. */ #[serde(default)] pub chaos: Option<f64> }
/// A session that ended: a file of its own.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Record {
    pub id: String,
    #[serde(default)]
    pub league: String,
    #[serde(deserialize_with = "whole")]
    pub started_at: i64,
    #[serde(deserialize_with = "whole")]
    pub ended_at: i64,
    #[serde(deserialize_with = "whole")]
    pub decks: i64,
    #[serde(default)]
    pub deck_chaos: Option<f64>,
    #[serde(default)]
    pub divine: Option<f64>,
    pub cards: Vec<Card>,
    #[serde(default)]
    pub draws: Vec<String>,
    #[serde(default, deserialize_with = "there", skip_serializing_if = "Edits::is_empty")]
    pub edits: Edits,
    /// What another version keeps in it.
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}
/// The newest first. One that isn't as it should be is left out alone; its file stays.
pub fn records(text: &str) -> Result<Vec<Record>, String> {
    let mut l: Vec<Record> = serde_json::from_str::<Vec<Value>>(text).map_err(|e| e.to_string())?.into_iter().filter_map(|v| serde_json::from_value(v).ok()).collect();
    l.sort_by_key(|r| std::cmp::Reverse(r.ended_at));
    Ok(l)
}

/// Up to where the log is counted: the second of the last card, and its lines.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen { pub until: Option<i64>, pub lines: Vec<String> }
impl Seen {
    pub fn read(tool: &Value) -> Seen { Seen { until: tool["seenUntil"].as_f64().map(|n| n as i64), lines: tool["seenLines"].as_array().into_iter().flatten().filter_map(|l| Some(l.as_str()?.into())).collect() } }
    /// From when on the log is read back: that second whole, as `lines` knows which of it are counted.
    pub fn back_to(&self, now: i64) -> Option<i64> { Some((self.until?.div_euclid(1000) * 1000).max(now - BACK_MS)) }
    /// False: this line was counted. `live`: just written, and not read back.
    pub fn count(&mut self, line: &str, at: i64, live: bool) -> bool {
        let second = at.div_euclid(1000) * 1000;
        match self.until.map(|u| second.cmp(&(u.div_euclid(1000) * 1000))) {
            // Live, the PC's clock was set back.
            Some(Ordering::Less) => return live,
            Some(Ordering::Equal) => { if self.lines.iter().any(|l| l == line) { return false } }
            _ => { self.until = Some(second); self.lines.clear() }
        }
        self.lines.push(line.into());
        true
    }
}

// ---- The community's drop weights ----

/// The Prohibited Library's, by how often each card came out of a Stacked Deck.
#[derive(Deserialize)]
pub struct Weights { pub patch: String, pub samples: f64, pub url: String, weights: Map<String, Value>, #[serde(skip)] sum: f64 }
pub static WEIGHTS: LazyLock<Weights> = LazyLock::new(|| {
    let mut w: Weights = serde_json::from_str(include_str!("../../../../../renderer/src/web/woke/stacked-decks/pl-weights.json")).expect("the cards' weights");
    w.sum = w.all().fold(0., |n, c| n + c.1);
    w
});
impl Weights {
    fn all(&self) -> impl Iterator<Item = (&str, f64)> { self.weights.iter().map(|(n, w)| (n.as_str(), w.as_f64().unwrap_or(0.))) }
    /// Its part of all draws.
    pub fn chance(&self, name: &str) -> f64 { self.weights.get(name).and_then(Value::as_f64).map_or(0., |w| w / self.sum) }
    /// Once in 2,000 decks or more. Those poe.ninja leaves out, for too few trades, are all of these.
    fn common(&self, name: &str) -> bool { self.weights.get(name).and_then(Value::as_f64).is_some_and(|w| w * 2000. >= self.sum) }
    pub fn credit(&self) -> String { format!("Card weights: Prohibited Library community research (patch {}, {} decks).", self.patch, js::locale(self.samples)) }
}

// ---- Prices ----

/// The price of every card, one that looks fake at its usual one. Read as it's asked for.
#[derive(Default)]
pub struct Prices {
    book: Option<Arc<PriceBook>>,
    days: usize,
    /// A Stacked Deck, and a Divine Orb.
    pub deck: Option<f64>,
    pub divine: Option<f64>,
    known: RefCell<HashMap<String, (Option<f64>, Option<Held>)>>,
}
impl Prices {
    pub fn new(book: &Arc<PriceBook>) -> Prices { Prices { days: book.feed_days(), deck: book.find(&Query::item(STACKED_DECK)).map(|f| f.row.chaos), divine: book.divine, book: Some(book.clone()), known: RefCell::default() } }
    /// poe.ninja's are here.
    pub fn ready(&self) -> bool { self.book.is_some() }
    pub fn at(&self) -> Option<f64> { self.book.as_ref()?.updated_at }
    pub fn is(&self, book: &Arc<PriceBook>) -> bool { self.book.as_ref().is_some_and(|b| Arc::ptr_eq(b, book)) }
    fn of(&self, name: &str) -> (Option<f64>, Option<Held>) {
        let Some(book) = &self.book else { return (None, None) };
        if let Some(p) = self.known.borrow().get(name) { return p.clone() }
        let p = match book.find(&Query::new("DIVINATION_CARD", name, None)) {
            None => (None, None),
            Some(f) => { let held = with_drop_rate(f.row.chaos, held_price(&f.row, self.days, Category::Cards, false), WEIGHTS.chance(name), self.deck); (held.as_ref().map_or(Some(f.row.chaos), |h| h.chaos), held) }
        };
        self.known.borrow_mut().insert(name.into(), p.clone());
        p
    }
    pub fn price(&self, name: &str) -> Option<f64> { self.of(name).0 }
    pub fn held(&self, name: &str) -> Option<Held> { self.of(name).1 }
}
/// Where a list takes its prices from: today's, or as they were.
pub trait Worth {
    fn price(&self, name: &str) -> Option<f64>;
    /// poe.ninja's price of it isn't the one that counts.
    fn held(&self, name: &str) -> Option<Held>;
}
impl Worth for Prices {
    fn price(&self, name: &str) -> Option<f64> { Prices::price(self, name) }
    fn held(&self, name: &str) -> Option<Held> { Prices::held(self, name) }
}
/// A saved session's own prices, less any that are fake by what is known now.
pub struct Then<'a> { saved: HashMap<&'a str, Option<f64>>, deck: Option<f64>, now: &'a Prices }
impl<'a> Then<'a> {
    pub fn new(r: &'a Record, now: &'a Prices) -> Then<'a> { Then { saved: r.cards.iter().map(|c| (c.name.as_str(), c.chaos)).collect(), deck: r.deck_chaos, now } }
    fn saved(&self, name: &str) -> Option<f64> { self.saved.get(name).copied().flatten() }
    /// The saved price first: today's fake can be far above it.
    fn fake(&self, name: &str) -> Option<Held> { self.saved(name).and_then(|c| with_drop_rate(c, None, WEIGHTS.chance(name), self.deck)).or_else(|| self.now.held(name)) }
}
impl Worth for Then<'_> {
    fn price(&self, name: &str) -> Option<f64> { let chaos = self.saved(name)?; match self.fake(name) { Some(h) if chaos >= h.ninja / 2. => h.chaos, _ => Some(chaos) } }
    fn held(&self, name: &str) -> Option<Held> { self.fake(name).filter(|h| self.saved(name).is_none_or(|c| c >= h.ninja / 2.)) }
}

// ---- Totals ----

/// Which cards are cheap, and whether they count.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Filter { pub under: f64, pub count: bool }
impl Default for Filter { fn default() -> Self { Filter { under: 2., count: true } } }
impl Filter {
    pub fn read(tool: &Value) -> Filter { let d = Filter::default(); Filter { under: tool["cheapUnder"].as_f64().filter(|u| *u >= 0.).unwrap_or(d.under), count: tool["countCheap"].as_bool().unwrap_or(d.count) } }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row { pub name: Arc<str>, pub qty: i64, /** The player's own price where there is one. */ pub each: Option<f64>, pub total: f64, pub mine: bool, /** Listed, counted nowhere. */ pub out: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Totals {
    pub decks: usize,
    /// Of the decks; none while their price isn't known.
    pub spent: Option<f64>,
    pub got: f64,
    pub result: Option<f64>,
    /// The result less one of the best card.
    pub without_top: Option<f64>,
    pub top: Option<Row>,
    pub rows: Vec<Row>,
    /// Folded away under them.
    pub cheap: Vec<Row>,
    pub cheap_count: i64,
    pub cheap_chaos: f64,
    /// Cards with no price, counted as 0.
    pub unpriced: i64,
}
/// Each card and how many, as they first came.
fn counts(draws: &[String]) -> Vec<(&str, i64)> {
    let mut at: HashMap<&str, usize> = HashMap::new();
    let mut out: Vec<(&str, i64)> = vec![];
    for d in draws { match at.get(d.as_str()) { Some(&i) => out[i].1 += 1, None => { at.insert(d, out.len()); out.push((d, 1)) } } }
    out
}
/// `common`: one with no price that drops this often is worth next to nothing,
/// and folds with the cheap ones once other prices are in. A rare one stays: it may be new.
pub fn totals(draws: &[String], worth: &dyn Worth, deck: Option<f64>, filter: Option<Filter>, common: &dyn Fn(&str) -> bool, edits: &Edits) -> Totals {
    let mut t = Totals { decks: draws.len(), ..Totals::default() };
    let all = counts(draws);
    let prices_in = all.iter().any(|c| worth.price(c.0).is_some());
    let mut rows: Vec<(Row, bool)> = vec![];
    for (name, qty) in all {
        let e = edits.get(name).copied().unwrap_or_default();
        let each = e.each.or_else(|| worth.price(name));
        let total = each.unwrap_or(0.) * qty as f64;
        let cheap = e.each.is_none() && filter.is_some_and(|f| each.map_or(f.under > 0. && prices_in && common(name), |c| c < f.under));
        if !e.out {
            if each.is_none() { t.unpriced += qty }
            if cheap { t.cheap_count += qty; t.cheap_chaos += total }
            if !cheap || filter.is_some_and(|f| f.count) { t.got += total }
        }
        rows.push((Row { name: name.into(), qty, each, total, mine: e.each.is_some(), out: e.out }, cheap));
    }
    rows.sort_by(|(a, _), (b, _)| b.total.partial_cmp(&a.total).unwrap_or(Ordering::Equal).then(b.qty.cmp(&a.qty)).then_with(|| locale_cmp(&a.name, &b.name)));
    let some = filter.is_some_and(|f| !f.count);
    for (r, cheap) in &rows { if !(r.out || some && *cheap) && r.each.is_some() && t.top.as_ref().is_none_or(|top| r.each > top.each) { t.top = Some(r.clone()) } }
    t.spent = deck.map(|d| d * draws.len() as f64);
    t.result = t.spent.map(|s| t.got - s);
    t.without_top = t.result.map(|r| r - t.top.as_ref().and_then(|t| t.each).unwrap_or(0.));
    (t.cheap, t.rows) = { let (c, r): (Vec<_>, Vec<_>) = rows.into_iter().partition(|r| r.1); (c.into_iter().map(|r| r.0).collect(), r.into_iter().map(|r| r.0).collect()) };
    t
}
/// The result after each deck, thinned to about 120 points, the last one always there.
pub fn running(draws: &[String], worth: &dyn Worth, deck: Option<f64>, filter: Filter, edits: &Edits) -> Vec<f64> {
    let mut known: HashMap<&str, f64> = HashMap::new();
    let mut value = |name| *known.entry(name).or_insert_with(|| {
        let e = edits.get(name).copied().unwrap_or_default();
        let each = if e.out { Some(0.) } else { e.each.or_else(|| worth.price(name)) };
        if !filter.count && e.each.is_none() && each.is_some_and(|c| c < filter.under) { 0. } else { each.unwrap_or(0.) }
    });
    let step = draws.len().div_ceil(120).max(1);
    let mut sum = 0.;
    draws.iter().enumerate().filter_map(|(i, name)| { sum += value(name) - deck.unwrap_or(0.); ((i + 1) % step == 0 || i + 1 == draws.len()).then_some(sum) }).collect()
}

// ---- What decks give ----

/// By the player's own decks, at today's prices.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Own { pub decks: f64, pub each: f64, /** Without the luckiest 1%. */ pub trimmed: f64 }
/// Under so many one card can swing it.
pub const FEW: f64 = 100.;
pub fn own<'a>(records: impl Iterator<Item = &'a Record>, price: impl Fn(&str) -> Option<f64>) -> Option<Own> {
    let l: Vec<DeckSession> = records.map(|r| DeckSession { decks: r.decks as f64, cards: r.cards.iter().map(|c| DeckCard { name: c.name.clone(), qty: c.qty as f64 }).collect() }).collect();
    own_average(&l, price).map(|(decks, each, trimmed)| Own { decks, each, trimmed })
}

/// Of so many own decks on, the weights are scaled to them: as they are they expect too little.
pub const ENOUGH: f64 = 500.;
/// Past this many, a session's total is as good as a normal curve.
const MOST: usize = 5000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Luck {
    /// Of a deck, by the weights as they are scaled.
    pub expected: f64,
    pub got: f64,
    /// So many sessions like it got less, 0 to 1.
    pub below: Option<f64>,
    pub scale: f64,
    pub own_decks: f64,
}
/// What these decks gave against what they should have. `price`: every card's, not only those drawn.
pub fn luck(draws: usize, got: f64, id: &str, price: impl Fn(&str) -> Option<f64>, own: Option<Own>) -> Option<Luck> {
    if draws == 0 || WEIGHTS.sum == 0. { return None }
    // Value and chance of each draw.
    let cards: Vec<(f64, f64)> = WEIGHTS.all().map(|(n, w)| (price(n).unwrap_or(0.), w / WEIGHTS.sum)).collect();
    let each = cards.iter().fold(0., |n, c| n + c.1 * c.0);
    if each <= 0. { return None }
    let scale = own.filter(|o| o.decks >= ENOUGH).map_or(1., |o| (o.each / each).clamp(0.7, 1.6));
    let seed = id.encode_utf16().fold(2_166_136_261u32, |h, c| (h ^ u32::from(c)).wrapping_mul(16_777_619)) ^ draws as u32;
    Some(Luck { expected: each * scale, got: got / draws as f64, below: Some(below(&cards, draws, got / scale, seed)), scale, own_decks: own.map_or(0., |o| o.decks) })
}
fn below(cards: &[(f64, f64)], decks: usize, got: f64, seed: u32) -> f64 {
    if decks > MOST {
        let (mean, square) = cards.iter().fold((0., 0.), |(m, s), c| (m + c.1 * c.0, s + c.1 * (c.0 * c.0)));
        let (mean, spread) = (mean * decks as f64, ((square - mean * mean).max(0.) * decks as f64).sqrt());
        return if spread == 0. { f64::from(u8::from(got >= mean)) } else { normal((got - mean) / spread) };
    }
    let mut all = 0.;
    let up_to: Vec<f64> = cards.iter().map(|c| { all += c.1; all }).collect();
    // Seeded, so the same session always has the same luck.
    let mut s = seed.max(1);
    let mut random = || { s ^= s << 13; s ^= s >> 17; s ^= s << 5; f64::from(s) / 4_294_967_296. };
    let tries = (2_000_000 / decks).clamp(200, 2000);
    let (mut less, mut same) = (0, 0);
    for _ in 0..tries {
        let sum = (0..decks).fold(0., |n, _| { let x = random() * all; n + cards[up_to.partition_point(|c| *c < x).min(cards.len() - 1)].0 });
        if sum < got - 1e-9 { less += 1 } else if (sum - got).abs() <= 1e-9 { same += 1 }
    }
    (f64::from(less) + f64::from(same) / 2.) / tries as f64
}
/// Below z on the normal curve: Abramowitz and Stegun 7.1.26, good to about 1e-7.
fn normal(z: f64) -> f64 {
    let t = 1. / (1. + 0.3275911 * z.abs() / std::f64::consts::SQRT_2);
    let erf = 1. - (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t - 0.284496736) * t + 0.254829592) * t * (-z * z / 2.).exp();
    if z >= 0. { (1. + erf) / 2. } else { (1. - erf) / 2. }
}
impl Luck {
    /// "top 5%", and whether that's lucky.
    pub fn rank(&self) -> Option<(String, bool)> {
        let p = js::round(self.below? * 100.);
        Some(if p >= 50. { (format!("top {}%", (100. - p).max(1.)), true) } else { (format!("bottom {}%", p.max(1.)), false) })
    }
    pub fn text(&self) -> Option<String> {
        let p = js::round(self.below? * 100.);
        Some(if p >= 50. { format!("Luckier than {}% of sessions like it", p.min(99.)) } else { format!("Unluckier than {}% of sessions like it", (100. - p).min(99.)) })
    }
    /// How the numbers are made.
    pub fn how(&self) -> String {
        let how = if self.scale != 1. { format!("The raw weights expect too little, so they're scaled by {} to match your {} decks.", js::to_fixed(self.scale, 2), js::locale(self.own_decks)) } else { format!("The raw weights expect too little; after {ENOUGH} of your own decks they're scaled to match.") };
        format!("An estimate.\n- **Expected**: a deck's value by how often each card drops, at today's poe.ninja prices.\n- {how}\n- **Luck**: how this session compares with simulated sessions of the same number of decks.\n\n{}", WEIGHTS.credit())
    }
}

/// Worth a popup and a sound.
pub fn big(chaos: Option<f64>, divine: Option<f64>, at: f64) -> bool { matches!((chaos, divine), (Some(c), Some(d)) if d > 0. && at > 0. && c >= at * d) }

// ---- What a session shows ----

/// How its numbers read: a price in this session's divines.
pub type Money<'a> = &'a dyn Fn(f64) -> String;
/// Everything under a session's title but its place on screen.
#[derive(Clone, Debug, PartialEq)]
pub struct Summary {
    pub totals: Totals,
    /// Its result after each deck.
    pub chart: Vec<f64>,
    pub deck: Option<f64>,
    /// Cards that poe.ninja doesn't list, and those with a price that looks fake.
    pub unlisted: Option<(i64, String)>,
    pub held: Option<(i64, String)>,
    /// On the price of a card, by its name; and whether it was set aside.
    pub hints: HashMap<Arc<str>, (Cow<'static, str>, bool)>,
    pub luck: Option<Luck>,
}
fn one(n: i64, one: &str, more: &str) -> String { format!("{n} {}", if n == 1 { one } else { more }) }
pub fn summary(draws: &[String], worth: &dyn Worth, deck: Option<f64>, filter: Filter, edits: &Edits, luck: Option<Luck>, money: Money) -> Summary {
    let totals = totals(draws, worth, deck, Some(filter), &|n| WEIGHTS.common(n) && worth.held(n).is_none(), edits);
    let (mut unlisted, mut held, mut priced, mut hints) = (0, 0, false, HashMap::new());
    for r in totals.rows.iter().chain(&totals.cheap) {
        let fake = worth.held(&r.name);
        let each = r.each.map(|c| format!("{} each", money(c)));
        let hint = if r.mine { each.map(|e| format!("Your price: {e}").into()) } else {
            let why = match &fake {
                Some(h) if h.kind == "drop-rate" => { let chance = WEIGHTS.chance(&r.name); Some(format!("poe.ninja: {} each, {}: it drops in about 1 in {} decks. That's a few fake listings, so it counts as 0.", money(h.ninja), h.why(), js::round(1. / if chance > 0. { chance } else { 1. }))) }
                Some(h) => Some(format!("poe.ninja: {} each, {}. Prices like that have been a few fake listings, so {} until the price holds.", money(h.ninja), h.why(), h.chaos.map_or("it counts as 0".into(), |c| format!("it counts at its usual {}", money(c))))),
                None if r.each.is_none() => Some("poe.ninja leaves out cards that trade too rarely to price. Common ones fold with the cheap cards. Counted as 0.".into()),
                None => None,
            };
            match (why, each) { (Some(w), Some(e)) => Some(format!("{w}. {e}").into()), (a, b) => a.or(b).map(Cow::from) }
        };
        if let Some(h) = hint { hints.insert(r.name.clone(), (h, fake.is_some() && !r.mine)); }
        if r.out { continue }
        if fake.is_some() && !r.mine { held += r.qty } else if r.each.is_none() { unlisted += r.qty } else { priced = true }
    }
    let gone = if priced { one(unlisted, "card isn't on poe.ninja (too few trades)", "cards aren't on poe.ninja (too few trades)") } else { one(unlisted, "card has no poe.ninja price", "cards have no poe.ninja price") };
    let fake = one(held, "card has a poe.ninja price that looks fake", "cards have poe.ninja prices that look fake");
    Summary {
        chart: running(draws, worth, deck, filter, edits), deck, hints, luck, totals,
        unlisted: (unlisted > 0).then(|| (unlisted, format!("{gone} and count as 0."))),
        held: (held > 0).then(|| (held, format!("{fake} (paused): counted at the usual price, or 0. Hover the price for poe.ninja's."))),
    }
}

/// A gain or a loss: "+12 c", "−3 c", and no sign for none.
pub fn signed(n: f64, size: impl Fn(f64) -> String) -> String { if n == 0. { size(0.) } else if n.is_finite() { format!("{}{}", if n > 0. { '+' } else { '−' }, size(n.abs())) } else { size(n) } }

impl Filter {
    /// The line the cheap ones fold into.
    pub fn line(&self, t: &Totals, rates: &Rates) -> String { format!("{} {} under {}{}", js::locale(t.cheap_count as f64), if t.cheap_count == 1 { "card" } else { "cards" }, rates.format(self.under, Show::Chaos, false), if self.count { "" } else { " · not counted" }) }
    pub fn title(&self) -> &'static str { if self.count { "Still counted in Got and Result. Change it in the Stacked decks settings." } else { "Left out of Got, Result and the chart. Change it in the Stacked decks settings." } }
}
impl Own {
    pub fn how(&self) -> String { format!("From all {} decks you've opened, at today's poe.ninja prices.{}", js::locale(self.decks), if self.decks < FEW { format!(" Still a small sample: under {FEW} decks one card can swing it.") } else { String::new() }) }
}

// ---- Past sessions ----

#[derive(Clone, Debug, PartialEq)]
pub struct PastRow { pub id: Arc<str>, pub started_at: i64, pub decks: i64, pub best: Option<Arc<str>>, /** In the unit of the list. */ pub result: Option<f64>, pub text: String, /** Percent of the biggest one's length. */ pub bar: f64 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Past { pub rows: Vec<PastRow>, pub decks: i64, pub result: Option<f64>, pub text: String }
/// Each at its own prices and its own divine. `div`: in divines, else as the player picked.
pub fn past<'a>(records: impl Iterator<Item = &'a Record>, now: &Prices, filter: Filter, rates: &Rates, div: bool) -> Past {
    let l: Vec<(&Record, Totals)> = records.map(|r| (r, totals(&r.draws, &Then::new(r, now), r.deck_chaos, Some(filter), &|_| false, &r.edits))).collect();
    let most = l.iter().filter_map(|x| x.1.result).fold(1., |m: f64, r| m.max(r.abs()));
    let size = |n: f64| if div { format!("{} div", format_amount(n)) } else { rates.format(n, Show::Chaos, false) };
    let text = |r: Option<f64>| r.map_or("—".into(), |r| signed(r, size));
    let rows: Vec<PastRow> = l.into_iter().map(|(r, t)| {
        let result = t.result.map(|c| if div { c / r.divine.or(now.divine).unwrap_or(f64::NAN) } else { c }).filter(|c| c.is_finite());
        PastRow { id: r.id.as_str().into(), started_at: r.started_at, decks: r.decks, best: t.top.map(|t| t.name), text: text(result), result, bar: t.result.map_or(0., |c| js::round(c.abs() / most * 100.).max(4.)) }
    }).collect();
    let result = rows.iter().try_fold(0., |n, r| Some(n + r.result?));
    Past { decks: rows.iter().map(|r| r.decks).sum(), text: text(result), result, rows }
}
/// A saved session as it was, what it should have given by today's prices.
pub fn opened(r: &Record, all: &[Record], now: &Prices, filter: Filter, money: Money) -> Summary {
    let then = Then::new(r, now);
    let got = totals(&r.draws, &then, None, None, &|_| false, &r.edits).got;
    // Its own prices tell of the cards it drew only.
    let price = |n: &str| then.price(n).or_else(|| now.price(n));
    let luck = luck(r.draws.len(), got, &r.id, price, own(all.iter().filter(|o| o.id != r.id), price));
    summary(&r.draws, &then, r.deck_chaos, filter, &r.edits, luck, money)
}
