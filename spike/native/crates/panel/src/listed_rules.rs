//! Which of your own listings the checked item is, and what price to put on it
//! (net-worth/listed-target.ts, cheapest.ts, pending.ts and poe2-stash.ts). No
//! drawing and no files here.
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use woke_net::js::num;
use woke_net::table::asks::Asks;

/// One of your listings, as Net worth saved it.
#[derive(Clone, Debug)]
pub struct Copy {
    pub id: String,
    pub name: String,
    pub type_line: String,
    pub base_type: String,
    pub frame: i64,
    pub icon: String,
    pub stack: f64,
    pub price: Price,
    pub map_tier: Option<f64>,
    pub gem_level: Option<f64>,
    pub quality: Option<f64>,
    pub tab: Option<Tab>,
    /// The item as the trade site sent it.
    pub tip: Option<Arc<Value>>,
    corrupted: bool,
    at: f64,
}
/// Uniques of one name whose rolls or mods set the price (ROLLED_UNIQUES in net-worth/pending.ts).
const ROLLED: [&str; 32] = [
    "Watcher's Eye", "Glorious Vanity", "Lethal Pride", "Brutal Restraint", "Militant Faith", "Elegant Hubris", "Forbidden Flame", "Forbidden Flesh",
    "Impossible Escape", "Thread of Hope", "Megalomaniac", "Voices", "Split Personality", "Unnatural Instinct", "Sublime Vision", "Grand Spectrum",
    "Precursor's Emblem", "Bottled Faith", "Dying Sun", "Ventor's Gamble", "Aul's Uprising", "Darkness Enthroned", "Ashes of the Stars", "Nimis", "The Squire",
    "Kalandra's Touch", "Replica Dragonfang's Flight", "Dragonfang's Flight", "Inspired Learning", "Small Cluster Jewel", "Medium Cluster Jewel", "Large Cluster Jewel",
];
impl Copy {
    /// A search by its name alone says little of its price.
    pub fn is_rough(&self) -> bool {
        let rolled = |n: &str| ROLLED.contains(&n);
        match self.frame {
            1 | 2 => true,
            3 | 9 => self.corrupted || rolled(&self.name) || rolled(&self.type_line),
            _ => false,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Tab { pub name: String, pub x: Option<f64>, pub y: Option<f64> }
#[derive(Clone, Debug, PartialEq)]
pub struct Price { pub amount: f64, pub currency: String }
impl Price {
    pub fn new(amount: f64, currency: &str) -> Price { Price { amount, currency: currency.into() } }
    fn read(v: &Value) -> Option<Price> { Some(Price { amount: v["amount"].as_f64()?, currency: v["currency"].as_str()?.into() }) }
}

impl Copy {
    /// `ask` and `indexed` are the PoE 2 stash's words for the price and the time.
    fn read(v: &Value) -> Option<Copy> {
        let text = |k: &str| v[k].as_str().unwrap_or_default().to_owned();
        let tab = match &v["tab"] {
            Value::Object(t) => Some(Tab { name: t.get("name").and_then(Value::as_str).unwrap_or_default().into(), x: t.get("x").and_then(Value::as_f64), y: t.get("y").and_then(Value::as_f64) }),
            Value::String(name) => Some(Tab { name: name.clone(), x: v["x"].as_f64(), y: v["y"].as_f64() }),
            _ => None,
        };
        Some(Copy {
            id: v["id"].as_str()?.into(), name: text("name"), type_line: text("typeLine"), base_type: text("baseType"), icon: text("icon"),
            frame: v["frameType"].as_i64().unwrap_or(0), stack: v["stack"].as_f64().unwrap_or(1.),
            price: Price::read(&v["price"]).or_else(|| Price::read(&v["ask"]))?,
            map_tier: v["mapTier"].as_f64(), gem_level: v["gemLevel"].as_f64(), quality: v["quality"].as_f64(), tab,
            tip: v.get("tip").filter(|t| t.is_object()).map(|t| Arc::new(t.clone())),
            corrupted: v["corrupted"] == true,
            at: v["at"].as_f64().or_else(|| v["indexed"].as_f64().filter(|t| *t > 0.)).or_else(|| v["readAt"].as_f64()).unwrap_or(0.),
        })
    }
    pub fn title(&self) -> &str { if self.name.is_empty() { &self.type_line } else { &self.name } }
    /// "5 × Divine Orb", "Fireball 20/20".
    pub fn label(&self) -> String {
        let some = |n: Option<f64>| n.filter(|n| *n != 0.);
        let gem = some(self.gem_level).filter(|_| self.frame == 4).map(|l| format!(" {}{}", num(l), some(self.quality).map(|q| format!("/{}", num(q))).unwrap_or_default()));
        format!("{}{}{}", if self.stack > 1. { format!("{} × ", num(self.stack)) } else { String::new() }, self.title(), gem.unwrap_or_default())
    }
}

/// What the price check knows of its item.
#[derive(Clone, Debug, Default)]
pub struct Checked {
    pub text: String,
    /// A unique or a rare: its own name is over its base.
    pub named: bool,
    pub map_tier: Option<f64>,
    pub gem_level: Option<f64>,
}

/// The line under "Rarity:", and the base under that.
pub fn names(text: &str) -> Option<(&str, Option<&str>)> {
    let mut lines = text.split('\n').map(str::trim).skip_while(|l| !l.starts_with("Rarity:")).skip(1);
    let line = |l: Option<&'_ str>| l.filter(|l| !l.is_empty() && !l.starts_with("--")).map(str::len);
    let (first, second) = (lines.next(), lines.next());
    line(first)?;
    Some((first?, second.filter(|_| line(second).is_some())))
}

/// The words a copied name has and a listing's doesn't. Foulborn is in both.
fn strip(name: &str) -> &str {
    ["Superior ", "Synthesised ", "Fated "].iter().find_map(|p| name.strip_prefix(p)).unwrap_or(name)
}

/// Your listings of the item: a unique or rare by its own name and base, the
/// rest by type, a map by its tier too, a gem by its level.
fn of_name(c: &Checked, all: Vec<Copy>) -> Vec<Copy> {
    let Some((name, base)) = names(&c.text) else { return vec![] };
    let (name, base) = (strip(name), base.map(strip));
    let apart = |a: Option<f64>, b: Option<f64>| a.zip(b).is_some_and(|(a, b)| a != b);
    all.into_iter().filter(|l| {
        if apart(c.map_tier, l.map_tier) || apart(c.gem_level, l.gem_level) { return false }
        if !l.name.is_empty() && c.named { return l.name == name && base.is_none_or(|b| b == l.base_type || b == l.type_line) }
        l.name.is_empty() && (l.type_line == name || l.base_type == name)
    }).collect()
}

/// A mod's line as the trade site words it: without the roll's range
/// (Ctrl+Alt+C's "6(4-6)%") or a last "(implicit)".
fn mod_line(line: &str) -> String {
    let line = line.trim();
    let line = line.strip_suffix(" — Unscalable Value").unwrap_or(line);
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(at) = rest.find('(') {
        let digit = rest[..at].chars().next_back().or_else(|| out.chars().next_back().filter(|_| at == 0)).is_some_and(|c| c.is_ascii_digit());
        let range = rest[at + 1..].find(')').filter(|end| digit && is_range(&rest[at + 1..at + 1 + end]));
        match range {
            Some(end) => { out += &rest[..at]; rest = &rest[at + end + 2..]; }
            None => { out += &rest[..=at]; rest = &rest[at + 1..]; }
        }
    }
    out += rest;
    const KINDS: [&str; 8] = ["implicit", "fractured", "crafted", "enchant", "scourge", "crucible", "desecrated", "rune"];
    let kind = out.strip_suffix(')').and_then(|s| s.rsplit_once(" (")).filter(|(_, k)| KINDS.contains(k)).map(|(l, _)| l.len());
    if let Some(end) = kind { out.truncate(end) }
    out
}
/// "4-6", "-10--5", "3".
fn is_range(s: &str) -> bool {
    let number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit() || b == b'.');
    let s = s.strip_prefix('-').unwrap_or(s);
    match s.split_once('-') { None => number(s), Some((a, b)) => number(a) && number(b.strip_prefix('-').unwrap_or(b)) }
}

/// Every explicit mod of the listing is on the copy, at the same rolls. None: it has none to tell by.
fn same_mods(lines: &std::collections::HashSet<String>, tip: Option<&Value>) -> Option<bool> {
    let mods = tip?["explicitMods"].as_array().filter(|m| !m.is_empty())?;
    Some(mods.iter().all(|m| m.as_str().or_else(|| m["description"].as_str()).is_some_and(|d| d.split('\n').all(|l| lines.contains(&mod_line(l))))))
}

/// Your listings of the checked item: the very copy when its mods tell, else all of that name.
pub fn copies(c: &Checked, all: Vec<Copy>) -> Vec<Copy> {
    let found = of_name(c, all);
    if found.len() < 2 { return found }
    let lines = c.text.split('\n').map(mod_line).collect();
    let same: Vec<Copy> = found.iter().filter(|l| same_mods(&lines, l.tip.as_deref()) == Some(true)).cloned().collect();
    if same.is_empty() { found } else { same }
}

/// Your listings as Net worth last read them, and when each was first seen.
#[derive(Default)]
pub struct Read { at: f64, pub listings: Vec<Copy>, first_seen: HashMap<String, f64> }

/// The saved listings of `league`; nothing when the file is another league's or no such file.
pub fn saved_read(doc: &Value, league: &str) -> Option<Read> {
    if doc["league"] != league { return None }
    Some(Read {
        at: doc["readAt"].as_f64()?, listings: doc["listings"].as_array()?.iter().filter_map(Copy::read).collect(),
        first_seen: doc["firstSeen"].as_object()?.iter().filter_map(|(id, at)| Some((id.clone(), at.as_f64()?))).collect(),
    })
}
/// The PoE 2 stash's public items with a price on them, if it was read later than `saved`.
/// Not while a sync runs, nor before the first one ends.
pub fn with_stash(saved: Option<Read>, stash: &Value) -> Option<Read> {
    let read = stash["readAt"].as_f64().filter(|_| stash["running"] != true).zip(stash["items"].as_array());
    let Some((at, items)) = read.filter(|(at, _)| saved.as_ref().is_none_or(|s| *at >= s.at)) else { return saved };
    let was = saved.map(|s| s.first_seen).unwrap_or_default();
    let listings: Vec<Copy> = items.iter().filter(|i| i["ask"].is_object()).filter_map(Copy::read).map(|mut l| { if l.at == 0. { l.at = at } l }).collect();
    let first_seen = listings.iter().map(|l| (l.id.clone(), was.get(&l.id).copied().filter(|t| *t < l.at).unwrap_or(l.at))).collect();
    Some(Read { at, listings, first_seen })
}
/// Leaves out what sold after it was listed.
pub fn unsold(read: Read, sales: &Value) -> Vec<Copy> {
    // The two times can be a little apart.
    const SLACK: f64 = 60_000.;
    let sold: std::collections::HashSet<&str> = sales.as_array().into_iter().flatten().filter_map(|s| {
        let id = s["id"].as_str()?;
        read.first_seen.get(id).filter(|first| s["at"].as_f64().is_some_and(|at| at >= **first - SLACK)).map(|_| id)
    }).collect();
    read.listings.into_iter().filter(|l| !sold.contains(l.id.as_str())).collect()
}

/// What the player's prices are valued by. `small`: PoE 2's small unit is the
/// exalt, unless the player shows chaos.
#[derive(Clone, Debug, Default)]
pub struct Rates {
    pub divine: Option<f64>,
    pub exalt: Option<f64>,
    pub small: Option<f64>,
    /// Any other currency, by trade tag.
    pub other: HashMap<String, f64>,
}
impl Rates {
    fn chaos(&self, p: &Price) -> Option<f64> {
        let some = |r: Option<f64>| r.filter(|r| *r > 0.);
        let other = || some(self.other.get(&p.currency).copied());
        let rate = match p.currency.as_str() { "chaos" => Some(1.), "divine" => some(self.divine).or_else(other), "exalted" => some(self.exalt).or_else(other), _ => other() };
        rate.map(|r| r * p.amount)
    }
    /// The listing already asks this or less.
    pub fn asks_at_most(&self, asked: &Price, p: &Price) -> bool {
        if asked.currency == p.currency { return asked.amount <= p.amount }
        self.chaos(asked).zip(self.chaos(p)).is_some_and(|(a, b)| a <= b)
    }

    /// Divines from one up, else the small unit.
    fn trade_price(&self, chaos: f64) -> Price {
        let whole = |n: f64| (n + 0.5).floor();
        if let Some(divine) = self.divine.filter(|d| *d != 0. && chaos >= *d) {
            let d = chaos / divine;
            return Price::new(if d >= 10. { whole(d) } else { whole(d * 10.) / 10. }, "divine");
        }
        match self.small.filter(|e| *e != 0.) {
            Some(e) => Price::new(whole(chaos / e).max(1.), "exalted"),
            None => Price::new(whole(chaos).max(1.), "chaos"),
        }
    }
    /// One less: 1c or 1 ex, 0.1 div, 1 div over 10.
    fn step_under(&self, p: &Price) -> Price {
        if p.currency != "divine" { return Price::new((p.amount - 1.).max(1.), &p.currency) }
        let amount = ((p.amount - if p.amount > 10. { 1. } else { 0.1 }) * 10. + 0.5).floor() / 10.;
        match self.divine.filter(|d| *d != 0. && amount < 1.) {
            Some(d) => self.trade_price(amount * d),
            None => Price::new(amount.max(0.1), "divine"),
        }
    }
    /// One step under the cheapest other listing, and the same as it, for your whole stack.
    /// The seller's own price is copied when their stack is the size of yours.
    pub fn suggest(&self, asks: &Asks, stack: f64) -> Option<[Price; 2]> {
        let stack = stack.max(1.);
        let chaos = asks.chaos.first().map(|c| c * stack).filter(|c| *c > 0.)?;
        let small = if self.small.is_some_and(|e| e != 0.) { "exalted" } else { "chaos" };
        let copied = asks.cheapest.as_ref().filter(|c| c.stack == stack && ((c.currency == small && c.amount >= 1.) || c.currency == "divine"));
        let same = copied.map_or_else(|| self.trade_price(chaos), |c| Price::new(c.amount, &c.currency));
        Some([self.step_under(&same), same])
    }
}

/// PoE 2's trade tags, by orb.
pub const POE2_TAGS: [(&str, &str); 38] = [
    ("wisdom", "Scroll of Wisdom"),
    ("transmute", "Orb of Transmutation"),
    ("greater-orb-of-transmutation", "Greater Orb of Transmutation"),
    ("perfect-orb-of-transmutation", "Perfect Orb of Transmutation"),
    ("aug", "Orb of Augmentation"),
    ("greater-orb-of-augmentation", "Greater Orb of Augmentation"),
    ("perfect-orb-of-augmentation", "Perfect Orb of Augmentation"),
    ("chance", "Orb of Chance"),
    ("alch", "Orb of Alchemy"),
    ("chaos", "Chaos Orb"),
    ("greater-chaos-orb", "Greater Chaos Orb"),
    ("perfect-chaos-orb", "Perfect Chaos Orb"),
    ("vaal", "Vaal Orb"),
    ("regal", "Regal Orb"),
    ("greater-regal-orb", "Greater Regal Orb"),
    ("perfect-regal-orb", "Perfect Regal Orb"),
    ("exalted", "Exalted Orb"),
    ("greater-exalted-orb", "Greater Exalted Orb"),
    ("perfect-exalted-orb", "Perfect Exalted Orb"),
    ("divine", "Divine Orb"),
    ("annul", "Orb of Annulment"),
    ("artificers", "Artificer's Orb"),
    ("fracturing-orb", "Fracturing Orb"),
    ("mirror", "Mirror of Kalandra"),
    ("hinekoras-lock", "Hinekora's Lock"),
    ("cryptic-key", "Cryptic Key"),
    ("lesser-jewellers-orb", "Lesser Jeweller's Orb"),
    ("greater-jewellers-orb", "Greater Jeweller's Orb"),
    ("perfect-jewellers-orb", "Perfect Jeweller's Orb"),
    ("scrap", "Armourer's Scrap"),
    ("whetstone", "Blacksmith's Whetstone"),
    ("etcher", "Arcanist's Etcher"),
    ("bauble", "Glassblower's Bauble"),
    ("gcp", "Gemcutter's Prism"),
    ("transmutation-shard", "Transmutation Shard"),
    ("chance-shard", "Chance Shard"),
    ("regal-shard", "Regal Shard"),
    ("artificers-shard", "Artificer's Shard"),
];
/// "34 div", "12c", "5 ex", "3 Greater Exalted Orb". PoE 1 keeps the trade site's tag.
pub fn price_words(p: &Price, poe2: bool) -> String {
    let n = num(p.amount);
    let orb = || POE2_TAGS.iter().find(|t| t.0 == p.currency).filter(|_| poe2);
    match p.currency.as_str() {
        "divine" => format!("{n} div"),
        "chaos" => format!("{n}c"),
        "exalted" if poe2 => format!("{n} ex"),
        tag => format!("{n} {}", orb().filter(|t| t.0.contains('-')).map_or(tag, |t| t.1)),
    }
}

const MAX_KEPT: usize = 300;
/// The newest of an id's records, `at` in each saying when.
fn newest(mut all: Vec<(String, Value)>) -> serde_json::Map<String, Value> {
    all.sort_by(|a, b| b.1["at"].as_f64().unwrap_or(0.).total_cmp(&a.1["at"].as_f64().unwrap_or(0.)));
    all.truncate(MAX_KEPT);
    all.into_iter().collect()
}
fn others(doc: &Value, part: &str, id: &str) -> Vec<(String, Value)> {
    doc[part].as_object().into_iter().flatten().filter(|(k, _)| *k != id).map(|(k, v)| (k.clone(), v.clone())).collect()
}
/// The league's own file; anything else starts it anew.
fn own<'a>(doc: &'a Value, league: &str) -> &'a Value { if doc["league"] == league && doc["checks"].is_object() { doc } else { &Value::Null } }

/// The saved prices with one more on a listing, or without it.
pub fn with_target(doc: &Value, league: &str, id: &str, set: Option<(&Price, f64)>) -> Value {
    let doc = own(doc, league);
    let mut targets = others(doc, "targets", id);
    if let Some((p, at)) = set { targets.push((id.into(), json!({ "amount": p.amount, "currency": p.currency, "at": at }))) }
    let targets = newest(targets);
    let mut out = json!({ "league": league, "checks": doc["checks"].as_object().cloned().unwrap_or_default() });
    if !targets.is_empty() { out["targets"] = targets.into() }
    out
}
/// The same with where a listing's price ranks.
pub fn with_check(doc: &Value, league: &str, id: &str, check: Value) -> Value {
    let doc = own(doc, league);
    let mut checks = others(doc, "checks", id);
    checks.push((id.into(), check));
    let mut out = json!({ "league": league, "checks": newest(checks) });
    if doc["targets"].is_object() { out["targets"] = doc["targets"].clone() }
    out
}
/// The price set on a listing, while it doesn't ask that yet.
pub fn target(doc: &Value, league: &str, l: &Copy) -> Option<Price> {
    Price::read(&own(doc, league)["targets"][&l.id]).filter(|t| *t != l.price)
}

/// Where the listing's price ranks among the loaded ones, for Net worth's Listed.
/// None while nothing can be said.
pub fn rank(l: &Copy, rates: &Rates, asks: &Asks, total: Option<f64>, all: bool, poe2: bool, at: f64) -> Option<Value> {
    if (total.is_none() && !all) || (asks.loaded == 0 && !all) { return None }
    // Asks this near are a tie.
    const TIE: f64 = 0.005;
    const SHOWN: usize = 5;
    // PoE 1 values only what a listing's ask can be in here.
    let mine = if poe2 || matches!(l.price.currency.as_str(), "chaos" | "divine") { rates.chaos(&l.price)? } else { return None } / l.stack.max(1.);
    let cheaper = asks.chaos.iter().filter(|a| **a < mine * (1. - TIE)).count();
    let total = total.unwrap_or((asks.chaos.len() + asks.mine) as f64) - asks.mine as f64;
    let mut out = json!({ "at": at, "price": { "amount": l.price.amount, "currency": l.price.currency }, "cheaper": cheaper,
        "asks": asks.chaos.iter().take(SHOWN).collect::<Vec<_>>(), "total": total.max(asks.chaos.len() as f64), "priceCheck": true });
    if !asks.chaos.is_empty() && cheaper == asks.chaos.len() && !all { out["more"] = true.into() }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufRead;
    use woke_net::table::asks::Cheapest;

    /// Today's answers to the same made-up listings, sales and asks (goldens/price/price-listed.golden.ts).
    #[test]
    fn your_listings_and_their_prices_as_today() {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../goldens/price/listed.ndjson.gz");
        let (mut seen, mut wrong) = (HashMap::<String, usize>::new(), vec![]);
        let mut doc = Value::Null;
        for line in std::io::BufReader::new(flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap())).lines() {
            let g: Value = serde_json::from_str(&line.unwrap()).unwrap();
            let (kind, a, want) = (g["kind"].as_str().unwrap(), &g["args"], &g["out"]);
            let list = |v: &Value| v.as_array().unwrap().iter().filter_map(Copy::read).collect::<Vec<_>>();
            let price = |p: &Price| json!({ "amount": p.amount, "currency": p.currency });
            let got = match kind {
                "copies" => {
                    let checked = Checked { text: a["text"].as_str().unwrap().into(), named: matches!(a["rarity"].as_str(), Some("Unique" | "Rare")), map_tier: a["mapTier"].as_f64(), gem_level: a["gemLevel"].as_f64() };
                    copies(&checked, list(&a["listings"])).iter().map(|l| json!([l.id, l.label()])).collect()
                }
                "unsold" => with_stash(saved_read(&a["doc"], "L"), &a["stash"]).map_or(Value::Null, |r| unsold(r, &a["sales"]).iter().map(|l| json!(l.id)).collect()),
                "price" => {
                    let poe2 = a["poe2"] == true;
                    let mut other: HashMap<String, f64> = serde_json::from_value(a["other"].clone()).unwrap();
                    if let (true, Some(e)) = (poe2, a["exalt"].as_f64()) { other.insert("exalted".into(), e); }
                    let rates = Rates { divine: a["divine"].as_f64(), exalt: a["exalt"].as_f64(), small: a["small"].as_f64(), other };
                    let rows = a["list"].as_array().unwrap();
                    let mut asks = Asks { loaded: rows.len(), mine: rows.iter().filter(|r| r["isMine"] == true).count(), ..Default::default() };
                    let mut each: Vec<(f64, Cheapest)> = rows.iter().filter(|r| r["isMine"] != true).filter_map(|r| {
                        let p = Price::new(r["priceAmount"].as_f64()?, r["priceCurrency"].as_str()?);
                        let rate = match p.currency.as_str() { "chaos" => 1., "divine" => rates.divine?, "exalted" => rates.exalt?, _ => return None };
                        let stack = r["stackSize"].as_f64().unwrap_or(1.);
                        Some((p.amount * rate / stack, Cheapest { amount: p.amount, currency: p.currency, stack }))
                    }).collect();
                    each.sort_by(|a, b| a.0.total_cmp(&b.0));
                    (asks.chaos, asks.cheapest) = (each.iter().map(|e| e.0).collect(), each.first().map(|e| e.1.clone()));
                    let l = Copy::read(&a["listing"]).unwrap();
                    let total = a["total"].as_f64();
                    let s = rates.suggest(&asks, l.stack);
                    json!({
                        "suggest": s.as_ref().map(|s| s.each_ref().map(&price)), "words": s.as_ref().map(|s| s.each_ref().map(|p| price_words(p, poe2))), "own": price_words(&l.price, poe2),
                        "shown": s.as_ref().map(|s| s.each_ref().map(|p| !rates.asks_at_most(&l.price, p))),
                        "rank": rank(&l, &rates, &asks, total, total.is_some_and(|t| rows.len() as f64 >= t), poe2, 1_797_000_000_000.),
                    })
                }
                "edit" => {
                    let id = a["id"].as_str().unwrap();
                    doc = if a["check"].is_object() { with_check(&doc, "L", id, a["check"].clone()) } else { with_target(&doc, "L", id, Price::read(&a["target"]).as_ref().map(|p| (p, a["target"]["at"].as_f64().unwrap()))) };
                    if want.is_null() { continue }
                    doc.clone()
                }
                _ => continue,
            };
            *seen.entry(kind.into()).or_default() += 1;
            // 1 and 1.0 are one number.
            if woke_net::js::json(&got) != woke_net::js::json(want) && !same(&got, want) { wrong.push(format!("{kind} {a}\n  mine  {got}\n  today {want}")) }
        }
        assert!(wrong.is_empty(), "{} differ:\n{}", wrong.len(), wrong.iter().take(5).cloned().collect::<Vec<_>>().join("\n"));
        assert!(seen["copies"] >= 400 && seen["unsold"] >= 400 && seen["price"] >= 2000 && seen["edit"] >= 7, "{seen:?}");
    }
    /// The same but for the order of an object's keys.
    fn same(a: &Value, b: &Value) -> bool {
        match (a, b) {
            (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
            (Value::Object(a), Value::Object(b)) => a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| same(v, w))),
            _ => woke_net::js::json(a) == woke_net::js::json(b),
        }
    }

    #[test]
    fn a_searchs_key_is_todays() {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../goldens/price/listed.ndjson.gz");
        let mut n = 0;
        for line in std::io::BufReader::new(flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap())).lines() {
            let g: Value = serde_json::from_str(&line.unwrap()).unwrap();
            if g["kind"] != "hash" { continue }
            assert_eq!(crate::check_log::hash(g["args"].as_str().unwrap()), g["out"].as_str().unwrap());
            n += 1;
        }
        assert_eq!(n, 3);
    }
}
