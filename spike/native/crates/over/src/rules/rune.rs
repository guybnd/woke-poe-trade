//! Gilded runes in the Runeshape Combinations panel (PoE 2): which each is and
//! which to take. The row's reward and the rune's place in the row name it from
//! the game's table; its glyph does when the reward can't be read. Ported from runes.ts.
use super::text::{apart, compact, words};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

#[derive(Debug, Deserialize)]
pub struct Rune { pub id: String, pub name: String, pub effect: String, pub weight: f64, /** /images/runeshape has a picture of it. */ #[serde(default)] pub icon: bool }
/// What the game draws it in, as on the screenshots of its panel: Opulent is gold, Wisdom silver and
/// seven are purple. The others are black ink there and blue in their own pictures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Colour { Blue, Purple, Gold, Silver }
impl Rune {
    pub fn colour(&self) -> Colour {
        match self.id.as_str() {
            "opulent" => Colour::Gold,
            "wisdom" => Colour::Silver,
            id if SEED.iter().any(|s| s.2 == id && matches!(s.1, 8 | 9)) => Colour::Purple,
            _ => Colour::Blue,
        }
    }
}
#[derive(Deserialize)]
struct Runes { runes: Vec<Rune> }
static RUNES: LazyLock<Vec<Rune>> = LazyLock::new(|| serde_json::from_str::<Runes>(include_str!("../../../../../../renderer/src/web/woke/runeshape/data/runes.json")).expect("the app's own file").runes);
pub fn all() -> &'static [Rune] { &RUNES }
pub fn by_id(id: &str) -> Option<&'static Rune> { RUNES.iter().find(|r| r.id == id) }

#[derive(Deserialize)]
struct Seed { bindings: Vec<(String, i64, String)> }
static SEED: LazyLock<Vec<(u64, i64, String)>> = LazyLock::new(|| {
    let s: Seed = serde_json::from_str(include_str!("../../../../../../renderer/src/web/woke/runeshape/data/seed.json")).expect("the app's own file");
    s.bindings.into_iter().map(|(h, hue, rune)| (u64::from_str_radix(&h, 16).expect("a hash"), hue, rune)).collect()
});

/// A rune heavier than this is worth carrying.
const HEAVY: f64 = 2.;
/// Bits a glyph may differ from a known one.
const BITS: u32 = 8;

struct Combination { name: String, level: u32, quantity: u32, runes: Vec<String> }
/// The game's Combinations table (data/runeshape-combinations.json). Empty, no
/// rune is named from its reward.
#[derive(Default)]
pub struct Table { keys: Vec<(String, Vec<Combination>)>, at: HashMap<String, usize> }
#[derive(Deserialize)]
struct Rows { combinations: Vec<(String, u32, u32, Vec<String>)> }

#[derive(Debug, PartialEq, Serialize)]
pub struct Read { pub key: String, pub name: String, pub level: u32, pub quantity: u32 }
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Reward { pub name: String, pub quantity: u32 }

/// "level 19" from `i` on, with how long it is.
fn level_at(s: &[char], i: usize) -> Option<(u32, usize)> {
    let word = |c: &char| c.is_ascii_alphanumeric() || *c == '_';
    if i > 0 && word(&s[i - 1]) || !s[i..].iter().zip("level".chars()).all(|(a, b)| a.to_ascii_lowercase() == b) || s.len() < i + 5 { return None }
    let mut at = i + 5;
    while s.get(at).is_some_and(|c| c.is_whitespace()) { at += 1 }
    let n: String = s[at..].iter().take_while(|c| c.is_ascii_digit()).collect();
    let end = at + n.len();
    ((1..=2).contains(&n.len()) && !s.get(end).is_some_and(word)).then(|| (n.parse().unwrap(), end - i))
}
/// 0 is read as O and 1 as I, l or | now and then.
fn number(s: &str) -> u32 { s.chars().map(|c| match c { 'O' | 'o' => '0', 'I' | 'i' | 'l' | '|' => '1', c => c }).collect::<String>().parse().unwrap_or(0) }
fn like_digit(c: char) -> bool { c.is_ascii_digit() || "OoIl|".contains(c) }
fn times(c: char) -> bool { "xX×".contains(c) }

/// "10x Divine Orb", "Uncut Skill Gem (Level 19)", "Divine Orb x10".
pub fn read(text: &str) -> Read {
    let all: Vec<char> = text.trim().chars().collect();
    let level = (0..all.len()).find_map(|i| level_at(&all, i)).map_or(0, |l| l.0);
    let from = all.iter().rposition(|c| *c == ':').filter(|i| i + 1 < all.len()).map_or(0, |i| i + 1);
    let s = &all[from..];
    let (mut t, mut i) = (String::new(), 0);
    while i < s.len() {
        let open = (s[i] == '(') as usize;
        match (i + open < s.len()).then(|| level_at(s, i + open)).flatten() {
            Some((_, n)) => { i += open + n; if s.get(i) == Some(&')') { i += 1 } t.push(' ') }
            None => { t.push(s[i]); i += 1 }
        }
    }
    let t = t.trim();
    let mut quantity = 0;
    let lead = || {
        let first = t.chars().next()?;
        let more: fn(char) -> bool = if first.is_ascii_digit() { like_digit } else if "Iil|".contains(first) { |c| c.is_ascii_digit() } else { |_| false };
        let head = if first.is_ascii_digit() || "Iil|".contains(first) { t.char_indices().skip(1).take(2).take_while(|(_, c)| more(*c)).last().map_or(first.len_utf8(), |(i, c)| i + c.len_utf8()) } else { 0 };
        let rest = t[head..].trim_start();
        let after = rest.strip_prefix(times)?;
        let name = after.trim_start();
        (name.len() < after.len()).then(|| (if head > 0 { number(&t[..head]) } else { 1 }, name))
    };
    let trail = || {
        let n = t.chars().rev().take_while(|c| like_digit(*c)).count();
        let tail = &t[t.char_indices().rev().nth(n.checked_sub(1)?)?.0..];
        if n > 3 || !tail.starts_with(|c: char| c.is_ascii_digit()) { return None }
        let before = t[..t.len() - tail.len()].trim_end().strip_suffix(times)?;
        let name = before.trim_end();
        (name.len() < before.len()).then(|| (number(tail), name))
    };
    let mut name = t;
    if let Some((n, rest)) = lead().or_else(trail) { (quantity, name) = (n, rest) }
    Read { key: compact(name), name: name.trim().into(), level, quantity }
}
/// Its name as the game writes it: "Ancient Rune of Blades".
fn cased(name: &str) -> String {
    name.split_whitespace().enumerate().map(|(i, w)| {
        if i > 0 && ["of", "the", "and"].contains(&w.to_ascii_lowercase().as_str()) { return w.to_lowercase() }
        woke_base::text::capital(w)
    }).collect::<Vec<String>>().join(" ")
}

impl Table {
    pub fn parse(text: &str) -> Option<Table> {
        let mut t = Table::default();
        for (name, level, quantity, runes) in serde_json::from_str::<Rows>(text).ok()?.combinations {
            let key = compact(&name);
            if key.is_empty() { continue }
            let i = *t.at.entry(key.clone()).or_insert_with(|| { t.keys.push((key, vec![])); t.keys.len() - 1 });
            t.keys[i].1.push(Combination { name, level, quantity, runes });
        }
        Some(t)
    }
    fn of(&self, key: &str) -> Vec<&Combination> {
        if let Some(i) = self.at.get(key) { return self.keys[*i].1.iter().collect() }
        let most = if key.chars().count() >= 8 { 2 } else { 1 };
        self.keys.iter().filter(|(k, _)| apart(key, k, most).is_some()).flat_map(|k| &k.1).collect()
    }
    /// A gem with levels is in the table under its name with the level.
    fn of_read(&self, r: &Read) -> Vec<&Combination> {
        if r.level > 0 {
            let leveled = self.of(&format!("{}level{}", r.key, r.level));
            if !leveled.is_empty() { return leveled }
        }
        self.of(&r.key)
    }
    /// What a row gives, as the game spells it, to price it by.
    pub fn reward(&self, text: &str) -> Option<Reward> {
        let r = read(text);
        if r.key.is_empty() { return None }
        let quantity = r.quantity.max(1);
        let list = self.of_read(&r);
        if let Some(first) = list.first() { return list.iter().all(|c| c.name == first.name).then(|| Reward { name: first.name.clone(), quantity }) }
        // One with a level that isn't in the table isn't priced as the plain gem.
        if r.level > 0 { return None }
        // Cut off ("ater Regal O"): the one name that holds it.
        if r.key.chars().count() >= 6 {
            let names: HashSet<&str> = self.keys.iter().filter(|(k, _)| k.contains(&r.key)).map(|(_, l)| l[0].name.as_str()).collect();
            if names.len() == 1 { return Some(Reward { name: names.into_iter().next()?.into(), quantity }) }
        }
        // Added to the game since: by its name as read.
        let name = cased(&r.name);
        (name.chars().count() > 3).then_some(Reward { name, quantity })
    }
    /// The rune at `cell` of a row of `cells`, when the table is sure.
    pub fn rune(&self, text: &str, cells: usize, cell: usize) -> Option<&str> {
        let r = read(text);
        if r.key.is_empty() { return None }
        let mut list = self.of_read(&r);
        if cells > 0 { list.retain(|c| c.runes.len() == cells) }
        // The recipe for a single one is listed with no number.
        if r.quantity > 0 { list.retain(|c| c.quantity == r.quantity || r.quantity == 1 && c.quantity == 0) }
        if r.level > 0 && list.iter().any(|c| c.level == r.level) { list.retain(|c| c.level == r.level) }
        let first = list.first()?.runes.get(cell)?;
        list.iter().all(|c| c.runes.get(cell) == Some(first)).then_some(first)
    }
}

/// A glyph the player named: its hash, colour and rune.
pub type Named = (String, i64, String);
/// What the player set for this tool.
#[derive(Clone, Debug, Default)]
pub struct Rules { pub weights: HashMap<String, f64>, pub carried: Vec<String>, pub glyphs: Vec<Named> }
impl Rules {
    /// From the tool's own settings.
    pub fn of(tool: &Value) -> Rules {
        Rules {
            weights: tool["weights"].as_object().map(|m| m.iter().filter_map(|(k, v)| Some((k.clone(), v.as_f64()?))).collect()).unwrap_or_default(),
            carried: carried(tool),
            glyphs: named(tool),
        }
    }
}
fn named(tool: &Value) -> Vec<Named> {
    let one = |g: &Value| Some((g[0].as_str()?.to_owned(), g[1].as_i64()?, g[2].as_str()?.to_owned())).filter(|_| g.as_array().is_some_and(|g| g.len() == 3));
    tool["glyphs"].as_array().map(|g| g.iter().filter_map(one).collect()).unwrap_or_default()
}
/// The runes you take to the next Remnant. One put there without a name has it as soon as its glyph is known.
pub fn carried(tool: &Value) -> Vec<String> {
    let own = named(tool);
    let mut out: Vec<String> = vec![];
    for id in tool["carried"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        let id = id.strip_prefix(GLYPH).and_then(|h| closest(h, &own, |_| true).or_else(|| alone(h, &own))).unwrap_or_else(|| id.to_owned());
        if !out.contains(&id) { out.push(id) }
    }
    out
}
/// What carrying a rune without a name goes by, with its glyph's hash.
const GLYPH: &str = "glyph:";
pub fn unnamed(id: &str) -> Option<&str> { id.strip_prefix(GLYPH) }
/// The three runes it looks most like.
pub fn like(hash: &str) -> Vec<&'static Rune> {
    let Ok(h) = u64::from_str_radix(hash, 16) else { return vec![] };
    let mut all: Vec<_> = SEED.iter().map(|s| ((h ^ s.0).count_ones(), s.2.as_str())).collect();
    all.sort();
    let mut out: Vec<&Rune> = vec![];
    for r in all.iter().filter_map(|a| by_id(a.1)) { if out.len() < 3 && !out.iter().any(|o| o.id == r.id) { out.push(r) } }
    out
}

