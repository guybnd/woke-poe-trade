//! Flips (PoE 1): put some of a kind of item in a vendor recipe or a Harvest
//! craft, get a random one back. What that makes at today's prices
//! (scarab-flip/families.ts, calc.ts, tattoos.ts). Without how much is traded,
//! and so without its Supply: that's the Flips window's.
use super::list::Item;
use crate::related::locale_cmp;
use std::collections::{HashMap, HashSet};

// Drop weights from PoeData.dev, within a family. Catalysts 3.25, Delirium Orbs
// 3.22 (those that still drop; Threaded is the renamed Skittering), Fossils 3.19,
// Essences 3.20, Runegrafts 3.27.
const CATALYST: &[(&str, f64)] = &[("Abrasive", 0.14403), ("Accelerating", 0.014914), ("Fertile", 0.035128), ("Imbued", 0.14209), ("Intrinsic", 0.28835), ("Noxious", 0.14305), ("Prismatic", 0.034007), ("Tempering", 0.032997), ("Turbulent", 0.15105), ("Unstable", 0.0144)];
const DELIRIUM: &[(&str, f64)] = &[("Armoursmith's", 0.12239), ("Blacksmith's", 0.11569), ("Blighted", 0.032788), ("Cartographer's", 0.029854), ("Diviner's", 0.058411), ("Fine", 0.12635), ("Jeweller's", 0.10164), ("Singular", 0.024527), ("Thaumaturge's", 0.028411), ("Threaded", 0.035405), ("Whispering", 0.050956)];
const FOSSIL: &[(&str, f64)] = &[("Aberrant", 0.10568), ("Aetheric", 0.02466), ("Bloodstained", 0.00083993), ("Bound", 0.020665), ("Corroded", 0.022182), ("Deft", 0.022545), ("Dense", 0.10766), ("Faceted", 0.00087601), ("Fractured", 0.0013165), ("Frigid", 0.10189), ("Fundamental", 0.021471), ("Gilded", 0.0025905), ("Glyphic", 0.0010975), ("Hollow", 0.0016703), ("Jagged", 0.11438), ("Lucent", 0.021891), ("Metallic", 0.11374), ("Opulent", 0.0034039), ("Prismatic", 0.020641), ("Pristine", 0.11752), ("Sanctified", 0.00067183), ("Scorched", 0.10242), ("Serrated", 0.023604), ("Shuddering", 0.02646), ("Tangled", 0.0021763)];
const ESSENCE: &[(&str, f64)] = &[("Anger", 0.049908), ("Anguish", 0.058716), ("Contempt", 0.048767), ("Dread", 0.046211), ("Envy", 0.049584), ("Fear", 0.057418), ("Greed", 0.050335), ("Hatred", 0.059749), ("Loathing", 0.056913), ("Misery", 0.051006), ("Rage", 0.055791), ("Scorn", 0.052403), ("Sorrow", 0.048253), ("Spite", 0.048866), ("Suffering", 0.051522), ("Torment", 0.054748), ("Woe", 0.064672), ("Wrath", 0.045023), ("Zeal", 0.050114)];
const RUNEGRAFT: &[(&str, f64)] = &[("Bellows", 0.08058), ("Blasphemy", 0.079075), ("Gemcraft", 0.0053892), ("Loyalty", 0.028324), ("Quaffing", 0.076199), ("Refraction", 0.054237), ("Restitching", 0.07491), ("Stability", 0.0024055), ("Time", 0.024126), ("Treachery", 0.053611), ("the Bound", 0.059394), ("the Combatant", 0.074241), ("the Fortress", 0.05402), ("the Jeweller", 0.08276), ("the Novamark", 0.049366), ("the River", 0.078234), ("the Sinistral", 0.083391), ("the Soulwick", 0.0083963), ("the Angler", 0.), ("the Warp", 0.027064), ("the Witchmark", 0.0042755)];

