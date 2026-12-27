//! Which items a mechanic shows, in which order and at which price.
use crate::table::{Group, Kind, Mechanic, Names, Of, beast};
use std::collections::HashMap;
use std::sync::Arc;
use woke_net::prices::book::PriceBook;
use woke_net::prices::lookup::{ASSUMED_LEVEL, wombgift_level};
use woke_net::prices::trust::{Thin, thin_mark};

/// A row of poe.ninja's.
#[derive(Clone, Debug, PartialEq)]
pub struct Price {
    pub kind: Arc<str>,
    pub name: Arc<str>,
    pub variant: Arc<str>,
    /// What it counts at.
    pub chaos: f64,
    pub gaps: u32,
    pub vol: Option<f64>,
    /// A week ago.
    pub before: Option<f64>,
    /// PoE 2, a new league's first days: what it sold for in the last one's.
    pub guess: bool,
}
impl Price {
    /// An estimate says so itself, and isn't called thin.
    pub fn thin(&self, poe2: bool) -> Option<Thin> { if self.guess { None } else { thin_mark(self.gaps, self.vol, poe2) } }
    /// Since a week ago: 0.12 is 12% up.
    pub fn week(&self) -> Option<f64> { self.before.filter(|b| *b > 0.).map(|b| self.chaos / b - 1.) }
}
/// All of a league's. In PoE 1 one that looks fake counts at its usual price.
pub fn prices(book: &PriceBook) -> Vec<Price> {
    let list = book.list();
    let row = |i: &woke_net::prices::list::Item, chaos| Price { kind: i.kind.clone(), name: i.name.clone(), variant: i.variant.clone(), chaos, gaps: i.gaps, vol: i.vol, before: i.d7, guess: false };
    if !book.poe2 { return list.counted().map(|(i, c)| row(i, c)).collect() }
    let mut out: Vec<Price> = list.items.iter().map(|i| row(i, i.chaos)).collect();
    let had: std::collections::HashSet<(Arc<str>, Arc<str>)> = out.iter().map(|p| (p.name.clone(), p.variant.clone())).collect();
    for b in book.stand_ins() {
        let kind: Arc<str> = b.kind.as_str().into();
        for r in book.rows(b) {
            let (name, variant): (Arc<str>, Arc<str>) = (r.name.into(), r.variant.unwrap_or_default().into());
            // By name: poe.ninja may file it elsewhere.
            if !had.contains(&(name.clone(), variant.clone())) { out.push(Price { kind: kind.clone(), name, variant, chaos: r.chaos, gaps: 0, vol: None, before: None, guess: true }) }
        }
    }
    out
}

/// One of a group. `chaos`: of as many as the group counts in.
#[derive(Clone, Debug, PartialEq)]
pub struct Row { pub of: Price, pub chaos: f64, pub tag: Option<String>, /** Its picture in place of the item's own. */ pub kind: Option<&'static Kind>, /** Its name, when the row shows a shorter one. */ pub short: Option<String> }
impl PartialEq for Kind { fn eq(&self, o: &Kind) -> bool { self.id == o.id } }

/// Which of the group's kinds an item is.
fn kind_of(g: &Group, name: &str) -> Option<&'static str> {
    match g.of? {
        Of::Beast => beast(name).map(|b| b.1),
        Of::Tribe => {
            let tribe = name.strip_prefix("Tattoo of the ")?.split_once(' ')?.0;
            crate::table::table(false).mechanics.iter().flat_map(|m| &m.groups).filter(|g| g.of == Some(Of::Tribe)).flat_map(|g| &g.kinds).find(|k| k.id == tribe).map(|k| &*k.id)
        }
    }
}
/// A 5- or 6-link unique: many times the price of the one that drops.
fn linked(variant: &str) -> bool { variant.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(|w| w == "5L" || w == "6L") }
fn map_drop(p: &Price) -> bool { !p.variant.is_empty() && wombgift_level(&p.name, ASSUMED_LEVEL).as_deref() == Some(&*p.variant) }

struct Ask<'a> { types: Option<&'a [String]>, names: Option<&'a Names>, cheapest: bool }
/// One row a name: a map drop's level, else the plain one, never a linked unique while there's another.
fn pick<'a>(ask: &Ask, all: &'a [Price], fits: impl Fn(&Price) -> bool) -> Vec<&'a Price> {
    let better = |a: &Price, b: &Price| {
        let (da, db) = (map_drop(a), map_drop(b));
        if da != db { return da }
        if ask.cheapest { return a.chaos < b.chaos }
        let (la, lb) = (linked(&a.variant), linked(&b.variant));
        if la != lb { !la } else { a.variant.is_empty() && !b.variant.is_empty() }
    };
    let (mut at, mut out): (HashMap<&str, usize>, Vec<&Price>) = Default::default();
    for p in all {
        if !ask.types.is_none_or(|t| t.iter().any(|t| **t == *p.kind)) || !ask.names.is_none_or(|n| n.has(&p.name)) || !fits(p) { continue }
        match at.get(&*p.name) {
            Some(i) => if better(p, out[*i]) { out[*i] = p },
            None => { at.insert(&p.name, out.len()); out.push(p); }
        }
    }
    out
}
/// The dearest first; estimates under what is priced now, as they're often far above it.
fn sort(rows: &mut [Row]) { rows.sort_by(|a, b| a.of.guess.cmp(&b.of.guess).then(b.chaos.total_cmp(&a.chaos))) }