/// The known glyph nearest to this one; the player's own win a tie.
pub fn glyph(hash: &str, hue: i64, own: &[Named]) -> Option<String> {
    closest(hash, own, |u| u == hue).or_else(|| alone(hash, own))
}
/// The colour is misread now and then, and a few more bits with it. Then it's the one that no other
/// comes near to: what is no rune at all is 18 bits and more from any.
fn alone(hash: &str, own: &[Named]) -> Option<String> {
    const MOST: u32 = 13;
    const AHEAD: u32 = 8;
    let h = u64::from_str_radix(hash, 16).ok()?;
    let mut all: Vec<_> = own.iter().filter_map(|(n, _, rune)| Some((u64::from_str_radix(n, 16).ok()?, rune))).chain(SEED.iter().map(|(n, _, rune)| (*n, rune))).map(|(n, rune)| ((h ^ n).count_ones(), rune)).collect();
    all.sort_by_key(|a| a.0);
    let (bits, rune) = *all.first()?;
    let next = all.iter().find(|a| a.1 != rune).map_or(64, |a| a.0);
    (bits <= MOST && next >= bits + AHEAD).then(|| rune.clone())
}
fn closest(hash: &str, own: &[Named], hue: impl Fn(i64) -> bool) -> Option<String> {
    let h = u64::from_str_radix(hash, 16).ok()?;
    let own = own.iter().filter_map(|(n, u, rune)| Some((u64::from_str_radix(n, 16).ok()?, *u, rune)));
    own.chain(SEED.iter().map(|(n, u, rune)| (*n, *u, rune))).filter(|g| hue(g.1)).map(|g| ((h ^ g.0).count_ones(), g.2)).filter(|g| g.0 <= BITS).min_by_key(|g| g.0).map(|g| g.1.clone())
}
fn weight(id: &str, r: &Rules) -> f64 { r.weights.get(id).copied().or_else(|| by_id(id).map(|r| r.weight)).unwrap_or(1.) }

