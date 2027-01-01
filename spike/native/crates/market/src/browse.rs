//! The Prices tab: poe.ninja's categories and one category's rows, over the
//! picked time. What poe.ninja doesn't price yet in PoE 2 is there as well.
use crate::moves::Corrupted;
use serde::Deserialize;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;
use woke_net::prices::book::{GRAPH_DAYS, PriceBook, graph_history, slug_for_type, type_for_slug};
use woke_net::prices::list::List;
use woke_net::prices::past::{self, Past, WEEK, days_text};
use woke_net::prices::trust::{category_gaps, thin_mark};
use woke_net::prices::units::{PriceUnit, Rates, worth_a_divine};
use woke_net::related::locale_cmp;

const HOUR: f64 = 3_600_000.;
const DAY: f64 = 24. * HOUR;

// ---- the side list ----

type Groups = &'static [(&'static str, &'static [&'static str])];
/// In poe.ninja's order. What it adds for a league stands at the end of the first.
const POE1: Groups = &[
    ("General", &["Currency", "Fragment", "Viscera", "Wombgift", "Runegraft", "AllflameEmber", "Corpse", "Tattoo", "Omen", "DjinnCoin", "Ducat", "EnshroudingCrystal", "DivinationCard", "Artifact", "Oil", "Incubator", "Coffin", "ScryingOrb"]),
    ("Equipment & Gems", &["UniqueWeapon", "UniqueArmour", "UniqueAccessory", "UniqueFlask", "UniqueJewel", "UniqueTincture", "UniqueRelic", "UniqueIdol", "SkillGem", "ImbuedGem", "Flask", "ForbiddenJewel", "ShrineBelt"]),
    ("Atlas", &["Map", "UniqueMap", "BlightedMap", "BlightRavagedMap", "ValdoMap", "Invitation", "Thread", "Scarab", "DeliriumOrb", "Astrolabe", "Memory", "IncursionTemple"]),
    ("Crafting", &["Essence", "Fossil", "Resonator", "Vial", "Beast"]),
];
const POE2: Groups = &[
    ("General", &["Currency", "Fragment", "Abyss", "Delirium", "Breach", "Expedition", "Verisium"]),
    ("Crafting", &["Runes", "Essence", "SoulCores", "Ritual", "Idols"]),
    ("Equipment & Gems", &["UniqueWeapon", "UniqueArmour", "UniqueAccessory", "UniqueFlask", "UniqueCharm", "UniqueJewel", "UniqueTablet", "UniqueSanctumRelic", "UncutGems", "LineageSupportGems"]),
];
type Words = &'static [(&'static str, &'static str)];
const LABELS: Words = &[
    ("Viscera", "Viscera"), ("Currency", "Currency"), ("Fragment", "Fragments"), ("DivinationCard", "Divination Cards"), ("UniqueArmour", "Unique Armours"),
    ("UniqueAccessory", "Unique Accessories"), ("SkillGem", "Skill Gems"), ("DeliriumOrb", "Delirium Orbs"), ("BlightRavagedMap", "Blight-ravaged Maps"), ("Memory", "Memories"),
    ("Essence", "Essences"), ("Beast", "Beasts"), ("EnshroudingCrystal", "Enshrouding Crystals"), ("DjinnCoin", "Djinn Coins"), ("AllflameEmber", "Allflame Embers"),
];
const LABELS_POE2: Words = &[
    ("Abyss", "Abyssal Bones"), ("Ritual", "Omens"), ("Delirium", "Distilled Emotions"), ("Breach", "Breach"), ("Expedition", "Expedition"), ("Verisium", "Verisium"), ("Runes", "Runes"),
    ("SoulCores", "Soul Cores"), ("Idols", "Idols"), ("UniqueSanctumRelic", "Unique Relics"), ("UncutGems", "Uncut Gems"), ("LineageSupportGems", "Lineage Gems"),
];
/// Whose art stands for a category; else its first item's that has any.
const ART: Words = &[
    ("Currency", "Exalted Orb"), ("Fragment", "Sacrifice at Midnight"), ("Wombgift", "Mysterious Wombgift"), ("Omen", "Omen of Fortune"), ("DivinationCard", "The Doctor"), ("Artifact", "Exotic Coinage"),
    ("Oil", "Golden Oil"), ("UniqueWeapon", "Starforge"), ("UniqueArmour", "Kaom's Heart"), ("UniqueAccessory", "Headhunter"), ("UniqueFlask", "Dying Sun"), ("UniqueJewel", "Watcher's Eye"),
    ("SkillGem", "Empower Support"), ("DeliriumOrb", "Delirium Orb"), ("Essence", "Deafening Essence of Greed"), ("Fossil", "Pristine Fossil"), ("Resonator", "Prime Chaotic Resonator"), ("Vial", "Vial of Fate"),
    // Their rows are a map's layout, a jewel's passive, a tier: the item they are of.
    ("ScryingOrb", "Scrying Orb"), ("ForbiddenJewel", "Forbidden Flame"), ("BlightedMap", "Blighted Map"), ("BlightRavagedMap", "Blight-ravaged Map"), ("IncursionTemple", "Chronicle of Atzoatl"),
    ("ValdoMap", "Valdo's Puzzle Box"), ("Scarab", "Ambush Scarab"), ("Memory", "Memory of Reverence"),
];
const ART_POE2: Words = &[("Currency", "Exalted Orb"), ("Breach", "Breachstone"), ("Expedition", "Expedition Logbook"), ("Verisium", "Verisium")];
fn word(list: Words, kind: &str) -> Option<&'static str> { list.iter().find(|w| w.0 == kind).map(|w| w.1) }

