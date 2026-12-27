//! Items by name: the league's prices, and what has none.
use crate::found::{Entry, Section, What};
use crate::groups::CLOSEST;
use crate::text::{Typed, closest, named, norm};
use crate::world::World;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use woke_core::data::{GameData, Namespace};
use woke_net::prices::book::{Query, namespace_for_type};
use woke_net::prices::list::{Item, List};
use woke_net::related::locale_cmp;
use woke_search_rows::{Card, Cx};

/// More than this and a list is too long to read: keep typing.
pub const LIMIT: usize = 30;

/// Currency the game itself calls Foulborn: items of their own.
const FOULBORN: [&str; 3] = ["Foulborn Exalted Orb", "Foulborn Orb of Augmentation", "Foulborn Regal Orb"];
/// The name the game's data has a unique by: a Foulborn one is its plain one there.
pub fn plain_name(name: &str) -> &str { if FOULBORN.contains(&name) { name } else { name.strip_prefix("Foulborn ").unwrap_or(name) } }
pub fn is_unique(kind: &str) -> bool { kind.starts_with("Unique") }

/// An item of the game. `name` is the shown one; the first of a name counts.
#[derive(Clone, Debug, PartialEq)]
pub struct Thing { pub name: Box<str>, pub ref_name: Box<str>, norm: Box<str>, pub ns: Namespace, /** A unique's base. */ pub base: Option<Arc<str>> }

#[derive(Default)]
pub struct Things { pub all: Vec<Arc<Thing>>, uniques: HashMap<Box<str>, u32>, by_base: HashMap<Arc<str>, Vec<Box<str>>>, bases: HashMap<Box<str>, Vec<Arc<str>>> }
impl Things {
    pub fn read(data: &GameData) -> Things {
        let mut out = Things::default();
        let mut seen: HashSet<Box<str>> = HashSet::new();
        for i in data.items("\"namespace\":\"", &[]) {
            if !matches!(i.namespace, Namespace::Item | Namespace::Unique | Namespace::Gem | Namespace::DivinationCard) { continue }
            let ref_name: Box<str> = i.ref_name.into();
            let mut base = None;
            if let (Namespace::Unique, Some(u)) = (i.namespace, i.unique) && !u.base.is_empty() {
                let b = out.by_base.get_key_value(u.base.as_str()).map_or_else(|| u.base.as_str().into(), |k| k.0.clone());
                let on = out.by_base.entry(b.clone()).or_default();
                if !on.contains(&ref_name) { on.push(ref_name.clone()) }
                let of = out.bases.entry(ref_name.clone()).or_default();
                if !of.contains(&b) { of.push(b.clone()) }
                base = Some(b);
            }
            let name: Box<str> = i.name.into();
            if !seen.insert(name.clone()) { continue }
            if i.namespace == Namespace::Unique { out.uniques.insert(ref_name.clone(), out.all.len() as u32); }
            out.all.push(Arc::new(Thing { norm: norm(&name).into(), name, ref_name, ns: i.namespace, base }));
        }
        out
    }
    pub fn unique(&self, ref_name: &str) -> Option<&Arc<Thing>> { self.uniques.get(ref_name).map(|i| &self.all[*i as usize]) }
    pub fn uniques_on(&self, base: &str) -> &[Box<str>] { self.by_base.get(base).map_or(&[], |l| l) }
    pub fn bases_of(&self, unique: &str) -> &[Arc<str>] { self.bases.get(unique).map_or(&[], |l| l) }
    /// The bases with uniques a search names: "shagreen" is three, "boots" is
    /// dozens, which counts as none.
    pub fn bases_named(&self, typed: &Typed) -> Vec<Arc<Thing>> {
        const MOST: usize = 3;
        let with = self.all.iter().filter(|t| t.ns == Namespace::Item && self.by_base.contains_key(&*t.ref_name));
        let found = named(with, typed, MOST + 1, |t| Cow::Borrowed(&t.norm));
        if found.len() > MOST { vec![] } else { found.into_iter().cloned().collect() }
    }
}

/// Whether corrupted gems are listed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Corrupted { #[default] Any, Only, Hide }
impl Corrupted { fn takes(self, i: &Item) -> bool { self == Corrupted::Any || i.corrupted() == (self == Corrupted::Only) } }