const LIMIT: usize = 20;
/// The rows of a group. `out`: names whose row is left out, before the limit, so cheaper ones move up.
pub fn rows(g: &'static Group, all: &[Price], out: impl Fn(&Price) -> bool) -> Vec<Row> {
    let unit = g.unit.unwrap_or(1.);
    let ask = Ask { types: g.types.as_deref(), names: g.names.as_ref(), cheapest: g.cheapest };
    let mut rows: Vec<Row> = pick(&ask, all, |_| true).into_iter().filter(|p| !out(p)).map(|p| {
        let kind = kind_of(g, &p.name);
        Row {
            chaos: p.chaos * unit,
            tag: if g.of == Some(Of::Beast) { beast(&p.name).map(|b| b.0.into()) } else { g.tags.get(&*p.name).cloned() },
            // A Tattoo keeps its own picture.
            kind: if g.of == Some(Of::Beast) { g.kinds.iter().find(|k| Some(&*k.id) == kind) } else { None },
            short: g.cut.as_ref().map(|c| if g.of == Some(Of::Tribe) { p.name.strip_prefix(&**c).unwrap_or(&p.name).into() } else { p.name.replacen(&**c, "", 1) }),
            of: p.clone(),
        }
    }).collect();
    sort(&mut rows);
    rows.truncate(g.limit.unwrap_or(LIMIT));
    rows
}
/// The Thread of a mechanic, or its scarabs in a league that has them.
pub fn scarabs(m: &Mechanic, all: &[Price]) -> Vec<Row> {
    let Some(names) = &m.scarabs else { return vec![] };
    let types = ["Scarab", "Thread", "Fragment"].map(String::from);
    let one_word_thread = |n: &str| n.strip_suffix(" Thread").is_some_and(|w| !w.is_empty() && !w.contains(char::is_whitespace));
    let mut rows: Vec<Row> = pick(&Ask { types: Some(&types), names: Some(names), cheapest: false }, all, |_| true).into_iter()
        .filter(|p| &*p.kind == "Scarab" || one_word_thread(&p.name)).map(|p| Row { chaos: p.chaos, of: p.clone(), tag: None, kind: None, short: None }).collect();
    sort(&mut rows);
    rows.truncate(8);
    rows
}
/// The prices of one kind of reward, for what a typical one is worth.
pub(crate) fn plain_rows(types: &[&str], fits: impl Fn(&str) -> bool, all: &[Price], limit: usize) -> Vec<Row> {
    let types: Vec<String> = types.iter().map(|t| t.to_string()).collect();
    let mut rows: Vec<Row> = pick(&Ask { types: Some(&types), names: None, cheapest: false }, all, |p| fits(&p.name)).into_iter().map(|p| Row { chaos: p.chaos, of: p.clone(), tag: None, kind: None, short: None }).collect();
    sort(&mut rows);
    rows.truncate(limit);
    rows
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rank { Best, Next }
/// A group as it's drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub group: &'static Group,
    pub rows: Vec<Row>,
    /// What a full bar stands for.
    pub most: f64,
    /// All of them are of a thin market, and those are left out.
    pub only_thin: bool,
    /// The one kind that shows.
    pub picked: Option<&'static Kind>,
}
impl PartialEq for Group { fn eq(&self, o: &Group) -> bool { std::ptr::eq(self, o) } }
impl Shown {
    pub fn of(g: &'static Group, all: &[Price], skip_thin: bool, picked: Option<&str>, poe2: bool) -> Shown {
        let other = |p: &Price| g.of.is_some() && picked.is_some() && kind_of(g, &p.name) != picked;
        let list = rows(g, all, |p| other(p) || (skip_thin && p.thin(poe2).is_some()));
        let only_thin = skip_thin && list.is_empty() && !rows(g, all, other).is_empty();
        let top = |guess: bool| list.iter().filter(|r| r.of.guess == guess).map(|r| r.chaos).fold(0., f64::max);
        let most = if list.iter().any(|r| !r.of.guess) { top(false) } else { top(true) };
        Shown { group: g, most, only_thin, picked: g.kinds.iter().find(|k| Some(&*k.id) == picked), rows: list }
    }
    /// How a row stands in its group. An estimate stands nowhere.
    pub fn rank(&self, i: usize) -> Option<Rank> {
        if self.group.unranked || self.rows.get(i)?.of.guess { return None }
        // Those priced now come first.
        match i { 0 => Some(Rank::Best), 1 => Some(Rank::Next), _ => None }
    }
    /// How much of its row a price fills: never so little that it can't be seen.
    pub fn bar(&self, i: usize) -> f32 { if self.most > 0. { (self.rows[i].chaos / self.most).clamp(0.03, 1.) as f32 } else { 0. } }
}
/// What the icon's card has of a mechanic's groups: the first, or all that have something to say.
pub fn on_card<'a>(m: &Mechanic, groups: &'a [Shown], loaded: bool) -> Vec<&'a Shown> {
    let all: Vec<&Shown> = if m.all && loaded { groups.iter().filter(|g| !g.rows.is_empty() || g.only_thin).collect() } else { vec![] };
    if all.is_empty() { groups.iter().take(1).collect() } else { all }
}
