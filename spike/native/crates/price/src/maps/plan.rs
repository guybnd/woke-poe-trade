//! Map mods' Planner (map-mods/plan-core.ts, poe2/planner.ts): "at least k of
//! these mods" as a search for the stash, which can't count. It is the same as:
//! every n-k+1 of the n mods hold one that's there. Each such group is a term,
//! `|` is "or" inside one, and all terms have to match.
use regex::Regex;
use serde_json::Value;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::LazyLock;

/// What the game's search box takes.
pub const LONGEST: usize = 250;

/// The words to find an item by one of its lines, in the least letters.
pub mod token {
    use super::*;

    /// Small letters, and each number, with its sign, as "#": the game shows a plus the data leaves out.
    fn plain(text: &str) -> String {
        static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[+-]?[0-9#]+(?:\.[0-9#]+)?").expect("a fixed pattern"));
        NUMBER.replace_all(&text.to_lowercase(), "#").into_owned()
    }
    struct Piece<'a> { start: bool, body: &'a [char], end: bool }
    impl Piece<'_> {
        /// A plus is typed as ".", which is any letter.
        fn on(&self, line: &[char]) -> bool {
            let same = |at: usize| self.body.iter().zip(&line[at..]).all(|(b, c)| b == c || *b == '+');
            let Some(last) = line.len().checked_sub(self.body.len()) else { return false };
            match (self.start, self.end) { (true, true) => last == 0 && same(0), (true, false) => same(0), (false, true) => same(last), _ => (0..=last).any(same) }
        }
        fn typed(&self) -> String {
            let body: String = self.body.iter().map(|c| match c { '+' => ".".into(), '#' => r"[+-]?\d+".into(), c => c.to_string() }).collect();
            format!("{}{body}{}", if self.start { "^" } else { "" }, if self.end { "$" } else { "" })
        }
        /// "m h" could be in a rare's name by chance.
        fn is_risky(&self) -> bool {
            if self.body.iter().any(|c| matches!(c, '#' | '%' | '+')) { return false }
            let mut words = self.body.split(|c| *c == ' ').peekable();
            let first = words.next().map_or(0, |w| w.len());
            words.peek().is_some() && (first < 2 || words.any(|w| w.len() < 2))
        }
    }
    /// The shortest that finds `lines` and none of `others`, of `least` letters or
    /// more when there is one. A line both have shows the same words: it's no other.
    pub fn of<'a>(lines: &[&str], others: impl Iterator<Item = &'a str>, least: usize) -> Option<String> {
        let own: Vec<Vec<char>> = lines.iter().map(|l| plain(l).chars().collect()).collect();
        let mut hay: Vec<Vec<char>> = others.map(|l| plain(l).chars().collect()).filter(|l| !own.contains(l)).collect();
        hay.sort_unstable();
        hay.dedup();
        shortest(&own, &hay, least).or_else(|| if least > 3 { shortest(&own, &hay, 3) } else { None })
    }
    fn shortest(own: &[Vec<char>], hay: &[Vec<char>], least: usize) -> Option<String> {
        let mut best: Option<(bool, usize, String)> = None;
        for len in least..=60 {
            if best.as_ref().is_some_and(|b| !b.0 && len > b.1) { break }
            for line in own {
                for i in 0..(line.len() + 1).saturating_sub(len) {
                    let body = &line[i..i + len];
                    // What the game's search reads as more than a letter.
                    if body.iter().any(|c| r#""|!\.*?()[]{}^$"#.contains(*c)) { continue }
                    let (first, last) = (i == 0, i + len == line.len());
                    for (start, end) in [(false, false), (true, false), (false, true), (true, true)] {
                        if (start && !first) || (end && !last) { continue }
                        // A space at an open end is fragile, and a number there says nothing.
                        if (!start && matches!(body[0], ' ' | '#')) || (!end && matches!(body[len - 1], ' ' | '#')) { continue }
                        let piece = Piece { start, body, end };
                        if hay.iter().any(|h| piece.on(h)) { continue }
                        let text = piece.typed();
                        let one = (piece.is_risky(), text.len(), text);
                        if best.as_ref().is_none_or(|b| one < *b) { best = Some(one) }
                    }
                }
            }
        }
        best.map(|b| b.2)
    }
}

