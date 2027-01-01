//! "Add a mod to search for": finds any trade stat by its words, and the trade
//! site's stat groups the added mods sit in (TypeScript's add-mod-search.ts,
//! augment-runes.ts, explicit-pools.ts and added-groups.ts).

use crate::actions::runes;
use crate::filters::types::*;
use crate::suggest::key;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, OnceLock};
use woke_base::text::{locale_cmp, utf16};
use crate::maps::check::tagged;
use woke_core::data::{Namespace, Stat, StatGroupResolver, StatOrGroup};
use woke_core::parser::meta::ItemCategory;
use woke_core::{GameData, ParsedItem};
use AddedModKind::*;

/// The kinds in the chips' order.
pub const KINDS: [(AddedModKind, &str, &str); 7] = [
    (Pseudo, "Pseudo", "The trade site's pseudo total: counts the mod wherever it is on the item"),
    (Explicit, "Explicit", "Prefix or suffix"),
    (Implicit, "Implicit", "Implicit modifier"),
    (Crafted, "Crafted", "Bench craft"),
    (Fractured, "Fractured", "Fractured modifier"),
    (Enchant, "Enchant", "Enchantment"),
    (Rune, "Augment", "A line from a rune or soul core in the item's sockets"),
];
const COUNT: usize = KINDS.len();
/// The most lines the list shows.
pub const SHOWN: usize = 12;
const UNUSUAL_SHOWN: usize = 3;
/// A stat with this many choices or fewer shows all of them once one makes the list, past `SHOWN` too.
const FEW: usize = 16;
/// PoE 2's Mage's Legacies; the value of one is how many times the belt has it.
const LEGACY: &str = "Legacy of #";
const ROOM: &str = "Has Room: ";
/// A unique's keystone at random. Its line on the item is the keystone's bare name, as if it granted it outright.
const KEYSTONE: &str = "#(Ancestral Bond-Zealot's Oath)";

pub fn label(kind: AddedModKind) -> &'static str { KINDS[kind as usize].1 }

/// The chips after "All" for this item.
pub fn chips(map: bool, poe2: bool) -> Vec<AddedModKind> {
    KINDS.iter().map(|k| k.0).filter(|k| if map { matches!(k, Explicit | Implicit) } else { *k != Rune || poe2 }).collect()
}

/// A stat, with the trade ids it has by kind.
#[derive(Debug, Default, Clone)]
pub struct Entry {
    pub stat_ref: String,
    /// Its wordings in lower case.
    pub(crate) hay: String,
    /// Those that count it the other way (`suggest::key`): "#% reduced" of an increase.
    pub(crate) less: Vec<String>,
    ids: [Vec<String>; COUNT],
    /// One choice of a stat that has several ("Legacy of Ruby"): its number on the trade site.
    pub option: Option<f64>,
    /// All its numbers there, by kind: two passives can share a name.
    options: [Vec<f64>; COUNT],
    /// The stat it is a choice of, "#" for the choice.
    of: String,
    /// Few enough choices to show them all.
    few: bool,
}
impl Entry {
    pub fn ids(&self, kind: AddedModKind) -> &[String] { &self.ids[kind as usize] }
    pub fn explicit(&self) -> &[String] { self.ids(Explicit) }
    /// A few choices stay together, in the trade site's order: small to large, A to Z.
    fn sorts_as(&self) -> &str { if self.few { &self.of } else { &self.stat_ref } }
    /// What one of PoE 2's Mage's Legacies grants.
    pub fn grants(&self) -> Option<&'static str> {
        if self.of != LEGACY { return None }
        crate::filters::poe2::LEGACIES.iter().find(|l| self.option == Some(l.0.into())).map(|l| l.2)
    }
}

/// Every stat that can be added. Reads the whole stat file: made once, on the
/// first letter typed.
#[derive(Debug, Default)]
pub struct Index { entries: Vec<Entry>, by_key: OnceLock<HashMap<String, usize>> }

