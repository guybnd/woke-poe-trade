//! What a search gives: rows under their headings.
use crate::items::{Priced, Thing};
use crate::mods::Mark;
use std::sync::Arc;
use woke_search_rows::Card;

#[derive(Clone, Debug)]
pub struct Entry {
    /// Unique in the list, so a row stays picked while the list is made again.
    pub id: String,
    pub name: String,
    pub sub: String,
    /// Tucked under the row before it: a base's unique under the base.
    pub under: bool,
    /// The line of a unique that had the words typed.
    pub mark: Option<Mark>,
    /// A row of the empty box: what it is kept as.
    pub line: Option<crate::lines::Line>,
    pub saved: bool,
    pub what: What,
}
#[derive(Clone, Debug)]
pub enum What { Price(Arc<Priced>), Item(Arc<Thing>), Card(Arc<Card>), Do(Arc<Do>) }

/// Something to open or do.
#[derive(Clone, Debug, PartialEq)]
pub struct Do { pub icon: String, pub about: String, /** The button's words. */ pub verb: &'static str, pub keys: Option<String>, /** Other names it's found by. */ pub aliases: Vec<String>, pub act: Act }
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    /// Opens the window with this `wmId`.
    Tool(i64),
    /// Opens Settings, on a page and at a setting there.
    Settings { page: Option<String>, find: Option<String> },
    /// Does what a tool's key does, then closes the search.
    Send(String),
    Updates,
    /// Everything a step bigger or smaller; the search stays open.
    Size(i32),
    Report,
    Discord,
    /// Puts this in the box.
    Again(String),
}
impl Entry {
    pub fn new(id: impl Into<String>, name: impl Into<String>, sub: impl Into<String>, what: What) -> Entry {
        Entry { id: id.into(), name: name.into(), sub: sub.into(), under: false, mark: None, line: None, saved: false, what }
    }
    pub fn card(card: Card) -> Entry { Entry::new(format!("l:{}", card.id), card.name.clone(), card.sub.clone(), What::Card(card.into())) }
    /// It's an item, and which: namespace and English name.
    pub fn item(&self) -> Option<(&str, &str)> {
        match &self.what {
            What::Price(p) => Some((p.namespace(), crate::items::plain_name(&p.name))),
            What::Item(t) => Some((t.ns.as_str(), &t.ref_name)),
            What::Card(c) => c.item.as_ref().map(|i| (i.namespace.as_str(), i.name.as_str())),
            What::Do(_) => None,
        }
    }
}

/// A group under its heading. `note`: what the words were read as, beside it.
#[derive(Clone, Debug, Default)]
pub struct Section { pub label: String, pub entries: Vec<Entry>, /** There was more than fits. */ pub capped: bool, pub note: Option<String> }
impl Section {
    pub fn new(label: impl Into<String>, entries: Vec<Entry>) -> Section { Section { label: label.into(), entries, ..Section::default() } }
}

/// A section for each group of cards, as they came.
pub fn grouped(cards: Vec<Card>) -> Vec<Section> {
    let mut out: Vec<Section> = vec![];
    for card in cards {
        let at = out.iter().position(|s| s.label == card.group).unwrap_or_else(|| { out.push(Section::new(card.group.as_str(), vec![])); out.len() - 1 });
        out[at].entries.push(Entry::card(card));
    }
    out
}