/// An item and all its prices, the dearest first.
#[derive(Clone, Debug, PartialEq)]
pub struct Priced { pub kind: Arc<str>, pub name: Arc<str>, norm: Box<str>, pub prices: Vec<Item> }
impl Priced {
    pub fn high(&self) -> f64 { self.prices.first().map_or(0., |p| p.chaos) }
    pub fn low(&self) -> f64 { self.prices.last().map_or(0., |p| p.chaos) }
    pub fn namespace(&self) -> &'static str { namespace_for_type(&self.kind) }
    pub fn key(&self) -> String { format!("{}\0{}", self.kind, self.name) }
    /// What each price is called: its variant, without a base all of them have.
    pub fn labels(&self, things: &Things) -> Vec<String> {
        let parts: Vec<Vec<&str>> = self.prices.iter().map(|p| p.variant.split(", ").collect()).collect();
        let base = (parts.len() > 1 && is_unique(&self.kind)).then(|| things.bases_of(plain_name(&self.name)).iter().find(|b| parts.iter().all(|p| p.len() > 1 && p.contains(&&***b)))).flatten();
        parts.iter().map(|p| {
            let left = p.iter().filter(|p| base.is_none_or(|b| **p != &**b)).copied().collect::<Vec<_>>().join(", ");
            if left.is_empty() { self.name.to_string() } else { left }
        }).collect()
    }
    fn only(&self, take: Corrupted) -> Option<Cow<'_, Priced>> {
        if take == Corrupted::Any || self.prices.iter().all(|p| take.takes(p)) { return Some(Cow::Borrowed(self)) }
        let prices: Vec<Item> = self.prices.iter().filter(|p| take.takes(p)).cloned().collect();
        (!prices.is_empty()).then(|| Cow::Owned(Priced { prices, ..self.clone() }))
    }
}

/// "Unique Armour" for poe.ninja's "UniqueArmour".
pub fn kind_label(kind: &str, name: &str) -> String {
    let mut out = String::new();
    for c in kind.chars() {
        if c.is_ascii_uppercase() && out.ends_with(|l: char| l.is_ascii_lowercase()) { out.push(' ') }
        out.push(c);
    }
    match (kind == "Beast").then(|| beast_kind(name)).flatten() { Some(b) => format!("{out} · {b}"), None => out }
}
/// "Amphibian · Deep", for a captured beast.
fn beast_kind(name: &str) -> Option<&'static str> {
    include_str!("../data/beasts.txt").lines().filter_map(|l| l.split_once(": ")).find(|(_, names)| names.split('|').any(|n| n == name)).map(|l| l.0)
}

pub fn price_row(p: Cow<Priced>) -> Entry {
    let sub = match &p.prices[..] {
        [one] if one.variant.is_empty() => kind_label(&p.kind, &p.name),
        [one] => one.variant.to_string(),
        all => format!("{} prices", all.len()),
    };
    let (id, name) = (format!("p:{}", p.key()), p.name.to_string());
    Entry::new(id, name, sub, What::Price(Arc::new(p.into_owned())))
}
pub fn item_row(thing: &Arc<Thing>, sub: String) -> Entry { Entry::new(format!("i:{}:{}", thing.ns.as_str(), thing.name), &*thing.name, sub, What::Item(thing.clone())) }

/// A league's price list as the search needs it; made once for each.
pub struct Stock { groups: Vec<Priced>, names: HashSet<Arc<str>>, /** Unique names with a price. */ pub uniques: HashSet<Arc<str>>, empty: bool }
impl Stock {
    pub fn new(list: &List) -> Stock {
        let (mut groups, mut at, mut seen): (Vec<Priced>, HashMap<(&str, &str), usize>, HashSet<_>) = (vec![], HashMap::new(), HashSet::new());
        for i in &list.items {
            // poe.ninja sends some rows twice.
            if !seen.insert(i.key()) { continue }
            let g = *at.entry((&i.kind, &i.name)).or_insert_with(|| {
                groups.push(Priced { kind: i.kind.clone(), name: i.name.clone(), norm: norm(&i.name).into(), prices: vec![] });
                groups.len() - 1
            });
            groups[g].prices.push(i.clone());
        }
        for g in &mut groups { g.prices.sort_by(|a, b| b.chaos.total_cmp(&a.chaos)) }
        let names = groups.iter().map(|g| match plain_name(&g.name) { n if n == &*g.name => g.name.clone(), n => n.into() }).collect();
        Stock { names, uniques: groups.iter().filter(|g| is_unique(&g.kind)).map(|g| g.name.clone()).collect(), empty: list.items.is_empty(), groups }
    }
    /// The best ranked, then the dearest, then by name.
    pub fn find(&self, take: Corrupted, limit: usize, rank: impl Fn(&Priced) -> Option<u8>) -> Vec<Cow<'_, Priced>> {
        let mut hits: Vec<(u8, Cow<Priced>)> = self.groups.iter().filter_map(|g| Some((rank(g)?, g.only(take)?))).collect();
        hits.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.high().total_cmp(&a.1.high())).then_with(|| locale_cmp(&a.1.name, &b.1.name)));
        hits.into_iter().take(limit).map(|h| h.1).collect()
    }
    pub fn exact(&self, name: &str, kind: Option<&str>) -> Option<&Priced> {
        self.groups.iter().filter(|g| &*g.name == name && kind.is_none_or(|k| &*g.kind == k)).fold(None, |m: Option<&Priced>, g| if m.is_none_or(|m| g.high() > m.high()) { Some(g) } else { m })
    }
}