impl Index {
    /// `map`: only what a map can roll.
    pub fn new(data: &GameData, map: bool) -> Index {
        let mut choices = Vec::new();
        let mut index = Index::of(data.stats("", &[]).inspect(|s| if !map && (s.trade.option == Some(true) || s.is_named_number()) { choices.push(s.clone()) }), map);
        index.entries.extend(choices.into_iter().flat_map(|s| choices_of(s, data.is_poe2())));
        index
    }
    /// Of some stats only, without those searched by a choice.
    pub fn of(stats: impl Iterator<Item = Stat>, map: bool) -> Index {
        let mut at: HashMap<String, usize> = HashMap::new();
        let mut entries: Vec<Entry> = Vec::new();
        for stat in stats {
            // PoE 2 only says that it is one.
            if map && !matches!(tagged(&stat), Some("yes" | "ubermap_exclusive")) { continue }
            let mut ids: [Vec<String>; COUNT] = Default::default();
            for (kind, ..) in KINDS {
                if map && !matches!(kind, Explicit | Implicit) { continue }
                ids[kind as usize] = ids_of(&stat, kind);
            }
            if ids.iter().all(Vec::is_empty) || stat.trade.option == Some(true) || stat.is_named_number() { continue }
            if let Some(&i) = at.get(&stat.ref_) {
                for (had, new) in entries[i].ids.iter_mut().zip(ids) { if had.is_empty() { *had = new } }
                continue;
            }
            let mut words = vec![stat.ref_.as_str()];
            for m in stat.matchers.iter().filter(|m| m.negate != Some(true)) {
                if !words.contains(&m.string.as_str()) { words.push(&m.string) }
            }
            let hay = words.join("\n").to_lowercase();
            at.insert(stat.ref_.clone(), entries.len());
            let less = stat.matchers.iter().filter(|m| m.negate == Some(true)).map(|m| key(&m.string)).collect();
            entries.push(Entry { stat_ref: stat.ref_, hay, less, ids, ..Default::default() });
        }
        Index { entries, by_key: OnceLock::new() }
    }
}

/// A line for each choice of a stat. PoE 1 has a stat for each already, but for a Temple's rooms: open is 1.
fn choices_of(stat: Stat, poe2: bool) -> Vec<Entry> {
    let ids = KINDS.map(|k| ids_of(&stat, k.0));
    if ids.iter().all(Vec::is_empty) { return vec![] }
    let line = |words: &str, option| Entry { stat_ref: words.into(), hay: words.to_lowercase(), option: Some(option), of: stat.ref_.clone(), few: stat.matchers.len() <= FEW, ..Default::default() };
    if !poe2 {
        if !stat.ref_.starts_with(ROOM) { return vec![] }
        let options = std::array::from_fn(|k| if ids[k].is_empty() { vec![] } else { vec![1.] });
        return vec![Entry { ids, options, ..line(&stat.ref_, 1.) }];
    }
    let (mut out, mut at): (Vec<Entry>, HashMap<String, usize>) = Default::default();
    if stat.is_named_number() {
        for m in &stat.matchers {
            if out.iter().any(|e| e.stat_ref == m.string) { continue }
            out.push(Entry { option: None, ids: ids.each_ref().map(|i| stat.named_ids(&m.string, i)), ..line(&m.string, 0.) });
        }
        return out;
    }
    for m in &stat.matchers {
        let Some(value) = m.value else { continue };
        let words = if stat.ref_ == KEYSTONE { format!("Random keystone: {}", m.string) } else { m.string.clone() };
        let i = *at.entry(words).or_insert_with_key(|w| { out.push(line(w, value)); out.len() - 1 });
        for (kind, ..) in KINDS {
            // Some passives can only be anointed.
            if m.no_explicit == Some(true) && kind != Enchant { continue }
            // An id the trade site doesn't know fails the whole search.
            if ids[kind as usize].is_empty() || m.lacks.iter().any(|k| k == kind_id(kind)) { continue }
            out[i].ids[kind as usize] = ids[kind as usize].clone();
            out[i].options[kind as usize].push(value);
        }
    }
    out
}

