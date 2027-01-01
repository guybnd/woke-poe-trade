//! The search box of a PoE 2 tablet, without its drawing: its type, the mods it
//! must have, any few of which will do, that it never has or that wait switched off.
//! What is picked lies in the check's added mods, so it is searched, marked on
//! listings and changed by its number box like any other.
use super::catalog::filled;
use super::num;
use super::poe2::{Family, Tab, WaystoneMods};
use super::settings::{MapMods, Picked, Rating, TabletLine, TabletSearch};
use super::strip::rows_mut;
use super::waystones::trade_ids;
use crate::filters::item_filters::is_tablet;
use crate::filters::presets::VIRTUAL;
use crate::filters::types::*;
use crate::look::order::{is_header_box, is_uses_box};
use std::collections::{HashMap, HashSet};
use woke_core::GameData;
use woke_core::data::Namespace;
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::modifiers::ModifierType;

/// Every type, and what it adds to a map.
pub const TYPES: [(&str, &str); 8] = [
    ("Abyss Tablet", "Adds Abysses to a Map"), ("Breach Tablet", "Adds an Otherworldy Breach to a Map"), ("Delirium Tablet", "Adds a Mirror of Delirium to a Map"),
    ("Expedition Tablet", "Adds a Kalguuran Expedition to a Map"), ("Irradiated Tablet", "Adds Irradiated to a Map"), ("Overseer Tablet", "Empowers the Map Boss of a Map"),
    ("Ritual Tablet", "Adds Ritual Altars to a Map"), ("Temple Tablet", "Adds Vaal Beacons to a Map"),
];
/// "Breach".
pub fn short(kind: usize) -> &'static str { TYPES[kind].0.trim_end_matches(" Tablet") }
/// Prefixes or suffixes a rare one holds; a corrupted one can have more.
const HOLDS: usize = 2;
/// The groups the picked mods sit in: the first is always there, and empty.
const MUST: u32 = 1;
const NEVER: u32 = 2;
const SOME: u32 = 3;

/// What the search does with a mod. `Some`: it is one of those a tablet needs any few of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Want { Off, Must, Some, Never }
impl Want {
    pub fn next(self) -> Want {
        match self { Want::Off => Want::Must, Want::Must => Want::Some, Want::Some => Want::Never, Want::Never => Want::Off }
    }
}

/// Whether a check gets the box: a tablet that isn't unique, by the same switch as a waystone's.
pub fn is_shown(item: &ParsedItem, set: &MapMods) -> bool {
    is_tablet(item) && item.rarity != Some(ItemRarity::Unique) && !item.is_unidentified && kind_of(item).is_some() && (item.raw_text == VIRTUAL || set.strip_on_price_check)
}
fn kind_of(item: &ParsedItem) -> Option<usize> { TYPES.iter().position(|t| t.0 == item.info.ref_name) }

#[derive(Debug, Clone)]
pub struct Mod {
    /// What its rating is saved under.
    pub key: String,
    /// With its rolls in it.
    pub text: String,
    pub prefix: bool,
    /// The one type it is on. None: any.
    pub only: Option<usize>,
    stat_ref: String,
    trade_id: Vec<String>,
    /// The least it rolls. None: it has no number.
    low: Option<f64>,
    /// The least and the most it rolls.
    pub rolls: Option<(f64, f64)>,
    /// "24% reduced" is -24 to the trade site.
    reversed: bool,
    hay: String,
}
impl Mod {
    fn fits(&self, kind: Option<usize>) -> bool { self.only.is_none() || kind.is_none() || self.only == kind }
}
/// Every tablet mod, and the trade site's name for each type's own line.
#[derive(Debug)]
pub struct Mods { pub mods: Vec<Mod>, lines: Vec<Vec<String>> }
/// The list's headings and mods.
#[derive(Debug, Clone, PartialEq)]
pub enum Item { Head(String), Mod(usize) }

