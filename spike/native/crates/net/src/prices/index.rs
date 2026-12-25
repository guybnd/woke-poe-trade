//! Every row of a book by its name, for a tool that looks up thousands at
//! once (a whole stash): `PriceBook::find` reads the text for each.
use super::book::{Block, PriceBook, namespace_for_type};
use super::list::Line;
use std::collections::HashMap;

/// Where each name's rows start, in the book's order. Rows are read when asked for.
pub struct Index<'a> { rows: HashMap<&'a str, Vec<(&'a Block, &'a str)>> }
pub struct Hit<'a> { pub row: Line<'a>, /** Its page on poe.ninja. */ pub slug: &'a str }

const NAME: &[u8] = b"{\"name\":\"";
/// Up to the quote that ends it.
fn quoted(text: &str) -> Option<usize> {
    let mut at = 0;
    loop {
        at += memchr::memchr2(b'"', b'\\', &text.as_bytes()[at..])?;
        if text.as_bytes()[at] == b'"' { return Some(at) }
        at += 2;
        if at >= text.len() { return None }
    }
}

impl<'a> Index<'a> {
    pub fn new(book: &'a PriceBook) -> Index<'a> {
        let mut rows: HashMap<&str, Vec<_>> = HashMap::new();
        for b in &book.blocks {
            let lines = book.lines(b);
            for at in memchr::memmem::find_iter(lines.as_bytes(), NAME) {
                let rest = &lines[at + NAME.len()..];
                if let Some(end) = quoted(rest) { rows.entry(&rest[..end]).or_default().push((b, &lines[at..])) }
            }
        }
        Index { rows }
    }
    fn of(&self, ns: &str, name: &str) -> impl Iterator<Item = Hit<'a>> {
        let raw = serde_json::Value::from(name).to_string();
        let found = self.rows.get(&raw[1..raw.len() - 1]).map_or(&[][..], |r| r);
        let ns = namespace_of(ns);
        // Rows hold no objects, so the first "}" ends one.
        found.iter().filter(move |(b, _)| b.ns == ns).filter_map(|(b, text)| Some(Hit { row: serde_json::from_str(&text[..memchr::memchr(b'}', text.as_bytes())? + 1]).ok()?, slug: &b.slug }))
    }
    /// The row with exactly this name and variant.
    pub fn find(&self, ns: &str, name: &str, variant: Option<&str>) -> Option<Hit<'a>> { self.of(ns, name).find(|h| h.row.variant.as_deref() == variant) }
    /// Every variant of it, never the plain row.
    pub fn variants(&self, ns: &str, name: &str) -> Vec<Hit<'a>> { self.of(ns, name).filter(|h| h.row.variant.is_some()).collect() }
}
/// The one the blocks are filed under.
fn namespace_of(ns: &str) -> &'static str { ["DIVINATION_CARD", "CAPTURED_BEAST", "GEM", "UNIQUE"].into_iter().find(|n| *n == ns).unwrap_or(namespace_for_type("Currency")) }
