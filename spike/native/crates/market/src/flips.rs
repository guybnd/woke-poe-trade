//! What a flip is worth: some items in, a random one of their family back.
//! Recipes and costs are poewiki.net's (vendor recipe system, Harvest crafting).
use crate::flip_weights::*;
use serde_json::Value;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};
use woke_base::num::median;
use woke_net::prices::list::List;
use woke_net::related::locale_cmp;

pub const LIFEFORCE: f64 = 30.;
/// Under so much chaos traded a day, a price means nothing.
pub const UNTRADED: f64 = 1.;
pub const JACKPOT: f64 = 200.;
/// Traded a day; one scale for every family, so a word means the same on each tab.
pub const SUPPLY_HIGH: f64 = 100.;
pub const SUPPLY_MEDIUM: f64 = 20.;
/// Under this, a profit is rounding noise in the sums.
const NOISE: f64 = 1e-6;
/// A rare item is cheap under this part of a typical rare one.
const CHEAP: f64 = 1. / 3.;
/// In a tier upgrade and in a tribe's recipe.
const THREE: f64 = 3.;

/// Biggest first, or as `||` goes on after a difference of 0 in the page.
fn down(a: f64, b: f64) -> Ordering { b.partial_cmp(&a).unwrap_or(Ordering::Equal) }
fn up(a: f64, b: f64) -> Ordering { down(b, a) }

// ---- The families ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How { Vendor, Harvest(/** Its lifeforce. */ &'static str), Upgrade, Tribe }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Method { pub how: How, pub label: &'static str, pub inputs: f64, /** The result is never what was put in. */ pub other: bool }
impl Method {
    /// As it's saved.
    pub fn id(&self) -> &'static str { match self.how { How::Vendor => "vendor", How::Harvest(_) => "harvest", How::Upgrade => "upgrade", How::Tribe => "tribe" } }
    pub fn lifeforce(&self) -> Option<String> { if let How::Harvest(colour) = self.how { Some(format!("{colour} Crystallised Lifeforce")) } else { None } }
}
const fn vendor(other: bool) -> Method { Method { how: How::Vendor, label: "Vendor 3 for 1", inputs: THREE, other } }
const fn harvest(colour: &'static str) -> Method { Method { how: How::Harvest(colour), label: "Harvest reroll", inputs: 1., other: true } }
const UPGRADE: Method = Method { how: How::Upgrade, label: "Vendor up a tier", inputs: THREE, other: false };
const TRIBE: Method = Method { how: How::Tribe, label: "Vendor 3 of a tribe for 1", inputs: THREE, other: false };

#[derive(Debug)]
pub struct Family {
    pub id: &'static str,
    pub label: &'static str,
    /// "orb": "9 orbs worth rerolling".
    pub noun: &'static str,
    /// poe.ninja's category, and its page of what is traded.
    pub kind: &'static str,
    pub methods: &'static [Method],
    weights: &'static [(&'static str, f64)],
    /// Those with no measured weight take the average of the rest.
    guess: bool,
    /// The chance at or under which an item counts as rare.
    pub rare: Option<f64>,
    /// Where the weights come from, and the same in a few words.
    pub source: &'static str,
    pub short: &'static str,
    pub low_confidence: Option<&'static str>,
    /// Nobody measured the odds: only the worst and best result, until the player sets weights.
    pub unmeasured: bool,
    /// Opens to a random one of the family.
    pub opener: Option<&'static str>,
}
impl PartialEq for Family { fn eq(&self, o: &Family) -> bool { self.id == o.id } }