/// A pattern for whole numbers of `n` and over, of so many digits at the most.
pub fn at_least(n: u32, digits: u32) -> String {
    let own: Vec<u32> = n.clamp(1, 10u32.pow(digits) - 1).to_string().chars().filter_map(|c| c.to_digit(10)).collect();
    let from = |d: u32| if d == 9 { "9".to_string() } else { format!("[{d}-9]") };
    // Noughts at the end go with the digit before them.
    let last = own.iter().rposition(|d| *d != 0).unwrap_or(0);
    let mut all = vec![];
    for i in 0..=last {
        let lead: String = own[..i].iter().map(|d| d.to_string()).collect();
        let rest = "[0-9]".repeat(own.len() - i - 1);
        if i == last { all.push(format!("{lead}{}{rest}", from(own[i]))) } else if own[i] < 9 { all.push(format!("{lead}{}{rest}", from(own[i] + 1))) }
    }
    all.extend((own.len()..digits as usize).map(|n| format!("[1-9]{}", "[0-9]".repeat(n))));
    if let [one] = &all[..] { one.clone() } else { format!("({})", all.join("|")) }
}

/// A mod that can be ticked. `value`: what it adds to the reward planned for.
#[derive(Clone, Debug, PartialEq)]
pub struct Mod { pub key: String, pub lines: Vec<String>, pub prefix: bool, pub value: f64 }

/// How many, and which were ticked or unticked by hand.
#[derive(Clone, Debug, PartialEq)]
pub struct Counts { pub on: Vec<String>, pub off: Vec<String>, pub need: usize, pub prefixes: usize, pub suffixes: usize }
impl Counts {
    pub fn read(v: &Value, need: usize) -> Counts {
        let words = |v: &Value| v.as_array().into_iter().flatten().filter_map(|t| t.as_str()).map(String::from).collect();
        let n = |v: &Value, new| v.as_f64().map_or(new, |n| n.max(0.) as usize);
        Counts { on: words(&v["on"]), off: words(&v["off"]), need: n(&v["need"], need), prefixes: n(&v["pre"], 0), suffixes: n(&v["suf"], 0) }
    }
    /// Why the mods ticked can't meet them.
    pub fn problem(&self, ticked: &[&Mod]) -> Option<String> {
        if self.need > ticked.len() { return Some(format!("Tick at least {} mods.", self.need)) }
        let prefixes = ticked.iter().filter(|m| m.prefix).count();
        if self.prefixes > prefixes { return Some(format!("Tick at least {} prefixes ({prefixes} ticked).", self.prefixes)) }
        let suffixes = ticked.len() - prefixes;
        (self.suffixes > suffixes).then(|| format!("Tick at least {} suffixes ({suffixes} ticked).", self.suffixes))
    }
}

/// None: it would take more terms than ever fit.
fn terms(tokens: &[&str], k: usize) -> Option<Vec<String>> {
    if k == 0 || k > tokens.len() { return Some(vec![]) }
    let size = tokens.len() - k + 1;
    if size < tokens.len() && (1..=size).fold(1., |r, i| r * (tokens.len() - size + i) as f64 / i as f64) > 20. { return None }
    fn groups<'a>(of: &[&'a str], size: usize) -> Vec<Vec<&'a str>> {
        if size == 0 { return vec![vec![]] }
        let Some((first, rest)) = of.split_first().filter(|_| of.len() >= size) else { return vec![] };
        groups(rest, size - 1).into_iter().map(|g| [&[*first][..], &g].concat()).chain(groups(rest, size)).collect()
    }
    Some(groups(tokens, size).iter().map(|g| format!("\"{}\"", g.join("|"))).collect())
}

pub enum Stash { Found(String), /** It works, and is longer than the box takes. */ Long(String), /** Why there's none. */ None(String), /** Too many ways to pick them. */ Many }
impl Stash { fn fits(&self) -> bool { matches!(self, Stash::Found(_)) } }

