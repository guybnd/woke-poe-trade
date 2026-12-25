//! What poe.ninja has for a stash item, from the prices the app holds anyway:
//! never a trade search. Rares and other gear without a row have no price. An
//! unidentified unique whose worth is a hidden roll takes what another window
//! looked up for it, or none. Ported from net-worth/prices.ts.
use crate::item::{Item, Uniques};
use crate::listed::Version;
use crate::kinds::{gift_level, mod_variant, of as kind_of, only_by_mod, plain};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use woke_net::js::num;
use woke_net::prices::book::{PriceBook, is_runic_base, namespace_for_type};
use woke_net::prices::index::{Hit, Index};
use woke_net::prices::lookup::{ASSUMED_LEVEL, forbidden_query, shrine_belt_query, wombgift_level};
use woke_net::prices::trust::{self, CardChances, THIN_GAPS, card_cap, graph_gaps, priced_only_today};
use woke_net::prices::variable::is_variable;

/// Where an item's worth counts. As it's saved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Category { Currency, Fragments, Cards, Gear, #[default] Other }
impl Category {
    pub const ALL: [Category; 5] = [Category::Currency, Category::Fragments, Category::Cards, Category::Gear, Category::Other];
    pub fn label(self) -> &'static str { ["Currency", "Fragments", "Div cards", "Gear (priced)", "Other"][self as usize] }
    pub fn id(self) -> &'static str { ["currency", "fragments", "cards", "gear", "other"][self as usize] }
    /// By the page it's on. Omens trade as currency does.
    pub fn of_page(slug: &str) -> Category {
        match slug { "currency" | "omens" => Category::Currency, "fragments" | "scarabs" | "invitations" | "artifacts" => Category::Fragments, _ => Category::Other }
    }
    /// Of one with no poe.ninja price.
    pub fn of_frame(frame: i64) -> Category {
        match frame { 3 | 9 | 10 | 1 | 2 | 4 => Category::Gear, 6 => Category::Cards, 5 => Category::Currency, _ => Category::Other }
    }
    pub(crate) fn trusted_as(self) -> trust::Category {
        match self { Category::Currency => trust::Category::Currency, Category::Cards => trust::Category::Cards, Category::Gear => trust::Category::Gear, _ => trust::Category::Other }
    }
}

pub type Days = Arc<[Option<f64>]>;
/// What one is worth, and what tells whether to believe it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Priced {
    pub chaos: f64,
    pub category: Category,
    /// poe.ninja's last 7 days, in % since the first.
    pub graph: Option<Days>,
    /// The same to judge it by (`PriceBook::settled`).
    pub judged: Option<Days>,
    /// Whose price it is, of a gem or a Wombgift.
    pub variant: Option<String>,
    /// poe.ninja had none on 3 or more of those days.
    pub thin: bool,
    /// Priced today and on none of the days before.
    pub one_day: bool,
    /// The most a card can be worth for how often it drops.
    pub cap: Option<f64>,
    /// The app's own saved prices for the days before today, oldest first.
    pub saved: Option<Days>,
}

/// The app's saved daily prices for what's in the stash: poe.ninja's line is
/// only % and can be fake from end to end.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Saved(HashMap<[String; 3], Days>);
/// How many days of them, and how old the newest may be: an old price would
/// hold back a real rise since.
pub const SAVED_DAYS: usize = 14;
pub const FRESH_DAYS: usize = 2;
impl Saved {
    /// From the app's answer: `dates` and a row a category, name and variant.
    /// `fresh`: the first date that still counts. Two rows of one name: neither.
    pub fn read(v: &Value, fresh: &str) -> Saved {
        let dates: Vec<&str> = v["dates"].as_array().into_iter().flatten().map(|d| d.as_str().unwrap_or("")).collect();
        let (mut out, mut twice) = (HashMap::new(), HashSet::new());
        for (key, row) in v["rows"].as_object().into_iter().flatten() {
            let mut parts = key.split('\0');
            let mut part = || parts.next().unwrap_or("");
            let k = [namespace_for_type(part()).to_string(), part().to_string(), part().to_string()];
            if twice.contains(&k) || out.remove(&k).is_some() { twice.insert(k); continue }
            let row: Days = row.as_array().into_iter().flatten().map(Value::as_f64).collect();
            let newest = row.iter().rposition(|v| v.is_some_and(|v| v > 0.));
            if newest.is_some_and(|n| dates.get(n).is_some_and(|d| *d >= fresh)) { out.insert(k, row); }
        }
        Saved(out)
    }
    fn of(&self, ns: &str, name: &str, variant: Option<&str>) -> Option<Days> { self.0.get(&[ns.into(), name.into(), variant.unwrap_or("").into()]).cloned() }
}