const NONE: Family = Family { id: "", label: "", noun: "", kind: "", methods: &[], weights: &[], guess: false, rare: None, source: "", short: "", low_confidence: None, unmeasured: false, opener: None };
pub static FAMILIES: [Family; 8] = [
    Family {
        id: "threads", label: "Threads", noun: "thread", kind: "Thread", methods: &[vendor(true)], unmeasured: true, short: "None measured", opener: Some("Frayed Thread"),
        source: "Weights: none measured yet, so every Thread counts as equally likely.",
        low_confidence: Some("Low confidence: no measured weights yet, so the average leans on your own weights from Settings."), ..NONE
    },
    // The recipe says only "random", so the same type can come back.
    Family { id: "catalysts", label: "Catalysts", noun: "catalyst", kind: "Currency", methods: &[vendor(false), harvest("Vivid")], weights: CATALYST_WEIGHTS, short: "PoeData 3.25", source: "Weights: PoeData.dev, 6 datasets, version 3.25.", ..NONE },
    Family {
        id: "delirium", label: "Delirium", noun: "orb", kind: "DeliriumOrb", methods: &[harvest("Primal")], weights: DELIRIUM_WEIGHTS, guess: true, short: "PoeData 3.22",
        source: "Weights: PoeData.dev, 5 datasets, version 3.22, cut to the 11 orbs that drop in 3.30. Threaded is the renamed Skittering, with its weight.", ..NONE
    },
    Family { id: "fossils", label: "Fossils", noun: "fossil", kind: "Fossil", methods: &[harvest("Wild")], weights: FOSSIL_WEIGHTS, rare: Some(0.005), short: "PoeData 3.19", source: "Weights: PoeData.dev, 9 datasets, version 3.19.", ..NONE },
    Family {
        id: "essences", label: "Essences", noun: "essence", kind: "Essence", methods: &[harvest("Primal"), UPGRADE], weights: DEAFENING_ESSENCE_WEIGHTS, short: "PoeData 3.20",
        source: "Rerolls keep the tier, so only Deafening is priced. Weights: PoeData.dev, 1 dataset, version 3.20. That sample rerolled Doubt, so Doubt uses the average weight.", ..NONE
    },
    Family { id: "oils", label: "Oils", noun: "oil", kind: "Oil", methods: &[UPGRADE], short: "The result is known, so no weights are involved", source: "The result is known, so no weights are involved. Harvest oil rerolls are left out: there are no public colour weights.", ..NONE },
    Family {
        id: "runegrafts", label: "Runegrafts", noun: "runegraft", kind: "Runegraft", methods: &[vendor(false)], weights: RUNEGRAFT_WEIGHTS, guess: true, short: "PoeData 3.27", source: "Weights: PoeData.dev, 1 dataset, version 3.27.",
        low_confidence: Some("Low confidence: thin trading, one sample, and much of the average rests on a few very expensive results."), ..NONE
    },
    Family {
        id: "tattoos", label: "Tattoos", noun: "tattoo", kind: "Tattoo", methods: &[TRIBE], short: "None measured", source: "Weights: none measured yet, so every Tattoo of a tribe counts as equally likely.",
        low_confidence: Some("No one has measured the odds, so the average counts every Tattoo of the tribe as equally likely. Set your own weights in Settings."), ..NONE
    },
];
/// Instead of an average, here and in Ctrl + Space.
pub const RANGE_NOTE: &str = "No one has measured the odds yet, so this shows the worst and best result, not an average. Set your own weights in Settings for one.";

/// Stopped dropping in 3.30: priced in Standard, but no reroll gives them.
const RETIRED: [&str; 12] = ["Abyssal", "Challenging", "Foreboding", "Fossilised", "Fragmented", "Imperial", "Kalguuran", "Obscured", "Portentous", "Primal", "Skittering", "Timeless"];
const OILS: [&str; 13] = ["Clear", "Sepia", "Amber", "Verdant", "Teal", "Azure", "Indigo", "Violet", "Crimson", "Black", "Opalescent", "Silver", "Golden"];
const TIERS: [&str; 7] = ["Whispering", "Muttering", "Weeping", "Wailing", "Screaming", "Shrieking", "Deafening"];
/// The one the essence sample rerolled, so it never came up. Hysteria,
/// Insanity, Horror and Delirium have no tier: neither flip can give them.
const DOUBT: &str = "Deafening Essence of Doubt";
static DOUBT_WEIGHT: LazyLock<f64> = LazyLock::new(|| DEAFENING_ESSENCE_WEIGHTS.iter().fold(0., |n, w| n + w.1) / DEAFENING_ESSENCE_WEIGHTS.len() as f64);

/// The tribe of a Tattoo; Journey, Honoured, Loyalty and the rest have none.
pub fn tribe(name: &str) -> Option<&'static str> {
    let (word, _) = name.strip_prefix("Tattoo of the ")?.split_once(' ')?;
    TRIBES.iter().map(|t| t.0).find(|t| *t == word)
}
/// Its rare-art Tattoo, whose picture stands for the tribe.
pub fn tribe_icon(tribe: &str) -> String { format!("Tattoo of the {tribe} Makanga") }
fn of_tribe(tribe: &str) -> impl Iterator<Item = String> { TRIBES.iter().find(|t| t.0 == tribe).into_iter().flat_map(move |t| t.1.iter().map(move |r| format!("Tattoo of the {} {r}", t.0))) }