/// A place as shares of the game's window.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
pub struct Place { pub x: f64, pub y: f64, pub width: f64, pub height: f64 }
/// What the reader found.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundKey { pub cell_index: usize, pub cell_count: usize, pub rect: Place, pub hash: String, pub hue: i64 }
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundRow { pub text: String, pub text_rect: Place, pub keys: Vec<FoundKey> }

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mark { Carried, New, Valuable }
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Key {
    #[serde(skip)] pub rect: Place,
    pub rune_id: Option<String>,
    /// What carrying it goes by: the rune, or its glyph without a name.
    pub carry_id: String,
    weight: f64,
    pub mark: Mark,
    pub top_pick: bool,
}
impl Key {
    /// Its tooltip: what it is, what it does and why it's marked.
    pub fn says(&self) -> String {
        let name = self.rune_id.as_deref().and_then(by_id).map_or("Unknown rune".into(), |r| format!("{}: {}", r.name, r.effect));
        let what = match self.mark { Mark::Carried => "carried already", _ if self.top_pick => "best pick here", Mark::Valuable => "worth carrying", Mark::New => "new" };
        let more = if self.rune_id.is_none() && !self.top_pick { "\nNot named yet: name it in the Expedition Solver panel" } else { "" };
        format!("{name} ({what}, weight {}){more}", self.weight)
    }
}
#[derive(Clone, Debug, Serialize)]
pub struct Row { pub keys: Vec<Key>, score: f64, best: bool }

