//! Rare jewels: every prefix and suffix they roll, a row for each mod with its tiers in one
//! range, and the trade search for those ticked (rare/pool.ts, query.ts, trade.ts).
use crate::megalo::{num, price_filter};
use crate::tags;
use regex::Regex;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;
use woke_core::data::{StatGroupResolver, StatOrGroup};
use woke_core::{GameData, Stat};
use woke_net::related::unique::stat_match_texts;

pub struct Col { /** As the file calls it. */ pub kind: &'static str, pub base: &'static str, pub short: &'static str, pub colour: u32 }
/// Each game's plain jewels, and its other kind: Abyss jewels, Time-Lost jewels.
pub struct Kinds { pub label: &'static str, pub category: &'static str, pub cols: &'static [Col], /** A base that rolls every column too. */ pub also: Option<&'static str> }
const fn col(kind: &'static str, base: &'static str, short: &'static str, colour: u32) -> Col { Col { kind, base, short, colour } }
const RED: u32 = 0xd2483a;
const GREEN: u32 = 0x49b35a;
const BLUE: u32 = 0x4a7fe0;
static KINDS: [[Kinds; 2]; 2] = [
    [
        Kinds { label: "Jewels", category: "jewel.base", also: None, cols: &[col("Crimson_Jewel", "Crimson Jewel", "Crimson", RED), col("Viridian_Jewel", "Viridian Jewel", "Viridian", GREEN), col("Cobalt_Jewel", "Cobalt Jewel", "Cobalt", BLUE)] },
        Kinds { label: "Abyss", category: "jewel.abyss", also: None, cols: &[col("Murderous_Eye_Jewel", "Murderous Eye Jewel", "Murderous", RED), col("Searching_Eye_Jewel", "Searching Eye Jewel", "Searching", GREEN), col("Hypnotic_Eye_Jewel", "Hypnotic Eye Jewel", "Hypnotic", BLUE), col("Ghastly_Eye_Jewel", "Ghastly Eye Jewel", "Ghastly", 0xb9b3c9)] },
    ],
    [
        Kinds { label: "Jewels", category: "jewel", also: Some("Diamond"), cols: &[col("Ruby", "Ruby", "Ruby", RED), col("Emerald", "Emerald", "Emerald", GREEN), col("Sapphire", "Sapphire", "Sapphire", BLUE)] },
        Kinds { label: "Time-Lost", category: "jewel", also: None, cols: &[col("Time-Lost_Ruby", "Time-Lost Ruby", "Ruby", RED), col("Time-Lost_Emerald", "Time-Lost Emerald", "Emerald", GREEN), col("Time-Lost_Sapphire", "Time-Lost Sapphire", "Sapphire", BLUE)] },
    ],
];
pub fn kinds(poe2: bool, alt: bool) -> &'static Kinds { &KINDS[usize::from(poe2)][usize::from(alt)] }
pub fn file(poe2: bool) -> &'static str { if poe2 { "poe2/mod-tiers.json" } else { "jewel-mods.json" } }

#[derive(Deserialize)]
struct Class { mods: Vec<Vec<Value>>, #[serde(default)] desecrated: Vec<Vec<Value>> }
#[derive(Deserialize)]
struct File { texts: Vec<String>, classes: HashMap<String, Value> }
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Emotion { name: String, time_lost: bool, adds: HashMap<String, Vec<Vec<Value>>> }
#[derive(Deserialize)]
struct Emotions { emotions: Vec<Emotion> }

/// Where a mod comes from. Each is its own stat on the trade site, so each is its own row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From { Roll, /** An Abyss mod that is revealed. */ Desecrated, /** A Liquid Emotion's. */ Instilled }
#[derive(Clone, Debug)]
pub struct Mod {
    /// Its side and its words without numbers: the same from one patch to the next.
    pub key: String,
    pub prefix: bool,
    /// "(5-15)% increased Fire Damage", over every tier.
    pub text: String,
    /// The first number's lowest and highest roll.
    pub span: Option<(f64, f64)>,
    pub tags: Vec<&'static str>,
    /// A bit for each column that rolls it.
    pub on: u8,
    pub from: From,
    pub emotions: Vec<String>,
}
impl Mod { pub fn is_on(&self, col: usize) -> bool { self.on >> col & 1 == 1 } }

macro_rules! re { ($p:literal) => {{ static R: LazyLock<Regex> = LazyLock::new(|| Regex::new($p).expect("a fixed pattern")); &*R }} }
fn wording(text: &str) -> String { re!(r"\+?\(-?[0-9.]+--?[0-9.]+\)|[+-]?[0-9]+(?:\.[0-9]+)?").replace_all(text, "#").into_owned() }
fn number() -> &'static Regex { re!(r"\((-?[0-9.]+)-(-?[0-9.]+)\)|(-?[0-9]+(?:\.[0-9]+)?)") }
fn ranges(text: &str) -> Vec<(f64, f64)> {
    let n = |m: regex::Match| m.as_str().parse().unwrap_or(f64::NAN);
    number().captures_iter(text).map(|c| match c.get(3) { Some(m) => (n(m), n(m)), None => (n(c.get(1).expect("one of two")), n(c.get(2).expect("one of two"))) }).collect()
}
/// One text with the lowest and highest number of all of them at each place.
fn merged(texts: &[&str]) -> String {
    let all: Vec<_> = texts.iter().map(|t| ranges(t)).collect();
    let mut i = 0;
    number().replace_all(texts[0], |_: &regex::Captures| {
        let at = all.iter().filter_map(|r| r.get(i));
        let (lo, hi) = at.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), r| (lo.min(r.0).min(r.1), hi.max(r.0).max(r.1)));
        i += 1;
        let n = woke_net::client::number_text;
        if lo == hi { n(lo) } else { format!("({}-{})", n(lo), n(hi)) }
    }).into_owned()
}

/// Both kinds' rows, prefixes first. `emotions`: PoE 2's; without them the rest is listed.
pub fn read(bytes: &[u8], emotions: Option<&[u8]>, poe2: bool) -> Option<[Vec<Mod>; 2]> {
    let mut f: File = serde_json::from_slice(bytes).ok()?;
    let emotions: Vec<Emotion> = emotions.and_then(|e| serde_json::from_slice::<Emotions>(e).ok()).map(|e| e.emotions).unwrap_or_default();
    let texts = std::mem::take(&mut f.texts);
    Some([false, true].map(|alt| rows(&texts, &mut f.classes, &emotions, kinds(poe2, alt))))
}
fn rows<'a>(texts: &'a [String], classes: &mut HashMap<String, Value>, emotions: &'a [Emotion], k: &Kinds) -> Vec<Mod> {
    struct Made<'a> { key: String, prefix: bool, from: From, texts: Vec<&'a str>, on: u8, emotions: Vec<String> }
    let (mut made, mut at): (Vec<Made>, HashMap<String, usize>) = Default::default();
    let mut add = |prefix: bool, from: From, text: Option<&'a str>, col: usize, emotion: Option<&str>| {
        let Some(text) = text.filter(|t| !t.is_empty()) else { return };
        let key = format!("{}|{}{}", if prefix { "prefix" } else { "suffix" }, wording(text), match from { From::Roll => "", From::Desecrated => "|desecrated", From::Instilled => "|instilled" });
        let i = *at.entry(key.clone()).or_insert_with(|| { made.push(Made { key, prefix, from, texts: vec![], on: 0, emotions: vec![] }); made.len() - 1 });
        let m = &mut made[i];
        m.texts.push(text);
        m.on |= 1 << col;
        if let Some(e) = emotion.filter(|e| !m.emotions.iter().any(|h| h == e)) { m.emotions.push(e.into()) }
    };
    let read: Vec<Class> = k.cols.iter().map(|c| classes.remove(c.kind).and_then(|c| serde_json::from_value(c).ok()).unwrap_or(Class { mods: vec![], desecrated: vec![] })).collect();
    for from in [From::Roll, From::Desecrated] {
        for (col, c) in read.iter().enumerate() {
            for m in if from == From::Roll { &c.mods } else { &c.desecrated } { add(m.first() == Some(&json!(1)), from, m.get(3).and_then(Value::as_u64).and_then(|t| texts.get(t as usize)).map(String::as_str), col, None) }
        }
    }
    for (col, c) in k.cols.iter().enumerate() {
        let (lost, colour) = c.kind.strip_prefix("Time-Lost_").map_or((false, c.kind), |c| (true, c));
        for e in emotions.iter().filter(|e| e.time_lost == lost) {
            for a in e.adds.get(colour).into_iter().flatten() { add(a.first() == Some(&json!(1)), From::Instilled, a.get(2).and_then(Value::as_str), col, Some(&e.name)) }
        }
    }
    let mut out: Vec<Mod> = made.into_iter().map(|m| {
        let text = merged(&m.texts);
        let nums = ranges(&text);
        // "Adds # to #": the trade site's value is the average of the two.
        let pair = re!(r"^[^0-9(]*\(?[0-9.-]+\)? to \(?[0-9.-]+\)? ").is_match(&text);
        let span = match &nums[..] { [a, b, ..] if pair => Some(((a.0 + b.0) / 2., (a.1 + b.1) / 2.)), [a, ..] => Some(*a), _ => None };
        Mod { key: m.key, prefix: m.prefix, tags: tags::of_mod(&text), text, span: span.map(|(a, b)| (a.min(b), a.max(b))), on: m.on, from: m.from, emotions: m.emotions }
    }).collect();
    out.sort_by_key(|m| !m.prefix);
    out
}