impl Family {
    pub fn of(id: &str) -> Option<&'static Family> { FAMILIES.iter().find(|f| f.id == id) }
    pub fn has(&self, name: &str) -> bool {
        match self.id {
            "threads" => name.ends_with(" Thread") && name != "Frayed Thread",
            "catalysts" => name.ends_with(" Catalyst") && !["Tainted ", "Sinistral ", "Dextral "].iter().any(|p| name.starts_with(p)),
            "delirium" => name.strip_suffix(" Delirium Orb").is_some_and(|n| !RETIRED.contains(&n)),
            "fossils" => name.ends_with(" Fossil"),
            "essences" => name.contains("Essence of "),
            "oils" => name.ends_with(" Oil"),
            "runegrafts" => name.starts_with("Runegraft of "),
            _ => tribe(name).is_some(),
        }
    }
    /// A flip can give it.
    fn gives(&self, name: &str) -> bool { self.id != "essences" || name.starts_with("Deafening ") }
    /// From the lowest tier up.
    fn chains(&self) -> Vec<Vec<String>> {
        match self.id {
            "oils" => vec![OILS.iter().map(|t| format!("{t} Oil")).collect()],
            "essences" => self.weights.iter().map(|w| w.0).chain([DOUBT]).filter_map(|n| n.strip_prefix("Deafening ")).map(|n| TIERS.iter().map(|t| format!("{t} {n}")).collect()).collect(),
            _ => vec![],
        }
    }
    fn measured(&self, name: &str) -> Option<(f64, Source)> {
        if matches!(self.id, "threads" | "tattoos") { return Some((1., Source::Guess)) }
        if self.id == "essences" && name == DOUBT { return Some((*DOUBT_WEIGHT, Source::Guess)) }
        self.weights.iter().find(|w| w.0 == name).map(|w| (w.1, Source::Sample))
    }
    fn weight(&self, own: &Own, name: &str) -> Option<(f64, Source)> { own.get(name).map(|w| (*w, Source::Yours)).or_else(|| self.measured(name)) }
    /// What one with no weight counts as: the average of the listed ones, which the player's own don't move.
    fn average<'a>(&self, own: &Own, names: impl Iterator<Item = &'a str> + Clone) -> Option<f64> {
        let mean = |of: &dyn Fn(&str) -> Option<f64>| { let (n, sum) = names.clone().filter_map(of).fold((0., 0.), |(n, s), w| (n + 1., s + w)); (n > 0.).then(|| sum / n) };
        mean(&|n| self.measured(n).map(|w| w.0)).or_else(|| mean(&|n| self.weight(own, n).map(|w| w.0)))
    }
    pub fn method(&self, id: &str) -> &'static Method { let all = self.methods; all.iter().find(|m| m.id() == id).unwrap_or(&all[0]) }
    /// Only the range of results is known.
    pub fn range_only(&self, own: &Own) -> bool { self.unmeasured && own.is_empty() }
}

/// The tab says the family, so its rows don't.
pub fn short(name: &str) -> String {
    let n = [" Delirium Orb", " Fossil", " Catalyst", " Thread"].iter().find_map(|s| name.strip_suffix(s)).unwrap_or(name);
    if let Some((tier, of)) = n.split_once(" Essence of ").filter(|t| !t.0.contains(char::is_whitespace) && !t.0.is_empty()) { return format!("{tier} {of}") }
    let n = n.strip_prefix("Runegraft of ").map_or(n, |r| r.strip_prefix("the ").unwrap_or(r));
    n.strip_prefix("Tattoo of the ").unwrap_or(n).to_string()
}

/// The player's own weights of one family; 0: it never comes up.
pub type Own = HashMap<String, f64>;
/// `weights` of the tool's settings, one family's.
pub fn own(weights: &Value, family: &Family) -> Own {
    weights[family.id].as_object().into_iter().flatten().filter_map(|(n, w)| Some((n.clone(), w.as_f64().filter(|w| *w >= 0.)?))).collect()
}

// ---- Prices ----

/// What the flips need of all the prices, each at the price that counts.
#[derive(Clone, Debug, PartialEq)]
pub struct Priced { pub kind: Arc<str>, pub name: Arc<str>, pub chaos: f64 }
pub fn priced(list: &List) -> Vec<Priced> {
    list.counted().filter(|(i, _)| FAMILIES.iter().any(|f| f.kind == &*i.kind) || i.name.ends_with(" Crystallised Lifeforce")).map(|(i, chaos)| Priced { kind: i.kind.clone(), name: i.name.clone(), chaos }).collect()
}

/// Of poe.ninja's exchange: the price in chaos, and the chaos traded in a day.
pub type Feed = Vec<(Arc<str>, f64, f64)>;
/// None when it isn't in chaos any more, or says nothing.
pub fn feed(page: &Value) -> Option<Feed> {
    if page["core"]["primary"] != "chaos" { return None }
    let names: HashMap<&str, &str> = page["items"].as_array()?.iter().filter_map(|i| Some((i["id"].as_str()?, i["name"].as_str()?))).collect();
    let mut out = Feed::new();
    for line in page["lines"].as_array()? {
        let (Some(name), Some(chaos)) = (line["id"].as_str().and_then(|id| names.get(id)), line["primaryValue"].as_f64().filter(|c| *c != 0.)) else { continue };
        let traded = line["volumePrimaryValue"].as_f64().unwrap_or(0.);
        match out.iter_mut().find(|q| &*q.0 == *name) { Some(q) => (q.1, q.2) = (chaos, traded), None => out.push(((*name).into(), chaos, traded)) }
    }
    (!out.is_empty()).then_some(out)
}
/// By category. None: it didn't load.
pub type Feeds = HashMap<&'static str, Option<Arc<Feed>>>;