impl Mods {
    pub fn new(data: &GameData, all: &WaystoneMods) -> Mods {
        let mods = all.tablet.mods.iter().filter_map(|f| {
            let f = Family { tiers: vec![f.rolls.clone()], ..f.clone() };
            let ids = trade_ids(data, &f);
            if ids.is_empty() { return None }
            let found = data.stat_by_match(f.key());
            let reversed = found.as_ref().is_some_and(|(s, m)| m.negates() != (s.trade.inverted == Some(true)));
            let stat_ref = found.map_or_else(|| f.key().to_owned(), |s| s.0.ref_.clone());
            let text = filled(&f);
            let only = f.tablets.as_ref().and_then(|t| (0..TYPES.len()).find(|k| t.iter().any(|t| t == short(*k))));
            Some(Mod { key: f.key().into(), hay: format!("{text}\n{}", f.lines.join("\n")).to_lowercase(), text, prefix: f.prefix(), only, stat_ref, trade_id: ids, low: f.rolls.first().map(|r| r.0), rolls: f.rolls.first().copied(), reversed })
        }).collect();
        let lines = TYPES.iter().map(|t| data.stat_by_match(&format!("{}\n# uses remaining", t.1)).and_then(|s| s.0.trade.ids.get("implicit").map(<[String]>::to_vec)).unwrap_or_default()).collect();
        Mods { mods, lines }
    }
    pub fn rating(&self, m: &Mod, set: &MapMods) -> Rating { set.poe2.tablet.ratings.get(&m.key).unwrap_or_default() }
    fn of_id(&self, ids: &[String]) -> Option<usize> { self.mods.iter().position(|m| share(&m.trade_id, ids)) }
    /// The mods a type can have: those of high value, its own, then the rest. Typed, one list of what matches.
    pub fn list(&self, typed: &str, kind: Option<usize>, set: &MapMods) -> Vec<Item> {
        let order: Vec<&str> = set.poe2.tablet.ratings.iter().filter(|r| r.1 == Rating::Good).map(|r| r.0).collect();
        let place = |i: &usize| order.iter().position(|k| *k == self.mods[*i].key).unwrap_or(usize::MAX);
        let mut fit: Vec<usize> = (0..self.mods.len()).filter(|i| self.mods[*i].fits(kind)).collect();
        fit.sort_by_key(place);
        let typed = typed.to_lowercase();
        let words: Vec<&str> = typed.split_whitespace().collect();
        if !words.is_empty() { return fit.into_iter().filter(|i| words.iter().all(|w| self.mods[*i].hay.contains(w))).map(Item::Mod).collect() }
        let (high, rest): (Vec<usize>, Vec<usize>) = fit.into_iter().partition(|i| place(i) != usize::MAX);
        let mut parts = vec![("High Value".to_owned(), high)];
        for k in 0..TYPES.len() {
            let name = if kind.is_some() { format!("{} only", short(k)) } else { short(k).to_owned() };
            parts.push((name, rest.iter().copied().filter(|i| self.mods[*i].only == Some(k)).collect()));
        }
        parts.push(("Any Tablet".into(), rest.into_iter().filter(|i| self.mods[*i].only.is_none()).collect()));
        parts.into_iter().filter(|p| !p.1.is_empty()).flat_map(|(head, all)| std::iter::once(Item::Head(head)).chain(all.into_iter().map(Item::Mod))).collect()
    }
}