fn kind_id(kind: AddedModKind) -> &'static str {
    match kind { Pseudo => "pseudo", Explicit => "explicit", Implicit => "implicit", Crafted => "crafted", Fractured => "fractured", Enchant => "enchant", Rune => "rune" }
}
fn ids_of(stat: &Stat, kind: AddedModKind) -> Vec<String> {
    stat.trade.ids.get(kind_id(kind)).map(<[String]>::to_vec).unwrap_or_default()
}

/// What a Bloodvial can put on each kind of gear (poe2/forgemarks.json), by the kinds' names in `Pools`.
/// The game's mod lists, which `Pools` come from, leave these out.
#[derive(Debug, Deserialize)]
pub struct Blood { blood: HashMap<String, Vec<Vial>> }
#[derive(Debug, Deserialize)]
struct Vial { text: String }
impl Blood {
    pub fn load(data: &Path) -> Option<Blood> { crate::tables::read(data, "poe2/forgemarks.json").ok() }
    fn on(&self, kind: &str, index: &Index) -> Vec<u32> {
        self.blood.get(kind).into_iter().flatten().flat_map(|v| index.written(&v.text)).flat_map(|e| e.explicit()).filter_map(|id| number_of(id)).collect()
    }
}
fn number_of(id: &str) -> Option<u32> { id.rsplit('_').next()?.parse().ok() }

/// What the item changes about the list. In PoE 1 only a Chronicle of Atzoatl's rooms; nothing on a map.
#[derive(Debug, Default)]
pub struct Gear {
    pub runes: Vec<Arc<runes::RuneLine>>,
    /// Rune ids nothing gives on this gear, while something gives them on other gear.
    off: HashSet<String>,
    /// The stat numbers its prefixes and suffixes can carry.
    pool: Option<HashSet<u32>>,
    /// An amulet: what "Allocates" as an enchantment goes on.
    amulet: bool,
    /// A Chronicle of Atzoatl: a Temple's rooms can be on it.
    temple: bool,
    /// A Prospero's Coin: nothing but its own mods is ever on it, and a list leaves the rest out.
    pub only: bool,
}
impl Gear {
    /// `blood` with the index its lines are looked up in.
    pub fn new(data: &GameData, item: &ParsedItem, pools: Option<&runes::Pools>, blood: Option<(&Blood, &Index)>) -> Gear {
        if !data.is_poe2() { return Gear { temple: item.info.ref_name == "Chronicle of Atzoatl", ..Gear::default() } }
        let (runes, off) = runes::lines_on(data, item);
        let pool = pools.and_then(|p| p.of(data, item, blood));
        Gear {
            only: pool.is_some() && item.info.craftable.as_ref().is_some_and(|c| c.category.as_str() == crate::actions::COIN),
            runes: runes.into_iter().map(Arc::new).collect(), off, pool,
            amulet: item.category == Some(ItemCategory::Amulet), temple: false,
        }
    }
    pub(crate) fn has(&self, e: &Entry, kind: AddedModKind) -> bool {
        if !self.temple && e.of.starts_with(ROOM) { return false }
        let ids = e.ids(kind);
        if self.only { return kind == Explicit && !self.unusual(e, kind) && !ids.is_empty() }
        !ids.is_empty() && (kind != Rune || !ids.iter().all(|id| self.off.contains(id)))
    }
    fn unusual(&self, e: &Entry, kind: AddedModKind) -> bool {
        let Some(pool) = &self.pool else { return false };
        if e.option.is_some() && kind == Enchant { return !self.amulet }
        (matches!(kind, Explicit | Fractured) || e.option.is_some()) && !e.ids(kind).is_empty()
            && !e.ids(kind).iter().any(|id| number_of(id).is_some_and(|n| pool.contains(&n)))
    }
}