pub const LOADING: &str = "Prices loading";
pub const NOT_YET: &str = "poe.ninja has no prices for this league yet";
/// Why there are no prices.
pub fn no_prices(cx: &Cx) -> &'static str {
    match (cx.poe2, cx.prices.book.is_empty()) { (false, _) => "No saved prices yet", (true, true) => LOADING, _ => NOT_YET }
}
/// The line under an item without a price row.
pub fn item_sub(cx: &Cx, stock: &Stock, ns: Namespace, name: &str) -> String {
    if !cx.poe2 { return if stock.empty { no_prices(cx) } else { "No poe.ninja price yet" }.into() }
    match cx.prices.book.find(&Query::new(woke_net::prices::lookup::ns_name(ns), name, None)).map(|f| f.row).filter(|r| r.chaos > 0.) {
        Some(r) => format!("{}{}", if r.est.is_some() { "Estimate: " } else { "" }, cx.rates.price(r.chaos)),
        None if !stock.empty => "No poe.ninja price yet".into(),
        None => no_prices(cx).into(),
    }
}

/// The price list, a base's uniques, uniques by their mods, and items without a
/// price. PoE 2's items are cards (`poe2/items.rs`), so there it's a base's uniques only.
pub fn sections(w: &World, cx: &Cx, stock: &Stock, take: Corrupted, typed: &str) -> (Vec<Section>, Vec<Arc<Thing>>) {
    let (q, things) = (Typed::new(typed), w.things());
    let priced = if q.is_short() || cx.poe2 { vec![] } else { stock.find(take, LIMIT, |g| q.rank(&g.norm)) };
    let other: Vec<Entry> = if cx.poe2 { vec![] } else {
        named(things.all.iter().filter(|t| !stock.names.contains(&*t.ref_name)), &q, 8, |t| Cow::Borrowed(&t.norm)).into_iter().map(|t| item_row(t, item_sub(cx, stock, t.ns, &t.ref_name))).collect()
    };
    let mut listed: HashSet<String> = priced.iter().map(|g| g.key()).collect();
    // A base brings its uniques: "shagreen" lists Three-step Assault.
    let bases = things.bases_named(&q);
    let on: HashSet<&str> = bases.iter().flat_map(|b| things.uniques_on(&b.ref_name)).map(|n| &**n).collect();
    let on_base = if on.is_empty() || cx.poe2 { vec![] } else { stock.find(take, LIMIT, |g| (is_unique(&g.kind) && on.contains(plain_name(&g.name))).then_some(0)) };
    let mut uniques: Vec<Entry> = on_base.into_iter().filter(|g| listed.insert(g.key())).map(|g| on_base_row(w, g, &bases)).collect();
    let without = no_price_on(w, cx, stock, &bases);
    uniques.extend(without.into_iter().filter(|e| !other.iter().any(|o| o.id == e.id)));
    listed.extend(other.iter().map(|e| e.id.clone()));
    let label = match &bases[..] { [b] => format!("Uniques on {}", b.name), _ => "Uniques on these bases".into() };
    let prices = Section { capped: priced.len() >= LIMIT, ..Section::new("Prices", priced.into_iter().map(price_row).collect()) };
    (vec![prices, Section::new(label, uniques), crate::mods::section(w, stock, take, typed, &listed), Section::new("Other items", other)], bases)
}

/// A unique found through its base says which base.
fn on_base_row(w: &World, g: Cow<Priced>, shown: &[Arc<Thing>]) -> Entry {
    let of = w.things().bases_of(plain_name(&g.name));
    let base = of.iter().find(|b| shown.iter().any(|s| *s.ref_name == ***b)).or(of.first());
    let name = base.map(|b| w.data.items_by_ref(Namespace::Item, b).and_then(|l| l.first().map(|i| i.name.clone())).unwrap_or(b.to_string()));
    let many = g.prices.len();
    let mut row = price_row(g);
    if let Some(n) = name { row.sub = if many > 1 { format!("{n} · {many} prices") } else { n } }
    row
}