/// A mod of the tablet in hand.
#[derive(Debug, Clone)]
struct Own { at: Option<usize>, stat_ref: String, trade_id: Vec<String>, text: String, value: Option<f64>, reversed: bool, gone: bool }
/// What the box remembers of one of the check's searches.
#[derive(Debug, Clone, Default)]
struct Kept {
    own: Vec<Own>,
    owned: HashSet<RowId>,
    /// The type searched. None: any.
    kind: Option<usize>,
    /// How many of the "any of these" mods a tablet needs. None: one.
    need: Option<usize>,
    /// The most prefixes and suffixes one holds.
    holds: (usize, usize),
    /// The box went, and its mods have the trade site's numbers till it is back.
    away: bool,
}
#[derive(Debug, Clone, Default)]
pub struct Strip { kept: HashMap<&'static str, Kept> }

/// The check the box works on.
pub struct At<'a> { pub data: &'a GameData, pub item: &'a ParsedItem, pub mods: &'a Mods, pub preset: &'a mut FilterPreset }

/// A line of the box: a mod in the search, or one that waits.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// Its place in the added mods.
    pub at: usize,
    /// Its place in the list. None: a mod the list doesn't know.
    pub listed: Option<usize>,
    pub text: String,
    pub prefix: Option<bool>,
    pub state: Want,
    /// It has a least number to ask for.
    pub number: bool,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Saved { pub id: String, pub name: String, pub kind: Option<usize>, pub on: bool }
#[derive(Debug, Clone, PartialEq)]
pub struct Facts {
    pub kind: Option<usize>,
    pub own: Vec<Line>,
    pub added: Vec<Line>,
    pub must: usize,
    /// How many mods are "any of these", the most of them that fit beside those it must have, and how many it needs.
    pub some: usize,
    pub room: usize,
    pub need: usize,
    /// No tablet has all it must have.
    pub over: bool,
    pub holds: (usize, usize),
    /// The least uses left, and whether that is asked for.
    pub uses: Option<(f64, bool)>,
    pub saved: Vec<Saved>,
    pub owned: HashSet<RowId>,
}

impl Facts {
    /// The tablet's own mods, then those that were added.
    pub fn lines(&self) -> impl Iterator<Item = &Line> { self.own.iter().chain(&self.added) }
}

fn share(a: &[String], b: &[String]) -> bool { a.iter().any(|id| b.contains(id)) }
fn state(m: &AddedMod) -> Want { if m.disabled { Want::Off } else { match m.group { NEVER => Want::Never, SOME => Want::Some, _ => Want::Must } } }
/// Never asks for no number: it waits in `before_not`.
fn put(m: &mut AddedMod, to: Want) {
    m.disabled = to == Want::Off;
    if to == Want::Never {
        if m.group != NEVER { m.before_not = Some(BeforeNot { group: MUST, min: m.min.take(), max: m.max.take() }); m.group = NEVER }
        return;
    }
    if m.group == NEVER && let Some(was) = m.before_not.take() { (m.min, m.max) = (was.min, was.max) }
    m.group = if to == Want::Some { SOME } else { MUST };
}
/// Between the "reduced" wording's numbers and the trade site's.
fn turn(min: &mut Option<f64>, max: &mut Option<f64>) { (*min, *max) = (max.map(|v| 0. - v), min.map(|v| 0. - v)) }
fn turn_all(m: &mut AddedMod) {
    turn(&mut m.min, &mut m.max);
    if let Some(was) = &mut m.before_not { turn(&mut was.min, &mut was.max) }
}
/// Typed the site's way in a "reduced" mod, below zero: -24 meant at least 24.
fn mend(min: &mut Option<f64>, max: &mut Option<f64>) {
    match (*min, *max) {
        (Some(a), Some(b)) if a.max(b) <= 0. && a.min(b) < 0. => turn(min, max),
        (Some(v), None) | (None, Some(v)) if v < 0. => (*min, *max) = (Some(-v), None),
        _ => {}
    }
}
/// A saved search with its "reduced" mods' numbers as they load.
fn mended(mods: &Mods, t: &TabletSearch) -> TabletSearch {
    let mut t = t.clone();
    for l in &mut t.lines { if mods.mods.iter().any(|m| m.reversed && m.key == l.key) { mend(&mut l.min, &mut l.max) } }
    t
}
fn made(stat_ref: &str, trade_id: &[String], min: Option<f64>, on: bool) -> AddedMod {
    AddedMod { stat_ref: stat_ref.into(), group: MUST, weight: None, kind: AddedModKind::Explicit, trade_id: trade_id.to_vec(), options: vec![], min, max: None, disabled: !on, before_not: None, reversed: false }
}

impl Strip {
    /// Takes a new check over: the high value mods the tablet has start in the search.
    pub fn open(&mut self, at: &mut At, set: &MapMods) {
        let id = at.preset.id;
        if self.kept.contains_key(id) || id == "filters.preset_bulk" { return }
        let mut k = Kept { kind: kind_of(at.item), ..Kept::default() };
        let mut on = vec![];
        for f in rows_mut(&mut at.preset.stats).filter(|f| !is_header_box(f)) {
            f.disabled = true;
            k.owned.insert(f.id);
            if !matches!(f.tag, FilterTag::Type(t) if t != ModifierType::Implicit) || f.trade_id.iter().all(|i| i.starts_with("item.")) { continue }
            let listed = at.mods.of_id(&f.trade_id);
            on.push(id != "filters.preset_base_item" && listed.is_some_and(|i| at.mods.rating(&at.mods.mods[i], set) == Rating::Good));
            k.own.push(Own { at: listed, stat_ref: f.stat_ref.clone(), trade_id: f.trade_id.clone(), text: match &f.roll { Some(r) => f.text.replacen('#', &num(r.value), 1), None => f.text.clone() }, value: f.roll.as_ref().map(|r| r.value), reversed: f.roll.as_ref().is_some_and(|r| r.trade_invert), gone: false });
        }
        let many = |prefix: bool| k.own.iter().filter(|o| o.at.is_some_and(|i| at.mods.mods[i].prefix == prefix)).count().max(HOLDS);
        k.holds = (many(true), many(false));
        at.preset.filters.added_mods = k.own.iter().zip(on).map(|(o, on)| made(&o.stat_ref, &o.trade_id, o.value, on)).collect();
        self.kept.insert(id, k);
        self.lay(at);
    }
    /// The mods stay in a check whose box went: they go by the trade site's numbers there. True: some changed.
    pub fn without_box(&mut self, preset: &mut FilterPreset) -> bool {
        if let Some(k) = self.kept.get_mut(preset.id) { k.away = true }
        let mut some = false;
        for m in preset.filters.added_mods.iter_mut().filter(|m| m.reversed) { turn_all(m); m.reversed = false; some = true }
        some
    }
    fn of(&self, at: &At) -> Option<&Kept> { self.kept.get(at.preset.id) }

