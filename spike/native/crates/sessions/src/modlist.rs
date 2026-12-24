//! What a map's mods are known by: the text of a copied map, and the game's own
//! mod list read off the screen. The second is noisy, so its lines are matched
//! to the known map mods by likeness. Ported from map-mods/tooltip-parse.ts,
//! death-recap/area-list.ts and checkFromItem in death-recap/store.ts.
use crate::deaths::{Check, Mod};
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;
use woke_core::GameData;
use woke_core::data::FromAreaMods;
use woke_core::parser::item::ItemRarity;
use woke_core::parser::meta::ItemCategory;
use woke_core::parser::modifiers::ModifierType;

macro_rules! re { ($r:expr) => {{ static R: LazyLock<Regex> = LazyLock::new(|| Regex::new($r).unwrap()); &*R }} }

/// A map or waystone that was copied; none: neither, or its mods say nothing.
pub fn of_item(data: &GameData, text: &str, at: i64, position: Option<(f64, f64)>) -> Option<Check> {
    if !text.starts_with(if data.is_poe2() { "Item Class: Waystones" } else { "Item Class: Maps" }) { return None }
    let item = woke_core::parser::parse(data, text).ok()?;
    if item.category != Some(ItemCategory::Map) || item.rarity == Some(ItemRarity::Unique) || item.is_unidentified { return None }
    let mods: Vec<Mod> = item.stats_by_type.iter().filter(|c| c.kind == ModifierType::Explicit).map(|c| { let (matcher, roll) = woke_price::maps::check::prepare(c); Mod { matcher, roll } }).collect();
    let unknown: Vec<String> = item.unknown_modifiers.iter().filter(|m| m.kind == ModifierType::Explicit).map(|m| m.text.clone()).collect();
    if mods.is_empty() && unknown.is_empty() { return None }
    let name = item.map_area.as_ref().map_or_else(|| item.info.name.clone(), |a| a.name.clone());
    Some(Check { at, name, tier: item.map_tier.map(|t| t as i64), mods, unknown, position })
}

/// 3.30 brought these; the data doesn't tag them.
const NEW: [&str; 7] = [
    "Area contains the Viridian Wildwood", "Area contains a buried Apex Sentinel", "Area contains a buried Stalker Sentinel", "Area contains a buried Pandemonium Sentinel",
    "Area contains an Evocator of Ghorr", "Area contains an Evocator of Beidat", "Area contains an Evocator of K'Tash",
];
const GONE: [&str; 2] = ["+#% Chance to contain a Vaal Side Area", "Map has a Vaal Side Area"];
/// Every wording of every map mod.
pub fn wordings(data: &GameData) -> Vec<String> {
    let mut all: Vec<String> = vec![];
    for s in data.stats("AreaMods", &[]) {
        let on = match &s.from_area_mods { Some(FromAreaMods::Kind(k)) => k != "heist_exclusive", Some(FromAreaMods::Flag(b)) => *b, None => false };
        if on && !GONE.contains(&s.ref_.as_str()) { all.extend(s.matchers.iter().map(|m| m.string.clone())) }
    }
    for s in data.stats("Area contains", &[]) { if NEW.contains(&s.ref_.as_str()) { all.extend(s.matchers.iter().map(|m| m.string.clone())) } }
    // Two as like as each other: the first of them, in the order people read.
    all.sort_by_cached_key(|m| (order(m), m.clone()));
    all.dedup();
    all
}
/// Letters and digits before signs, whatever their case, as near as today's sorting needs.
fn order(s: &str) -> Vec<(u8, char)> { s.chars().map(|c| (if c == ' ' { 0 } else if c.is_ascii_digit() { 2 } else if c.is_alphabetic() { 3 } else { 1 }, c.to_ascii_lowercase())).collect() }