/// The uniques on these bases that have no price row, and all of PoE 2's.
fn no_price_on(w: &World, cx: &Cx, stock: &Stock, bases: &[Arc<Thing>]) -> Vec<Entry> {
    let mut has: HashSet<&str> = if cx.poe2 { HashSet::new() } else { stock.uniques.iter().map(|n| plain_name(n)).collect() };
    let mut out: Vec<(f64, Entry)> = vec![];
    for b in bases {
        for n in w.things().uniques_on(&b.ref_name) {
            if !has.insert(n) { continue }
            let Some(found) = w.data.items_by_ref(Namespace::Unique, n).filter(|l| !l.is_empty()) else { continue };
            let i = found.iter().find(|u| u.unique.as_ref().is_some_and(|u| *u.base == *b.ref_name)).unwrap_or(&found[0]);
            let (chaos, price) = if cx.poe2 {
                (cx.prices.book.find(&Query::new("UNIQUE", n, None)).map_or(-1., |f| f.row.chaos), item_sub(cx, stock, Namespace::Unique, n))
            } else { (-1., if stock.empty { no_prices(cx) } else { "no price yet" }.into()) };
            let thing = Thing { norm: norm(&i.name).into(), name: i.name.as_str().into(), ref_name: n.clone(), ns: Namespace::Unique, base: i.unique.as_ref().map(|u| u.base.as_str().into()) };
            out.push((chaos, item_row(&Arc::new(thing), format!("{} · {price}", b.name))));
        }
    }
    out.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| locale_cmp(&a.1.name, &b.1.name)));
    out.into_iter().map(|o| o.1).collect()
}

/// A base's uniques go right under the base's own row, wherever that is. A base
/// with no row keeps them in their own group.
pub fn tuck_under_bases(w: &World, bases: &[Arc<Thing>], mut sections: Vec<Section>) -> Vec<Section> {
    let Some(at) = sections.iter().position(|s| s.label.starts_with("Uniques on ")).filter(|_| !bases.is_empty()) else { return sections };
    let mut pool = std::mem::take(&mut sections[at].entries);
    let base_of = |e: &Entry| -> Option<Arc<str>> {
        match &e.what {
            What::Price(p) => w.things().bases_of(plain_name(&p.name)).iter().find(|b| bases.iter().any(|x| *x.ref_name == ***b)).cloned(),
            What::Item(t) => t.base.clone(),
            _ => None,
        }
    };
    let mut placed: HashSet<&str> = HashSet::new();
    for s in &mut sections {
        for e in std::mem::take(&mut s.entries) {
            let own = e.item().filter(|(ns, _)| *ns == "ITEM" && !e.under && !matches!(&e.what, What::Price(p) if &*p.kind != "BaseType"))
                .and_then(|(_, n)| bases.iter().find(|b| *b.ref_name == *n && !placed.contains(&*b.ref_name)));
            s.entries.push(e);
            let Some(b) = own else { continue };
            placed.insert(&b.ref_name);
            let (mine, rest): (Vec<_>, Vec<_>) = pool.into_iter().partition(|u| base_of(u).is_some_and(|x| *x == *b.ref_name));
            pool = rest;
            // The base is right above: the row says its price, not the base again.
            s.entries.extend(mine.into_iter().map(|u| {
                let sub = match &u.what { What::Price(p) => price_row(Cow::Borrowed(p)).sub, _ => u.sub.split_once(" · ").map_or(u.sub.clone(), |s| s.1.into()) };
                Entry { sub, under: true, ..u }
            }));
        }
    }
    sections[at].entries = pool;
    sections.retain(|s| !s.entries.is_empty());
    sections
}

/// The item a letter or two away from a search that found nothing. `cards`: PoE 2's item cards for a name.
pub fn nearest(w: &World, cx: &Cx, stock: &Stock, typed: &str, cards: impl FnOnce(&str) -> Vec<Card>) -> Option<Section> {
    let things = &w.things().all;
    let name = closest(cx.prices.list.items.iter().map(|i| &*i.name).chain(things.iter().map(|t| &*t.name)), typed)?;
    let mine = |c: &Card| c.name == name || c.item.as_ref().is_some_and(|i| i.name == name);
    let row = if cx.poe2 { cards(name).into_iter().find(mine).map(Entry::card) } else { stock.exact(name, None).map(|g| price_row(Cow::Borrowed(g))) };
    let row = row.or_else(|| things.iter().find(|t| *t.name == *name).map(|t| item_row(t, item_sub(cx, stock, t.ns, &t.ref_name))));
    Some(Section::new(CLOSEST, vec![row.unwrap_or_else(|| crate::lines::again(name))]))
}
