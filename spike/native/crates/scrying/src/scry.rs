//! What a scry is worth. A Scrying Orb names a map; used on a map on the Atlas, that
//! map's own divination cards become the named map's (poedb, Map Scrying). Only
//! non-unique maps with bonus objectives can be scried, to or from. So it adds, for each
//! map run, the cards a map drops times how much more one of the named map's is worth.
use serde_json::{Value, json};
use std::cmp::Ordering;
use woke_base::names::by_name;
use woke_net::js;
use woke_net::prices::cards::CardDrops;

/// "Necropolis Map" as its area is named, which is how poe.ninja names its orb.
pub fn label(map: &str) -> &str { map.strip_suffix(" Map").unwrap_or(map) }

/// The maps an orb can name, by name. `can`: the trade site has an orb of it, which guardian
/// maps, Vaal Temple and a few others have none of.
pub fn scryable(drops: &CardDrops, can: impl Fn(&str) -> bool) -> Vec<String> {
    let mut all: Vec<String> = drops.maps().filter(|(n, tier)| *tier > 0 && n.ends_with(" Map") && can(n)).map(|(n, _)| n.into()).collect();
    all.sort_by(|a, b| by_name(a, b));
    all
}

#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub name: String,
    /// About one in so many of the map's own cards.
    pub one_in: f64,
    pub price: Option<f64>,
    /// What it adds to one card drop.
    pub adds: Option<f64>,
}
/// A map's own cards, the one that adds most first.
pub fn cards(drops: &CardDrops, map: &str, price: impl Fn(&str) -> Option<f64>) -> Vec<Card> {
    let (pool, total) = drops.pool(map);
    let mut all: Vec<Card> = pool.into_iter().map(|(name, weight)| {
        let price = price(name);
        Card { name: name.into(), one_in: js::round(total / weight).max(1.), price, adds: price.map(|p| p * weight / total) }
    }).collect();
    all.sort_by(|a, b| b.adds.unwrap_or(-1.).total_cmp(&a.adds.unwrap_or(-1.)).then(a.one_in.total_cmp(&b.one_in)));
    all
}
/// What one of the map's own cards is worth on average; one with no price counts as nothing. None: none has one.
pub fn value(drops: &CardDrops, map: &str, price: impl Fn(&str) -> Option<f64>) -> Option<f64> {
    let (pool, total) = drops.pool(map);
    let mut priced = pool.into_iter().filter_map(|(n, w)| Some(price(n)? * w)).peekable();
    priced.peek()?;
    Some(priced.sum::<f64>() / total)
}
/// What the cards of the map you run make in one run; every gain is over this. 0 with none set,
/// None when none of its cards has a price.
pub fn baseline(drops: &CardDrops, from: Option<&str>, price: impl Fn(&str) -> Option<f64>, cards: f64) -> Option<f64> {
    from.map_or(Some(0.), |m| value(drops, m, price)).map(|v| v * cards.max(0.))
}

/// What an orb costs, in chaos.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quote {
    pub chaos: f64,
    /// On trade; none for poe.ninja's.
    pub listings: f64,
    pub ninja: bool,
    /// When it was looked up on trade.
    pub at: f64,
}
/// poe.ninja's first, trade's only for a map it has no price of.
pub fn quote(ninja: Option<f64>, trade: impl FnOnce() -> Option<Quote>) -> Option<Quote> {
    ninja.filter(|c| *c > 0.).map(|chaos| Quote { chaos, listings: 0., ninja: true, at: 0. }).or_else(trade)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub map: String,
    pub tier: u32,
    /// One of the map's own cards on average.
    pub value: Option<f64>,
    /// For each map run, over the map you scry from. None: no card of it has a price.
    pub gain: Option<f64>,
    pub orb: Option<Quote>,
    /// Maps until the orb is paid for. None: no price, or it never is.
    pub payback: Option<f64>,
    pub cards: Vec<Card>,
}
impl Row {
    /// The card that adds most.
    pub fn top(&self) -> Option<&Card> { self.cards.first().filter(|c| c.adds.is_some()) }
    /// Its chip in the list: none until the orb is priced.
    pub fn pays_back(&self) -> Option<String> { self.orb.map(|_| self.payback.map_or("never".into(), maps)) }
}
pub fn maps(n: f64) -> String { format!("{} {}", js::num(n), if n == 1. { "map" } else { "maps" }) }

/// Every map of `all` but the one you run.
pub fn rows(drops: &CardDrops, all: &[String], price: impl Fn(&str) -> Option<f64>, per_map: f64, from: Option<&str>, orb: impl Fn(&str) -> Option<Quote>) -> Vec<Row> {
    let per_map = per_map.max(0.);
    let base = from.and_then(|m| value(drops, m, &price)).unwrap_or(0.);
    let tier = |map: &str| drops.maps().find(|m| m.0 == map).map_or(0, |m| m.1);
    all.iter().filter(|m| Some(m.as_str()) != from).map(|map| {
        let value = value(drops, map, &price);
        let gain = value.map(|v| per_map * (v - base));
        let orb = orb(map);
        let payback = orb.zip(gain).filter(|(_, g)| *g > 0.).map(|(o, g)| (o.chaos / g).ceil().max(1.));
        Row { map: map.clone(), tier: tier(map), value, gain, orb, payback, cards: cards(drops, map, &price) }
    }).collect()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort { #[default] Gain, Payback }
/// The rows by what they are worth, as their places in the list given.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ranked { pub good: Vec<usize>, /** No gain, or a loss. */ pub losing: Vec<usize>, /** No card prices. */ pub no_data: Vec<usize> }
pub fn rank(rows: &[Row], sort: Sort) -> Ranked {
    let gain = |i: &usize| rows[*i].gain.unwrap_or(0.);
    let less = |a: f64, b: f64| a.partial_cmp(&b).unwrap_or(Ordering::Equal);
    let (mut priced, no_data): (Vec<usize>, Vec<usize>) = (0..rows.len()).partition(|i| rows[*i].gain.is_some());
    // The ones that pay back soonest; those with no price of their orb go by gain after them.
    let pays = |i: &usize| if sort == Sort::Payback { rows[*i].payback.unwrap_or(f64::INFINITY) } else { 0. };
    priced.sort_by(|a, b| less(pays(a), pays(b)).then_with(|| less(gain(b), gain(a))));
    let (good, losing) = priced.into_iter().partition(|i| gain(i) > 0.);
    Ranked { good, losing, no_data }
}

/// How many cards a map may be said to drop. One saved that isn't among them stays offered.
pub fn steps(now: f64) -> Vec<f64> {
    let mut all = vec![1., 1.5, 2., 2.5, 3., 3.5, 4., 4.5, 5., 5.5, 6., 7., 8., 10., 12., 15., 20.];
    if !all.contains(&now) && now > 0. { all.push(now) }
    all.sort_by(f64::total_cmp);
    all
}
pub fn cards_label(n: f64) -> String { format!("{} {}", js::locale(n), if n == 1. { "card" } else { "cards" }) }

/// The trade site's search for a map's orb, cheapest first. `area`: the site's id of the map's area.
pub fn trade_query(area: &str) -> Value {
    json!({ "query": { "status": { "option": "securable" }, "type": { "discriminator": "scrying_orb", "option": area }, "stats": [] }, "sort": { "price": "asc" } })
}