/// PoE 2's: waystones by the reward their mods add.
pub struct Waystones<'a> {
    /// Every waystone mod's lines, so a token finds its own only.
    all: Vec<&'a [String]>,
    counts: &'a Counts,
    /// The term for the waystone's own total, when one is asked for.
    total: Option<String>,
    tokens: RefCell<HashMap<(String, usize), Option<String>>>,
}
/// What else stands on a waystone or a tablet.
const TOOLTIP: [&str; 40] = [
    "item class: waystones", "item class: tablet", "rarity: rare", "rarity: magic", "rarity: normal", "waystone (tier 16)", "waystone tier: 16", "revives available: 2", "item rarity: +100%", "pack size: +100%",
    "magic monsters: +100%", "rare monsters: +100%", "monster rarity: +100%", "monster effectiveness: +100%", "waystone drop chance: +100%", "item level: 80", "corrupted", "unidentified", "rarity: unique",
    "can be used in a map device, allowing you to enter a map. waystones can only be used once.", "can be used in a personal map device to add modifiers to a map.", "10 uses remaining", "note: ~price 1 exalted",
    "breach tablet", "delirium tablet", "ritual tablet", "expedition tablet", "abyss tablet", "irradiated tablet", "overseer tablet", "temple tablet", "precursor tablet",
    "adds abysses to a map", "adds an otherworldy breach to a map", "adds a mirror of delirium to a map", "adds a kalguuran expedition to a map", "adds irradiated to a map", "empowers the map boss of a map", "adds ritual altars to a map", "adds vaal beacons to a map",
];
/// What starts ticked, and what the searches see: those left out are neither counted nor avoided.
pub struct Ticks<'a> { pub ticked: Vec<&'a Mod>, avoided: Vec<&'a Mod> }

