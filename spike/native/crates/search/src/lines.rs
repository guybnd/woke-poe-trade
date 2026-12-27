//! What the empty box lists: saved lines, then what was typed and looked up
//! last. Kept in the search's own entry of the settings, each game its own.
use crate::found::{Act, Do, Entry, Section, What};
use crate::items::{NOT_YET, LOADING, Stock, price_row};
use crate::text::one_line;
use serde_json::{Map, Value, json};
use std::borrow::Cow;
use std::sync::Arc;
use woke_search_rows::{Card, Cx};

const SAVED: usize = 10;
const RECENT: usize = 6;
const QUERIES: usize = 3;
pub const PINS: usize = 5;
/// Shows things to try.
pub const HELP: &str = "?";

/// A typed search, or an item. PoE 1 keeps an item by poe.ninja's kind, PoE 2 by its namespace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line { Typed(String), Item { kind: String, name: String } }
impl Line {
    fn read(v: &Value) -> Option<Line> {
        let text = |k: &str| v[k].as_str().map(String::from);
        text("q").map(Line::Typed).or_else(|| Some(Line::Item { kind: text("type")?, name: text("name")? }))
    }
    fn json(&self) -> Value { match self { Line::Typed(q) => json!({ "q": q }), Line::Item { kind, name } => json!({ "type": kind, "name": name }) } }
    /// What a row is remembered as.
    pub fn of(row: &Entry, poe2: bool) -> Option<Line> {
        match &row.what {
            What::Price(p) => Some(Line::Item { kind: p.kind.to_string(), name: p.name.to_string() }),
            What::Card(c) if poe2 => c.item.as_ref().map(|i| Line::Item { kind: i.namespace.clone(), name: i.name.clone() }),
            _ => None,
        }
    }
}
/// A pinned item: one of poe.ninja's rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pin { pub kind: String, pub name: String, pub variant: String }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lines { pub saved: Vec<Line>, pub queries: Vec<String>, pub recent: Vec<Line>, pub pins: Vec<Pin> }
impl Lines {
    /// `entry`: the search's in the settings. PoE 2 had no lists of its own at
    /// first: its start is what was typed.
    pub fn read(entry: &Value, poe2: bool) -> Lines {
        let own = poe2 && entry["poe2"].is_object();
        let from = if own { &entry["poe2"] } else { entry };
        let list = |k: &str| from[k].as_array().into_iter().flatten();
        let mut out = Lines { saved: list("saved").filter_map(Line::read).collect(), queries: list("queries").filter_map(|q| q.as_str().map(String::from)).collect(), ..Lines::default() };
        if poe2 && !own { out.saved.retain(|l| matches!(l, Line::Typed(_))); return out }
        let text = |v: &Value, k: &str| v[k].as_str().unwrap_or("").to_string();
        out.recent = list("recent").filter_map(Line::read).collect();
        out.pins = list("pins").map(|p| Pin { kind: text(p, "type"), name: text(p, "name"), variant: text(p, "variant") }).collect();
        out
    }
    pub fn write(&self, entry: &mut Value, poe2: bool) {
        if poe2 && !entry["poe2"].is_object() { entry["poe2"] = json!({}) }
        let Some(to): Option<&mut Map<String, Value>> = (if poe2 { &mut entry["poe2"] } else { entry }).as_object_mut() else { return };
        let mut put = |k: &str, list: Vec<Value>| if list.is_empty() { to.shift_remove(k); } else { to.insert(k.into(), list.into()); };
        put("saved", self.saved.iter().map(Line::json).collect());
        put("queries", self.queries.iter().map(|q| q.as_str().into()).collect());
        put("recent", self.recent.iter().map(Line::json).collect());
        put("pins", self.pins.iter().map(|p| json!({ "type": p.kind, "name": p.name, "variant": p.variant })).collect());
    }
    /// Takes a line off every list.
    pub fn drop(&mut self, line: &Line) {
        self.saved.retain(|l| l != line);
        self.recent.retain(|l| l != line);
        if let Line::Typed(q) = line { self.queries.retain(|l| l != q) }
    }
    pub fn save(&mut self, line: &Line) {
        self.drop(line);
        self.saved.insert(0, line.clone());
        self.saved.truncate(SAVED);
    }
    /// Back to the top of Recent.
    pub fn unsave(&mut self, line: &Line) {
        self.drop(line);
        match line { Line::Typed(q) => { self.queries.insert(0, q.clone()); self.queries.truncate(QUERIES) } l => { self.recent.insert(0, l.clone()); self.recent.truncate(RECENT) } }
    }
    /// An item that was opened goes first. False: nothing changed.
    pub fn looked_up(&mut self, line: &Line) -> bool {
        if self.saved.contains(line) || self.recent.first() == Some(line) { return false }
        self.recent.retain(|l| l != line);
        self.recent.insert(0, line.clone());
        self.recent.truncate(RECENT);
        true
    }
    /// What was typed goes first. A search that grew from an older one takes its place.
    pub fn typed(&mut self, text: &str) -> bool {
        let q = one_line(text);
        if q.encode_utf16().count() < 2 || q == HELP || self.queries.first() == Some(&q) || self.saved.contains(&Line::Typed(q.clone())) { return false }
        let low = q.to_lowercase();
        self.queries.retain(|o| !low.starts_with(&o.to_lowercase()));
        self.queries.insert(0, q);
        self.queries.truncate(QUERIES);
        true
    }
    /// Pins it, or takes it off; one too many takes the oldest off.
    pub fn pin(&mut self, pin: Pin) {
        if let Some(i) = self.pins.iter().position(|p| *p == pin) { self.pins.remove(i); return }
        self.pins.push(pin);
        if self.pins.len() > PINS { self.pins.remove(0); }
    }