#[derive(Debug, Clone)]
pub struct Hit {
    /// Its place in the index.
    pub(crate) at: usize,
    pub kind: AddedModKind,
    /// Found by the name of a rune or soul core.
    pub rune: Option<Arc<runes::RuneLine>>,
    /// Outside the item's own mods: "Unusual on this item".
    pub unusual: bool,
}

impl Hit {
    pub(crate) fn of(at: usize, kind: AddedModKind) -> Hit { Hit { at, kind, rune: None, unusual: false } }
}

fn words(query: &str) -> Vec<String> {
    query.to_lowercase().split(|c: char| c.is_whitespace() || "#%+".contains(c)).filter(|w| !w.is_empty()).map(str::to_owned).collect()
}

/// The word stands at the start of a word of the text.
fn starts(hay: &str, word: &str) -> bool {
    let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
    let mut from = 0;
    while let Some(i) = hay[from..].find(word) {
        let at = from + i;
        if !hay[..at].chars().next_back().is_some_and(plain) { return true }
        from = at + hay[at..].chars().next().map_or(1, char::len_utf8);
    }
    false
}

impl Index {
    pub fn entry(&self, hit: &Hit) -> &Entry { &self.entries[hit.at] }
    /// The stats that have this kind, each with its place.
    pub(crate) fn having(&self, kind: AddedModKind) -> impl Iterator<Item = (usize, &Entry)> { self.entries.iter().enumerate().filter(move |(_, e)| !e.ids(kind).is_empty()) }
    pub(crate) fn stat_ref(&self, at: usize) -> &str { &self.entries[at].stat_ref }
    /// Every wording (`suggest::key`) of a stat with an explicit version, to its place.
    pub(crate) fn explicit_by_key(&self) -> &HashMap<String, usize> {
        self.by_key.get_or_init(|| {
            let explicit = || self.entries.iter().enumerate().filter(|(_, e)| !e.ids(Explicit).is_empty());
            let mut out: HashMap<String, usize> = explicit().map(|(i, e)| (key(&e.stat_ref), i)).collect();
            for (i, e) in explicit() { for line in e.hay.split('\n') { out.entry(key(line)).or_insert(i); } }
            out
        })
    }

    /// The stats a mod of the game's files is, its choices all of them: "Legacy of (Amethyst-Topaz)".
    fn written(&self, text: &str) -> Vec<&Entry> {
        let mut out: Vec<&Entry> = std::iter::once(text).chain(text.split('\n')).filter_map(|l| self.of_line(l)).collect();
        if out.is_empty() {
            let choice = text.split_once('(').and_then(|(before, rest)| Some(format!("{before}#{}", rest.split_once(')')?.1)));
            // The trade site breaks some long lines in two.
            let whole = key(text);
            out = self.entries.iter().filter(|e| choice.as_ref() == Some(&e.of) || (e.stat_ref.contains('\n') && key(&e.stat_ref.replace('\n', " ")) == whole)).collect();
        }
        out
    }

    pub fn first(&self) -> Option<&Entry> { self.entries.first() }
    /// The stat an explicit mod's line is.
    pub fn of_line(&self, line: &str) -> Option<&Entry> { self.explicit_by_key().get(&key(line)).map(|i| &self.entries[*i]) }
    /// The same for a line the trade site has as less than nothing: "30% reduced" of an increase.
    pub fn of_reduced_line(&self, line: &str) -> Option<&Entry> { let k = key(line); self.entries.iter().find(|e| !e.ids(Explicit).is_empty() && e.less.contains(&k)) }