fn normalize(s: &str) -> String {
    let s = s.to_lowercase();
    let s = re!(r"[0-9]+(\.[0-9]+)?").replace_all(&s, "#").replace('+', "");
    let s = re!(r"#\s*%").replace_all(&s, "#%");
    let s = re!(r"[^a-z#%' ]").replace_all(&s, " ");
    woke_base::text::trim(&re!(r"\s+").replace_all(&s, " ")).into()
}
fn similarity(a: &str, b: &str) -> f64 {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let len = a.len().max(b.len());
    if len == 0 || a == b { return 1. }
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut diag = row[0];
        row[0] = i;
        for j in 1..=b.len() {
            let was = row[j];
            row[j] = (row[j] + 1).min(row[j - 1] + 1).min(diag + usize::from(a[i - 1] != b[j - 1]));
            diag = was;
        }
    }
    1. - row[b.len()] as f64 / len as f64
}

const LABELS: [&str; 11] = ["map tier", "atlas drops", "item quantity", "item rarity", "monster pack size", "quality", "more currency", "more threads", "more scarabs", "more maps", "more divination cards"];
const OTHER_LABELS: [&str; 9] = ["monster level", "item level", "map area", "reward", "conqueror map", "unique map", "scarab", "stack size", "limit"];
/// "Atlas Drops: +87%", also with a letter or two misread.
fn is_number_line(line: &str) -> bool {
    let Some(m) = re!(r"(?i)^\s*([a-z][a-z .']*?)\s*[:;.,]?\s*\+?\s*([0-9]+)\s*%?\s*(\(.*\))?\s*$").captures(line) else { return false };
    let label = m[1].to_lowercase();
    let label = re!(r"[^a-z ]").replace_all(&label, "");
    let label = re!(r"\s+").replace_all(&label, " ");
    let label = label.trim();
    OTHER_LABELS.iter().any(|o| similarity(label, o) >= 0.75) || LABELS.iter().any(|o| similarity(label, o) >= 0.7)
}

const LIKE: f64 = 0.8;
/// Below this it's a guess.
const SURE: f64 = 0.9;
const CACHE: usize = 2000;
/// Words most map mods have narrow nothing down.
const COMMON: [&str; 17] = ["increased", "reduced", "more", "less", "monsters", "monster", "area", "this", "have", "with", "from", "found", "players", "player", "chance", "damage", "additional"];
fn key_words(norm: &str) -> impl Iterator<Item = String> + '_ {
    norm.split(' ').map(|w| w.replace(['#', '%', '\''], "")).filter(|w| w.len() >= 4 && !COMMON.contains(&w.as_str()))
}
fn numbers(s: &str) -> Vec<&str> { re!("[0-9]+").find_iter(s).map(|m| m.as_str()).collect() }
/// Keeps the sign: "Players have -12% to all maximum Resistances".
fn first_number(s: &str) -> Option<f64> { re!("-?[0-9]+").find(s).and_then(|m| m.as_str().parse().ok()) }

