//! How typed words match a name, and which match comes first. The search, its
//! list of tools and settings and every answer rank by these.
use std::collections::HashSet;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
use woke_base::text::is_space;

pub const MIN_QUERY: usize = 2;

/// Latin letters lose their accents, so "morrigan" finds Black Mórrigan. Other
/// scripts stay whole.
fn fold_into(out: &mut String, c: char) {
    match c {
        '\u{c0}'..='\u{24f}' => out.extend(c.nfd().filter(|c| !is_combining_mark(*c))),
        c => out.push(c),
    }
}
pub fn fold_accents(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    text.chars().for_each(|c| fold_into(&mut out, c));
    out
}
/// Lower case, no accents or apostrophes, one space between words.
pub fn norm(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars().flat_map(char::to_lowercase) {
        if is_space(c) { if !out.is_empty() && !out.ends_with(' ') { out.push(' ') } } else if !matches!(c, '\'' | '’') { fold_into(&mut out, c) }
    }
    if out.ends_with(' ') { out.pop(); }
    out
}
/// Lower case, one space between words: how an answer reads a whole question.
pub fn plain(text: &str) -> String { one_line(&text.to_lowercase()) }
/// One space between words.
pub fn one_line(text: &str) -> String { text.split(is_space).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ") }
pub fn letters_of(typed: &str) -> usize { typed.trim_matches(is_space).encode_utf16().count() }

/// What was typed, ready to be held against names.
#[derive(Clone, Debug)]
pub struct Typed { pub norm: String }
impl Typed {
    pub fn new(text: &str) -> Typed { Typed { norm: norm(text) } }
    pub fn is_short(&self) -> bool { self.norm.encode_utf16().count() < MIN_QUERY }
    /// 0: the name starts with it. 1: every word of it starts a word. 2: it is
    /// inside. `name` is as `norm` gives it.
    pub fn rank(&self, name: &str) -> Option<u8> {
        let q = self.norm.as_str();
        if q.is_empty() { return None }
        if name.starts_with(q) { return Some(0) }
        let mut parts = q.split(' ');
        if !parts.clone().all(|p| name.contains(p)) { return None }
        let starts = |p: &str| name.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(p));
        Some(if parts.all(starts) { 1 } else { 2 })
    }
    pub fn on(&self, name: &str) -> Option<u8> { self.rank(&norm(name)) }
}
pub fn rank(name: &str, typed: &str) -> Option<u8> { Typed::new(typed).on(name) }
/// The name starts with it, or every word of it starts a word.
pub fn starts(name: &str, typed: &str) -> bool { rank(name, typed).is_some_and(|r| r < 2) }

/// The best matches, `limit` of them; those alike stay in the list's order.
/// `name` gives a name as `norm` does.
pub fn named<'a, T>(list: impl IntoIterator<Item = T>, typed: &Typed, limit: usize, name: impl Fn(&T) -> std::borrow::Cow<'a, str>) -> Vec<T> {
    if typed.is_short() { return vec![] }
    let mut hits: Vec<(u8, T)> = list.into_iter().filter_map(|t| Some((typed.rank(&name(&t))?, t))).collect();
    hits.sort_by_key(|h| h.0);
    hits.into_iter().take(limit).map(|h| h.1).collect()
}

/// Letters and digits only: "Three-step Assault" is "threestepassault".
pub fn letters(text: &str) -> String { norm(text).chars().filter(|c| c.is_alphanumeric()).collect() }