    /// Every typed word must be in the stat's text. Words at a word's start
    /// first, then totals, then the shorter text. `only`: one kind.
    pub fn search(&self, query: &str, only: Option<AddedModKind>, gear: &Gear, build: &[String]) -> Vec<Hit> { self.search_up_to(SHOWN, query, only, gear, build) }
    /// The same, up to so many lines.
    pub fn search_up_to(&self, shown: usize, query: &str, only: Option<AddedModKind>, gear: &Gear, build: &[String]) -> Vec<Hit> {
        let ws = words(query);
        if ws.is_empty() { return vec![] }
        let mut out = if matches!(only, None | Some(Rune)) { self.runes_named(&ws, gear) } else { vec![] };
        out.truncate(shown);
        let named = out.len();
        let mut hits: Vec<(usize, usize)> = self.entries.iter().enumerate()
            .filter(|(_, e)| match only { Some(k) => gear.has(e, k), None => KINDS.iter().any(|k| gear.has(e, k.0)) })
            .filter(|(_, e)| ws.iter().all(|w| e.hay.contains(w)))
            .map(|(i, e)| (i, ws.iter().filter(|w| !starts(&e.hay, w)).count())).collect();
        let lead = |e: &Entry| only.is_some() || e.ids(Pseudo).is_empty();
        let reach = |e: &Entry| e.ids.iter().filter(|i| !i.is_empty()).count().min(2);
        hits.sort_by(|(a, sa), (b, sb)| {
            let (a, b) = (&self.entries[*a], &self.entries[*b]);
            // Your build's stats before all others, where the words start its words.
            let mine = |e: &Entry, s: usize| s != 0 || !build.contains(&e.stat_ref);
            mine(a, *sa).cmp(&mine(b, *sb)).then(sa.cmp(sb)).then(a.option.is_some().cmp(&b.option.is_some())).then(lead(a).cmp(&lead(b))).then(reach(b).cmp(&reach(a)))
                .then_with(|| utf16(a.sorts_as()).cmp(&utf16(b.sorts_as()))).then_with(|| locale_cmp(a.sorts_as(), b.sorts_as()))
                .then_with(|| a.option.unwrap_or(0.).total_cmp(&b.option.unwrap_or(0.)))
        });
        let beside = |v: &[Hit], h: &Hit| v.last().is_some_and(|l| { let (l, h) = (self.entry(l), self.entry(h)); h.few && h.of == l.of });
        let mut last: Vec<Hit> = Vec::new();
        for (at, _) in hits {
            if out.len() >= shown && last.len() >= shown + FEW { break }
            let e = &self.entries[at];
            let kinds = KINDS.iter().map(|k| k.0).filter(|k| only.is_none_or(|o| o == *k) && gear.has(e, *k)).map(|k| Hit { unusual: gear.unusual(e, k), ..Hit::of(at, k) });
            // A choice is one line, as there are many: its other kinds are under their chips.
            let mut told = false;
            for h in kinds {
                if e.option.is_some() && !h.unusual && std::mem::replace(&mut told, true) { continue }
                if h.unusual { if e.option.is_none() || h.kind == Explicit || only.is_some() { last.push(h) } }
                else if out.len() < shown || beside(&out, &h) { out.push(h) }
            }
        }
        // The unusual lines keep a few places at the end.
        let whole = |v: &[Hit], n: usize| { let mut n = n.min(v.len()); while n > 0 && n < v.len() && beside(&v[..n], &v[n]) { n += 1 } n };
        let cut = out.len().min(named.max(shown - last.len().min(UNUSUAL_SHOWN)));
        out.truncate(whole(&out, cut));
        last.truncate(whole(&last, shown - cut));
        out.extend(last);
        out
    }

    fn runes_named(&self, ws: &[String], gear: &Gear) -> Vec<Hit> {
        let mut out: Vec<Hit> = gear.runes.iter().filter(|r| { let name = r.rune.to_lowercase(); ws.iter().all(|w| name.contains(w)) })
            .filter_map(|r| {
                let at = self.entries.iter().rposition(|e| e.stat_ref == r.stat_ref && !e.ids(Rune).is_empty())?;
                Some(Hit { at, kind: Rune, rune: Some(r.clone()), unusual: false })
            }).collect();
        let name = |h: &Hit| h.rune.clone().unwrap();
        out.sort_by(|a, b| { let (a, b) = (name(a), name(b)); utf16(&a.rune).cmp(&utf16(&b.rune)).then_with(|| locale_cmp(&a.rune, &b.rune)) });
        out
    }