    /// The mods that are "any of these", the most of them that fit beside those a tablet must have, and whether those alone are too many.
    fn room(k: &Kept, at: &At) -> (usize, usize, bool) {
        let of = |want, prefix| at.preset.filters.added_mods.iter().filter(|m| state(m) == want && at.mods.of_id(&m.trade_id).map(|i| at.mods.mods[i].prefix) == prefix).count();
        let (must, some) = ([of(Want::Must, Some(true)), of(Want::Must, Some(false))], [of(Want::Some, Some(true)), of(Want::Some, Some(false)), of(Want::Some, None)]);
        let fits = |i: usize, holds: usize| some[i].min(holds.saturating_sub(must[i]));
        (some.iter().sum(), fits(0, k.holds.0) + fits(1, k.holds.1) + some[2], must[0] > k.holds.0 || must[1] > k.holds.1)
    }
    fn need(k: &Kept, room: usize) -> usize { k.need.unwrap_or(1).min(room).max(1) }
    /// Puts the tablet's own mods in front, and the type and the count into the search.
    fn lay(&mut self, at: &mut At) {
        let Some(k) = self.kept.get_mut(at.preset.id) else { return };
        let away = std::mem::take(&mut k.away);
        let k = &*k;
        let mut n = 0;
        for o in k.own.iter().filter(|o| !o.gone && o.at.is_none_or(|i| at.mods.mods[i].fits(k.kind))) {
            let all = &mut at.preset.filters.added_mods;
            let m = match all.iter().position(|m| share(&m.trade_id, &o.trade_id)) { Some(i) => all.remove(i), None => AddedMod { reversed: o.reversed, ..made(&o.stat_ref, &o.trade_id, o.value, false) } };
            all.insert(n, m);
            n += 1;
        }
        // Its numbers are as the tablet says them, also in a search saved before.
        for m in &mut at.preset.filters.added_mods {
            let own = k.own.iter().find(|o| share(&o.trade_id, &m.trade_id)).map(|o| o.reversed);
            let reversed = own.or_else(|| at.mods.of_id(&m.trade_id).map(|i| at.mods.mods[i].reversed)).unwrap_or(m.reversed);
            if reversed && !m.reversed {
                if away { turn_all(m) } else {
                    mend(&mut m.min, &mut m.max);
                    if let Some(was) = &mut m.before_not { mend(&mut was.min, &mut was.max) }
                }
            }
            m.reversed = reversed;
        }
        let (some, room, _) = Self::room(k, at);
        let group = |id, kind, min| AddedGroup { id, kind, min, max: None };
        let f = &mut at.preset.filters;
        f.added_groups = vec![group(0, AddedGroupType::And, None), group(MUST, AddedGroupType::And, None), group(NEVER, AddedGroupType::Not, None)];
        if some > 0 { f.added_groups.push(group(SOME, AddedGroupType::Count, Some(Self::need(k, room) as f64))) }
        // Of one type it goes by its base, of any by what kind of item it is.
        if let Some(kind) = k.kind {
            let base = at.data.items_by_ref(Namespace::Item, TYPES[kind].0).and_then(|i| i.first().map(|i| i.name.clone())).unwrap_or_else(|| TYPES[kind].0.into());
            // Its words for the trade site were made in the language the site is asked in.
            let english = f.search_exact.base_type_trade.as_ref().is_some_and(|t| TYPES.iter().any(|o| o.0 == t));
            (f.search_exact.base_type_trade, f.search_exact.base_type) = (Some(if english { TYPES[kind].0.into() } else { base.clone() }), Some(base));
        }
        let any = f.search_relaxed.get_or_insert_with(|| RelaxedSearch { search: SearchFilter { category: at.item.category.clone(), ..SearchFilter::default() }, ..RelaxedSearch::default() });
        any.disabled = k.kind.is_some();
        let lines = match k.kind { Some(i) => at.mods.lines[i].clone(), None => at.mods.lines.concat() };
        if !lines.is_empty() && let Some(f) = rows_mut(&mut at.preset.stats).find(|f| is_uses_box(f)) { f.trade_id = lines }
    }
    fn change(&mut self, at: &mut At, f: impl FnOnce(&mut Kept, &mut At)) {
        if let Some(k) = self.kept.get_mut(at.preset.id) { f(k, at) }
        self.lay(at);
    }

