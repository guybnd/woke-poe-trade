//! "Your saved items": regexes, trade searches, builds and atlas strategies by
//! name, folder or tag (search/lookups/saved.ts). They are ranked together and
//! no more than eight come, so each tool only says what it keeps (`Keeps`),
//! and `SavedItems` answers for all of them.
use crate::{Card, Cx, Offers};
use std::sync::Arc;
use unicode_normalization::UnicodeNormalization as _;
use woke_base::names::by_name;
use woke_base::text::{is_space, trim, utf16};

const GROUP: &str = "Your saved items";
const MOST: usize = 8;

pub struct Saved {
    /// Its name is what it's found by first. `SavedItems` gives it its group.
    pub card: Card,
    /// The folder as it's searched, and its tags.
    pub folder: String,
    pub tags: Vec<String>,
}
/// A tool that keeps things of the player's.
pub trait Keeps: Send + Sync {
    /// All of the game played; none while the tool is off.
    fn kept(&self, cx: &Cx) -> Vec<Saved>;
    /// The search opens: a good time to read a file.
    fn open(&self, _cx: &Cx) {}
}

pub struct SavedItems(pub Vec<Arc<dyn Keeps>>);
impl Offers for SavedItems {
    fn id(&self) -> &'static str { "saved" }
    fn look_up(&self, typed: &str, cx: &Cx) -> Vec<Card> {
        if utf16(trim(typed)) < 3 { return vec![] }
        find(self.0.iter().flat_map(|k| k.kept(cx)).collect(), typed)
    }
    fn open(&self, cx: &Cx) { for k in &self.0 { k.open(cx) } }
}
/// Names first, then folders and tags.
pub fn find(all: Vec<Saved>, typed: &str) -> Vec<Card> {
    let near = |text: &str| match_rank(text, typed).filter(|r| *r < 2);
    let mut hits: Vec<(u8, Card)> = all.into_iter().filter_map(|s| {
        let other = std::iter::once(&s.folder).chain(&s.tags).filter_map(|t| near(t)).min().map(|r| r + 2);
        Some((near(&s.card.name).into_iter().chain(other).min()?, s.card))
    }).collect();
    hits.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| by_name(&a.1.name, &b.1.name)));
    hits.into_iter().take(MOST).map(|(_, c)| Card { group: GROUP.into(), ..c }).collect()
}

/// How `text` is compared: small letters, no accents or apostrophes, one space between words.
pub fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.to_lowercase().chars() {
        match c {
            '\'' | '’' => {}
            // Latin only; other scripts are left whole.
            '\u{c0}'..='\u{24f}' => out.extend(c.nfd().filter(|c| !('\u{300}'..='\u{36f}').contains(c))),
            _ => out.push(c),
        }
    }
    out.split(is_space).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}
/// 0: `name` starts with it, 1: each of its words starts a word, 2: found inside words.
pub fn match_rank(name: &str, typed: &str) -> Option<u8> {
    let (n, q) = (plain(name), plain(typed));
    if q.is_empty() { return None }
    if n.starts_with(&q) { return Some(0) }
    if !q.split(' ').all(|p| n.contains(p)) { return None }
    let words: Vec<&str> = n.split(|c: char| !c.is_alphanumeric()).collect();
    Some(if q.split(' ').all(|p| words.iter().any(|w| w.starts_with(p))) { 1 } else { 2 })
}