    /// `cards`: PoE 2's item cards for a name.
    pub fn sections(&self, cx: &Cx, stock: &Stock, cards: &dyn Fn(&str) -> Vec<Card>) -> Vec<Section> {
        let row = |l: &Line, saved: bool| -> Option<Entry> {
            let (kind, name) = match l {
                Line::Typed(q) => return Some(Entry { line: Some(l.clone()), saved, ..again(q) }),
                Line::Item { kind, name } => (kind, name),
            };
            let found = if cx.poe2 { cards(name).into_iter().find(|c| c.item.as_ref().is_some_and(|i| i.name == *name && i.namespace == *kind)).map(Entry::card) }
                else { stock.exact(name, Some(kind)).map(|g| price_row(Cow::Borrowed(g))) };
            // One saved stays listed without a price, to be searched or taken off.
            let left = || saved.then(|| {
                let sub = if cx.poe2 { "Search again" } else if !cx.prices.list.items.is_empty() { "No price right now" } else if cx.poe2 { NOT_YET } else { LOADING };
                Entry { id: format!("s:{kind}:{name}"), sub: sub.into(), ..again(name) }
            });
            Some(Entry { line: Some(l.clone()), saved, ..found.or_else(left)? })
        };
        let typed: Vec<Line> = self.queries.iter().map(|q| Line::Typed(q.clone())).collect();
        let recent = typed.iter().chain(&self.recent).filter(|l| !self.saved.contains(l));
        [Section::new("Saved", self.saved.iter().filter_map(|l| row(l, true)).collect()), Section::new("Recent", recent.filter_map(|l| row(l, false)).collect())].into_iter().filter(|s| !s.entries.is_empty()).collect()
    }
}
pub fn again(q: &str) -> Entry {
    let what = Do { icon: "fas fa-history".into(), about: "Puts this search back in the box.".into(), verb: "Search", keys: None, aliases: vec![], act: Act::Again(q.into()) };
    Entry::new(format!("q:{q}"), q, "Search again", What::Do(Arc::new(what)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_game_keeps_its_own() {
        let mut entry = json!({ "wmId": 3, "queries": ["kaom"], "saved": [{ "q": "a b" }, { "type": "Currency", "name": "Divine Orb" }], "recent": [{ "type": "Currency", "name": "Chaos Orb" }] });
        let mut two = Lines::read(&entry, true);
        assert_eq!((two.saved.len(), two.queries.len(), two.recent.len()), (1, 1, 0));
        assert!(two.typed(" kaom  heart ") && !two.typed("kaom heart") && !two.typed("?") && !two.typed("a b"));
        two.write(&mut entry, true);
        assert_eq!(entry["poe2"], json!({ "saved": [{ "q": "a b" }], "queries": ["kaom heart"] }));
        assert_eq!(Lines::read(&entry, false).queries, ["kaom"]);
    }
    #[test]
    fn saving_moves_a_line() {
        let mut l = Lines { queries: vec!["tab".into(), "x y".into()], ..Lines::default() };
        l.save(&Line::Typed("tab".into()));
        assert_eq!((l.saved.len(), &l.queries[..]), (1, &["x y".to_string()][..]));
        l.unsave(&Line::Typed("tab".into()));
        assert_eq!((l.saved.len(), &l.queries[..]), (0, &["tab".to_string(), "x y".to_string()][..]));
        let pin = |n: &str| Pin { kind: "Currency".into(), name: n.into(), variant: String::new() };
        for n in ["a", "b", "c", "d", "e", "f"] { l.pin(pin(n)) }
        l.pin(pin("c"));
        assert_eq!(l.pins.iter().map(|p| p.name.as_str()).collect::<String>(), "bdef");
    }
}
