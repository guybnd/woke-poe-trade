//! Divination cards: where each drops (card-drops.ts), what a full set gives
//! (card-tip-extras.ts, reward-price.ts), and whether a Stacked Deck is worth
//! opening (stacked-decks/deck.ts).

use super::book::{PriceBook, Query, Row, is_runic_base};
use super::trust::{CardChances, Category, held_price, with_drop_rate};
use super::units::Rates;
use super::variable::is_variable;
use crate::js;
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};

// ---- a card's price, as the lists count it ----

/// poe.ninja's, or the usual price when it looks fake; `None` for nothing.
pub fn card_price(book: &PriceBook, chances: Option<&CardChances>, name: &str) -> Option<f64> {
    let row = book.find(&Query::new("DIVINATION_CARD", name, None))?.row;
    let held = held_price(&row, book.feed_days(), Category::Cards, false);
    match with_drop_rate(row.chaos, held, chances.map_or(0., |c| c.chance(name)), book.deck_price()) {
        Some(h) => h.chaos,
        None => Some(row.chaos),
    }
}

// ---- drops ----

#[derive(Debug, Clone, Default, Deserialize)]
struct Drop {
    #[serde(default)]
    m: Vec<String>,
    #[serde(default)]
    s: Vec<String>,
    /// The lowest area level.
    l: Option<u32>,
    w: Option<f64>,
    x: Option<u8>,
}
/// public/data/card-drops.json, from the community Divcord sheet.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct CardDrops { maps: HashMap<String, u32>, /** By name, as in the file: sums come out alike to the last bit. */ cards: BTreeMap<String, Drop> }

#[derive(Debug, Clone, PartialEq)]
pub struct DropMap {
    pub name: String,
    pub tier: Option<u32>,
    /// About one in this many of the map's own cards is this one.
    pub one_in: Option<f64>,
}
impl DropMap {
    pub fn label(&self) -> &str { self.name.strip_suffix(" Map").unwrap_or(&self.name) }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DropFacts {
    /// Likeliest first.
    pub maps: Vec<DropMap>,
    pub other: Vec<String>,
    /// One in this many Stacked Decks.
    pub one_in: Option<f64>,
    pub level: Option<u32>,
    pub disabled: bool,
}

impl CardDrops {
    /// A map's cards with a drop weight, and the weights' total.
    pub fn pool(&self, map: &str) -> (BTreeMap<&str, f64>, f64) {
        let cards: BTreeMap<&str, f64> = self.cards.iter().filter(|(_, e)| e.x.is_none() && e.m.iter().any(|m| m == map))
            .filter_map(|(n, e)| Some((n.as_str(), 1. / e.w.filter(|w| *w > 0.)?))).collect();
        let total = cards.values().sum();
        (cards, total)
    }
    /// Every map with its tier; 0 is a unique one.
    pub fn maps(&self) -> impl Iterator<Item = (&str, u32)> { self.maps.iter().map(|(n, t)| (n.as_str(), *t)) }
    fn tier(&self, map: &str) -> Option<u32> { self.maps.get(map).copied().filter(|t| *t > 0) }

    pub fn facts(&self, card: &str) -> Option<DropFacts> {
        let e = self.cards.get(card)?;
        let mut maps: Vec<DropMap> = e.m.iter().map(|m| {
            let (cards, total) = self.pool(m);
            DropMap { name: m.clone(), tier: self.tier(m), one_in: cards.get(card).map(|w| js::round(total / w).max(1.)) }
        }).collect();
        maps.sort_by(|a, b| a.one_in.unwrap_or(f64::INFINITY).total_cmp(&b.one_in.unwrap_or(f64::INFINITY)));
        Some(DropFacts { maps, other: e.s.clone(), one_in: e.w.filter(|w| *w > 0.), level: e.l.filter(|l| *l > 0), disabled: e.x.is_some() })
    }