    pub fn set(&mut self, at: &mut At, i: usize, to: Want) { self.change(at, |_, at| if let Some(m) = at.preset.filters.added_mods.get_mut(i) { put(m, to) }) }
    /// A press on a line: must have, any of these, never, off, and round again.
    pub fn press(&mut self, at: &mut At, i: usize) {
        let Some(m) = at.preset.filters.added_mods.get(i) else { return };
        self.set(at, i, state(m).next());
    }
    /// Takes the line away. One of the tablet's own is in the list to be had back.
    pub fn remove(&mut self, at: &mut At, i: usize) {
        self.change(at, |k, at| {
            if i >= at.preset.filters.added_mods.len() { return }
            let m = at.preset.filters.added_mods.remove(i);
            for o in k.own.iter_mut().filter(|o| share(&o.trade_id, &m.trade_id)) { o.gone = true }
        });
    }
    pub fn state_of(&self, at: &At, listed: usize) -> Option<Want> {
        let ids = &at.mods.mods.get(listed)?.trade_id;
        at.preset.filters.added_mods.iter().find(|m| share(&m.trade_id, ids)).map(state)
    }
    /// A mod of the list goes into the search, or changes there.
    pub fn put_listed(&mut self, at: &mut At, listed: usize, to: Want) {
        self.change(at, |k, at| {
            let Some(m) = at.mods.mods.get(listed) else { return };
            let all = &mut at.preset.filters.added_mods;
            if let Some(m) = all.iter_mut().find(|a| share(&a.trade_id, &m.trade_id)) { return put(m, to) }
            let own = k.own.iter_mut().find(|o| share(&o.trade_id, &m.trade_id));
            let min = match own { Some(o) => { o.gone = false; o.value } None => m.low };
            let mut new = made(&m.stat_ref, &m.trade_id, min, true);
            put(&mut new, to);
            all.push(new);
        });
    }
    /// Another type. Says how many mods it can't have were taken out; the tablet's own come back with theirs.
    pub fn set_kind(&mut self, at: &mut At, kind: Option<usize>) -> usize {
        let mut out = 0;
        self.change(at, |k, at| {
            k.kind = kind;
            let mods = at.mods;
            at.preset.filters.added_mods.retain(|m| {
                let fits = mods.of_id(&m.trade_id).is_none_or(|i| mods.mods[i].fits(kind));
                out += usize::from(!fits && !m.disabled);
                fits
            });
        });
        out
    }
    /// A tablet needs this many of the "any of these" mods.
    pub fn set_need(&mut self, at: &mut At, n: usize) {
        let Some((_, room, _)) = self.of(at).map(|k| Self::room(k, at)) else { return };
        self.change(at, |k, _| k.need = Some(n.min(room).max(1)));
    }
    pub fn step_need(&mut self, at: &mut At, up: bool) {
        let Some(now) = self.of(at).map(|k| Self::need(k, Self::room(k, at).1)) else { return };
        self.set_need(at, if up { now + 1 } else { now.saturating_sub(1).max(1) });
    }