/// Names and marks every gilded rune, and stars the one to take: from the row
/// whose new runes add up to the most, its heaviest.
pub fn score(rows: &[FoundRow], table: &Table, set: &Rules) -> Vec<Row> {
    let mut out: Vec<Row> = rows.iter().map(|row| {
        let (mut counted, mut score) = (HashSet::new(), 0.);
        let keys = row.keys.iter().map(|k| {
            let rune_id = table.rune(&row.text, k.cell_count, k.cell_index).map(str::to_owned).or_else(|| glyph(&k.hash, k.hue, &set.glyphs));
            let carry_id = rune_id.clone().unwrap_or_else(|| format!("{GLYPH}{}", k.hash));
            let weight = rune_id.as_ref().map_or(if matches!(k.hue, 6 | 7) { 0.5 } else { 1. }, |id| weight(id, set));
            let carried = set.carried.contains(&carry_id);
            if !carried && counted.insert(carry_id.clone()) { score += weight }
            Key { rect: k.rect, rune_id, carry_id, weight, mark: if carried { Mark::Carried } else if weight > HEAVY { Mark::Valuable } else { Mark::New }, top_pick: false }
        }).collect();
        Row { keys, score, best: false }
    }).collect();
    // With all alike (nothing named yet) a star would be made up.
    let new = |r: &Row| r.keys.iter().filter(|k| k.mark != Mark::Carried).map(|k| k.weight).collect::<Vec<_>>();
    let differ: HashSet<i64> = out.iter().flat_map(new).map(|w| (w * 1e6 + 0.5).floor() as i64).collect();
    if differ.len() < 2 { return out }
    let heaviest = |r: &Row| new(r).into_iter().fold(0., f64::max);
    let beats = |a: usize, b: usize| {
        let (x, y) = (&out[a], &out[b]);
        if (x.score - y.score).abs() > 1e-9 { return x.score > y.score }
        let (p, q) = (heaviest(x), heaviest(y));
        if (p - q).abs() > 1e-9 { return p > q }
        rows[a].text_rect.y < rows[b].text_rect.y
    };
    let mut pick = None;
    for i in 0..out.len() { if out[i].score > 0. && pick.is_none_or(|p| beats(i, p)) { pick = Some(i) } }
    let Some(row) = pick.map(|p| &mut out[p]) else { return out };
    let mut star: Option<usize> = None;
    for (i, k) in row.keys.iter().enumerate().filter(|(_, k)| k.mark != Mark::Carried) {
        if star.is_none_or(|s| k.weight > row.keys[s].weight || k.weight == row.keys[s].weight && k.rect.x < row.keys[s].rect.x) { star = Some(i) }
    }
    if let Some(s) = star { (row.keys[s].top_pick, row.best) = (true, true) }
    out
}

