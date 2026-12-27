//! Every price of a book as one list: what the Market shows, what is saved as
//! history, and what every tool counts with. Read once for whoever asks while
//! somebody still holds it; the book keeps none.
use super::book::{Block, GRAPH_DAYS, PriceBook, Row, graph_history};
use super::trust::{graph_chaos, CardChances, Category, Held, category_gaps, category_of_type, held_price, with_drop_rate};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::sync::Arc;

/// An item's category, name and variant ("" for none).
pub type Key<'a> = (&'a str, &'a str, &'a str);

/// As it's saved, field for field in today's order.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Item {
    #[serde(rename = "type")]
    pub kind: Arc<str>,
    pub name: Arc<str>,
    pub variant: Arc<str>,
    /// poe.ninja's price.
    pub chaos: f64,
    /// Of the last 7 days, those without a price.
    pub gaps: u32,
    /// A week and a day ago, by poe.ninja's line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub d7: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub d1: Option<f64>,
    /// PoE 2, with no price of yesterday: what it was worth when the app last ran.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<f64>,
    /// PoE 2: what was traded, in divines.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vol: Option<f64>,
    /// It looks fake: what counts instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub held: Option<Held>,
}
impl Item {
    pub fn key(&self) -> Key<'_> { (&self.kind, &self.name, &self.variant) }
    /// The price to count with; none for one that looks fake and has no other.
    pub fn counted(&self) -> Option<f64> { self.held.as_ref().map_or(Some(self.chaos), |h| h.chaos.filter(|c| *c > 0.)) }
    /// poe.ninja prices gems only when corrupted: "21/20c".
    pub fn corrupted(&self) -> bool { &*self.kind == "SkillGem" && self.variant.ends_with('c') }
}

/// In the book's order, which settles who comes first of the same name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct List { pub items: Vec<Item>, /** A Divine Orb in chaos. */ pub divine: Option<f64>, /** PoE 2: an Exalted Orb in chaos. */ pub exalt: Option<f64> }
impl List {
    pub fn new(items: Vec<Item>, poe2: bool) -> List {
        let orb = |name: &str| items.iter().find(|i| i.key() == ("Currency", name, "")).map(|i| i.chaos);
        let (divine, exalt) = (orb("Divine Orb").filter(|c| *c >= 1.), orb("Exalted Orb").filter(|c| poe2 && *c > 0.));
        List { items, divine, exalt }
    }
    pub fn find(&self, key: Key) -> Option<&Item> { self.items.iter().find(|i| i.key() == key) }
    /// Each with the price to count: one that looks fake at its usual price, or left out.
    pub fn counted(&self) -> impl Iterator<Item = (&Item, f64)> { self.items.iter().filter_map(|i| Some((i, i.counted()?))) }
}

/// A row as poe.ninja has it, its line over the last days with it.
#[derive(Deserialize)]
pub struct Line<'a> {
    #[serde(borrow)]
    pub name: Cow<'a, str>,
    #[serde(default, borrow)]
    pub variant: Option<Cow<'a, str>>,
    pub chaos: f64,
    #[serde(default)]
    pub graph: Option<Vec<Option<f64>>>,
    #[serde(default)]
    pub judged: Option<Vec<Option<f64>>>,
    #[serde(default)]
    pub vol: Option<f64>,
    /// PoE 2 uniques: how many are listed.
    #[serde(default)]
    pub list: Option<f64>,
}

impl Line<'_> {
    /// The line to judge the price by (`Row::judged`); None for a row with no line at all.
    pub fn judged(&self) -> Option<&[Option<f64>]> { self.judged.as_deref().or(self.graph.as_deref()) }
}

/// Rows of a block hold no objects, so the first "}" ends one.
fn lines(text: &str) -> impl Iterator<Item = Line<'_>> {
    let mut at = 0;
    std::iter::from_fn(move || loop {
        let from = at + memchr::memmem::find(&text.as_bytes()[at..], b"{\"name\":")?;
        at = from + memchr::memchr(b'}', &text.as_bytes()[from..])? + 1;
        if let Ok(l) = serde_json::from_str(&text[from..at]) { return Some(l) }
    })
}

/// What it was worth a week and a day ago. `own`: by the app's own record,
/// which may not go back a week; poe.ninja says itself what it calls one.
fn before(chaos: f64, graph: &[Option<f64>], own: bool) -> (Option<f64>, Option<f64>) {
    let part = |v: Option<f64>| v.map(|v| 1. + v / 100.).filter(|p| *p > 0.);
    match (graph.len() == GRAPH_DAYS).then(|| part(graph[6])).flatten() {
        Some(today) => (Some(chaos / today).filter(|_| !own || graph[0].is_some()), part(graph[5]).map(|y| chaos * y / today)),
        None => (None, None),
    }
}