const OILS: [&str; 13] = ["Clear", "Sepia", "Amber", "Verdant", "Teal", "Azure", "Indigo", "Violet", "Crimson", "Black", "Opalescent", "Silver", "Golden"];
const ESSENCE_TIERS: [&str; 7] = ["Whispering", "Muttering", "Weeping", "Wailing", "Screaming", "Shrieking", "Deafening"];
/// Rerolled for the sample, so it never came back: it takes the average.
const NOT_SAMPLED: &str = "Doubt";
/// Orbs that don't drop since 3.30.
const RETIRED: [&str; 12] = ["Abyssal", "Challenging", "Foreboding", "Fossilised", "Fragmented", "Imperial", "Kalguuran", "Obscured", "Portentous", "Primal", "Skittering", "Timeless"];
/// Each tribe's six Tattoos.
pub const TRIBES: [(&str, [&str; 6]); 10] = [
    ("Arohongui", ["Makanga", "Moonwarden", "Scout", "Shaman", "Warmonger", "Warrior"]), ("Hinekora", ["Deathwarden", "Makanga", "Shaman", "Storyteller", "Warmonger", "Warrior"]),
    ("Kitava", ["Blood Drinker", "Heart Eater", "Makanga", "Rebel", "Shaman", "Warrior"]), ("Ngamahu", ["Firewalker", "Makanga", "Shaman", "Warmonger", "Warrior", "Woodcarver"]),
    ("Ramako", ["Archer", "Fleetfoot", "Makanga", "Scout", "Shaman", "Sniper"]), ("Rongokurai", ["Brute", "Goliath", "Guard", "Makanga", "Turtle", "Warrior"]),
    ("Tasalio", ["Bladedancer", "Makanga", "Scout", "Shaman", "Tideshifter", "Warrior"]), ("Tawhoa", ["Herbalist", "Makanga", "Naturalist", "Scout", "Shaman", "Warrior"]),
    ("Tukohama", ["Brawler", "Makanga", "Shaman", "Warcaller", "Warmonger", "Warrior"]), ("Valako", ["Makanga", "Scout", "Shaman", "Shieldbearer", "Stormrider", "Warrior"]),
];
/// How many of an item its recipe takes.
const INPUTS: f64 = 3.;