/// How many letters are to be changed, added, left out or swapped with the next;
/// `max + 1` once it's more than `max`.
fn distance(a: &[char], b: &[char], max: usize) -> usize {
    if a.len().abs_diff(b.len()) > max { return max + 1 }
    let mut before: Vec<usize> = vec![];
    let mut last: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut now = vec![i];
        let mut low = i;
        for j in 1..=b.len() {
            let mut v = (last[j] + 1).min(now[j - 1] + 1).min(last[j - 1] + (a[i - 1] != b[j - 1]) as usize);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] { v = v.min(before[j - 2] + 1) }
            now.push(v);
            low = low.min(v);
        }
        if low > max { return max + 1 }
        before = std::mem::replace(&mut last, now);
    }
    last[b.len()]
}
/// The name a letter or two from what was typed: a whole name, or from six
/// letters the start of one. The nearest, then the shorter, then the first.
pub fn closest<'a>(names: impl Iterator<Item = &'a str>, typed: &str) -> Option<&'a str> {
    let q: Vec<char> = letters(typed).chars().collect();
    if q.len() < 4 { return None }
    let max = if q.len() >= 10 { 2 } else { 1 };
    // Half a letter counts double.
    let mut best: Option<(usize, usize, &str)> = None;
    let mut seen = HashSet::new();
    for name in names {
        if !seen.insert(name) { continue }
        let n: Vec<char> = letters(name).chars().collect();
        if n.is_empty() || n.len() + max < q.len() { continue }
        let mut d = distance(&q, &n, max) * 2;
        if n.len() > q.len() && q.len() >= 6 {
            for k in (q.len() - max).max(1)..=(n.len() - 1).min(q.len() + max) { d = d.min(distance(&q, &n[..k], max) * 2 + 1) }
        }
        if d <= max * 2 + 1 && best.is_none_or(|b| (d, n.len()) < (b.0, b.1)) { best = Some((d, n.len(), name)) }
    }
    best.map(|b| b.2)
}

/// Stat text is matched from this many letters: "it" is on hundreds of lines.
pub const MOD_LETTERS: usize = 4;
pub fn words(text: &str) -> impl Iterator<Item = &str> { text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()) }
fn is_number(w: &str) -> bool { w.bytes().all(|b| b.is_ascii_digit()) }
/// The typed words that are held against stat text: "30% rarity" is "rarity".
pub fn mod_words(typed: &str) -> Vec<String> {
    let words = plain_mod_words(typed);
    let long = |w: &String| w.chars().count() >= 3;
    if words.iter().map(|w| w.chars().count()).sum::<usize>() >= MOD_LETTERS && words.iter().any(long) { words } else { vec![] }
}
pub fn plain_mod_words(typed: &str) -> Vec<String> { words(&norm(typed)).filter(|w| !is_number(w)).map(String::from).collect() }
/// Every part starts one of the words.
pub fn all_start<W: AsRef<str>, P: AsRef<str>>(words: &[W], parts: &[P]) -> bool { parts.iter().all(|p| words.iter().any(|w| w.as_ref().starts_with(p.as_ref()))) }

/// First letter small.
pub fn small(s: &str) -> String { let mut c = s.chars(); c.next().map_or(String::new(), |f| f.to_lowercase().collect::<String>() + c.as_str()) }
/// "1 card", "3 cards".
pub fn count(n: usize, one: &str) -> String { format!("{n} {one}{}", if n == 1 { "" } else { "s" }) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_name_starts_with_it_before_a_word_does() {
        assert_eq!(rank("Kaom's Heart", "KAOMS  heart"), Some(0));
        assert_eq!(rank("Black Mórrigan", "morrigan"), Some(1));
        assert_eq!(rank("Minion Damage Support", "mage"), Some(2));
        assert_eq!((rank("Mageblood", ""), rank("Mageblood", "x")), (None, None));
    }
    #[test]
    fn a_typo_finds_the_nearest_name() {
        let names = ["Mirage Archer", "Mirror of Kalandra", "Three-step Assault", "Kaltenhalt", "Mageblood"];
        let near = |q| closest(names.into_iter(), q);
        assert_eq!(near("three step asault"), Some("Three-step Assault"));
        assert_eq!((near("kaltenhat"), near("magblood"), near("mria")), (Some("Kaltenhalt"), Some("Mageblood"), None));
    }
}