// ---- the search ----

/// PoE 2: the trade stats a jewel can have, as one wording can be an armour piece's too.
pub fn jewel_stats(bytes: &[u8]) -> Option<HashSet<u64>> {
    #[derive(Deserialize)] struct Kind { cls: String, ids: Vec<u64> }
    #[derive(Deserialize)] struct Pools { kinds: HashMap<String, Kind> }
    let ids: HashSet<u64> = serde_json::from_slice::<Pools>(bytes).ok()?.kinds.into_values().filter(|k| k.cls == "Jewel").flat_map(|k| k.ids).collect();
    (!ids.is_empty()).then_some(ids)
}
/// A mod's stat on the trade site, and whether the site has it the other way round.
pub fn stat(data: &GameData, text: &str, from: From, jewels: Option<&HashSet<u64>>) -> Option<(String, bool)> {
    // A stat the game wraps over two lines matches whole; a mod of two stats by its first line.
    let first = text.split('\n').next().filter(|f| *f != text);
    for line in [Some(text), first].into_iter().flatten() {
        // "for 4 seconds" is part of some stats' own text.
        let fixed = re!(r"[+-]?\(-?[0-9.]+-[0-9.]+\)").replace_all(line, "#").into_owned();
        for words in stat_match_texts(line).into_iter().chain([fixed]) {
            let Some(found) = data.stat_or_group_by_match(&words) else { continue };
            let stats: Vec<Stat> = match found {
                StatOrGroup::Stat(s) => vec![*s],
                // PoE 1 names it by the item: only the one a jewel has.
                StatOrGroup::Group(g) => match &g.resolve {
                    StatGroupResolver::Select { test } => { let at = test.iter().position(|t| t.as_deref() == Some("Jewel")).or_else(|| test.iter().position(Option::is_none)); at.and_then(|i| g.stats.into_iter().nth(i)).into_iter().collect() }
                    _ => g.stats,
                },
            };
            let mut best: Option<(u8, String, bool)> = None;
            for s in &stats {
                let Some(m) = s.matcher(&words) else { continue };
                let flip = (m.negate == Some(true)) != (s.trade.inverted == Some(true));
                let kind = match from { From::Roll => "explicit", From::Desecrated => "desecrated", From::Instilled => "crafted" };
                for id in s.trade.ids.get(kind).or_else(|| s.trade.ids.get("explicit")).unwrap_or_default() {
                    let part = |id: &str| id.split('_').nth(1).map(str::to_string);
                    let own = part(id);
                    let on_jewels = jewels.zip(own.as_ref().and_then(|n| n.parse().ok())).is_some_and(|(j, n)| j.contains(&n));
                    // What can be fractured is a prefix or a suffix, not a unique's own mod of the same words.
                    let rolls = s.trade.ids.get("fractured").is_some_and(|f| f.iter().any(|f| part(f) == own));
                    let good = if on_jewels { 2 } else { u8::from(rolls) };
                    if best.as_ref().is_none_or(|b| good > b.0) { best = Some((good, id.to_string(), flip)) }
                }
            }
            if let Some((_, id, flip)) = best { return Some((id, flip)) }
        }
    }
    None
}