/// The variant of every Valdo Map's row, and of no other.
const VALDO: &str = "T0";
/// A crafting base at that level ("86", "Shaper 85"), never a plain white item.
fn is_base_row(variant: &str) -> bool {
    if variant.is_empty() { return false }
    variant.bytes().all(|b| b.is_ascii_digit())
        || ["Shaper", "Elder", "Crusader", "Hunter", "Redeemer", "Warlord", "Searing Exarch", "Eater of Worlds"].iter().any(|i| variant.strip_prefix(i).is_some_and(|r| !r.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')))
}
fn variant<'h>(h: &'h Hit) -> &'h str { h.row.variant.as_deref().unwrap_or("") }
/// "Imperial Bow, 6L", or "6L" alone.
fn links_of(h: &Hit) -> f64 {
    let v = variant(h);
    let Some(rest) = v.strip_suffix('L') else { return 0. };
    let Some(n) = rest.chars().last().and_then(|c| c.to_digit(10)) else { return 0. };
    let before = &rest[..rest.len() - 1];
    if before.is_empty() || before.ends_with(", ") { f64::from(n) } else { 0. }
}
/// The first of equals.
fn cheapest<'h, 'a>(rows: impl Iterator<Item = &'h Hit<'a>>) -> Option<&'h Hit<'a>> where 'a: 'h { rows.reduce(|m, r| if r.row.chaos < m.row.chaos { r } else { m }) }
/// Without a unique's rare runic copies, unless it has no other (PoE 2).
fn own_bases<'h, 'a>(rows: Vec<&'h Hit<'a>>) -> Vec<&'h Hit<'a>> {
    let own: Vec<_> = rows.iter().copied().filter(|r| !is_runic_base(variant(r))).collect();
    if own.is_empty() { rows } else { own }
}

/// One set of prices, each item looked up once.
pub struct Prices<'a> {
    book: &'a PriceBook,
    rows: Index<'a>,
    /// How many days the league has prices for: a new one's items aren't all thin.
    days: usize,
    divine: Option<f64>,
    poe2: bool,
    deck: Option<f64>,
    pub uniques: &'a Uniques,
    saved: &'a Saved,
    unid: &'a dyn Fn(&str) -> Option<f64>,
    known: HashMap<String, Option<Arc<Priced>>>,
}
/// PoE 2's base of it, which its runemastered kind says in the type line only.
fn own_base(i: &Item) -> &str { if i.base_type.is_empty() || is_runic_base(&i.type_line) { &i.type_line } else { &i.base_type } }
impl<'a> Prices<'a> {
    /// `unid`: what an unidentified unique was looked up to sell for.
    pub fn new(book: &'a PriceBook, uniques: &'a Uniques, saved: &'a Saved, unid: &'a dyn Fn(&str) -> Option<f64>) -> Prices<'a> {
        let rows = Index::new(book);
        let deck = rows.find("ITEM", "Stacked Deck", None).map(|h| h.row.chaos);
        Prices { book, rows, days: book.feed_days(), divine: book.divine, poe2: book.poe2, deck, uniques, saved, unid, known: HashMap::new() }
    }

    pub fn of(&mut self, i: &Item) -> Option<Arc<Priced>> {
        let mut own = None;
        // A map is priced by its base, whatever its rarity. No other magic or rare item has a price.
        if i.is_rolled_map() { own = Some(Item { name: String::new(), type_line: i.map_base(), frame: 0, ..i.clone() }) }
        else if matches!(i.frame, 1 | 2) { return None }
        else if i.is_unique() && i.name.is_empty() && let Some(unid) = self.uniques.by_art(i) {
            // Asked each time: another window may look it up later.
            if is_variable(unid, self.poe2) { return (self.unid)(unid).map(|chaos| Arc::new(Priced { chaos, category: Category::Gear, ..Priced::default() })) }
            own = Some(Item { name: unid.into(), ..i.clone() });
        }
        let i = own.as_ref().unwrap_or(i);
        let n = |x: Option<f64>| x.map_or(String::new(), num);
        let kind = if self.poe2 { None } else { kind_of(i, false) };
        let key = format!("{}|{}|{}|{}|{}|{}|{}|{}|{}", i.frame, i.name, i.type_line, if i.name.is_empty() { &i.icon } else { "" }, n(i.gem_level), n(i.quality), i.corrupted, n(i.links), kind.unwrap_or_default());
        if let Some(p) = self.known.get(&key) { return p.clone() }
        // "Priced today only" goes by the days the Divine Orb has here. The shared
        // price list (net's prices::list) goes by the longest line on the item's own
        // page: the two differ in today's app too, and each is as it is there. On the
        // tests' made-up prices: Exalted Orb 15.3c and Exotic Coinage 3368.5c have no
        // price here and one there (15.3c, 421.1c); The Doctor's 66.3c is the other way
        // round. One rule for both would be a change to both, so don't "fix" one alone.
        let p = self.look(i).map(|mut p| {
            if let Some(g) = &p.judged { p.thin = graph_gaps(g, self.days) >= THIN_GAPS; p.one_day = priced_only_today(g, self.days) }
            Arc::new(p)
        });
        self.known.insert(key, p.clone());
        p
    }

    fn price(&self, h: &Hit, category: Category, saved: Option<(&str, &str, Option<&str>)>) -> Priced {
        let graph = h.row.graph.as_deref().map(Days::from);
        let judged = graph.clone().map(|g| match self.book.settled(&g) { std::borrow::Cow::Borrowed(_) => g.clone(), std::borrow::Cow::Owned(o) => o.into() });
        Priced { chaos: h.row.chaos, category, graph, judged, saved: saved.and_then(|(ns, name, v)| self.saved.of(ns, name, v)), ..Priced::default() }
    }

    fn look(&self, i: &Item) -> Option<Priced> {
        let line = i.type_line.as_str();
        let orb = |chaos| Priced { chaos, category: Category::Currency, ..Priced::default() };
        if line == "Chaos Orb" { return Some(orb(1.)) }
        if line == "Divine Orb" && let Some(d) = self.divine { return Some(orb(d)) }
        if i.frame == 6 {
            let row = self.rows.find("DIVINATION_CARD", line, None)?;
            return Some(Priced { cap: card_cap(CardChances::known().chance(line), self.deck), ..self.price(&row, Category::Cards, Some(("DIVINATION_CARD", line, None))) });
        }
        // Each is listed by its own name, which can be another item's too ("Torture Cage").
        if line == "Valdo Map" && !i.name.is_empty() { return self.rows.find("ITEM", &i.name, Some(VALDO)).map(|h| self.price(&h, Category::Other, None)) }
        if i.is_unique() { return self.unique(i) }
        if i.frame == 4 {
            let rows = self.rows.variants("GEM", line);
            let by = |v: String| rows.iter().find(|r| variant(r) == v);
            let plain;
            let row = match by(i.gem_variant(true)).or_else(|| by(i.gem_variant(false))).or_else(|| cheapest(rows.iter())) { Some(r) => r, None => { plain = self.rows.find("GEM", line, None)?; &plain } };
            let v = row.row.variant.as_deref();
            return Some(Priced { variant: v.map(String::from), ..self.price(row, Category::Gear, Some(("GEM", line, v))) });
        }
        if let Some(h) = self.rows.find("ITEM", line, None) { return Some(self.price(&h, Category::of_page(h.slug), Some(("ITEM", line, None)))) }
        let rows = self.rows.variants("ITEM", line);
        // A Wombgift by its own level; that one missing or unread, as a map's drop.
        let level = gift_level(i, self.poe2);
        let drop = wombgift_level(line, ASSUMED_LEVEL);
        let by = |v: &Option<String>| v.as_deref().and_then(|v| rows.iter().find(|r| variant(r) == v));
        if let Some(g) = by(&level).or_else(|| by(&drop)) { return Some(Priced { variant: g.row.variant.as_deref().map(String::from), ..self.price(g, Category::Other, Some(("ITEM", line, g.row.variant.as_deref()))) }) }
        let white = i.frame == 0 && woke_core::js::truthy(i.map_tier).is_none();
        let any = cheapest(rows.iter().filter(|r| variant(r) != VALDO && !(white && is_base_row(variant(r)))))?;
        Some(self.price(any, Category::Other, Some(("ITEM", line, any.row.variant.as_deref()))))
    }

    /// Whether a unique's price is its own, by its base. PoE 1's names have links and mods beside that.
    /// `sockets`: poe.ninja's prices don't tell them apart, and buyers pay a lot for a second or third.
    pub fn version(&self, i: &Item, sockets: usize) -> Version {
        if !self.poe2 || !i.is_unique() { return Version::Any }
        let rows = self.rows.variants("UNIQUE", i.unique_name());
        let base = own_base(i);
        if rows.is_empty() || rows.iter().any(|r| variant(r) == base || variant(r) == "Relic") { if sockets > 1 { Version::Sockets } else { Version::Own } } else { Version::Plain }
    }
    fn unique(&self, i: &Item) -> Option<Priced> {
        let name = i.unique_name();
        if !self.poe2 {
            let lines = i.lines();
            // Its notable's or its buffs' row; one poe.ninja doesn't list takes the plain one's below.
            for q in [forbidden_query(name, &lines), shrine_belt_query(name, &lines)].into_iter().flatten() {
                if let Some(h) = self.rows.find(q.ns, &q.name, q.variant.as_deref()) { return Some(self.price(&h, Category::Gear, Some((q.ns, &q.name, q.variant.as_deref())))) }
            }
            // Its mod unread, it has no price, never the cheapest kind's.
            if only_by_mod(plain(name)) {
                let key = mod_variant(plain(name), &lines)? + ", ";
                let rows = self.rows.variants("UNIQUE", name);
                let h = rows.iter().find(|r| variant(r).starts_with(&key))?;
                return Some(self.price(h, Category::Gear, Some(("UNIQUE", name, h.row.variant.as_deref()))));
            }
        }
        let rows = self.rows.variants("UNIQUE", name);
        // PoE 2's rows are a base each.
        let base = own_base(i);
        let exact = self.rows.find("UNIQUE", name, None).or_else(|| if self.poe2 { self.rows.find("UNIQUE", name, Some(base)) } else { None });
        let runic = || is_runic_base(&i.type_line).then(|| rows.iter().find(|r| variant(r) == i.type_line)).flatten();
        let plain = exact.as_ref().or_else(runic).or_else(|| cheapest(own_bases(rows.iter().filter(|r| links_of(r) == 0.).collect()).into_iter()));
        let links = i.links.unwrap_or(0.);
        let linked = if links >= 5. { self.linked(&rows, links, if i.base_type.is_empty() { &i.type_line } else { &i.base_type }, plain) } else { None };
        // Only linked rows (Tabula Rasa): never for one known to have fewer.
        let some = || if i.links.is_none() || links >= 5. { cheapest(rows.iter().filter(|r| links == 0. || links_of(r) <= links)) } else { None };
        let h = linked.or(plain).or_else(some)?;
        Some(self.price(h, Category::Gear, Some(("UNIQUE", name, h.row.variant.as_deref()))))
    }

    /// The row with that many links, on its own base when it has several. Not a
    /// thin one, nor one under the unlinked price. None with 6: as with 5.
    fn linked<'h>(&self, rows: &'h [Hit<'a>], links: f64, base: &str, plain: Option<&Hit>) -> Option<&'h Hit<'a>> {
        let all: Vec<_> = rows.iter().filter(|r| links_of(r) == links).collect();
        let own: Vec<_> = all.iter().copied().filter(|r| variant(r).split(", ").any(|p| p == base)).collect();
        let row = cheapest(if own.is_empty() { all } else { own }.into_iter().filter(|r| r.row.graph.as_ref().is_none_or(|g| graph_gaps(&self.book.settled(g), self.days) < THIN_GAPS)));
        row.filter(|r| plain.is_none_or(|p| r.row.chaos >= p.row.chaos)).or_else(|| if links > 5. { self.linked(rows, links - 1., base, plain) } else { None })
    }
}