#[derive(Clone, Debug, PartialEq)]
struct Quote { name: Arc<str>, chaos: f64, /** Chaos a day; none without the exchange's page. */ traded: Option<f64> }
fn is_traded(traded: Option<f64>) -> bool { traded.is_none_or(|t| t >= UNTRADED) }

/// The exchange's prices where there are any: newer, and what the volume refers
/// to. One with none of the family says nothing about its volume.
fn quotes(items: &[Priced], family: &Family, feeds: &Feeds) -> Vec<Quote> {
    let feed: Vec<_> = feeds.get(family.kind).and_then(Option::as_ref).into_iter().flat_map(|f| f.iter()).filter(|q| family.has(&q.0)).collect();
    let mut out: Vec<Quote> = vec![];
    let mut put = |name: &Arc<str>, chaos, traded| match out.iter_mut().find(|q| q.name == *name) { Some(q) => (q.chaos, q.traded) = (chaos, traded), None => out.push(Quote { name: name.clone(), chaos, traded }) };
    for i in items.iter().filter(|i| &*i.kind == family.kind && i.chaos > 0. && family.has(&i.name)) { put(&i.name, i.chaos, (!feed.is_empty()).then_some(0.)) }
    for (name, chaos, traded) in feed { put(name, *chaos, Some(*traded)) }
    out
}
/// Those poe.ninja prices in this league. With no prices at all every family
/// stays, so the window can say what it waits for.
pub fn families(items: &[Priced]) -> Vec<&'static Family> {
    let l: Vec<_> = FAMILIES.iter().filter(|f| items.iter().any(|i| &*i.kind == f.kind && f.has(&i.name))).collect();
    if l.is_empty() { FAMILIES.iter().collect() } else { l }
}
/// Chaos for one craft on one item.
fn craft(method: &Method, per_item: f64, items: &[Priced], feeds: &Feeds) -> Option<f64> {
    let Some(name) = method.lifeforce() else { return Some(0.) };
    let traded = feeds.get("Currency").and_then(Option::as_ref).and_then(|f| f.iter().find(|q| *q.0 == *name)).map(|q| q.1);
    traded.or_else(|| items.iter().find(|i| *i.name == *name).map(|i| i.chaos)).filter(|c| *c != 0.).map(|c| c * per_item.max(0.))
}

// ---- What a flip is worth ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source { Sample, /** Nothing measured it: an average. */ Guess, /** Set in Settings. */ Yours }

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub name: Arc<str>,
    /// What to put in: `name` may say a recipe ("Black to Opalescent Oil").
    pub item: Arc<str>,
    /// Its known result.
    pub into: Option<Arc<str>>,
    pub chaos: f64,
    /// The chance that it's the result, before what is put in is taken out.
    pub share: f64,
    pub source: Source,
    pub traded: Option<f64>,
    /// So many a day this flip could use.
    pub supply: Option<f64>,
    pub profit: f64,
    /// Of each put in: what the window shows.
    pub each: f64,
    /// The most a day's trades could make.
    pub a_day: Option<f64>,
    pub rare: bool,
    /// Exceptionally rare but cheap: it may rise.
    pub rare_cheap: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub rows: Vec<Row>,
    /// Priced, but left out: nobody knows its weight.
    pub unrated: Vec<Arc<str>>,
    /// What a flip gives on average.
    pub value: f64,
    pub typical_rare: Option<f64>,
    /// Lifeforce for one flip.
    pub cost: f64,
    pub inputs: f64,
    /// Of the family's weight, the part on items with no price.
    pub unpriced: f64,
    keep: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Options { /** Lost selling under the listed price, 0 to 1. */ pub discount: f64, /** Flips results again where that pays more. */ pub reroll: bool }