impl<'a> Waystones<'a> {
    /// `total`: the waystone's own number to ask for, as its line begins, and whether it can pass 999.
    pub fn new(all: Vec<&'a [String]>, counts: &'a Counts, total: Option<(&str, u32, bool)>) -> Waystones<'a> {
        let total = total.map(|(line, n, long)| format!("\"{line}{}%\"", at_least(n, if long { 4 } else { 3 })));
        Waystones { all, counts, total, tokens: Default::default() }
    }
    fn token(&self, m: &Mod, least: usize) -> Option<String> {
        if let Some(t) = self.tokens.borrow().get(&(m.key.clone(), least)) { return t.clone() }
        let same = |a: &[String], b: &[String]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.eq_ignore_ascii_case(b));
        let others: Vec<&str> = self.all.iter().filter(|a| !same(a, &m.lines)).flat_map(|a| a.iter()).map(|l| &**l).collect();
        // A line another mod has as well can't stand for this one.
        let own: Vec<&str> = m.lines.iter().map(|l| &**l).filter(|l| !others.iter().any(|o| o.eq_ignore_ascii_case(l))).collect();
        let lines = if own.is_empty() { m.lines.iter().map(|l| &**l).collect() } else { own };
        let t = token::of(&lines, others.into_iter().chain(TOOLTIP.iter().copied()), least);
        self.tokens.borrow_mut().insert((m.key.clone(), least), t.clone());
        t
    }
    /// The longest pieces of text that still fit: they are the safest.
    pub fn stash(&self, ticks: &Ticks) -> Stash {
        let mut last = Stash::Many;
        for least in [6, 5, 4] {
            last = self.stash_at(ticks, least);
            if matches!(last, Stash::Found(_) | Stash::None(_)) { break }
        }
        last
    }
    fn stash_at(&self, ticks: &Ticks, least: usize) -> Stash {
        if let Some(p) = self.counts.problem(&ticks.ticked) { return Stash::None(p) }
        let tokens: Vec<(&Mod, Option<String>)> = ticks.ticked.iter().map(|m| (*m, self.token(m, least))).collect();
        let lost: Vec<&str> = tokens.iter().filter(|t| t.1.is_none()).map(|t| &*t.0.key).collect();
        if !lost.is_empty() { return Stash::None(format!("No stash search text for {}. Untick it or use the trade search.", lost.join(", "))) }
        let of = |prefix: Option<bool>| tokens.iter().filter(|t| prefix.is_none_or(|p| t.0.prefix == p)).filter_map(|t| t.1.as_deref()).collect::<Vec<_>>();
        let mut all: Vec<String> = vec![];
        for (of, k) in [(of(None), self.counts.need), (of(Some(true)), self.counts.prefixes), (of(Some(false)), self.counts.suffixes)] {
            let Some(t) = terms(&of, k) else { return Stash::Many };
            all.extend(t);
        }
        let mut avoid: Vec<String> = vec![];
        for t in ticks.avoided.iter().filter_map(|m| self.token(m, least)) { if !avoid.contains(&t) { avoid.push(t) } }
        if !avoid.is_empty() { all.push(format!("\"!{}\"", avoid.join("|"))) }
        all.extend(self.total.clone());
        let mut once: Vec<String> = vec![];
        for t in all { if !once.contains(&t) { once.push(t) } }
        let text = once.join(" ");
        if text.encode_utf16().count() > LONGEST { Stash::Long(text) } else { Stash::Found(text) }
    }
    /// A reward can have twenty mods: only the best start ticked, eight at the
    /// most and no more than the search fits. `avoid`: rated Bad and not listed.
    pub fn ticks(&self, listed: &'a [Mod], avoid: &'a [Mod], is_bad: impl Fn(&str) -> bool) -> Ticks<'a> {
        const MOST: usize = 8;
        let on = |m: &Mod| self.counts.on.contains(&m.key) || (!self.counts.off.contains(&m.key) && !is_bad(&m.key));
        let by_hand = |m: &Mod| self.counts.on.contains(&m.key) || self.counts.off.contains(&m.key);
        let free: Vec<&str> = listed.iter().filter(|m| on(m) && !by_hand(m)).map(|m| &*m.key).collect();
        let at = |n: usize| Ticks { ticked: listed.iter().filter(|m| on(m) && (by_hand(m) || free[..n].contains(&&*m.key))).collect(), avoided: listed.iter().filter(|m| !on(m)).chain(avoid).collect() };
        let most = free.len().min(MOST);
        (0..=most).rev().map(at).find(|t| self.stash(t).fits()).unwrap_or_else(|| at(most))
    }
}
/// Those that add half of the best one's or more, the best first.
pub fn listed(mods: impl Iterator<Item = Mod>) -> Vec<Mod> {
    let mut all: Vec<Mod> = mods.filter(|m| m.value > 0.).collect();
    let best = all.iter().map(|m| m.value).fold(0., f64::max);
    all.retain(|m| m.value * 2. >= best);
    all.sort_by(|a, b| b.value.total_cmp(&a.value).then_with(|| crate::filters::pick_list::locale_cmp(&a.key, &b.key)));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_and_over() {
        for (n, digits, min_max) in [(80, 3, 999), (7, 3, 999), (99, 3, 999), (100, 3, 999), (125, 4, 9999), (1, 3, 999), (909, 3, 999)] {
            let r = Regex::new(&format!("^{}$", at_least(n, digits))).unwrap();
            for x in 0..=min_max { assert_eq!(r.is_match(&x.to_string()), x >= n, "{x} for {n}: {r}") }
        }
        assert_eq!(at_least(80, 3), "([8-9][0-9]|[1-9][0-9][0-9])");
    }
    #[test]
    fn at_least_two_of_three_is_every_pair() {
        assert_eq!(terms(&["a", "b", "c"], 2).unwrap(), [r#""a|b""#, r#""a|c""#, r#""b|c""#]);
        assert_eq!(terms(&["a", "b", "c"], 1).unwrap(), [r#""a|b|c""#]);
        assert!(terms(&["a"; 12], 5).is_none());
    }
    #[test]
    fn a_token_finds_its_own_line_only() {
        let find = |own: &str, others: &[&str]| token::of(&[own], others.iter().copied(), 3).unwrap();
        // The line's own word sits in a longer one: its end tells them apart.
        assert_eq!(find("Hexproof", &["Hexproof Monsters", "Monsters are Hexproof too"]), "oof$");
        assert_eq!(find("Buffs expire #% faster", &["Buffs expire #% slower"]), "fas");
    }
}