    /// How many matches each kind has, by its place in `KINDS`.
    pub fn counts(&self, query: &str, gear: &Gear) -> [usize; COUNT] {
        let mut out = [0; COUNT];
        let ws = words(query);
        if ws.is_empty() { return out }
        out[Rune as usize] = self.runes_named(&ws, gear).len();
        for e in self.entries.iter().filter(|e| ws.iter().all(|w| e.hay.contains(w))) {
            for (kind, ..) in KINDS { if gear.has(e, kind) { out[kind as usize] += 1 } }
        }
        out
    }

    /// Adds the picked line to the group; one already there is ticked again.
    /// Returns its place in `added_mods`.
    pub fn add(&self, data: &GameData, item: &ParsedItem, gear: &Gear, hit: &Hit, filters: &mut ItemFilters, group: u32) -> usize {
        let e = self.entry(hit);
        let groups = groups_of(filters);
        let not = groups.iter().any(|g| g.id == group && g.kind == AddedGroupType::Not);
        // Without a number "# Empty Prefix Modifiers" would be any item at all.
        let one = e.of == LEGACY || (hit.kind == Pseudo && e.stat_ref.starts_with("# Empty "));
        let least = hit.rune.as_ref().and_then(|r| r.value).or(one.then_some(1.)).filter(|_| !not);
        let there = filters.added_mods.iter().position(|m| m.stat_ref == e.stat_ref && m.kind == hit.kind && home(m, &groups) == group);
        if let Some(i) = there {
            let m = &mut filters.added_mods[i];
            m.disabled = false;
            if least.is_some() && (hit.rune.is_some() || m.min.is_none()) { m.min = least }
            return i;
        }
        let trade_id = self.ids_for(data, item, gear, e, hit.kind);
        // The first group is the one a mod with no group sits in.
        let group = if group == groups[0].id { 0 } else { group };
        filters.added_mods.push(AddedMod { stat_ref: e.stat_ref.clone(), group, weight: None, kind: hit.kind, trade_id, options: e.options[hit.kind as usize].clone(), min: least, max: None, disabled: false, before_not: None, reversed: false });
        filters.added_mods.len() - 1
    }

    /// The local version of a stat on armour, shields and weapons, the global
    /// one on the rest; a rune's line keeps only the ids given on this gear.
    fn ids_for(&self, data: &GameData, item: &ParsedItem, gear: &Gear, e: &Entry, kind: AddedModKind) -> Vec<String> {
        let mut own = e.ids(kind).to_vec();
        if kind == Rune && !gear.off.is_empty() {
            let here: Vec<String> = own.iter().filter(|id| !gear.off.contains(*id)).cloned().collect();
            if !here.is_empty() { own = here }
        }
        version_for(data.stat_by_ref(&e.stat_ref).as_ref(), e, kind, item.category.as_ref()).unwrap_or(own)
    }
}

/// The explicit ids of a stat on a class of item: the local version on armour,
/// shields and weapons, the global one on the rest.
pub fn explicit_on(group: Option<&StatOrGroup>, e: &Entry, category: &ItemCategory) -> Vec<String> {
    version_for(group, e, Explicit, Some(category)).unwrap_or_else(|| e.ids(Explicit).to_vec())
}
fn version_for(group: Option<&StatOrGroup>, e: &Entry, kind: AddedModKind, category: Option<&ItemCategory>) -> Option<Vec<String>> {
    let Some(StatOrGroup::Group(g)) = group else { return None };
    let StatGroupResolver::Select { test } = &g.resolve else { return None };
    let at = test.iter().position(|t| t.as_deref().is_some_and(|t| category.is_some_and(|c| c.passes(t)))).or_else(|| test.iter().position(Option::is_none));
    at.and_then(|i| g.stats.get(i)).filter(|s| s.ref_ == e.stat_ref).map(|s| ids_of(s, kind)).filter(|ids| !ids.is_empty())
}

// ---- groups ----