    // ---- saved searches ----

    fn lines(at: &At) -> Vec<TabletLine> {
        at.preset.filters.added_mods.iter().filter_map(|m| {
            let key = at.mods.mods[at.mods.of_id(&m.trade_id)?].key.clone();
            let picked = match state(m) { Want::Must => Picked::Has, Want::Some => Picked::Some, Want::Never => Picked::Not, Want::Off => Picked::Off };
            let (mut min, mut max) = (m.min.or(m.before_not.as_ref().and_then(|b| b.min)), m.max.or(m.before_not.as_ref().and_then(|b| b.max)));
            if m.reversed { mend(&mut min, &mut max) }
            Some(TabletLine { key, state: picked, min, max })
        }).collect()
    }
    fn uses(at: &At) -> Option<(f64, bool)> { super::strip::rows(&at.preset.stats).find(|f| is_uses_box(f)).map(|f| (f.roll.as_ref().and_then(|r| r.min).unwrap_or(1.), !f.disabled)) }
    /// The search as it stands.
    pub fn as_saved(&self, at: &At, id: String, name: String) -> Option<TabletSearch> {
        let k = self.of(at)?;
        let (some, room, _) = Self::room(k, at);
        Some(TabletSearch { id, name, kind: k.kind.map(|i| short(i).to_owned()), uses: Self::uses(at).filter(|u| u.1).map(|u| u.0), need: (some > 0).then(|| Self::need(k, room)), lines: Self::lines(at) })
    }
    /// A name to start from: "My Breach".
    pub fn new_name(&self, at: &At, set: &MapMods) -> String {
        let base = self.of(at).and_then(|k| k.kind).map_or("My Search".to_owned(), |i| format!("My {}", short(i)));
        let taken = |n: &String| set.poe2.tablet_searches.iter().any(|t| t.name == *n);
        if !taken(&base) { return base }
        (2..).map(|n| format!("{base} {n}")).find(|n| !taken(n)).unwrap_or(base)
    }
    /// Every line of it is back, those that were off too.
    pub fn load(&mut self, at: &mut At, t: &TabletSearch) {
        self.change(at, |k, at| {
            k.kind = t.kind.as_ref().and_then(|n| (0..TYPES.len()).find(|i| short(*i) == n));
            k.need = t.need;
            // Saved while the count was of all its mods.
            let all = t.need.is_some() && !t.lines.iter().any(|l| l.state == Picked::Some);
            for o in &mut k.own { o.gone = false }
            at.preset.filters.added_mods = t.lines.iter().filter_map(|l| {
                let m = at.mods.mods.iter().find(|m| m.key == l.key)?;
                let mut a = made(&m.stat_ref, &m.trade_id, l.min, true);
                a.max = l.max;
                put(&mut a, match l.state { Picked::Has if all => Want::Some, Picked::Has => Want::Must, Picked::Some => Want::Some, Picked::Not => Want::Never, Picked::Off => Want::Off });
                Some(a)
            }).collect();
            if let Some(f) = rows_mut(&mut at.preset.stats).find(|f| is_uses_box(f)) {
                f.disabled = t.uses.is_none();
                if let (Some(n), Some(r)) = (t.uses, &mut f.roll) { r.min = Some(n) }
            }
        });
    }
    /// Whether it asks for the same: what waits switched off doesn't count.
    fn same(a: &TabletSearch, b: &TabletSearch) -> bool {
        let on = |t: &TabletSearch| { let mut l: Vec<TabletLine> = t.lines.iter().filter(|l| l.state != Picked::Off).cloned().collect(); l.sort_by(|a, b| a.key.cmp(&b.key)); l };
        (&a.kind, a.uses, a.need) == (&b.kind, b.uses, b.need) && on(a) == on(b)
    }