/// "UniqueWeapon" reads as "Unique Weapons". `known`: PoE 2's.
pub fn label(kind: &str, known: Option<&Known>) -> String {
    let own = known.and_then(|k| word(LABELS_POE2, kind).map(String::from).or_else(|| k.labels.get(kind).cloned()));
    own.or_else(|| word(LABELS, kind).map(String::from)).unwrap_or_else(|| {
        let mut out = String::new();
        let mut small = false;
        for c in kind.chars() {
            if c.is_ascii_uppercase() && small { out.push(' ') }
            small = c.is_ascii_lowercase();
            out.push(c);
        }
        if !out.ends_with('s') { out.push('s') }
        out
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Category {
    pub kind: Arc<str>,
    pub label: String,
    pub count: usize,
    /// The items whose art may stand for it, the first that has any.
    pub art: Vec<Arc<str>>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Group { pub label: &'static str, pub all: Vec<Category> }

/// Those with an item, priced or not, grouped as on poe.ninja.
pub fn groups(list: &List, extra: &Extras, known: Option<&Known>) -> Vec<Group> {
    let mut found: Vec<(Arc<str>, usize, Vec<Arc<str>>)> = vec![];
    let mut at: HashMap<Arc<str>, usize> = HashMap::new();
    let mut add = |kind: &Arc<str>, name: &Arc<str>, sample: bool| {
        let i = *at.entry(kind.clone()).or_insert_with(|| { found.push((kind.clone(), 0, vec![])); found.len() - 1 });
        found[i].1 += 1;
        if sample && found[i].2.len() < 8 { found[i].2.push(name.clone()) }
    };
    for i in &list.items { add(&i.kind, &i.name, true) }
    let priced: HashSet<&str> = list.items.iter().map(|i| &*i.kind).collect();
    for (kind, rows) in &extra.0 { for r in rows { add(kind, &r.name, !priced.contains(&**kind)) } }

    let poe2 = known.is_some();
    let mut left: Vec<Option<Category>> = found.into_iter().map(|(kind, count, sample)| {
        let art = word(if poe2 { ART_POE2 } else { ART }, &kind).map(Arc::from).into_iter().chain(sample).collect();
        Some(Category { label: label(&kind, known), kind, count, art })
    }).collect();
    let mut out: Vec<Group> = if poe2 { POE2 } else { POE1 }.iter().map(|(label, kinds)| Group { label, all: kinds.iter().filter_map(|k| left[*at.get(*k)?].take()).collect() }).collect();
    out[0].all.extend(left.into_iter().flatten());
    out.retain(|g| !g.all.is_empty());
    out
}

// ---- what poe.ninja doesn't price (PoE 2) ----

/// What the game has, by its own files: the trade site's exchange groups and every unique.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Known { groups: Vec<Exchange>, labels: HashMap<String, String>, uniques: Vec<Unique> }
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
struct Exchange { id: String, label: String, names: Vec<String> }
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
struct Unique { name: String, #[serde(default)] unique: Base, #[serde(default)] tags: Vec<String>, /** The game dropped it. */ #[serde(default)] gone: serde_json::Value }
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
struct Base { #[serde(default)] base: String }

/// The category that lists an exchange group.
fn of_group(id: &str) -> String { type_for_slug(&slug_for_type(id, true), id, true).into() }

impl Known {
    /// `root`: the folder that holds `data` (`Cx::data_root`).
    pub fn load(root: &Path) -> Known {
        let root = root.join("data");
        #[derive(Deserialize)]
        struct File { groups: Vec<Exchange> }
        let groups = std::fs::read(root.join("poe2/exchange-groups.json")).ok().and_then(|b| serde_json::from_slice::<File>(&b).ok()).map(|f| f.groups).unwrap_or_default();
        let items = std::fs::read_to_string(root.join("poe2/en/items.ndjson")).unwrap_or_default();
        Known::new(groups, items.lines().filter(|l| l.contains("\"namespace\":\"UNIQUE\"")).filter_map(|l| serde_json::from_str::<Unique>(l).ok()).filter(|u| matches!(u.gone, serde_json::Value::Null | serde_json::Value::Bool(false))).collect())
    }
    fn new(groups: Vec<Exchange>, uniques: Vec<Unique>) -> Known {
        let mut labels = HashMap::new();
        for g in &groups { labels.entry(of_group(&g.id)).or_insert_with(|| g.label.clone()); }
        Known { groups, labels, uniques }
    }
}

/// poe.ninja's category of a unique, by its item's tags. None: one it doesn't list.
fn unique_kind(tags: &[String]) -> Option<&'static str> {
    let has = |l: &[&str]| tags.iter().any(|t| l.contains(&&**t));
    Some(match () {
        _ if has(&["demigods"]) => return None,
        _ if has(&["flask"]) => if has(&["utility_flask"]) { "UniqueCharm" } else { "UniqueFlask" },
        _ if has(&["jewel"]) => "UniqueJewel",
        _ if has(&["tower_augment"]) => "UniqueTablet",
        _ if tags.iter().any(|t| t.ends_with("sanctum_relic")) => "UniqueSanctumRelic",
        _ if has(&["ring", "amulet", "belt"]) => "UniqueAccessory",
        _ if has(&["armour", "quiver", "shield", "focus"]) => "UniqueArmour",
        _ if has(&["weapon", "onehand", "twohand"]) => "UniqueWeapon",
        _ => return None,
    })
}

/// `chaos`: over the last league's first days. None: no price at all.
#[derive(Clone, Debug, PartialEq)]
pub struct Extra { pub name: Arc<str>, pub variant: Arc<str>, pub chaos: Option<f64> }
/// By category, in the order they are found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Extras(pub Vec<(Arc<str>, Vec<Extra>)>);
impl Extras {
    pub fn of(&self, kind: &str) -> &[Extra] { self.0.iter().find(|e| &*e.0 == kind).map_or(&[], |e| &e.1) }
    fn add(&mut self, kind: &str, row: Extra) {
        match self.0.iter_mut().find(|e| &*e.0 == kind) { Some(e) => e.1.push(row), None => self.0.push((kind.into(), vec![row])) }
    }

    pub fn new(book: &PriceBook, list: &List, known: &Known) -> Extras {
        let mut out = Extras::default();
        let mut taken: HashSet<(Arc<str>, Arc<str>)> = list.items.iter().map(|i| (i.name.clone(), i.variant.clone())).collect();
        let mut named: HashSet<Arc<str>> = list.items.iter().map(|i| i.name.clone()).collect();
        for b in book.stand_ins() {
            for r in book.rows(b) {
                let (name, variant): (Arc<str>, Arc<str>) = (r.name.into(), r.variant.unwrap_or_default().into());
                if !taken.insert((name.clone(), variant.clone())) { continue }
                named.insert(name.clone());
                out.add(&b.kind, Extra { name, variant, chaos: Some(r.chaos) });
            }
        }
        for g in &known.groups {
            let kind = of_group(&g.id);
            for name in &g.names {
                let name: Arc<str> = name.as_str().into();
                if taken.insert((name.clone(), "".into())) { out.add(&kind, Extra { name, variant: "".into(), chaos: None }) }
            }
        }
        // One priced under any base isn't there again: a base that got another name would read as a second item.
        for u in &known.uniques {
            if u.unique.base.is_empty() || named.contains(&*u.name) { continue }
            let Some(kind) = unique_kind(&u.tags) else { continue };
            let variant = match kind { "UniqueFlask" => "", "UniqueSanctumRelic" => "Relic", _ => &u.unique.base };
            let (name, variant): (Arc<str>, Arc<str>) = (u.name.as_str().into(), variant.into());
            if taken.insert((name.clone(), variant.clone())) { out.add(kind, Extra { name, variant, chaos: None }) }
        }
        out
    }
}

// ---- a category's rows ----

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Range { H3, H6, H12, H24, D2, D3, #[default] D7 }
impl Range {
    pub const ALL: [Range; 7] = [Range::H3, Range::H6, Range::H12, Range::H24, Range::D2, Range::D3, Range::D7];
    pub fn id(self) -> &'static str { match self { Range::H3 => "3h", Range::H6 => "6h", Range::H12 => "12h", Range::H24 => "24h", Range::D2 => "2d", Range::D3 => "3d", Range::D7 => "7d" } }
    pub fn of(id: &str) -> Range { Range::ALL.into_iter().find(|r| r.id() == id).unwrap_or_default() }
    pub fn long(self) -> &'static str { match self { Range::H3 => "Last 3 Hours", Range::H6 => "Last 6 Hours", Range::H12 => "Last 12 Hours", Range::H24 => "Last 24 Hours", Range::D2 => "Last 2 Days", Range::D3 => "Last 3 Days", Range::D7 => "Last 7 Days" } }
    pub fn ms(self) -> f64 { HOUR * match self { Range::H3 => 3., Range::H6 => 6., Range::H12 => 12., Range::H24 => 24., Range::D2 => 48., Range::D3 => 72., Range::D7 => 168. } }
    /// From the prices the app saved: poe.ninja has one a day.
    pub fn saved(self) -> bool { self.ms() < 72. * HOUR }
    /// Days of poe.ninja's own line that cover it.
    pub fn days(self) -> Option<usize> { match self { Range::H24 => Some(1), Range::D2 => Some(2), Range::D3 => Some(3), Range::D7 => Some(WEEK), _ => None } }
}

/// What the app saved over a range ("market-series"): a price at each time, by name and variant.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Series { pub times: Vec<f64>, pub rows: HashMap<String, Vec<Option<f64>>> }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Price {
    pub name: Arc<str>,
    pub variant: Arc<str>,
    /// None: nobody knows.
    pub chaos: Option<f64>,
    /// Of the last league's first days, not poe.ninja's price.
    pub est: bool,
    pub gaps: u32,
    pub vol: Option<f64>,
    /// The week, by the days it has a price of.
    pub week: Past,
    /// Since yesterday, in %.
    pub day: Option<f64>,
    poe2: bool,
    graph: Vec<Option<f64>>,
    /// Over the picked time: its prices, when they were (empty if it can't be told), and the change in %.
    pub line: Vec<f64>,
    pub times: Vec<f64>,
    pub change: Option<f64>,
    /// How many days the change is over, when its prices don't go back as far as was asked.
    pub short: Option<usize>,
}
impl Price {
    fn value(&self) -> f64 { self.chaos.unwrap_or(0.) }
    /// Its line and change over `asked` days, as far as there are prices.
    fn goes(&mut self, p: Past, asked: usize, now: f64) {
        self.short = Some(p.covers()).filter(|n| *n < asked);
        (self.line, self.times) = p.days.iter().map(|d| (d.chaos, now - d.ago as f64 * DAY)).unzip();
        self.change = p.change;
    }
}

pub(crate) fn part(v: Option<f64>) -> Option<f64> { v.map(|v| 1. + v / 100.).filter(|p| *p > 0.) }
pub(crate) fn day_change(graph: &[Option<f64>]) -> Option<f64> {
    let [.., before, today] = graph else { return None };
    Some(((1. + (*today)? / 100.) / part(*before)? - 1.) * 100.)
}

/// poe.ninja's rows, then what it has no price for, each over its 7 days.
pub fn rows(book: &PriceBook, kind: &str, extra: &[Extra]) -> Vec<Price> {
    let mut seen = HashSet::new();
    // What each is judged by. A row that has no line at all says nothing of its days.
    let mut judged: Vec<Option<Vec<Option<f64>>>> = vec![];
    let mut out: Vec<Price> = book.listed().find(|b| b.kind == kind).into_iter().flat_map(|b| book.lines_of(b)).filter_map(|r| {
        let (name, variant): (Arc<str>, Arc<str>) = ((&*r.name).into(), r.variant.as_deref().unwrap_or_default().into());
        if !seen.insert((name.clone(), variant.clone())) { return None }
        judged.push(r.judged().map(<[_]>::to_vec));
        let graph = r.graph.unwrap_or_default();
        let week = past::past(r.chaos, &graph, WEEK, book.poe2);
        Some(Price { name, variant, chaos: Some(r.chaos), vol: r.vol, week, day: day_change(&graph), graph, poe2: book.poe2, ..Price::default() })
    }).collect();
    let days = book.feed_days();
    let own = judged.iter().flatten().map(|g| graph_history(g)).max().unwrap_or(0).min(days);
    for (r, g) in out.iter_mut().zip(&judged) { r.gaps = g.as_ref().map_or(0, |g| category_gaps(g, own, days)) }
    out.extend(extra.iter().map(|e| Price { name: e.name.clone(), variant: e.variant.clone(), chaos: e.chaos, est: e.chaos.is_some(), ..Price::default() }));
    out
}

/// Gives each row its line and change over the range. `saved`: None while it's read.
pub fn over(rows: &mut [Price], range: Range, saved: Option<&Series>, now: f64) {
    for r in rows {
        (r.line, r.times, r.change, r.short) = Default::default();
        let Some(chaos) = r.chaos.filter(|_| !r.est) else { continue };
        if range == Range::D7 { r.goes(r.week.clone(), WEEK, now) }
        else if range.saved() && saved.is_none() { continue }
        else if let Some((own, first, times)) = saved.filter(|_| range.saved()).and_then(|s| { let own = s.rows.get(&format!("{}\0{}", r.name, r.variant))?; Some((own, (*own.first()?).filter(|f| *f > 0.)?, &s.times)) }) {
            (r.line, r.times) = own.iter().zip(times).filter_map(|(v, t)| Some((v.filter(|v| *v > 0.)?, *t))).chain([(chaos, now)]).unzip();
            r.change = Some((chaos / first - 1.) * 100.);
        }
        else if let Some(days) = range.days() { r.goes(past::past(chaos, &r.graph, days, r.poe2), days, now) }
        if r.line.len() < 2 { r.times.clear() }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort { #[default] Value, Name, Change }
impl Sort {
    pub fn id(self) -> &'static str { match self { Sort::Value => "value", Sort::Name => "name", Sort::Change => "change" } }
    pub fn of(id: &str) -> Sort { match id { "name" => Sort::Name, "change" => Sort::Change, _ => Sort::Value } }
}
/// Those with no price come last, by name, unless it's names that are sorted.
pub fn sort(rows: &mut [Price], by: Sort, desc: bool) {
    let turn = |o: Ordering| if desc { o.reverse() } else { o };
    let dear = |a: &Price, b: &Price| b.value().total_cmp(&a.value());
    let last = |a: &Price, b: &Price| a.chaos.is_none().cmp(&b.chaos.is_none()).then_with(|| if a.chaos.is_none() && b.chaos.is_none() { locale_cmp(&a.name, &b.name) } else { Ordering::Equal });
    match by {
        Sort::Name => rows.sort_by(|a, b| turn(locale_cmp(&a.name, &b.name)).then_with(|| dear(a, b))),
        Sort::Value => rows.sort_by(|a, b| last(a, b).then_with(|| turn(a.value().total_cmp(&b.value())))),
        Sort::Change => rows.sort_by(|a, b| last(a, b).then_with(|| match (a.change, b.change) {
            (Some(x), Some(y)) => turn(x.total_cmp(&y)),
            (None, None) => dear(a, b),
            (x, y) => x.is_none().cmp(&y.is_none()),
        })),
    }
}

/// Typed words, in any order.
fn words(typed: &str) -> Vec<String> { typed.to_lowercase().split_whitespace().map(String::from).collect() }
fn has(words: &[String], name: &str, variant: &str) -> bool { let text = format!("{name} {variant}").to_lowercase(); words.iter().all(|w| text.contains(&**w)) }

#[derive(Clone, Copy, Debug, Default)]
pub struct Only<'a> { pub typed: &'a str, /** Without those hardly anybody trades, or poe.ninja doesn't price. */ pub sure: bool, pub corrupted: Corrupted }
/// The places in `rows` of those that are shown.
pub fn filter(rows: &[Price], kind: &str, only: Only, poe2: bool) -> Vec<usize> {
    let typed = words(only.typed);
    let gems = kind == "SkillGem" && only.corrupted != Corrupted::Any;
    rows.iter().enumerate().filter(|(_, r)| (typed.is_empty() || has(&typed, &r.name, &r.variant))
        && (!only.sure || !r.est && r.chaos.is_some() && thin_mark(r.gaps, r.vol, poe2).is_none())
        && (!gems || r.variant.ends_with('c') == (only.corrupted == Corrupted::Only))).map(|(i, _)| i).collect()
}
/// How many each other category has of what is typed, most first.
pub fn also_in(groups: &[Group], list: &List, extra: &Extras, typed: &str, now: &str) -> Vec<(Arc<str>, usize)> {
    if typed.trim().chars().count() < 2 { return vec![] }
    let typed = words(typed);
    let mut count: HashMap<&str, usize> = HashMap::new();
    let all = list.items.iter().map(|i| (&i.kind, &i.name, &i.variant)).chain(extra.0.iter().flat_map(|(k, l)| l.iter().map(move |r| (k, &r.name, &r.variant))));
    for (kind, name, variant) in all { if &**kind != now && has(&typed, name, variant) { *count.entry(kind).or_default() += 1 } }
    let mut out: Vec<(Arc<str>, usize)> = groups.iter().flat_map(|g| &g.all).filter_map(|c| Some((c.kind.clone(), *count.get(&*c.kind)?))).collect();
    out.sort_by_key(|c| std::cmp::Reverse(c.1));
    out
}

// ---- how a price reads ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Main { /** Chaos, or exalts in PoE 2. */ Small, Divine, /** "1 div / N", as poe.ninja writes what costs less than one. */ Bulk }
/// The price in the player's unit, and the other one under it once it's worth a divine.
pub fn units(name: &str, chaos: f64, rates: &Rates) -> (Main, Option<Main>) {
    // An Exalted Orb reads as what a divine buys of it.
    let exalt = rates.exalt.filter(|_| name != "Exalted Orb");
    let Some(divine) = rates.divine else { return (Main::Small, None) };
    if chaos < exalt.unwrap_or(1.) { return (Main::Bulk, None) }
    if name == "Divine Orb" { return (Main::Small, None) }
    let main = if rates.pick == PriceUnit::Divine || worth_a_divine(chaos, divine) { Main::Divine } else { Main::Small };
    (main, (chaos >= divine).then_some(if main == Main::Divine { Main::Small } else { Main::Divine }))
}
/// A long variant, or a PoE 2 unique's base, has a line of its own under the name.
pub fn two_lines(kind: &str, variant: &str, poe2: bool) -> bool { variant.encode_utf16().count() > 24 || !variant.is_empty() && poe2 && kind.starts_with("Unique") }

pub const NO_PRICE: &str = "poe.ninja has no price for this yet.";
pub const ESTIMATE: &str = "poe.ninja has no price for this yet: what it was worth over the last league's first days.";
/// "+12%", "−3.4%".
pub fn percent(v: f64) -> String {
    let a = v.abs();
    format!("{}{}%", if v == 0. { "" } else if v < 0. { "−" } else { "+" }, woke_net::js::to_fixed(a, usize::from(a < 10.)))
}
/// Under a row's item: how it moved, and a filled dot for each day it had a price.
pub fn note(r: &Price, range: Range) -> String {
    if r.est || r.chaos.is_none() { return NO_PRICE.into() }
    let said = |c: Option<f64>| c.map_or("not enough data".into(), percent);
    let mut out = format!("1 day: {}", said(r.day));
    // A shorter past isn't called a week.
    let covers = if r.week.change.is_some() { r.week.covers() } else { WEEK };
    if covers == WEEK { out += &format!(" · 7 days: {}", said(r.week.change)) } else if covers > 1 { out += &format!(" · {}: {}", days_text(covers), said(r.week.change)) }
    if range != Range::D7 && r.short.is_none() { out += &format!(" · {}: {}", woke_base::text::capital(&range.long().to_lowercase()), said(r.change)) }
    // Today last. A row poe.ninja sent no line for says nothing of its days.
    let had: Vec<bool> = (0..GRAPH_DAYS).rev().map(|ago| r.graph.is_empty() || r.week.days.iter().any(|d| d.ago == ago)).collect();
    let count = had.iter().filter(|h| **h).count();
    let days = if r.graph.is_empty() { return out } else if count == GRAPH_DAYS { "Priced every day".into() } else if r.poe2 { format!("Saved prices of {count} of the last 7 days") } else { format!("Priced on {count} of the last 7 days") };
    format!("{out}\n{}  {days}", had.iter().map(|h| if *h { '●' } else { '○' }).collect::<String>())
}