#[derive(Clone, Debug)]
pub struct Pick { pub stat: String, pub flip: bool, /** The lowest roll it must have. */ pub min: Option<f64>, pub weight: f64, pub must: bool }
/// `weighted`: its least total, if any.
pub struct Rule<'a> { pub weighted: bool, pub need: usize, pub least: Option<f64>, pub max_div: Option<f64>, pub category: &'a str, pub base: Option<&'a str> }
/// The site takes 35: some room is left.
const MAX_FILTERS: usize = 30;
pub fn query(picks: &[Pick], r: &Rule) -> Value {
    let filter = |p: &Pick, weight: bool| {
        let mut v = serde_json::Map::new();
        if let Some(m) = p.min { if p.flip { v.insert("max".into(), num(-m)) } else { v.insert("min".into(), num(m)) }; }
        if weight { v.insert("weight".into(), num(if p.flip { -p.weight } else { p.weight })); }
        let mut f = json!({ "id": p.stat });
        if !v.is_empty() { f["value"] = v.into() }
        f["disabled"] = false.into();
        f
    };
    let (must, rest): (Vec<&Pick>, Vec<&Pick>) = picks.iter().take(MAX_FILTERS).partition(|p| p.must);
    let mut stats = vec![];
    if !must.is_empty() { stats.push(json!({ "type": "and", "filters": must.iter().map(|p| filter(p, false)).collect::<Vec<_>>() })) }
    if r.weighted {
        if !picks.is_empty() {
            // The second kind leaves a mod below its Min out of the sum; the first drops the listing.
            let mut g = json!({ "type": if rest.iter().any(|p| p.min.is_some()) { "weight2" } else { "weight" } });
            if let Some(l) = r.least.filter(|l| *l > 0.) { g["value"] = json!({ "min": num(l) }) }
            g["filters"] = must.iter().chain(&rest).map(|p| filter(p, true)).collect();
            stats.push(g)
        }
    } else if r.need.min(rest.len()) > 0 {
        stats.push(json!({ "type": "count", "value": { "min": r.need.min(rest.len()) }, "filters": rest.iter().map(|p| filter(p, false)).collect::<Vec<_>>() }))
    }
    let mut q = json!({});
    if let Some(b) = r.base { q["type"] = b.into() }
    q["stats"] = stats.into();
    q["filters"] = json!({ "type_filters": { "filters": { "category": { "option": r.category }, "rarity": { "option": "nonunique" } } } });
    if let Some(p) = price_filter(r.max_div) { q["filters"]["trade_filters"] = p }
    q
}