pub const GROUP_TYPES: [(AddedGroupType, &str, &str, &str); 6] = [
    (AddedGroupType::And, "And", "has all", "Listings have every mod in this group, each in its own range."),
    (AddedGroupType::Not, "Not", "has none", "Listings have none of the mods in this group."),
    (AddedGroupType::If, "If", "only if present", "A mod's range only counts when the listing has the mod: listings without it still show."),
    (AddedGroupType::Count, "Count", "has N of these", "Listings have at least (and at most) this many of the mods, each in its own range."),
    (AddedGroupType::Weight, "Weighted Sum", "sum, every range holds", "Each mod's value times its weight, added up, must be in the group's range. Every mod's own range must still hold. Needs you signed in to pathofexile.com."),
    (AddedGroupType::Weight2, "Weighted Sum v2", "sum of rows that pass", "Each mod's value times its weight, added up, must be in the group's range. A mod outside its own range is left out of the sum instead of failing the listing. Needs you signed in to pathofexile.com."),
];

fn new_group(id: u32) -> AddedGroup { AddedGroup { id, kind: AddedGroupType::And, min: None, max: None } }
pub fn is_weighted(t: AddedGroupType) -> bool { matches!(t, AddedGroupType::Weight | AddedGroupType::Weight2) }
/// Count and the weighted sums take a range of their own.
pub fn has_range(t: AddedGroupType) -> bool { t == AddedGroupType::Count || is_weighted(t) }

pub fn groups_of(f: &ItemFilters) -> Vec<AddedGroup> {
    if f.added_groups.is_empty() { vec![new_group(0)] } else { f.added_groups.clone() }
}
/// The group a mod sits in: the first when its own is gone.
pub fn home(m: &AddedMod, groups: &[AddedGroup]) -> u32 {
    if groups.iter().any(|g| g.id == m.group) { m.group } else { groups[0].id }
}
/// The "Added" list shows once there is something in it.
pub fn is_shown(f: &ItemFilters, opened: bool) -> bool {
    opened || !f.added_mods.is_empty() || f.added_groups.len() > 1 || f.added_groups.first().is_some_and(|g| g.kind != AddedGroupType::And)
}
fn real(f: &mut ItemFilters) -> &mut Vec<AddedGroup> {
    if f.added_groups.is_empty() { f.added_groups.push(new_group(0)) }
    &mut f.added_groups
}
pub fn group_mut(f: &mut ItemFilters, id: u32) -> Option<&mut AddedGroup> { real(f).iter_mut().find(|g| g.id == id) }
pub fn add_group(f: &mut ItemFilters) -> u32 {
    let groups = real(f);
    let id = groups.iter().map(|g| g.id).max().unwrap_or(0) + 1;
    groups.push(new_group(id));
    id
}
/// The group and its mods. The first always stays.
pub fn remove_group(f: &mut ItemFilters, id: u32) {
    let groups = real(f).clone();
    if id == groups[0].id { return }
    f.added_mods.retain(|m| home(m, &groups) != id);
    f.added_groups.retain(|g| g.id != id);
}
/// Into another group. In a Not its numbers go, as with an item's own mod: "items without it",
/// not "without a good roll of it". They are back with it.
pub fn move_to(f: &mut ItemFilters, at: usize, group: u32) {
    let groups = real(f).clone();
    let is_not = |id: u32| groups.iter().any(|g| g.id == id && g.kind == AddedGroupType::Not);
    let Some(m) = f.added_mods.get_mut(at).filter(|_| groups.iter().any(|g| g.id == group)) else { return };
    let from = home(m, &groups);
    if from == group { return }
    m.group = group;
    if is_not(group) && !is_not(from) {
        m.before_not = Some(BeforeNot { group: from, min: m.min.take(), max: m.max.take() });
    } else if is_not(from) && !is_not(group) {
        if let Some(was) = m.before_not.take().filter(|_| m.min.is_none() && m.max.is_none()) { (m.min, m.max) = (was.min, was.max) }
        // The Not made for it goes with it.
        if from != groups[0].id && !f.added_mods.iter().any(|m| home(m, &groups) == from) { remove_group(f, from) }
    }
}
/// "Leave it out", and back to where it was.
pub fn toggle_not(f: &mut ItemFilters, at: usize) {
    let groups = real(f).clone();
    let Some(m) = f.added_mods.get_mut(at) else { return };
    m.disabled = false;
    let from = home(m, &groups);
    let left_out = groups.iter().any(|g| g.id == from && g.kind == AddedGroupType::Not);
    let was = m.before_not.as_ref().map(|b| b.group);
    let fits = |g: &&AddedGroup| (g.kind == AddedGroupType::Not) != left_out;
    let to = groups.iter().find(|g| Some(g.id) == was && fits(g)).or_else(|| groups.iter().find(fits)).map(|g| g.id);
    let to = to.unwrap_or_else(|| { let id = add_group(f); if !left_out { set_type(f, id, AddedGroupType::Not) } id });
    move_to(f, at, to);
}
/// The numbers of a group's mods as its type wants them: gone in a Not, and back with any other.
pub fn numbers_follow(f: &mut ItemFilters, group: u32) {
    let groups = groups_of(f);
    let not = groups.iter().any(|g| g.id == group && g.kind == AddedGroupType::Not);
    for m in f.added_mods.iter_mut().filter(|m| home(m, &groups) == group) {
        if not && (m.min.is_some() || m.max.is_some()) { m.before_not = Some(BeforeNot { group, min: m.min.take(), max: m.max.take() }) }
        else if !not && let Some(was) = m.before_not.take_if(|b| b.group == group) { (m.min, m.max) = (was.min, was.max) }
    }
}
pub fn set_type(f: &mut ItemFilters, id: u32, to: AddedGroupType) {
    let range = |t| (t == AddedGroupType::Count, is_weighted(t));
    let Some(g) = group_mut(f, id) else { return };
    // A count and a total mean different numbers: the range starts blank.
    if range(g.kind) != range(to) { (g.min, g.max) = (None, None) }
    g.kind = to;
}

