//! What a unique's own copy is worth beyond its plain price: how high it rolled
//! (unique-roll.ts), and what each version of it sells for (unique-premiums.ts).

use crate::actions::rolls::{self, RollPreset};
use crate::filters::types::*;
use crate::look::text::unique_roll_pct;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;
use woke_core::data::GameData;
use woke_core::js;
use woke_core::parser::item::ParsedItem;
use woke_core::parser::modifiers::StatSource;

// ---- high roll ----

/// The chip shows when the rolling lines average at least this %...
const HIGH_PCT: f64 = 75.;
/// ...over this many lines, so one lucky line isn't "a high roll".
const HIGH_LINES: usize = 2;

#[derive(Debug, Clone, PartialEq)]
pub struct HighRoll { pub pct: f64, pub lines: Vec<RowId> }

pub fn high_roll(stats: &[FilterOrGroup], item: &ParsedItem) -> Option<HighRoll> {
    let key = |s: &StatSource| format!("{}|{:?}|{}", s.stat.stat.ref_, s.stat.roll.as_ref().map(|r| r.value), s.modifier.info.kind.as_str());
    let rows = || stats.iter().filter_map(|s| match s { FilterOrGroup::Row(r) => Some(r), _ => None });
    // A total split into its mods lists both: only the total counts.
    let in_totals: HashSet<String> = rows().filter(|f| f.sources.len() > 1).flat_map(|f| f.sources.iter().map(key)).collect();
    let (lines, pcts): (Vec<RowId>, Vec<f64>) = rows()
        .filter(|f| f.hidden.is_none() && !matches!(&f.sources[..], [one] if in_totals.contains(&key(one))))
        .filter_map(|f| Some((f.id, unique_roll_pct(f, item)?))).unzip();
    if lines.len() < HIGH_LINES { return None }
    let pct = js::round(pcts.iter().sum::<f64>() / pcts.len() as f64);
    (pct >= HIGH_PCT).then_some(HighRoll { pct, lines })
}

/// Each rolling line ticked, its boxes close around this copy's roll.
pub fn search_high(stats: &mut [FilterOrGroup], high: &HighRoll) {
    for s in stats {
        if let FilterOrGroup::Row(f) = s && high.lines.contains(&f.id) && rolls::can_pick(f) { rolls::apply_one(f, RollPreset::Near) }
    }
}

// ---- versions ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Tag {
    #[serde(rename = "plain")]
    Plain,
    #[serde(rename = "6L")]
    SixLink,
    #[serde(rename = "5L")]
    FiveLink,
    #[serde(rename = "corrupted")]
    Corrupted,
    #[serde(rename = "foil")]
    Foil,
    #[serde(rename = "foulborn")]
    Foulborn,
    /// PoE 2's extra rune sockets.
    #[serde(rename = "sockets")]
    Sockets,
}
impl Tag {
    fn label(self) -> &'static str {
        match self {
            Tag::Plain => "Plain",
            Tag::SixLink => "6-link",
            Tag::FiveLink => "5-link",
            Tag::Corrupted => "Corrupted",
            Tag::Foil => "Foil",
            Tag::Foulborn => "Foulborn",
            Tag::Sockets => "Sockets",
        }
    }
}

/// One of your searches of a unique by name, with the one property it asked for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Read {
    /// "poe2", or left out for PoE 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub g: Option<String>,
    pub league: String,
    pub name: String,
    pub tag: Tag,
    /// Sockets asked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub s: Option<f64>,
    /// The verdict's fair price, chaos.
    pub fair: f64,
    /// Listings behind it.
    pub n: usize,
    pub ts: f64,
}

const DAY: f64 = 86_400_000.;
/// A read older than this isn't used...
const READ_MAX_AGE: f64 = 7. * DAY;
/// ...and one older than this is dropped from the file.
const KEEP: f64 = 14. * DAY;
const MAX_READS: usize = 1500;