impl PriceBook {
    /// The categories in the list: not those only lookups find, nor the base
    /// types (tens of thousands, by level and influence).
    pub fn listed(&self) -> impl Iterator<Item = &Block> { self.blocks.iter().filter(|b| !b.lookup_only && b.kind != "BaseType") }

    pub fn lines_of(&self, b: &Block) -> impl Iterator<Item = Line<'_>> { lines(self.lines(b)) }

    pub fn list(&self) -> Arc<List> {
        let mut kept = self.list.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(l) = kept.upgrade() { return l }
        let l = Arc::new(self.read_list());
        *kept = Arc::downgrade(&l);
        l
    }

    fn read_list(&self) -> List {
        let blocks: Vec<(Arc<str>, Vec<Line>)> = self.listed().map(|b| (b.kind.as_str().into(), lines(self.lines(b)).collect())).collect();
        let had = |rows: &[Line]| rows.iter().map(|r| r.judged().map_or(0, graph_history)).max().unwrap_or(0);
        // Gaps count inside the days the league has prices for, or everything is thin in its first week.
        let days = blocks.iter().map(|b| had(&b.1)).max().unwrap_or(0);
        let deck = blocks.iter().flat_map(|b| &b.1).find(|r| r.name == "Stacked Deck" && r.chaos > 0.).map(|r| r.chaos);
        let (cards, none): (_, Arc<str>) = (CardChances::known(), "".into());
        let mut items = Vec::with_capacity(blocks.iter().map(|b| b.1.len()).sum());
        for (kind, rows) in blocks {
            let own = had(&rows).min(days);
            let category = category_of_type(&kind);
            for r in rows {
                let gaps = r.judged().map_or(0, |g| category_gaps(g, own, days));
                // The day the app last ran before today, when that wasn't yesterday.
                let ran = self.recorded && r.judged().is_some_and(|g| g.len() == GRAPH_DAYS && g[GRAPH_DAYS - 2].is_some());
                let graph = r.graph.unwrap_or_default();
                let (d7, d1) = before(r.chaos, &graph, self.recorded);
                let last = if d1.is_none() && ran { graph_chaos(r.chaos, &graph).into_iter().rev().skip(1).flatten().next() } else { None };
                let mut held = None;
                if category != Category::Gear {
                    held = held_price(&Row { chaos: r.chaos, graph, ..Row::default() }, own, category, self.poe2);
                    if category == Category::Cards { held = with_drop_rate(r.chaos, held, cards.chance(&r.name), deck) }
                }
                let variant = r.variant.filter(|v| !v.is_empty()).map_or_else(|| none.clone(), |v| (&*v).into());
                items.push(Item { kind: kind.clone(), name: (&*r.name).into(), variant, chaos: r.chaos, gaps, d7, d1, before: last, vol: r.vol, held });
            }
        }
        List::new(items, self.poe2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A steady rise over days not played isn't a step from a week ago.
    #[test]
    fn the_last_price_stands_in_for_yesterdays() {
        let read = |rows: &str, end: &str| PriceBook::read(format!(r#"{{"overviews":[{{"type":"Currency","lines":[{rows}]}}]{end}"#), "x", true, 0.).unwrap().list();
        let own = read(concat!(
            r#"{"name":"Rises","chaos":600,"graph":[0,100,200,300,null,null,500],"judged":[0,0,0,100,200,300,500]},"#,
            r#"{"name":"Gone last time","chaos":600,"graph":[0,null,null,null,null,null,500],"judged":[0,0,0,0,0,null,500]}"#), super::super::poe2::RECORDED);
        let of = |i: usize| { let i = &own.items[i]; (i.d7.map(f64::round), i.d1, i.before.map(f64::round)) };
        assert_eq!((of(0), of(1)), ((Some(100.), None, Some(400.)), (Some(100.), None, None)));
        assert_eq!(super::super::trust::saved_step(600., own.items[0].d1.or(own.items[0].before), own.items[0].d7), None);
        // poe.ninja's own line says itself which days it lacks.
        assert_eq!(read(r#"{"name":"Rises","chaos":600,"graph":[0,100,200,300,null,null,500]}"#, "}").items[0].before, None);
    }
}