impl runes::Pools {
    /// `None` keeps the plain order: a unique, or gear the file doesn't know.
    fn of(&self, data: &GameData, item: &ParsedItem, blood: Option<(&Blood, &Index)>) -> Option<HashSet<u32>> {
        if item.info.namespace == Namespace::Unique { return None }
        let class = runes::class_of(item)?;
        let tags = runes::base_tags(data, item);
        let mut fit: Vec<(&String, &runes::Pool)> = self.kinds.iter().filter(|(_, k)| k.cls == class)
            .filter(|(_, k)| k.tag.is_empty() || tags.as_ref().is_none_or(|t| k.tag.split(',').all(|x| t.iter().any(|t| t == x)))).collect();
        if fit.is_empty() { return None }
        // "Can roll Ring Modifiers": that kind's mods too.
        for line in item.raw_text.lines() {
            let Some((name, rest)) = line.strip_prefix("Can roll ").and_then(|l| l.split_once(" Modifiers")) else { continue };
            if name.is_empty() || rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_') { continue }
            let name = name.to_lowercase();
            let had = fit.len();
            fit.extend(self.kinds.iter().filter(|(_, k)| { let c = k.cls.to_lowercase(); c == name || name.strip_suffix('s') == Some(&c) }));
            if fit.len() == had { return None }
        }
        let of_blood = fit.iter().flat_map(|(name, _)| blood.map_or(vec![], |(b, index)| b.on(name, index)));
        Some(fit.iter().flat_map(|(_, k)| k.ids.iter().copied()).chain(of_blood).collect())
    }
    /// What any base of a class ("Ring", "One Hand Axe") can carry.
    pub fn of_class(&self, class: &str) -> HashSet<u32> { self.kinds.values().filter(|k| k.cls == class).flat_map(|k| k.ids.iter().copied()).collect() }
    pub fn load(data: &Path) -> Option<runes::Pools> { crate::tables::read(data, "poe2/explicit-pools.json").ok() }
}