    // ---- the facts ----

    /// What to draw, after a change.
    pub fn facts(&mut self, at: &mut At, set: &MapMods) -> Option<Facts> {
        // Its numbers and ticks are changed by others too.
        self.lay(at);
        let k = self.of(at)?;
        let line = |(i, m): (usize, &AddedMod)| {
            let listed = at.mods.of_id(&m.trade_id);
            let own = k.own.iter().find(|o| share(&o.trade_id, &m.trade_id));
            let text = own.map(|o| o.text.clone()).or(listed.map(|l| at.mods.mods[l].text.clone())).unwrap_or_else(|| m.stat_ref.clone());
            let number = own.map_or_else(|| listed.is_some_and(|l| at.mods.mods[l].low.is_some()), |o| o.value.is_some());
            (own.is_some(), Line { at: i, listed, text: text.replace('\n', ", "), prefix: listed.map(|l| at.mods.mods[l].prefix), state: state(m), number })
        };
        let (own, added): (Vec<_>, Vec<_>) = at.preset.filters.added_mods.iter().enumerate().map(line).partition(|l| l.0);
        let (some, room, over) = Self::room(k, at);
        let must = at.preset.filters.added_mods.iter().filter(|m| state(m) == Want::Must).count();
        let now = self.as_saved(at, String::new(), String::new())?;
        let saved = set.poe2.tablet_searches.iter().map(|t| Saved { id: t.id.clone(), name: t.name.clone(), kind: t.kind.as_ref().and_then(|n| (0..TYPES.len()).find(|i| short(*i) == n)), on: Self::same(&now, &mended(at.mods, t)) }).collect();
        let bare = |l: Vec<(bool, Line)>| l.into_iter().map(|l| l.1).collect();
        Some(Facts { kind: k.kind, own: bare(own), added: bare(added), must, some, room, need: Self::need(k, room), over, holds: k.holds, uses: Self::uses(at), saved, owned: k.owned.clone() })
    }
}
/// What is said under the count when no tablet can have what is asked for, or fewer of "any of these" than are picked.
pub fn too_many(f: &Facts) -> Option<String> {
    let holds = format!("One tablet holds {} prefixes and {} suffixes at most", num(f.holds.0 as f64), num(f.holds.1 as f64));
    if f.over { Some(format!("{holds}, so none has all your Must mods. Set some of them to Any.")) }
    else if f.some > 0 && f.room == 0 { Some(format!("{holds}, so none of the Any mods fits beside your Must mods.")) }
    else { (f.some > f.room).then(|| format!("{holds}, so {} is the most of the Any mods it can have.", f.room)) }
}
/// Its ratings are the tablets' own.
pub const TAB: Tab = Tab::Tablet;