struct Long { matcher: String, raw: Vec<String>, lines: Vec<String> }
/// The known map mods, ready to be compared with a list read off the screen.
pub struct ModList {
    known: Vec<(String, String)>,
    /// By their less common words, so a line meets a few dozen, not all.
    by_word: HashMap<String, Vec<usize>>,
    /// The words in the order they were first seen.
    words: Vec<String>,
    /// Those without such a word: always compared.
    plain: Vec<usize>,
    /// Mods over several lines, which are read one at a time.
    long: Vec<Long>,
    cache: HashMap<String, Option<(usize, f64)>>,
}
impl ModList {
    pub fn new(wordings: Vec<String>) -> ModList {
        let mut l = ModList { known: vec![], by_word: HashMap::new(), words: vec![], plain: vec![], long: vec![], cache: HashMap::new() };
        for (i, m) in wordings.into_iter().enumerate() {
            let norm = normalize(&m);
            if m.contains('\n') { l.long.push(Long { raw: m.split('\n').map(Into::into).collect(), lines: m.split('\n').map(normalize).collect(), matcher: m.clone() }) }
            let mut seen = HashSet::new();
            for w in key_words(&norm) {
                if !seen.insert(w.clone()) { continue }
                l.by_word.entry(w.clone()).or_insert_with(|| { l.words.push(w); vec![] }).push(i);
            }
            if seen.is_empty() { l.plain.push(i) }
            l.known.push((m, norm));
        }
        l
    }
    fn best(&mut self, norm: &str) -> Option<(usize, f64)> {
        if let Some(b) = self.cache.get(norm) { return *b }
        let len = norm.len() as f64;
        let mut near = HashSet::new();
        let mut among = |all: &mut dyn Iterator<Item = usize>| {
            let mut best: Option<(usize, f64)> = None;
            for i in all {
                let known = &self.known[i].1;
                // Told by the length alone, before the slow look.
                if !near.insert(i) || (known.len() as f64 - len).abs() > len * (1. - LIKE) + 2. { continue }
                let score = similarity(norm, known);
                if score >= LIKE && best.is_none_or(|b| score > b.1) { best = Some((i, score)) }
            }
            best
        };
        let words: Vec<String> = key_words(norm).collect();
        let shares = words.iter().filter_map(|w| self.by_word.get(w)).flatten().copied();
        // Every telling word was misread: all of them.
        let best = among(&mut self.plain.iter().copied().chain(shares)).or_else(|| among(&mut self.words.iter().flat_map(|w| &self.by_word[w]).copied()));
        if self.cache.len() >= CACHE { self.cache.clear() }
        self.cache.insert(norm.into(), best);
        best
    }
    /// The mods, and the lines that look like one but can't be told.
    pub fn parse(&mut self, lines: &[String]) -> (Vec<Mod>, Vec<String>) {
        // The list ends with totals. 3.30 shows quantity as "61% increased Atlas Drops in this Area".
        let total = |l: &str| re!(r"(?i)(quantity|rarity) of items found|atlas drops|pack size|more .* found in this area|area is corrupted").is_match(l);
        let lines: Vec<&String> = lines.iter().filter(|l| !l.is_empty() && !total(l)).collect();
        let norms: Vec<String> = lines.iter().map(|l| normalize(l)).collect();
        let (mut mods, mut weak, mut used, mut map) = (vec![], vec![], HashSet::new(), false);
        for m in &self.long {
            // Fixed numbers tell one mod from another, though both read alike.
            let is = |i: usize, j: usize| similarity(&norms[i + j], &m.lines[j]) >= SURE && { let fixed = numbers(&m.raw[j]); fixed.is_empty() || fixed == numbers(lines[i + j]) };
            let Some(i) = (0..(norms.len() + 1).saturating_sub(m.lines.len())).find(|i| (0..m.lines.len()).all(|j| is(*i, j))) else { continue };
            let roll = m.raw.iter().position(|r| r.contains('#')).and_then(|j| first_number(lines[i + j]));
            mods.push(Mod { matcher: m.matcher.clone(), roll });
            used.extend(i..i + m.lines.len());
        }
        let mut seen: HashSet<String> = mods.iter().map(|m| m.matcher.clone()).collect();
        for (i, (line, norm)) in lines.iter().zip(&norms).enumerate() {
            if re!(r"(?i)\bmap\s*\(\s*tier\s*([0-9]+)\s*\)").is_match(line) || is_number_line(line) { map = true; continue }
            let found = if norm.len() < 8 { None } else { self.best(norm) };
            if let Some((k, _)) = found && seen.insert(self.known[k].0.clone()) { mods.push(Mod { matcher: self.known[k].0.clone(), roll: first_number(line) }) }
            if used.contains(&i) { continue }
            let unsure = match found {
                Some((_, score)) => score < SURE,
                None => !["area is influenced by the elder", "area is influenced by the shaper"].iter().any(|n| similarity(norm, n) >= SURE)
                    && norm.len() >= 15 && re!(r"^(monsters?|players?|rare|unique|area|buffs|auras|debuffs|the maven|#% (more|less|increased|reduced))").is_match(norm),
            };
            if unsure { weak.push(line.to_string()) }
        }
        // Something else on the screen.
        if !map && mods.is_empty() { return (mods, vec![]) }
        mods.retain(|m| !total(&m.matcher));
        (mods, weak)
    }
}