    /// Every map with cards of its own.
    pub fn with_cards(&self) -> impl Iterator<Item = &str> { self.maps.keys().map(|m| &**m).filter(|m| self.on(m).next().is_some()) }
    fn on(&self, map: &str) -> impl Iterator<Item = &str> { self.cards.iter().filter(move |(_, e)| e.x.is_none() && e.m.iter().any(|m| m == map)).map(|(n, _)| &**n) }
    pub fn of_map(&self, map: &str, price: impl Fn(&str) -> Option<f64>) -> MapCards {
        let (pool, total) = self.pool(map);
        let mut cards: Vec<(String, Option<f64>, Option<f64>)> = self.on(map).map(|n| (n.into(), price(n), pool.get(n).map(|w| js::round(total / w).max(1.)))).collect();
        cards.sort_by(|a, b| b.1.unwrap_or(-1.).total_cmp(&a.1.unwrap_or(-1.)).then_with(|| a.0.cmp(&b.0)));
        let priced: Vec<f64> = cards.iter().filter_map(|(n, p, _)| Some((*p)? * pool.get(&**n)?)).collect();
        MapCards { tier: self.tier(map), average: (!priced.is_empty()).then(|| priced.iter().sum::<f64>() / total), cards }
    }
    /// The map's tooltip.
    pub fn map_tip(&self, map: &str, price: impl Fn(&str) -> Option<f64>, format: impl Fn(f64) -> String) -> MapTip {
        let m = self.of_map(map, price);
        MapTip { name: map.into(), tier: m.tier, average: m.average.map(&format), cards: m.cards.into_iter().map(|(name, p, n)| MapCard { name, price: p.map(&format), one_in: n.map(one_in_text) }).collect() }
    }
}

/// A map's cards, priciest first (price, and about one in how many of its own), and what one is worth on average.
#[derive(Debug, Clone, PartialEq)]
pub struct MapCards { pub tier: Option<u32>, pub cards: Vec<(String, Option<f64>, Option<f64>)>, pub average: Option<f64> }
#[derive(Debug, Clone, PartialEq)]
pub struct MapCard { pub name: String, pub price: Option<String>, pub one_in: Option<String> }
#[derive(Debug, Clone, PartialEq)]
pub struct MapTip { pub name: String, pub tier: Option<u32>, pub cards: Vec<MapCard>, pub average: Option<String> }

/// "1 in 12", "1 in 4,300", "1 in 121k", "1 in 1.2M".
pub fn one_in_text(n: f64) -> String {
    if n < 10_000. { return format!("1 in {}", js::locale(n)) }
    let k = js::round(n / 1000.);
    if k < 1000. { return format!("1 in {k}k") }
    format!("1 in {}M", js::to_fixed(n / 1_000_000., 1).trim_end_matches(".0"))
}
pub fn rarity_words(one_in: f64) -> String {
    format!("About {} Stacked Decks gives this card. Each deck draws one card by drop weight, the same odds as a card dropping anywhere (the Prohibited Library's research)", one_in_text(one_in))
}

// ---- the full set ----

/// A card in tips/items.json: what the set gives in the game's markup, and its size.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CardText { #[serde(default)] pub d: Option<String>, #[serde(default)] pub n: Option<f64>, /** How it's used. */ #[serde(default)] pub u: Option<String> }

#[derive(Debug, Clone, PartialEq)]
pub struct Reward { pub name: String, pub ns: &'static str, pub count: f64, pub corrupted: bool }

/// "<tag>{text}" as the tag and its text.
fn tagged(line: &str) -> Option<(&str, &str)> {
    line.strip_prefix('<')?.strip_suffix('}')?.split_once(">{").filter(|(_, t)| !t.is_empty())
}
/// The one thing a card gives that has a price: a unique, currency, or another card.
pub fn reward(markup: &str) -> Option<Reward> {
    let mut lines = markup.split('\n').map(|l| l.trim_end_matches('\r'));
    let (tag, name) = tagged(lines.next()?)?;
    let rest: Vec<&str> = lines.collect();
    let one = |ns| Reward { name: name.into(), ns, count: 1., corrupted: false };
    match tag {
        // A level, links or an influence make it something else than the plain unique.
        "uniqueitem" => rest.iter().all(|l| *l == "<corrupted>{Corrupted}").then(|| Reward { corrupted: !rest.is_empty(), ..one("UNIQUE") }),
        _ if !rest.is_empty() => None,
        "divination" => Some(one("DIVINATION_CARD")),
        "currencyitem" => {
            let stack = name.split_once("x ").and_then(|(n, of)| Some((n.replace(',', "").parse::<f64>().ok()?, of)));
            Some(match stack { Some((count, of)) => Reward { name: of.into(), count, ..one("ITEM") }, None => one("ITEM") })
        }
        _ => None,
    }
}

/// What the reward is worth, and why that is an estimate.
pub fn reward_price(book: &PriceBook, chances: Option<&CardChances>, r: &Reward) -> Option<(f64, Option<String>)> {
    if r.ns == "DIVINATION_CARD" { return card_price(book, chances, &r.name).filter(|c| *c > 0.).map(|c| (c, None)) }
    let days = book.feed_days();
    let counted = |row: &Row, category| held_price(row, days, category, false).map_or(Some(row.chaos), |h| h.chaos);
    if r.ns != "UNIQUE" {
        let row = book.by_name(r.ns, &r.name)?;
        return counted(&row, Category::Other).filter(|c| *c > 0.).map(|c| (c, None));
    }
    // Priced unidentified, which a card's isn't.
    if is_variable(&r.name, false) { return None }
    let variants = book.variants(r.ns, &r.name);
    let own_base = variants.iter().any(|v| !v.variant.as_deref().is_some_and(is_runic_base));
    let rows: Vec<(Option<String>, f64)> = book.find(&Query::new(r.ns, &r.name, None)).map(|f| f.row).into_iter()
        .chain(variants.into_iter().filter(|v| !own_base || !v.variant.as_deref().is_some_and(is_runic_base)))
        .filter_map(|row| Some((row.variant.clone().filter(|v| !v.is_empty()), counted(&row, Category::Gear)?)))
        .filter(|(v, c)| *c > 0. && v.as_deref() != Some("Relic")).collect();
    let linked = |v: &Option<String>| v.as_deref().is_some_and(|v| v.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| matches!(w.as_bytes(), [d, b'L'] if d.is_ascii_digit())));
    let plain: Vec<_> = rows.iter().filter(|(v, _)| !linked(v)).cloned().collect();
    let usable = if plain.is_empty() { rows } else { plain };
    let mut notes = vec![];
    let chaos = match (usable.iter().find(|r| r.0.is_none()), &usable[..]) {
        (Some(own), _) => own.1,
        (None, []) => return None,
        (None, [one]) => one.1,
        (None, all) => {
            // The card gives a random one: a Mageblood of 2 to 5 flasks.
            let kinds: Vec<&str> = all.iter().filter_map(|r| r.0.as_deref()).collect();
            notes.push(format!("The average of its {} kinds on poe.ninja ({}): the card gives a random one", all.len(), kinds.join("; ")));
            all.iter().map(|r| r.1).sum::<f64>() / all.len() as f64
        }
    };
    if r.corrupted { notes.push("Corrupted: priced as a clean copy".into()) }
    Some((chaos, (!notes.is_empty()).then(|| notes.join(". "))))
}

/// The instant card's sum: "8 cards 7200 c · reward 9000 c +25%".
#[derive(Debug, Clone, PartialEq)]
pub struct SetSum { pub set: String, pub reward: Option<String>, pub approx: Option<String>, /** Its text, and whether it's a gain. */ pub gain: Option<(String, bool)> }

pub fn set_sum(n: f64, each: Option<f64>, reward: Option<(f64, Option<String>)>, rates: &Rates) -> Option<SetSum> {
    let set = each.filter(|c| *c > 0.)? * n;
    let approx = reward.as_ref().and_then(|r| r.1.clone());
    let about = if approx.is_some() { "~" } else { "" };
    let gain = reward.as_ref().map(|(chaos, _)| {
        let pct = js::round((chaos / set - 1.) * 100.);
        if pct == 0. { return (format!("{about}even"), true) }
        (format!("{about}{}{}%", if pct > 0. { "+" } else { "\u{2212}" }, js::num(pct.abs())), pct > 0.)
    });
    Some(SetSum { set: rates.price(set), reward: reward.map(|(c, _)| format!("{about}{}", rates.price(c))), approx, gain })
}

// ---- Stacked Decks ----

pub const STACKED_DECK: &str = "Stacked Deck";
const MIN_OWN_DECKS: f64 = 100.;

/// A saved session of the deck tracker: its file has more.
#[derive(Debug, Clone, Deserialize)]
pub struct DeckSession { pub decks: f64, pub cards: Vec<DeckCard> }
#[derive(Debug, Clone, Deserialize)]
pub struct DeckCard { pub name: String, pub qty: f64 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeckCall { Open, /** Only with a lucky hit. */ Luck, Sell }

/// What a deck gives you at today's prices, with and without your luckiest 1%.
pub fn own_average(sessions: &[DeckSession], price: impl Fn(&str) -> Option<f64>) -> Option<(f64, f64, f64)> {
    let mut counts: Vec<(&str, f64)> = vec![];
    for c in sessions.iter().flat_map(|s| &s.cards) {
        match counts.iter_mut().find(|n| n.0 == c.name) { Some(n) => n.1 += c.qty, None => counts.push((&c.name, c.qty)) }
    }
    let decks: f64 = sessions.iter().map(|s| s.decks).sum();
    if decks <= 0. { return None }
    let mut values: Vec<(f64, f64)> = counts.into_iter().map(|(n, qty)| (price(n).unwrap_or(0.), qty)).collect();
    values.sort_by(|a, b| b.0.total_cmp(&a.0));
    let total: f64 = values.iter().map(|v| v.0 * v.1).sum();
    let trim = (decks * 0.01).ceil().max(1.);
    let trim = if trim >= decks { decks - 1. } else { trim };
    let (mut trimmed, mut left) = (total, trim);
    for (each, qty) in values {
        let take = left.min(qty);
        trimmed -= each * take;
        left -= take;
        if left <= 0. { break }
    }
    Some((decks, total / decks, if decks > trim { trimmed / (decks - trim) } else { total / decks }))
}

/// The chip on a Stacked Deck: what opening gives, and its hover.
pub fn deck_verdict(book: &PriceBook, chances: &CardChances, sessions: &[DeckSession], rates: &Rates) -> Option<(DeckCall, String, String)> {
    let deck = book.find(&Query::item(STACKED_DECK))?.row.chaos;
    let price = |name: &str| card_price(book, Some(chances), name);
    let money = |c| rates.price(c);
    if let Some((decks, each, trimmed)) = own_average(sessions, price).filter(|o| o.0 >= MIN_OWN_DECKS) {
        let call = if trimmed > deck { DeckCall::Open } else if each > deck { DeckCall::Luck } else { DeckCall::Sell };
        let luck = if call == DeckCall::Luck { " Opening only pays with a lucky hit." } else { "" };
        return Some((call, format!("Your opens: {} avg", money(each)), format!(
            "Your {} decks give {} each at today's prices ({} without your luckiest 1%). A deck sells for {}.{luck}", js::locale(decks), money(each), money(trimmed), money(deck))));
    }
    let each = chances.average(price)?;
    Some((if each > deck { DeckCall::Open } else { DeckCall::Sell }, format!("Drop rates: ~{} avg", money(each)), format!(
        "About {} a deck by card drop rates, a little low. Sells for {}. Uses your own average after {MIN_OWN_DECKS} decks.\nWeights: Prohibited Library", money(each), money(deck))))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drops() -> CardDrops {
        serde_json::from_str(r#"{"maps":{"Waste Pool Map":13,"Hall Map":0},"cards":{"A":{"m":["Hall Map","Waste Pool Map"],"w":100},"B":{"m":["Hall Map"],"w":10},"C":{"m":["Waste Pool Map"],"w":100,"s":["Boss"]},"D":{"x":1}}}"#).unwrap()
    }

    #[test]
    fn likeliest_map_first() {
        let f = drops().facts("A").unwrap();
        assert_eq!(f.maps.iter().map(|m| (m.label(), m.tier, m.one_in)).collect::<Vec<_>>(), [("Waste Pool", Some(13), Some(2.)), ("Hall", None, Some(11.))]);
        assert!(drops().facts("D").unwrap().disabled && drops().facts("Z").is_none());
        let tip = drops().map_tip("Waste Pool Map", |n| (n == "C").then_some(50.), |c| format!("{c} c"));
        assert_eq!(tip.cards.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["C", "A"]);
        assert_eq!(tip.average.as_deref(), Some("25 c"));
        assert_eq!([12., 4300., 120_689., 1_240_000., 2_000_000.].map(one_in_text), ["1 in 12", "1 in 4,300", "1 in 121k", "1 in 1.2M", "1 in 2M"]);
    }

    #[test]
    fn what_a_set_gives() {
        let of = |m: &str| reward(m).map(|r| (r.name, r.ns, r.count, r.corrupted));
        assert_eq!(of("<uniqueitem>{Headhunter}"), Some(("Headhunter".into(), "UNIQUE", 1., false)));
        assert_eq!(of("<uniqueitem>{Headhunter}\r\n<corrupted>{Corrupted}"), Some(("Headhunter".into(), "UNIQUE", 1., true)));
        assert_eq!(of("<currencyitem>{1,000x Chaos Orb}"), Some(("Chaos Orb".into(), "ITEM", 1000., false)));
        assert_eq!(of("<gemitem>{Level 21 Fireball}"), None);
        assert_eq!(of("<uniqueitem>{Tabula Rasa}\n<default>{Item Level:} <normal>{100}"), None);
        let rates = Rates { divine: Some(200.), ..Rates::default() };
        let sum = set_sum(8., Some(10.), Some((90., Some("why".into()))), &rates).unwrap();
        assert_eq!((sum.set.as_str(), sum.reward.as_deref(), sum.gain), ("80 c", Some("~90 c"), Some(("~+13%".into(), true))));
        assert!(set_sum(8., None, None, &rates).is_none());
    }

    #[test]
    fn your_decks_without_the_luckiest() {
        let s = [DeckSession { decks: 200., cards: vec![DeckCard { name: "Lucky".into(), qty: 1. }, DeckCard { name: "Usual".into(), qty: 199. }] }];
        let own = own_average(&s, |n| Some(if n == "Lucky" { 1000. } else { 1. })).unwrap();
        assert_eq!((own.0, own.1), (200., 1199. / 200.));
        assert!((own.2 - 1.).abs() < 1e-9);
    }
}