/// One that is ticked, as the sums below need it.
#[derive(Clone, Copy)]
pub struct Ticked<'a> { pub m: &'a Mod, pub weight: f64, pub must: bool }
impl Kinds {
    /// The one jewel all of them roll on; none when several do.
    pub fn only(&self, t: &[Ticked]) -> Option<&'static Col> {
        if t.is_empty() { return None }
        let mut fit = self.cols.iter().enumerate().filter(|(i, _)| t.iter().all(|t| t.m.is_on(*i))).map(|c| c.1);
        fit.next().filter(|_| fit.next().is_none())
    }
    /// The base a search names: none when another rolls it too.
    pub fn base(&self, t: &[Ticked]) -> Option<&'static str> { if self.also.is_some() { None } else { self.only(t).map(|c| c.base) } }
    /// No single jewel has room for all that every result must have: the musts, and the wants when a count needs them all.
    pub fn none_fits(&self, t: &[Ticked], weighted: bool, need: usize) -> bool {
        let all = !weighted && need >= t.iter().filter(|t| !t.must).count();
        let must: Vec<_> = t.iter().filter(|t| all || t.must).collect();
        self.also.is_none() && !must.is_empty() && !(0..self.cols.len()).any(|i| must.iter().all(|t| t.m.is_on(i)))
    }
    /// The highest total one jewel reaches: its 2 best prefixes and 2 best suffixes, musts first.
    pub fn best_total(&self, t: &[Ticked]) -> f64 {
        let value = |t: &Ticked| t.m.span.map_or(0., |s| s.1) * t.weight;
        let side = |of: &[Ticked], prefix: bool| {
            let mut of: Vec<_> = of.iter().filter(|t| t.m.prefix == prefix).collect();
            of.sort_by(|a, b| b.must.cmp(&a.must).then_with(|| value(b).total_cmp(&value(a))));
            of.iter().take(2).map(|t| value(t)).sum::<f64>()
        };
        let total = |of: &[Ticked]| side(of, true) + side(of, false);
        let best = if self.also.is_some() { total(t) } else {
            (0..self.cols.len()).filter(|i| t.iter().all(|t| !t.must || t.m.is_on(*i))).map(|i| total(&t.iter().filter(|t| t.m.is_on(i)).copied().collect::<Vec<_>>())).fold(0., f64::max)
        };
        woke_base::num::half_up(best)
    }
}
/// Every word typed is in the text.
pub fn has_words(text: &str, query: &str) -> bool { let (t, q) = (text.to_lowercase(), query.to_lowercase()); q.split_whitespace().all(|w| t.contains(w)) }
/// The rows to list: with something typed, all that have its words; else those of the tags, and
/// those every build wants. No tags are all of them.
pub fn shown(mods: &[Mod], tags: &[&str], query: &str) -> Vec<usize> {
    let typed = !query.trim().is_empty();
    mods.iter().enumerate().filter(|(_, m)| if typed { has_words(&m.text, query) } else { tags.is_empty() || m.tags.iter().any(|t| *t == tags::META || tags.contains(t)) }).map(|(i, _)| i).collect()
}