fn model(quotes: &[Quote], options: Options, family: &Family, method: &Method, cost: f64, own: &Own) -> Model {
    let mut pool: Vec<(&Quote, f64, Source)> = vec![];
    let mut unrated: Vec<&Quote> = vec![];
    for q in quotes { match family.weight(own, &q.name) { Some((w, s)) => pool.push((q, w, s)), None => unrated.push(q) } }
    if family.guess && let Some(average) = family.average(own, pool.iter().map(|p| &*p.0.name)) {
        pool.extend(unrated.drain(..).map(|q| (q, average, Source::Guess)));
    }
    let total = pool.iter().fold(0., |n, p| n + p.1);
    let (keep, inputs) = (1. - options.discount, method.inputs);
    let prices: Vec<(f64, f64)> = pool.iter().map(|p| (p.1, p.0.chaos * keep)).collect();
    let floor = (options.reroll && total > 0.).then(|| reroll_worth(&prices, total, inputs, cost));
    let value = match floor { Some(f) => f * inputs + cost, None if total > 0. => prices.iter().fold(0., |n, p| n + p.0 * p.1) / total, None => 0. };
    let worth = |chaos: f64| (chaos * keep).max(floor.unwrap_or(0.));
    let rare = |w: f64| family.rare.is_some_and(|r| w > 0. && w / total <= r);
    let typical_rare = median(&pool.iter().filter(|p| rare(p.1)).map(|p| p.0.chaos).collect::<Vec<_>>());
    let rows = pool.iter().map(|&(q, w, source)| {
        let gives = if !method.other { value } else if total > w { (value * total - w * worth(q.chaos)) / (total - w) } else { 0. };
        let profit = gives - inputs * q.chaos - cost;
        let supply = q.traded.map(|t| t / q.chaos);
        let rare = rare(w);
        Row {
            name: q.name.clone(), item: q.name.clone(), into: None, chaos: q.chaos, share: if total > 0. { w / total } else { 0. }, source, traded: q.traded, supply, profit, each: profit / inputs,
            a_day: supply.map(|s| profit.max(0.) * s / inputs), rare, rare_cheap: rare && typical_rare.is_some_and(|t| q.chaos < t * CHEAP),
        }
    }).collect();
    let all = family.weights.iter().map(|w| *w).chain((family.id == "essences").then(|| (DOUBT, *DOUBT_WEIGHT)));
    let (sum, missing) = all.fold((0., 0.), |(n, m), (name, w)| (n + w, if quotes.iter().any(|q| &*q.name == name) { m } else { m + w }));
    Model { rows, unrated: unrated.iter().map(|q| q.name.clone()).collect(), value, typical_rare, cost, inputs, unpriced: if sum > 0. { missing / sum } else { 0. }, keep }
}
/// What an item is worth put in when results are flipped again wherever that
/// pays: worth = (average result - cost) / inputs, each result at the more of
/// its price and `worth`. The priciest are kept first, so the answer is the
/// first cut-off that agrees with itself.
fn reroll_worth(prices: &[(f64, f64)], total: f64, inputs: f64, cost: f64) -> f64 {
    let mut l = prices.to_vec();
    l.sort_by(|a, b| down(a.1, b.1));
    let (mut kept, mut weight) = (0., 0.);
    for (i, p) in l.iter().enumerate() {
        kept += p.0 * p.1;
        weight += p.0;
        let worth = (kept - cost * total) / (inputs * total - (total - weight));
        if l.get(i + 1).is_none_or(|n| n.1 <= worth) { return worth }
    }
    0.
}

/// 3 of a tier give 1 of the next. It needs buyers of that as well as sellers
/// of this, so the thinner side of the market counts.
fn upgrades(quotes: &[Quote], chains: &[Vec<String>], discount: f64) -> Vec<Row> {
    let of = |name: &str| quotes.iter().find(|q| &*q.name == name);
    chains.iter().flat_map(|c| c.windows(2)).filter_map(|pair| {
        let (from, into) = (of(&pair[0])?, of(&pair[1])?);
        let profit = into.chaos * (1. - discount) - THREE * from.chaos;
        let recipes = from.traded.map(|t| (t / from.chaos / THREE).min(into.traded.map_or(f64::INFINITY, |t| t / into.chaos)));
        Some(Row {
            name: format!("{} to {}", pair[0].split(' ').next().unwrap_or(""), pair[1]).into(), item: from.name.clone(), into: Some(into.name.clone()), chaos: from.chaos, share: 0., source: Source::Sample,
            traded: match (from.traded, into.traded) { (Some(a), Some(b)) => Some(a.min(b)), (a, b) => a.or(b) },
            supply: recipes.map(|r| r * THREE), profit, each: profit / THREE, a_day: recipes.map(|r| profit.max(0.) * r), rare: false, rare_cheap: false,
        })
    }).collect()
}