/// The price to light up: the highest, when two or more are known and they aren't all the same.
pub fn best_price(prices: impl Iterator<Item = Option<f64>>) -> Option<f64> {
    let known: Vec<f64> = prices.flatten().filter(|p| *p > 0.).collect();
    let most = known.iter().copied().fold(0., f64::max);
    (known.len() > 1 && known.iter().any(|p| *p < most * SAME)).then_some(most)
}
/// Within half a percent is the same price.
pub const SAME: f64 = 0.995;

/// Which rune a socketed one's tooltip names. Loose enough for a misread, and
/// no looser: PoE 2's own runes are named alike.
pub fn of_tooltip(lines: &[String]) -> Option<&'static Rune> {
    static NAMES: LazyLock<Vec<(String, &'static Rune)>> = LazyLock::new(|| RUNES.iter().map(|r| (words(&r.name), r)).collect());
    let plain: Vec<String> = lines.iter().map(|l| words(l)).collect();
    // The line above "Runes gain …" first, then any that ends in "Rune".
    let above = (1..lines.len()).filter(|i| apart(&plain[*i].chars().take(10).collect::<String>(), "runes gain", 2).is_some() || plain[*i].ends_with(" gain")).map(|i| i - 1);
    let named = (0..lines.len()).filter(|i| apart(plain[*i].rsplit(' ').next().unwrap_or(""), "rune", 1).is_some());
    above.chain(named).find_map(|i| {
        let line: Vec<&str> = plain[i].split(' ').filter(|w| !w.is_empty()).collect();
        // Its first words may be stray.
        let mut best: Option<(usize, &Rune)> = None;
        for skip in 0..line.len() {
            let part = line[skip..].join(" ");
            for &(ref name, rune) in &*NAMES {
                let Some(d) = apart(&part, name, if name.len() >= 12 { 2 } else { 1 }) else { continue };
                if best.is_none_or(|b| d < b.0) { best = Some((d, rune)) }
            }
        }
        best.map(|b| b.1)
    })
}