/// The latest read of each version is kept. False: nothing changed.
pub fn add_read(list: &mut Vec<Read>, read: Read, now: f64) -> bool {
    let same = |o: &Read| o.g == read.g && o.league == read.league && o.name == read.name && o.tag == read.tag && o.s == read.s;
    if list.iter().find(|o| same(o)).is_some_and(|o| *o == read) { return false }
    list.retain(|o| !same(o));
    list.push(read);
    list.retain(|r| now - r.ts < KEEP);
    let over = list.len().saturating_sub(MAX_READS);
    list.drain(..over);
    true
}

/// A poe.ninja row of the unique.
#[derive(Debug, Clone, PartialEq)]
pub struct NinjaRow { pub variant: Option<String>, pub chaos: f64 }

/// "Varnished Coat, 6L" is a linked row.
fn is_linked(variant: &str) -> bool {
    variant.strip_suffix("6L").or_else(|| variant.strip_suffix("5L")).is_some_and(|v| v.is_empty() || v.ends_with(", "))
}
/// "Varnished Coat, 6L" without its links.
pub fn unlinked(variant: Option<&str>) -> Option<String> {
    let v = variant?;
    let v = if is_linked(v) { v[..v.len() - 2].trim_end_matches(", ") } else { v };
    (!v.is_empty()).then(|| v.to_string())
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Held {
    pub links: u32,
    pub corrupted: bool,
    pub foil: bool,
    pub foulborn: bool,
    pub sockets: u32,
}
impl Held {
    pub fn of(item: &ParsedItem) -> Held {
        Held {
            links: item.sockets.as_ref().and_then(|s| s.linked).unwrap_or(0), corrupted: item.is_corrupted,
            foil: item.is_foil, foulborn: item.is_foulborn, sockets: item.rune_sockets.unwrap_or(0),
        }
    }
}

/// What prices the versions: poe.ninja's rows and your own searches.
#[derive(Debug, Clone, Default)]
pub struct Known {
    pub poe2: bool,
    /// poe.ninja's row for this unique on this base, without links.
    pub plain: Option<NinjaRow>,
    pub l6: Option<NinjaRow>,
    pub l5: Option<NinjaRow>,
    pub foulborn: Vec<NinjaRow>,
    /// The item's base variant, to keep Foulborn rows on the same base.
    pub base: Option<String>,
    /// Your reads of this unique in this league and game, any age.
    pub reads: Vec<Read>,
    pub item: Held,
    pub now: f64,
    pub divine: Option<f64>,
}
impl Known {
    /// The Foulborn rows on the item's own base.
    fn foulborn_rows(&self) -> Vec<&NinjaRow> {
        self.foulborn.iter().filter(|r| {
            let v = r.variant.as_deref().unwrap_or("");
            r.chaos > 0. && !is_linked(v) && self.base.as_ref().is_none_or(|b| v == b || v.ends_with(&format!(", {b}")))
        }).collect()
    }
    /// How many of poe.ninja's rows are behind the prices.
    pub fn rows(&self) -> usize {
        [&self.plain, &self.l6, &self.l5].into_iter().flatten().count() + self.foulborn_rows().len()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Premium {
    pub tag: Tag,
    pub label: String,
    /// How many times the plain price, low and high; `None` with no plain price to trust.
    pub times: Option<(f64, f64)>,
    /// The version's own price in chaos, low and high.
    pub price: (f64, f64),
    /// From poe.ninja, not your own search.
    pub ninja: bool,
    pub sockets: Option<f64>,
    /// The checked copy is this version.
    pub applies: bool,
    pub why: String,
}

/// A plain price under this many divines is too thin to divide by.
const MIN_PLAIN_DIV: f64 = 0.01;
const TOO_CHEAP: &str = " (its plain row is under 0.01 div, too cheap to compare against)";

/// `ago`: "4m ago" for a time.
pub fn premiums(k: &Known, ago: impl Fn(f64) -> String) -> Vec<Premium> {
    let latest = |tag: Tag| {
        k.reads.iter().filter(|r| r.tag == tag && r.fair > 0. && k.now - r.ts <= READ_MAX_AGE)
            .fold(None::<&Read>, |best, r| if best.is_none_or(|b| r.ts > b.ts) { Some(r) } else { best })
    };
    let order: &[Tag] = if k.poe2 { &[Tag::Corrupted, Tag::Sockets] } else { &[Tag::SixLink, Tag::FiveLink, Tag::Corrupted, Tag::Foil, Tag::Foulborn] };
    let mine = latest(Tag::Plain);
    let plain = k.plain.as_ref().map(|r| r.chaos).filter(|c| *c > 0.);
    let base = plain.filter(|p| js::truthy(k.divine).is_none_or(|d| *p >= d * MIN_PLAIN_DIV));
    let against = if base.is_some() { " against its plain row" } else { TOO_CHEAP };
    let mut out = vec![];
    for &tag in order {
        let linked = match tag { Tag::SixLink => k.l6.as_ref(), Tag::FiveLink => k.l5.as_ref(), _ => None }.filter(|r| r.chaos > 0.);
        let foulborn = if tag == Tag::Foulborn { k.foulborn_rows() } else { vec![] };
        let (mut price, mut from, mut why, mut read, mut ninja) = ((0., 0.), base, String::new(), None, true);
        if !k.poe2 && plain.is_some() {
            if let Some(r) = linked {
                price = (r.chaos, r.chaos);
                why = format!("poe.ninja's {} row{against}", tag.label());
            } else if !foulborn.is_empty() {
                price = foulborn.iter().fold((f64::INFINITY, 0.), |(lo, hi), r| (js::min(lo, r.chaos), js::max(hi, r.chaos)));
                why = match foulborn.len() {
                    1 => format!("poe.ninja's Foulborn row{against}"),
                    n => format!("poe.ninja's {n} Foulborn rows (one per Foulborn mod){against}"),
                };
            }
        }
        if price.0 <= 0. {
            let Some(r) = latest(tag) else { continue };
            // Against your own plain search when there is one, else poe.ninja's plain row.
            from = mine.map(|m| m.fair).or(base);
            price = (r.fair, r.fair);
            ninja = false;
            read = r.s.filter(|_| tag == Tag::Sockets);
            let what = read.map_or(tag.label().to_string(), |s| format!("{s} sockets"));
            let than = match mine {
                Some(m) => format!(" against your plain search {}", ago(m.ts)),
                None if base.is_some() => " against poe.ninja's plain row".into(),
                None => ", no plain price to compare against".into(),
            };
            why = format!("your search for {what} copies {} ({} listings){than}", ago(r.ts), r.n);
        }
        let applies = match tag {
            Tag::SixLink => k.item.links == 6,
            Tag::FiveLink => k.item.links == 5,
            Tag::Corrupted => k.item.corrupted,
            Tag::Foil => k.item.foil,
            Tag::Foulborn => k.item.foulborn,
            Tag::Sockets => read.is_some_and(|s| f64::from(k.item.sockets) >= s),
            Tag::Plain => false,
        };
        out.push(Premium {
            tag, label: read.map_or(tag.label().into(), |s| format!("{s} sockets")), times: from.map(|b| (price.0 / b, price.1 / b)),
            price, ninja, sockets: read, applies, why,
        });
    }
    out
}

/// "4.2", "17", "0.9".
fn times_text(m: f64) -> String {
    if m >= 10. { return js::round(m).to_string() }
    let r = js::round(m * 10.) / 10.;
    if r == 0. { "0.1".into() } else { r.to_string() }
}
impl Premium {
    /// "×4.2", "×2–9" for a range, nothing with no plain price.
    pub fn times_text(&self) -> String {
        let Some((low, high)) = self.times else { return String::new() };
        let (a, b) = (times_text(low), times_text(high));
        if a == b { format!("×{a}") } else { format!("×{a}–{b}") }
    }
    /// "120 c", or "4.3 c–15 c".
    pub fn price_text(&self, format: impl Fn(f64) -> String) -> String {
        let (a, b) = (format(self.price.0), format(self.price.1));
        if a == b { a } else { format!("{a}–{b}") }
    }
}

// ---- which version a search priced ----

/// The request asks for nothing beyond the name and one version's properties.
fn is_clean(body: &Value, poe2: bool) -> bool {
    let on = |v: &Value| v["disabled"] != true;
    let ticked = |g: &Value| on(g) && g["filters"].as_array().is_some_and(|f| f.iter().any(on));
    if body["query"]["stats"].as_array().is_some_and(|s| s.iter().any(ticked)) { return false }
    let Some(groups) = body["query"]["filters"].as_object() else { return true };
    groups.iter().flat_map(|(g, v)| v["filters"].as_object().into_iter().flatten().map(move |(k, v)| (g.as_str(), k.as_str(), v)))
        .filter(|(_, _, v)| v.as_object().is_none_or(|o| !o.is_empty()))
        .all(|(group, key, v)| match (group, key) {
            ("trade_filters", "price" | "collapse" | "indexed") | ("type_filters", "category") | ("misc_filters", "corrupted" | "foulborn_item") => true,
            ("type_filters", "rarity") => v["option"] == "uniquefoil",
            ("misc_filters", "vestigial" | "mirrored" | "split" | "gem_imbued" | "fractured_item") => v["option"] == "false",
            ("socket_filters", "links") => !poe2,
            ("equipment_filters", "rune_sockets") => poe2,
            _ => false,
        })
}

fn is_sockets(f: &StatFilter) -> bool {
    f.trade_id.first().is_some_and(|id| id == "item.rune_sockets")
}

/// What a search tells about one version: the unique by name alone, asking for
/// at most one property. `None` when it says nothing clean. `body`: its request.
pub fn classify(data: &GameData, f: &ItemFilters, stats: &[FilterOrGroup], body: &Value) -> Option<(Tag, Option<f64>)> {
    let poe2 = data.is_poe2();
    let mut sockets = None;
    for s in stats.iter().filter(|s| !s.head().disabled) {
        match s {
            FilterOrGroup::Row(r) if poe2 && is_sockets(r) && r.roll.as_ref().is_some_and(|r| r.min.is_some()) => sockets = r.roll.as_ref()?.min,
            _ => return None,
        }
    }
    let on = |s: &Option<Switch>| s.is_some_and(|s| !s.disabled);
    if !f.added_mods.is_empty() || !f.template_not.is_empty() { return None }
    // Mirrored, vestigial or unidentified copies aren't the version's price.
    if f.vestigial == Some(true) || on(&f.mirrored) || on(&f.unidentified) { return None }
    if f.search_relaxed.as_ref().is_some_and(|r| !r.disabled) || f.search_exact.sub.as_ref().is_some_and(|s| !s.disabled) { return None }
    if !is_clean(body, poe2) { return None }
    let corrupted = f.corrupted?.search;
    // Foulborn and plain copies together.
    if f.foulborn.is_some_and(|v| v.value && !v.only) { return None }
    let mut tags = vec![];
    if let Some(links) = f.linked_sockets.filter(|l| !poe2 && !l.disabled) {
        match links.value {
            v if v >= 6. => tags.push((Tag::SixLink, None)),
            // 6-links are 5-linked too: only a search capped at 5 is the 5-link price.
            5. if links.max == Some(5.) => tags.push((Tag::FiveLink, None)),
            v if v > 0. => return None,
            _ => {}
        }
    }
    if corrupted == CorruptedSearch::Corrupted { tags.push((Tag::Corrupted, None)) }
    if !poe2 && on(&f.foil) { tags.push((Tag::Foil, None)) }
    if !poe2 && f.foulborn.is_some_and(|v| v.only) { tags.push((Tag::Foulborn, None)) }
    if let Some(s) = sockets.filter(|s| *s > 0.) { tags.push((Tag::Sockets, Some(s))) }
    match tags[..] {
        [] => (corrupted == CorruptedSearch::NotCorrupted).then_some((Tag::Plain, None)),
        // Any corruption mixes corrupted copies into the price.
        [one] => (one.0 == Tag::Corrupted || corrupted == CorruptedSearch::NotCorrupted).then_some(one),
        _ => None,
    }
}

// ---- a chip's click ----

/// The item's own filters and rows, as they were before a chip's click.
#[derive(Debug, Clone)]
pub struct Snapshot { filters: ItemFilters, rows: Vec<(bool, Option<f64>)> }

pub fn snapshot(filters: &ItemFilters, stats: &[FilterOrGroup]) -> Snapshot {
    Snapshot { filters: filters.clone(), rows: stats.iter().map(|s| (s.head().disabled, s.head().roll.as_ref().and_then(|r| r.min))).collect() }
}
/// Puts them back; how to trade stays as it is now.
pub fn restore(filters: &mut ItemFilters, stats: &mut [FilterOrGroup], own: &Snapshot) {
    *filters = ItemFilters { trade: filters.trade.clone(), ..own.filters.clone() };
    for (s, (disabled, min)) in stats.iter_mut().zip(&own.rows) {
        let is_row = matches!(s, FilterOrGroup::Row(_));
        let head = s.head_mut();
        head.disabled = *disabled;
        if let Some(r) = head.roll.as_mut().filter(|_| is_row) { r.min = *min }
    }
}

/// The price check can search this version with the filters it has.
pub fn can_search(p: &Premium, filters: &ItemFilters, stats: &[FilterOrGroup]) -> bool {
    match p.tag {
        Tag::Corrupted => filters.corrupted.is_some(),
        Tag::Foulborn => filters.foulborn.is_some(),
        Tag::Sockets => p.sockets.is_some() && stats.iter().any(|s| matches!(s, FilterOrGroup::Row(r) if is_sockets(r) && r.roll.is_some())),
        _ => true,
    }
}

/// Sets the filters to this version alone: the name, its property, uncorrupted
/// otherwise. Every other filter goes off, so the search is the version's price,
/// not this copy's rolls.
pub fn apply(p: &Premium, f: &mut ItemFilters, stats: &mut [FilterOrGroup]) {
    let off = |n: &mut Option<FilterNumeric>| if let Some(n) = n { n.disabled = true };
    let shut = |s: &mut Option<Switch>| if let Some(s) = s { s.disabled = true };
    let links = match p.tag { Tag::SixLink => 6., Tag::FiveLink => 5., _ => 0. };
    if links > 0. {
        f.linked_sockets = Some(FilterNumeric { value: links, max: (links == 5.).then_some(5.), disabled: false, suggested: false });
    } else {
        off(&mut f.linked_sockets);
    }
    if let Some(c) = &mut f.corrupted {
        *c = CorruptedFilter { search: if p.tag == Tag::Corrupted { CorruptedSearch::Corrupted } else { CorruptedSearch::NotCorrupted }, twice: false };
    }
    if p.tag == Tag::Foil { f.foil = Some(Switch::default()) } else { shut(&mut f.foil) }
    if let Some(v) = &mut f.foulborn { *v = FoulbornFilter { value: p.tag == Tag::Foulborn, only: p.tag == Tag::Foulborn } }
    off(&mut f.white_sockets);
    f.socket_colours.iter_mut().flatten().for_each(|c| c.disabled = true);
    shut(&mut f.not_catalysed);
    off(&mut f.quality);
    off(&mut f.item_level);
    shut(&mut f.sanctified);
    if let Some(m) = &mut f.mageblood { m.disabled = true }
    if let Some(p) = f.picker.as_mut().filter(|p| !p.picks.is_empty()) { p.disabled = true }
    shut(&mut f.unidentified);
    if let Some(v) = &mut f.veiled { v.disabled = true }
    f.influences.iter_mut().for_each(|i| i.disabled = true);
    if let Some(r) = &mut f.search_relaxed { r.disabled = true }
    if let Some(s) = &mut f.search_exact.sub { s.disabled = true }
    if f.vestigial == Some(true) { f.vestigial = Some(false) }
    if f.fractured == Some(true) { f.fractured = Some(false) }
    f.added_mods.clear();
    f.added_groups.clear();
    shut(&mut f.mirrored);
    for s in stats {
        match s {
            FilterOrGroup::Row(r) if is_sockets(r) => {
                r.disabled = p.tag != Tag::Sockets;
                if let Some(roll) = r.roll.as_mut().filter(|_| p.tag == Tag::Sockets) { roll.min = p.sockets }
            }
            _ => s.head_mut().disabled = true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(variant: &str, chaos: f64) -> NinjaRow { NinjaRow { variant: Some(variant.into()), chaos } }
    fn read(tag: Tag, fair: f64, ts: f64) -> Read {
        Read { g: None, league: "L".into(), name: "Carcass Jack".into(), tag, s: None, fair, n: 9, ts }
    }

    #[test]
    fn links_are_cut_from_a_variant() {
        assert_eq!(unlinked(Some("Varnished Coat, 6L")).as_deref(), Some("Varnished Coat"));
        assert_eq!(unlinked(Some("6L")), None);
        assert_eq!(unlinked(Some("2 Jewels")).as_deref(), Some("2 Jewels"));
        assert!(!is_linked("16L"));
    }

    #[test]
    fn poe_ninja_prices_versions_and_your_searches_fill_in() {
        let k = Known {
            plain: Some(row("Varnished Coat", 10.)), l6: Some(row("Varnished Coat, 6L", 42.)), base: Some("Varnished Coat".into()),
            foulborn: vec![row("Varnished Coat", 20.), row("More Area, Varnished Coat", 90.), row("Varnished Coat, 6L", 500.), row("Other Coat", 1.)],
            reads: vec![read(Tag::Corrupted, 9., 5.), read(Tag::Corrupted, 8., 4.)], item: Held { corrupted: true, ..Held::default() }, now: 10., divine: Some(200.), ..Known::default()
        };
        let p = premiums(&k, |_| "4m ago".into());
        assert_eq!(p.iter().map(|p| format!("{} {}", p.label, p.times_text())).collect::<Vec<_>>(), ["6-link ×4.2", "Corrupted ×0.9", "Foulborn ×2–9"]);
        assert_eq!(p[0].why, "poe.ninja's 6-link row against its plain row");
        assert_eq!(p[1].why, "your search for Corrupted copies 4m ago (9 listings) against poe.ninja's plain row");
        assert!(p[1].applies && !p[0].applies && !p[1].ninja);
        assert_eq!(k.rows(), 4);
    }

    #[test]
    fn a_plain_price_too_cheap_is_not_divided_by() {
        let k = Known { plain: Some(row("", 1.)), l6: Some(row("6L", 40.)), divine: Some(200.), ..Known::default() };
        let p = premiums(&k, |_| String::new());
        assert_eq!((p[0].times, p[0].price), (None, (40., 40.)));
        assert!(p[0].why.ends_with("too cheap to compare against)"));
    }

    #[test]
    fn old_reads_are_left_out_and_the_newest_is_kept() {
        let mut list = vec![read(Tag::Foil, 5., 0.)];
        assert!(!add_read(&mut list, read(Tag::Foil, 5., 0.), 1.));
        assert!(add_read(&mut list, read(Tag::Foil, 6., 2.), 2.));
        assert_eq!(list.len(), 1);
        let k = Known { reads: list.clone(), now: 8. * DAY, ..Known::default() };
        assert!(premiums(&k, |_| String::new()).is_empty());
        assert!(add_read(&mut list, read(Tag::Plain, 6., 15. * DAY), 15. * DAY));
        assert_eq!(list.len(), 1);
    }

    #[test]
    fn only_one_versions_filters_are_clean() {
        let body = |filters: Value| serde_json::json!({ "query": { "stats": [{ "type": "and", "filters": [{ "id": "x", "disabled": true }] }], "filters": filters } });
        assert!(is_clean(&body(serde_json::json!({ "misc_filters": { "filters": { "corrupted": { "option": "false" }, "quality": {} } } })), false));
        assert!(!is_clean(&body(serde_json::json!({ "misc_filters": { "filters": { "quality": { "min": 20 } } } })), false));
        assert!(!is_clean(&body(serde_json::json!({ "equipment_filters": { "filters": { "rune_sockets": { "min": 3 } } } })), false));
    }
}