/// What an item goes in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way { /** 3 for 1 at a vendor; whether the same can come back. */ Vendor { same: bool }, /** One for another, for this lifeforce. */ Harvest(&'static str), /** 3 for one of the next tier. */ Up, /** 3 of a tribe for one of it. */ Tribe }
impl Way {
    pub fn label(self) -> &'static str { match self { Way::Vendor { .. } => "Vendor 3 for 1", Way::Harvest(_) => "Harvest reroll", Way::Up => "Vendor up a tier", Way::Tribe => "Vendor 3 of a tribe for 1" } }
}
#[derive(Debug)]
pub struct Family { pub id: &'static str, pub label: &'static str, /** poe.ninja's word for them. */ pub kind: &'static str, pub ways: &'static [Way], /** Why its numbers are a guess. */ pub doubt: Option<&'static str>, start: &'static str, end: &'static str, weights: &'static [(&'static str, f64)] }
const fn f(id: &'static str, label: &'static str, kind: &'static str, start: &'static str, end: &'static str, weights: &'static [(&'static str, f64)], ways: &'static [Way], doubt: Option<&'static str>) -> Family { Family { id, label, kind, ways, doubt, start, end, weights } }
pub const FAMILIES: [Family; 8] = [
    f(THREADS, "Threads", "Thread", "", " Thread", &[], &[Way::Vendor { same: false }], Some("Low confidence: no measured weights yet, so the average leans on your own weights from Settings.")),
    f("catalysts", "Catalysts", "Currency", "", " Catalyst", CATALYST, &[Way::Vendor { same: true }, Way::Harvest("Vivid")], None),
    f("delirium", "Delirium", "DeliriumOrb", "", " Delirium Orb", DELIRIUM, &[Way::Harvest("Primal")], None),
    f("fossils", "Fossils", "Fossil", "", " Fossil", FOSSIL, &[Way::Harvest("Wild")], None),
    f(ESSENCES, "Essences", "Essence", "", "", ESSENCE, &[Way::Harvest("Primal"), Way::Up], None),
    f(OIL, "Oils", "Oil", "", " Oil", &[], &[Way::Up], None),
    f("runegrafts", "Runegrafts", "Runegraft", "Runegraft of ", "", RUNEGRAFT, &[Way::Vendor { same: true }], Some("Low confidence: thin trading, one sample, and much of the average rests on a few very expensive results.")),
    f(TATTOOS, "Tattoos", "Tattoo", "Tattoo of the ", "", &[], &[Way::Tribe], Some("No one has measured the odds, so the average counts every Tattoo of the tribe as equally likely. Set your own weights in Settings.")),
];
const THREADS: &str = "threads";
const ESSENCES: &str = "essences";
const OIL: &str = "oils";
pub const TATTOOS: &str = "tattoos";
/// What's said in place of an average.
pub const RANGE_NOTE: &str = "No one has measured the odds yet, so this shows the worst and best result, not an average. Set your own weights in Settings for one.";

pub fn tribe_of(tattoo: &str) -> Option<&'static str> { let name = tattoo.strip_prefix("Tattoo of the ")?.split_once(' ')?.0; TRIBES.iter().map(|t| t.0).find(|t| *t == name) }
/// Without what its kind is called.
pub fn short(name: &str) -> String {
    let name = [" Delirium Orb", " Fossil", " Catalyst", " Thread"].iter().find_map(|e| name.strip_suffix(e)).unwrap_or(name);
    if let Some((tier, of)) = name.split_once(" Essence of ").filter(|(t, _)| !t.contains(' ')) { return format!("{tier} {of}") }
    let name = name.strip_prefix("Runegraft of ").map_or(name, |n| n.strip_prefix("the ").unwrap_or(n));
    name.strip_prefix("Tattoo of the ").unwrap_or(name).into()
}

impl Family {
    pub fn of(item: &Item) -> Option<&'static Family> { FAMILIES.iter().find(|f| f.has(item)) }
    fn has(&self, i: &Item) -> bool { *i.kind == *self.kind && self.named(&i.name) }
    fn named(&self, name: &str) -> bool {
        let Some(core) = name.strip_prefix(self.start).and_then(|n| n.strip_suffix(self.end)) else { return false };
        match self.id {
            // It opens into a Thread and is none.
            THREADS => core != "Frayed",
            "catalysts" => !["Tainted ", "Sinistral ", "Dextral "].iter().any(|p| name.starts_with(p)),
            "delirium" => !RETIRED.contains(&core),
            ESSENCES => name.contains("Essence of "),
            TATTOOS => tribe_of(name).is_some(),
            _ => true,
        }
    }
    /// How often it comes back, as measured. Threads and Tattoos never were: each counts as one.
    fn measured(&self, name: &str) -> Option<f64> {
        if matches!(self.id, THREADS | TATTOOS) { return Some(1.) }
        let core = if self.id == ESSENCES { name.strip_prefix("Deafening Essence of ")? } else { name.strip_prefix(self.start)?.strip_suffix(self.end)? };
        if self.id == ESSENCES && core == NOT_SAMPLED { return Some(self.weights.iter().map(|w| w.1).sum::<f64>() / self.weights.len() as f64) }
        self.weights.iter().find(|w| w.0 == core).map(|w| w.1)
    }
    /// Items without a weight take the average of the rest.
    fn guesses(&self) -> bool { matches!(self.id, "delirium" | "runegrafts") }
    fn chains(&self) -> Vec<Vec<String>> {
        if self.id == OIL { return vec![OILS.iter().map(|t| format!("{t} Oil")).collect()] }
        self.weights.iter().map(|w| w.0).chain([NOT_SAMPLED]).map(|of| ESSENCE_TIERS.iter().map(|t| format!("{t} Essence of {of}")).collect()).collect()
    }
}

/// The Flips window's settings.
#[derive(Debug, Clone, Default)]
pub struct Settings { /** Lost on what comes back, 0 to 1. */ pub lost: f64, /** Flips again what is worth more that way. */ pub again: bool, pub lifeforce: Option<f64>, weights: serde_json::Value }
impl Settings {
    pub fn read(widget: &serde_json::Value) -> Settings {
        let n = |v: &serde_json::Value| v.as_f64().or_else(|| v.as_str()?.trim().parse().ok());
        Settings { lost: n(&widget["sellDiscount"]).unwrap_or(0.) / 100., again: widget["reroll"] == true, lifeforce: n(&widget["lifeforcePerItem"]).filter(|n| *n > 0.), weights: widget["weights"].clone() }
    }
    fn own(&self, f: &Family, name: &str) -> Option<f64> { self.weights[f.id][name].as_f64().filter(|w| *w >= 0.) }
    /// Whether some weight of the family is the player's own.
    pub fn has_own(&self, f: &Family) -> bool { self.weights[f.id].as_object().is_some_and(|w| w.values().any(|w| w.as_f64().is_some_and(|w| w >= 0.))) }
    /// Nobody measured the family's odds, and there are none of the player's own.
    pub fn only_range(&self, f: &Family) -> bool { f.id == THREADS && !self.has_own(f) }
}

/// `each`: what one put in makes.
#[derive(Debug, Clone, PartialEq)]
pub struct Made { pub name: String, /** What it becomes, when that's known. */ pub into: Option<String>, pub each: f64 }
#[derive(Debug, Clone, PartialEq)]
pub struct Range { pub name: String, pub cost: f64, pub low: f64, pub high: f64 }
#[derive(Debug, Clone, PartialEq)]
pub struct Tattoo { pub name: String, /** The tribe's cheapest when it has no price. */ pub chaos: f64, pub priced: bool }
/// Its Tattoos are priciest first. `each`: with the cheapest put in.
#[derive(Debug, Clone, PartialEq)]
pub struct Tribe { pub name: &'static str, pub average: f64, pub tattoos: Vec<Tattoo>, pub each: Option<f64> }
impl Tribe {
    pub fn makes(&self, chaos: f64) -> f64 { (self.average - INPUTS * chaos) / INPUTS }
    pub fn unpriced(&self) -> usize { self.tattoos.iter().filter(|t| !t.priced).count() }
}
#[derive(Debug, Clone, PartialEq)]
pub enum Flip { Made(Vec<Made>), Range(Vec<Range>), Tribes(Vec<Tribe>), /** The craft's lifeforce has no price. */ NoCost }

/// One way to flip a family; none when nothing of it has a price.
pub fn flip(f: &Family, way: Way, items: &[Item], s: &Settings) -> Option<Flip> {
    let mut quotes: Vec<(&str, f64)> = vec![];
    let mut at = HashMap::new();
    for i in items.iter().filter(|i| i.chaos > 0. && f.has(i)) { let n = *at.entry(&*i.name).or_insert(quotes.len()); if n == quotes.len() { quotes.push((&i.name, i.chaos)) } else { quotes[n].1 = i.chaos } }
    if quotes.is_empty() { return None }
    let keep = 1. - s.lost;
    let price = |name: &str| at.get(name).map(|i| quotes[*i].1);
    let (inputs, same, cost) = match way {
        Way::Up => return Some(Flip::Made(f.chains().iter().flat_map(|c| c.windows(2).filter_map(|p| Some(Made { name: p[0].clone(), into: Some(p[1].clone()), each: (price(&p[1])? * keep - INPUTS * price(&p[0])?) / INPUTS })).collect::<Vec<_>>()).collect())),
        Way::Tribe => return Some(Flip::Tribes(tribes(f, &quotes, price, s))),
        Way::Vendor { same } => (INPUTS, same, 0.),
        Way::Harvest(colour) => {
            /// The wiki's cost of these crafts.
            const LIFEFORCE: f64 = 30.;
            let of = format!("{colour} Crystallised Lifeforce");
            let Some(each) = items.iter().find(|i| *i.name == *of).map(|i| i.chaos).filter(|c| *c > 0.) else { return Some(Flip::NoCost) };
            (1., false, each * s.lifeforce.unwrap_or(LIFEFORCE))
        }
    };
    // A reroll keeps the tier, and only this one was measured.
    if f.id == ESSENCES { quotes.retain(|q| q.0.starts_with("Deafening ")) }
    if quotes.is_empty() { return None }
    if s.only_range(f) {
        return Some(Flip::Range(quotes.iter().filter_map(|(name, chaos)| {
            let others = || quotes.iter().filter(|q| same || q.0 != *name).map(|q| q.1 * keep);
            Some(Range { name: (*name).into(), cost: inputs * chaos + cost, low: others().min_by(f64::total_cmp)?, high: others().max_by(f64::total_cmp)? })
        }).collect()));
    }
    let weight = |name: &str| s.own(f, name).or_else(|| f.measured(name));
    let mut pool: Vec<(&str, f64, f64)> = quotes.iter().filter_map(|q| Some((q.0, q.1, weight(q.0)?))).collect();
    if f.guesses() && !pool.is_empty() {
        // From the measured ones: your own number for one mustn't move the others.
        let measured: Vec<f64> = pool.iter().filter_map(|p| f.measured(p.0)).collect();
        let from = if measured.is_empty() { pool.iter().map(|p| p.2).collect() } else { measured };
        let average = from.iter().sum::<f64>() / from.len() as f64;
        for q in &quotes { if weight(q.0).is_none() { pool.push((q.0, q.1, average)) } }
    }
    let total: f64 = pool.iter().map(|p| p.2).sum();
    let floor = (s.again && total > 0.).then(|| again(&pool, keep, total, inputs, cost));
    let value = floor.map_or_else(|| if total > 0. { pool.iter().map(|p| p.2 * p.1 * keep).sum::<f64>() / total } else { 0. }, |f| f * inputs + cost);
    Some(Flip::Made(pool.iter().map(|(name, chaos, w)| {
        let value = if same { value } else if total > *w { (value * total - w * (chaos * keep).max(floor.unwrap_or(0.))) / (total - w) } else { 0. };
        Made { name: (*name).into(), into: None, each: (value - inputs * chaos - cost) / inputs }
    }).collect()))
}
/// What one is worth as an input when results are flipped again whenever that
/// pays: they're kept from the priciest down, to the first cut that agrees with itself.
fn again(pool: &[(&str, f64, f64)], keep: f64, total: f64, inputs: f64, cost: f64) -> f64 {
    let mut all: Vec<(f64, f64)> = pool.iter().map(|p| (p.1 * keep, p.2)).collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    let (mut kept, mut weight) = (0., 0.);
    for (i, (chaos, w)) in all.iter().enumerate() {
        kept += w * chaos;
        weight += w;
        let worth = (kept - cost * total) / (inputs * total - (total - weight));
        if all.get(i + 1).is_none_or(|n| n.0 <= worth) { return worth }
    }
    0.
}
fn tribes(f: &Family, quotes: &[(&str, f64)], price: impl Fn(&str) -> Option<f64>, s: &Settings) -> Vec<Tribe> {
    let mut seen = HashSet::new();
    let mut out: Vec<Tribe> = quotes.iter().filter_map(|q| tribe_of(q.0)).filter(|t| seen.insert(*t)).map(|tribe| {
        let roles = TRIBES.iter().find(|t| t.0 == tribe).map_or(&[][..], |t| &t.1);
        let names: Vec<String> = roles.iter().map(|r| format!("Tattoo of the {tribe} {r}")).collect();
        let floor = names.iter().filter_map(|n| price(n)).fold(f64::INFINITY, f64::min);
        let mut all: Vec<(Tattoo, f64)> = names.into_iter().map(|name| { let (p, w) = (price(&name), s.own(f, &name).unwrap_or(1.)); (Tattoo { chaos: p.unwrap_or(floor), priced: p.is_some(), name }, w) }).collect();
        if all.iter().all(|t| t.1 <= 0.) { for t in &mut all { t.1 = 1. } }
        let total: f64 = all.iter().map(|t| t.1).sum();
        all.sort_by(|a, b| b.0.chaos.total_cmp(&a.0.chaos).then_with(|| locale_cmp(&a.0.name, &b.0.name)));
        let average = all.iter().map(|t| t.1 / total * t.0.chaos * (1. - s.lost)).sum();
        let mut tribe = Tribe { name: tribe, average, tattoos: all.into_iter().map(|t| t.0).collect(), each: None };
        tribe.each = tribe.tattoos.iter().rfind(|t| t.priced).map(|t| tribe.makes(t.chaos));
        tribe
    }).collect();
    let each = |t: &Tribe| t.each.unwrap_or(f64::NEG_INFINITY);
    out.sort_by(|a, b| each(b).total_cmp(&each(a)).then(b.average.total_cmp(&a.average)));
    out
}

pub struct Best { pub family: &'static Family, pub way: Way, pub name: String, pub each: f64 }
/// What makes most for each put in; families whose numbers are a guess stay out.
pub fn best(items: &[Item], s: &Settings) -> Option<Best> {
    /// Less is what rounding leaves.
    const NOTHING: f64 = 1e-6;
    let mut best: Option<Best> = None;
    for family in FAMILIES.iter().filter(|f| f.doubt.is_none()) {
        for way in family.ways {
            let Some(Flip::Made(rows)) = flip(family, *way, items, s) else { continue };
            for r in rows { if r.each > best.as_ref().map_or(NOTHING, |b| b.each) { best = Some(Best { family, way: *way, name: r.name, each: r.each }) } }
        }
    }
    best
}