/// Nobody measured the odds: what one recipe costs against its worst and best result.
#[derive(Clone, Debug, PartialEq)]
pub struct Range { pub name: Arc<str>, pub chaos: f64, pub cost: f64, pub low: (Arc<str>, f64), pub high: (Arc<str>, f64), pub traded: Option<f64> }
fn ranges(quotes: &[Quote], method: &Method, cost: f64, discount: f64, hide: bool) -> Vec<Range> {
    let keep = 1. - discount;
    let mut out: Vec<Range> = quotes.iter().filter(|q| !hide || is_traded(q.traded)).filter_map(|q| {
        // Any priced one can come back, traded or not.
        let mut l = quotes.iter().filter(|o| !method.other || o.name != q.name);
        let first = l.next()?;
        let (low, high) = l.fold((first, first), |(a, b), r| (if r.chaos < a.chaos { r } else { a }, if r.chaos > b.chaos { r } else { b }));
        Some(Range { name: q.name.clone(), chaos: q.chaos, cost: method.inputs * q.chaos + cost, low: (low.name.clone(), low.chaos * keep), high: (high.name.clone(), high.chaos * keep), traded: q.traded })
    }).collect();
    out.sort_by(|a, b| up(a.chaos, b.chaos).then_with(|| locale_cmp(&a.name, &b.name)));
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tattoo { pub name: Arc<str>, pub chaos: f64, pub share: f64, pub traded: Option<f64>, /** It counts at the tribe's cheapest price, so the average is a guess. */ pub unpriced: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct Tribe {
    pub tribe: &'static str,
    pub average: f64,
    /// The priciest first.
    pub tattoos: Vec<Tattoo>,
    /// To put in; none when none trades.
    pub cheapest: Option<Tattoo>,
    pub each: Option<f64>,
    pub supply: Option<f64>,
    /// So many have no price. Never called the best.
    pub unpriced: usize,
}
impl Tribe {
    /// What one makes put in with 2 more like it.
    pub fn each_of(&self, chaos: f64) -> f64 { (self.average - THREE * chaos) / THREE }
    pub fn worth(&self) -> bool { self.unpriced == 0 && self.each.is_some_and(|e| e > 0.) && self.cheapest.is_some() }
}
fn tribes(quotes: &[Quote], discount: f64, family: &Family, own: &Own, hide: bool) -> Vec<Tribe> {
    let keep = 1. - discount;
    let mut there: Vec<&'static str> = vec![];
    for t in quotes.iter().filter_map(|q| tribe(&q.name)) { if !there.contains(&t) { there.push(t) } }
    let mut out: Vec<Tribe> = there.into_iter().map(|tribe| {
        let mut list: Vec<(Arc<str>, Option<&Quote>, f64)> = of_tribe(tribe).map(|n| { let n: Arc<str> = n.into(); (n.clone(), quotes.iter().find(|q| q.name == n), family.weight(own, &n).map_or(1., |w| w.0)) }).collect();
        let floor = list.iter().filter_map(|t| t.1).map(|q| q.chaos).fold(f64::INFINITY, f64::min);
        // All at 0 would leave no result.
        if !list.iter().any(|t| t.2 > 0.) { for t in &mut list { t.2 = 1. } }
        let total = list.iter().fold(0., |n, t| n + t.2);
        let mut tattoos: Vec<Tattoo> = list.into_iter().map(|(name, q, w)| Tattoo { name, chaos: q.map_or(floor, |q| q.chaos), share: w / total, traded: q.and_then(|q| q.traded), unpriced: q.is_none() }).collect();
        tattoos.sort_by(|a, b| down(a.chaos, b.chaos).then_with(|| locale_cmp(&a.name, &b.name)));
        let average = tattoos.iter().fold(0., |n, t| n + t.share * t.chaos * keep);
        let cheapest = tattoos.iter().rfind(|t| !t.unpriced && (!hide || is_traded(t.traded))).cloned();
        Tribe {
            tribe, average, each: cheapest.as_ref().map(|c| (average - THREE * c.chaos) / THREE), supply: cheapest.as_ref().and_then(|c| Some(c.traded? / c.chaos)),
            unpriced: tattoos.iter().filter(|t| t.unpriced).count(), tattoos, cheapest,
        }
    }).collect();
    let each = |t: &Tribe| t.each.unwrap_or(f64::NEG_INFINITY);
    out.sort_by(|a, b| down(each(a), each(b)).then_with(|| down(a.average, b.average)));
    out
}

#[derive(Clone, Debug, PartialEq)]
pub enum Flip {
    Pool(Model),
    /// Unmeasured odds.
    Range(Vec<Range>),
    /// The result is known.
    Upgrade(Vec<Row>),
    Tribes(Vec<Tribe>),
    /// No lifeforce price, so nobody knows what a craft costs.
    NoCost,
    /// Prices, but none this flip can use.
    NoPool,
}
/// How the player set it up, for one family's flip.
#[derive(Clone, Debug, PartialEq)]
pub struct Rules { pub options: Options, pub lifeforce: f64, /** `weights` of the tool's settings. */ pub weights: Value, /** Leaves out what hardly trades. */ pub hide: bool }
impl Default for Rules { fn default() -> Self { Rules { options: Options::default(), lifeforce: LIFEFORCE, weights: Value::Null, hide: true } } }
impl Rules {
    pub fn read(tool: &Value) -> Rules {
        let typed = |v: &Value| v.as_f64().or_else(|| v.as_str()?.trim().parse().ok()).filter(|c| *c > 0.);
        Rules { options: Options { discount: tool["sellDiscount"].as_f64().unwrap_or(0.) / 100., reroll: tool["reroll"] == true }, lifeforce: typed(&tool["lifeforcePerItem"]).unwrap_or(LIFEFORCE), weights: tool["weights"].clone(), hide: tool["hideUntraded"].as_bool().unwrap_or(true) }
    }
}
/// None: the family has no prices.
pub fn price(family: &Family, method: &Method, items: &[Priced], feeds: &Feeds, r: &Rules) -> Option<Flip> {
    let mut all = quotes(items, family, feeds);
    if all.is_empty() { return None }
    let own = own(&r.weights, family);
    Some(match method.how {
        How::Upgrade => Flip::Upgrade(upgrades(&all, &family.chains(), r.options.discount)),
        How::Tribe => Flip::Tribes(tribes(&all, r.options.discount, family, &own, r.hide)),
        How::Vendor | How::Harvest(_) => {
            all.retain(|q| family.gives(&q.name));
            if all.is_empty() { return Some(Flip::NoPool) }
            let Some(cost) = craft(method, r.lifeforce, items, feeds) else { return Some(Flip::NoCost) };
            if family.range_only(&own) { Flip::Range(ranges(&all, method, cost, r.options.discount, r.hide)) } else { Flip::Pool(model(&all, r.options, family, method, cost, &own)) }
        }
    })
}
impl Flip {
    pub fn rows(&self) -> &[Row] { match self { Flip::Pool(m) => &m.rows, Flip::Upgrade(l) => l, _ => &[] } }
    pub fn has_volume(&self) -> bool { self.rows().iter().any(|r| r.traded.is_some()) }
}

/// Worth flipping, the biggest supply of profit first.
pub fn worth(rows: &[Row], hide: bool) -> Vec<Row> {
    let mut l: Vec<Row> = rows.iter().filter(|r| r.profit > NOISE && (!hide || is_traded(r.traded))).cloned().collect();
    l.sort_by(|a, b| down(a.a_day.unwrap_or(0.), b.a_day.unwrap_or(0.)).then_with(|| down(a.profit, b.profit)));
    l
}
#[derive(Clone, Debug, PartialEq)]
pub struct Best { pub family: &'static Family, pub method: &'static Method, pub row: Row }
/// For the dock's card. One without volume ranks by its profit, below any that
/// has it; those with little to go by stay out.
pub fn best(items: &[Priced], feeds: &Feeds, rules: &Rules) -> Option<Best> {
    let rules = Rules { hide: true, ..rules.clone() };
    let mut top: Option<Best> = None;
    for family in FAMILIES.iter().filter(|f| f.low_confidence.is_none()) {
        for method in family.methods {
            let Some(row) = price(family, method, items, feeds, &rules).and_then(|f| worth(f.rows(), true).into_iter().next()) else { continue };
            let beats = |b: &Best| match (row.a_day, b.row.a_day) { (Some(a), Some(b)) => a > b, (None, None) => row.each > b.row.each, (a, _) => a.is_some() };
            if top.as_ref().is_none_or(beats) { top = Some(Best { family, method, row }) }
        }
    }
    top
}

// ---- The list ----

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Supply { /** Priced, but no trades were seen. */ None, Low, Medium, High }
impl Supply {
    pub fn of(a_day: Option<f64>) -> Option<Supply> { a_day.map(|n| if n <= 0. { Supply::None } else if n >= SUPPLY_HIGH { Supply::High } else if n >= SUPPLY_MEDIUM { Supply::Medium } else { Supply::Low }) }
    pub fn name(self) -> &'static str { match self { Supply::None => "None", Supply::Low => "Low", Supply::Medium => "Medium", Supply::High => "High" } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum By { Item, Price, #[default] Profit, Supply }
impl By {
    pub const ALL: [By; 4] = [By::Item, By::Price, By::Profit, By::Supply];
    pub fn id(self) -> &'static str { match self { By::Item => "item", By::Price => "price", By::Profit => "profit", By::Supply => "supply" } }
    /// Names from A to Z, numbers from the biggest.
    pub fn first(self) -> bool { self != By::Item }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sort { pub by: By, pub desc: bool }
impl Default for Sort { fn default() -> Self { Sort { by: By::Profit, desc: true } } }
impl Sort {
    /// As it's saved; a hand-edited one that isn't one is the usual.
    pub fn read(v: &Value) -> Sort {
        let by = By::ALL.into_iter().find(|b| v["key"] == b.id());
        match (by, v["dir"].as_str()) { (Some(by), Some(dir @ ("asc" | "desc"))) => Sort { by, desc: dir == "desc" }, _ => Sort::default() }
    }
    /// Its head was clicked.
    pub fn click(self, by: By) -> Sort { Sort { by, desc: if by == self.by { !self.desc } else { by.first() } } }
}
/// Supply is three words, so inside one the best profit is first, whichever way they run.
pub fn sort(rows: &mut [Row], s: Sort) {
    let mut l: Vec<(String, Row)> = rows.iter().map(|r| (short(&r.name), r.clone())).collect();
    let turn = |o: Ordering| if s.desc { o.reverse() } else { o };
    l.sort_by(|(an, a), (bn, b)| {
        let (name, best) = (locale_cmp(an, bn), down(a.each, b.each));
        match s.by {
            By::Item => turn(name),
            By::Price => turn(up(a.chaos, b.chaos)).then(best).then(name),
            By::Profit => turn(up(a.each, b.each)).then(name),
            By::Supply => turn(Supply::of(a.supply).cmp(&Supply::of(b.supply))).then(best).then(name),
        }
    });
    for (to, (_, r)) in rows.iter_mut().zip(l) { *to = r }
}
/// The cheapest first, without prices that nothing trades at.
pub fn rare_cheap(m: &Model) -> Vec<Row> {
    let mut l: Vec<Row> = m.rows.iter().filter(|r| r.rare_cheap && is_traded(r.traded)).cloned().collect();
    l.sort_by(|a, b| up(a.chaos, b.chaos));
    l
}

// ---- The odds ----

#[derive(Clone, Debug, PartialEq)]
pub struct Bucket { pub label: &'static str, pub chance: f64, /** Of the flip's value, the part from here. */ pub value: f64 }
#[derive(Clone, Debug, PartialEq)]
pub struct Odds {
    pub buckets: Vec<Bucket>,
    /// What a result sells for on average, before any is flipped again.
    pub sale: f64,
    pub median: Option<f64>,
    /// The biggest sources of value, each with its price and part.
    pub sources: Vec<(Arc<str>, f64, f64)>,
    /// Flips for one of 200 c or more.
    pub jackpot: Option<f64>,
    pub without_jackpot: f64,
}
pub fn odds(m: &Model) -> Odds {
    const UNDER: [(&str, f64); 6] = [("Under 1c", 1.), ("1–3c", 3.), ("3–10c", 10.), ("10–50c", 50.), ("50–200c", JACKPOT), ("200c+", f64::INFINITY)];
    let sells = |r: &Row| r.share * r.chaos * m.keep;
    let sum = |l: &dyn Fn(&Row) -> Option<f64>| m.rows.iter().filter_map(l).fold(0., |n, v| n + v);
    let sale = sum(&|r| Some(sells(r)));
    let part = |r: &Row| if sale > 0. { sells(r) / sale } else { 0. };
    let mut from = 0.;
    let buckets = UNDER.iter().map(|&(label, under)| {
        let here = |r: &Row| r.chaos >= from && r.chaos < under;
        let b = Bucket { label, chance: sum(&|r| here(r).then_some(r.share)), value: sum(&|r| here(r).then(|| part(r))) };
        from = under;
        b
    }).collect();
    let mut by_price: Vec<&Row> = m.rows.iter().collect();
    by_price.sort_by(|a, b| up(a.chaos, b.chaos));
    let mut seen = 0.;
    let median = by_price.iter().find(|r| { seen += r.share; seen >= 0.5 }).map(|r| r.chaos * m.keep);
    let mut sources: Vec<_> = m.rows.iter().map(|r| (r.name.clone(), r.chaos, part(r))).collect();
    sources.sort_by(|a, b| down(a.2, b.2));
    sources.truncate(5);
    let chance = sum(&|r| (r.chaos >= JACKPOT).then_some(r.share));
    Odds { buckets, sale, median, sources, jackpot: (chance > 0.).then(|| 1. / chance), without_jackpot: sale - sum(&|r| (r.chaos >= JACKPOT).then(|| sells(r))) }
}

// ---- The player's own weights, in Settings ----

#[derive(Clone, Debug, PartialEq)]
pub struct Weight { pub name: Arc<str>, /** Of the results; none: it sits out. */ pub percent: Option<f64>, pub source: Option<Source> }
fn weighed(family: &Family, names: &[Arc<str>], own: &Own) -> Vec<(Arc<str>, Option<f64>, Option<Source>)> {
    let mut live: Vec<&Arc<str>> = names.iter().filter(|n| family.has(n) && family.gives(n)).collect();
    live.sort_by(|a, b| locale_cmp(a, b));
    let average = if family.guess { family.average(own, live.iter().filter(|n| family.weight(own, n).is_some()).map(|n| &***n)) } else { None };
    live.into_iter().map(|n| match family.weight(own, n) { Some((w, s)) => (n.clone(), Some(w), Some(s)), None => (n.clone(), average, average.map(|_| Source::Guess)) }).collect()
}
/// Shares are taken inside a Tattoo's tribe.
fn beside(family: &Family, a: &str, b: &str) -> bool { family.id != "tattoos" || tribe(a) == tribe(b) }
/// Each item as a part of the results.
pub fn weights(family: &Family, names: &[Arc<str>], own: &Own) -> Vec<Weight> {
    let l = weighed(family, names, own);
    l.iter().map(|(name, w, source)| {
        let total = l.iter().filter(|o| beside(family, name, &o.0)).fold(0., |n, o| n + o.1.unwrap_or(0.));
        Weight { name: name.clone(), percent: w.filter(|_| total > 0.).map(|w| w / total * 100.), source: *source }
    }).collect()
}
/// The weight that makes it this part of the results, under 100, the rest as they are.
pub fn weight_for(family: &Family, names: &[Arc<str>], own: &Own, name: &str, percent: f64) -> f64 {
    let others = weighed(family, names, own).iter().filter(|o| beside(family, name, &o.0)).fold(0., |n, o| n + if &*o.0 == name { 0. } else { o.1.unwrap_or(0.) });
    percent * others / (100. - percent)
}
