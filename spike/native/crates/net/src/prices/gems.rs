//! A gem's other versions at poe.ninja (gem-versions/versions.ts, table.ts,
//! targets.ts), and what a Vaal Orb on a max-level one gives (vaal-ev.ts).

use super::book::{PriceBook, Query, Row};
use super::lookup::exact_query;
use crate::js;
use std::sync::Arc;
use woke_core::data::{BaseType, GameData, Namespace};
use woke_core::parser::item::ParsedItem;
use woke_core::parser::meta::ItemCategory;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kind { pub vaal: bool, pub level: u32, pub quality: u32, pub corrupted: bool }

#[derive(Debug, Clone, PartialEq)]
pub struct GemVersion {
    /// poe.ninja's own words: "21/20c".
    pub key: String,
    pub is: Kind,
    pub chaos: f64,
    /// The copied gem's.
    pub own: bool,
}

/// "21/20c" as level, quality and whether it's corrupted.
pub fn parse_variant(v: Option<&str>) -> Option<(u32, u32, bool)> {
    let v = v?;
    let (v, corrupted) = v.strip_suffix('c').map_or((v, false), |v| (v, true));
    let (level, quality) = v.split_once('/').map_or((v, "0"), |(l, q)| (l, q));
    let digits = |s: &str| if s.bytes().all(|b| b.is_ascii_digit()) { s.parse().ok() } else { None };
    Some((digits(level)?, digits(quality)?, corrupted))
}

/// The gem's normal and Vaal forms, whichever was copied.
#[derive(Debug, Clone)]
pub struct GemForms { pub base: Arc<BaseType>, pub vaal: Option<Arc<BaseType>> }

fn is_vaal(b: &BaseType) -> bool {
    b.gem.as_ref().is_some_and(|g| g.vaal == Some(true))
}
impl GemForms {
    pub fn of(data: &GameData, item: &ParsedItem) -> Option<GemForms> {
        item.info.gem.as_ref()?;
        let named = || std::iter::once(&item.info).chain(&item.vaal_gem);
        let first = |name: &str| data.items_by_ref(Namespace::Gem, name)?.into_iter().next();
        let vaal = named().find(|b| is_vaal(b)).cloned();
        let base = named().find(|b| !is_vaal(b)).cloned()
            .or_else(|| { let name = &vaal.as_ref()?.ref_name; first(name.strip_prefix("Vaal ").unwrap_or(name)) })?;
        let vaal = vaal.or_else(|| first(&format!("Vaal {}", base.ref_name))).filter(|b| is_vaal(b));
        Some(GemForms { base, vaal })
    }
}

fn own_kind(item: &ParsedItem) -> Kind {
    let n = |v: Option<f64>, or: f64| v.unwrap_or(or).max(0.) as u32;
    Kind {
        vaal: is_vaal(&item.info) || item.vaal_gem.as_ref().is_some_and(|b| is_vaal(b)),
        level: n(item.gem_level, 1.), quality: n(item.quality, 0.), corrupted: item.is_corrupted,
    }
}

/// Every priced version, the normal form first.
pub fn list(base: &[Row], vaal: &[Row], own: Kind) -> Vec<GemVersion> {
    let read = |rows: &[Row], vaal: bool| rows.iter().filter(|r| r.chaos > 0.).filter_map(|r| {
        let (level, quality, corrupted) = parse_variant(r.variant.as_deref())?;
        let is = Kind { vaal, level, quality, corrupted };
        Some(GemVersion { key: r.variant.clone()?, is, chaos: r.chaos, own: is == own })
    }).collect::<Vec<_>>();
    let mut out = read(base, false);
    out.extend(read(vaal, true));
    out.sort_by_key(|v| (v.is.vaal, v.is.level, v.is.quality, v.is.corrupted));
    out
}

/// The copied gem's versions in this book.
pub fn versions_of(book: &PriceBook, forms: &GemForms, item: &ParsedItem) -> Vec<GemVersion> {
    if book.divine.is_none() || book.updated_at.is_none() { return vec![] }
    let vaal = forms.vaal.as_ref().map(|v| book.variants("GEM", &v.ref_name)).unwrap_or_default();
    list(&book.variants("GEM", &forms.base.ref_name), &vaal, own_kind(item))
}

// ---- the table ----

/// One level and quality, its prices side by side.
#[derive(Debug, Clone, PartialEq)]
pub struct VersionRow {
    pub level: u32,
    pub quality: u32,
    /// Clean, corrupted, Vaal.
    pub cells: [Option<GemVersion>; 3],
    /// The row's best price minus your gem's.
    pub delta: Option<f64>,
    pub own: bool,
    /// A new level starts here.
    pub first_of_level: bool,
}

pub fn table(versions: &[GemVersion]) -> Vec<VersionRow> {
    let own = versions.iter().find(|v| v.own).map(|v| v.chaos);
    let mut rows: Vec<VersionRow> = vec![];
    for v in versions {
        let at = rows.iter().position(|r| (r.level, r.quality) == (v.is.level, v.is.quality)).unwrap_or_else(|| {
            rows.push(VersionRow { level: v.is.level, quality: v.is.quality, cells: [None, None, None], delta: None, own: false, first_of_level: false });
            rows.len() - 1
        });
        rows[at].cells[if v.is.vaal { 2 } else { v.is.corrupted as usize }] = Some(v.clone());
        rows[at].own |= v.own;
    }
    rows.sort_by_key(|r| (r.level, r.quality));
    let mut before = None;
    for r in &mut rows {
        r.first_of_level = before.is_some_and(|l| l != r.level);
        before = Some(r.level);
        let best = r.cells.iter().flatten().map(|v| v.chaos).fold(f64::NEG_INFINITY, f64::max);
        r.delta = own.map(|own| best - own);
    }
    rows
}

/// The folded line: cheapest, dearest, your gem's price and where it sits
/// between them (0 to 1, on a log scale).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VersionRange { pub low: f64, pub high: f64, pub own: Option<f64>, pub at: Option<f64> }

pub fn range(versions: &[GemVersion]) -> Option<VersionRange> {
    let (low, high) = versions.iter().map(|v| v.chaos).filter(|c| *c > 0.).fold((f64::INFINITY, 0f64), |(lo, hi), c| (lo.min(c), hi.max(c)));
    if high <= 0. { return None }
    let own = versions.iter().find(|v| v.own).map(|v| v.chaos);
    let at = own.filter(|o| *o > 0.).map(|o| if high > low { ((o.ln() - low.ln()) / (high.ln() - low.ln())).clamp(0., 1.) } else { 0.5 });
    Some(VersionRange { low, high, own, at })
}

// ---- Vaal it? ----

const START_QUALITY: u32 = 20;
const QUALITY_CAP: u32 = 23;
const QUALITY_STEP: u32 = 10;

#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub label: String,
    pub chance: f64,
    /// `None` when poe.ninja has nothing close.
    pub chaos: Option<f64>,
    /// How the price was found when it isn't the version's own row.
    pub est: Option<String>,
    /// Against the starting gem.
    pub delta: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VaalEv {
    /// Its max level at 20%.
    pub start: (u32, u32),
    /// That gem's clean price.
    pub now: f64,
    pub outcomes: Vec<Outcome>,
    /// The average result, minus the Vaal Orb.
    pub ev: f64,
    pub profit: f64,
    pub gain: f64,
    pub same: f64,
    pub lose: f64,
    /// The chance of outcomes with no price, counted as 0.
    pub unpriced: f64,
}

type Priced = (Option<f64>, Option<String>);

/// Its own row, else the corrupted row at that level with the most quality under it.
fn corrupted_price(rows: &[GemVersion], vaal: bool, level: u32, quality: u32) -> Priced {
    let at = || rows.iter().filter(move |r| r.is.vaal == vaal && (r.is.corrupted || r.is.vaal) && r.is.level == level);
    if let Some(exact) = at().find(|r| r.is.quality == quality) { return (Some(exact.chaos), None) }
    let below = at().filter(|r| r.is.quality < quality).fold(None::<&GemVersion>, |b, r| if b.is_none_or(|b| r.is.quality > b.is.quality) { Some(r) } else { b });
    match below {
        Some(b) => (Some(b.chaos), Some(format!("priced as {level}/{}", b.is.quality))),
        None => (None, Some("no price, counted as 0".into())),
    }
}
/// The same, else the cheapest version at or under its level and quality.
fn at_least(rows: &[GemVersion], level: u32, quality: u32) -> Priced {
    let p = corrupted_price(rows, false, level, quality);
    if p.0.is_some() { return p }
    let floor = rows.iter().filter(|r| !r.is.vaal && r.is.level <= level && r.is.quality <= quality)
        .fold(None::<&GemVersion>, |a, b| if a.is_none_or(|a| b.chaos < a.chaos) { Some(b) } else { a });
    floor.map_or(p, |f| (Some(f.chaos), Some(format!("priced as {}/{} {}", f.is.level, f.is.quality, if f.is.corrupted { "corrupted" } else { "clean" }))))
}

/// Community odds, 25% each: no change, the Vaal form, a level up or down, 1 to
/// 10 quality up or down.
pub fn vaal_ev(rows: &[GemVersion], vaal_orb: Option<f64>, has_vaal_form: bool) -> Option<VaalEv> {
    let quality = START_QUALITY;
    let clean = || rows.iter().filter(move |r| !r.is.vaal && !r.is.corrupted && r.is.quality == quality);
    let level = clean().map(|r| r.is.level).max().filter(|l| *l >= 2)?;
    let now = clean().find(|r| r.is.level == level)?.chaos;
    let same = corrupted_price(rows, false, level, quality);
    if same.0.is_none() || same.1.is_some() { return None }
    let mut out: Vec<Outcome> = vec![];
    let mut add = |label: String, chance: f64, (chaos, est): Priced| out.push(Outcome { label, chance, chaos, est, delta: chaos.map(|c| c - now) });
    if has_vaal_form {
        add("No change".into(), 0.25, same);
        add("Vaal form".into(), 0.25, corrupted_price(rows, true, level, quality));
    } else {
        add("No change \u{b7} no Vaal form".into(), 0.5, same);
    }
    add(format!("Level {}", level + 1), 0.125, corrupted_price(rows, false, level + 1, quality));
    // A lost level is worth a corrupted level 1.
    add(format!("Level {}", level - 1), 0.125, at_least(rows, 1, quality));
    // Each of the 20 quality steps is equally likely; over 23 stays at 23.
    let step = 0.25 / f64::from(2 * QUALITY_STEP);
    let times = |n: u32| (0..n).fold(0., |s, _| s + step);
    let middle = QUALITY_CAP - quality - 1;
    add(format!("Quality {QUALITY_CAP}"), times(QUALITY_STEP - middle), corrupted_price(rows, false, level, QUALITY_CAP));
    // Priced at the lowest of the range: no row says what 21 is worth over 20.
    add(format!("Quality {}–{}", quality + 1, QUALITY_CAP - 1), times(middle), corrupted_price(rows, false, level, quality + 1));
    add(format!("Quality {}–{}", quality - QUALITY_STEP, quality - 1), times(QUALITY_STEP), at_least(rows, level, quality - 1));

    let ev = out.iter().map(|o| o.chance * o.chaos.unwrap_or(0.)).sum::<f64>() - vaal_orb.filter(|c| *c > 0.).unwrap_or(1.);
    let band = (now * 0.05).max(2.);
    let sum = |f: &dyn Fn(&Outcome) -> bool| out.iter().filter(|o| f(o)).map(|o| o.chance).sum::<f64>();
    let gain = sum(&|o| o.delta.is_some_and(|d| d > band));
    let lose = sum(&|o| o.delta.is_none_or(|d| d < -band));
    let unpriced = sum(&|o| o.chaos.is_none());
    Some(VaalEv { start: (level, quality), now, ev, profit: ev - now, gain, lose, same: (1. - gain - lose).max(0.), unpriced, outcomes: out })
}

/// "+12 c", "−12 c" with a true minus; no sign for no change.
pub fn signed(n: f64, format: impl Fn(f64) -> String) -> String {
    if n == 0. || !n.is_finite() { return format(n) }
    format!("{}{}", if n > 0. { "+" } else { "\u{2212}" }, format(n.abs()))
}
pub fn percent(x: f64) -> String {
    format!("{}%", js::num(js::round(x * 100.)))
}
/// "12.5%".
pub fn chance(x: f64) -> String {
    format!("{}%", js::num(js::fixed(x * 100., 1)))
}

// ---- corruption targets, on the instant card ----

#[derive(Debug, Clone, PartialEq)]
pub struct GemTarget { /** "21/20", or "Lv 4" for a gem with no quality. */ pub label: String, pub key: String, pub chaos: f64, /** The level went up, not the quality. */ pub level: bool }

/// The corrupted versions one Vaal Orb can reach, that poe.ninja prices.
pub fn targets(versions: &[GemVersion], own: Kind) -> Vec<GemTarget> {
    if own.corrupted || own.vaal { return vec![] }
    let corrupted = || versions.iter().filter(|v| !v.is.vaal && v.is.corrupted);
    let make = |v: &GemVersion, level| GemTarget {
        label: if v.is.quality > 0 { format!("{}/{}", v.is.level, v.is.quality) } else { format!("Lv {}", v.is.level) }, key: v.key.clone(), chaos: v.chaos, level,
    };
    let up = corrupted().find(|v| v.is.level == own.level + 1 && v.is.quality == own.quality).map(|v| make(v, true));
    // Only a gem that has some quality, so the orb's +1 to +10 lands near the cap.
    let top = QUALITY_CAP.min(own.quality + QUALITY_STEP);
    let best = corrupted().filter(|v| own.quality > 0 && v.is.level == own.level && v.is.quality > own.quality && v.is.quality <= top)
        .max_by_key(|v| v.is.quality).map(|v| make(v, false));
    up.into_iter().chain(best).collect()
}

/// A copied gem's targets. PoE 1 only: PoE 2's gems have no such rows.
pub fn item_targets(book: &PriceBook, data: &GameData, item: &ParsedItem) -> Vec<GemTarget> {
    let read = || {
        if data.is_poe2() || item.category != Some(ItemCategory::Gem) || item.is_corrupted { return None }
        // The version poe.ninja prices it as: "20/20" for a 20/17, "3" for an Enlighten.
        let (level, quality, corrupted) = parse_variant(exact_query(item, false)?.variant.as_deref())?;
        let forms = GemForms::of(data, item)?;
        // Priced as another level: its targets would be that one's.
        if f64::from(level) != item.gem_level.unwrap_or(1.) { return None }
        let own = Kind { vaal: is_vaal(&item.info), level, quality, corrupted };
        Some(targets(&list(&book.variants("GEM", &forms.base.ref_name), &[], own), own))
    };
    read().unwrap_or_default()
}

pub fn vaal_orb(book: &PriceBook) -> Option<f64> {
    book.find(&Query::item("Vaal Orb")).map(|f| f.row.chaos)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(variant: &str, chaos: f64) -> Row {
        Row { name: "Fireball".into(), variant: Some(variant.into()), chaos, ..Row::default() }
    }
    const OWN: Kind = Kind { vaal: false, level: 20, quality: 20, corrupted: false };
    fn versions() -> Vec<GemVersion> {
        let base = [row("21/20c", 60.), row("20/20", 20.), row("20/20c", 15.), row("1", 1.), row("20/23c", 40.), row("odd", 9.), row("1/20", 2.)];
        list(&base, &[row("20/20", 30.)], OWN)
    }

    #[test]
    fn variants_read_as_level_and_quality() {
        assert_eq!(parse_variant(Some("21/20c")), Some((21, 20, true)));
        assert_eq!(parse_variant(Some("3")), Some((3, 0, false)));
        for bad in ["", "c", "a/20", "20/", "20/20/1"] { assert_eq!(parse_variant(Some(bad)), None, "{bad}") }
    }

    #[test]
    fn versions_line_up_by_level_and_quality() {
        let v = versions();
        assert_eq!(v.iter().map(|v| v.key.as_str()).collect::<Vec<_>>(), ["1", "1/20", "20/20", "20/20c", "20/23c", "21/20c", "20/20"]);
        let rows = table(&v);
        assert_eq!(rows.iter().map(|r| (r.level, r.quality, r.delta, r.first_of_level)).collect::<Vec<_>>(),
            [(1, 0, Some(-19.), false), (1, 20, Some(-18.), false), (20, 20, Some(10.), true), (20, 23, Some(20.), false), (21, 20, Some(40.), true)]);
        assert!(rows[2].own && rows[2].cells.iter().all(Option::is_some));
        let r = range(&v).unwrap();
        assert_eq!((r.low, r.high, r.own), (1., 60., Some(20.)));
        assert!((r.at.unwrap() - 20f64.ln() / 60f64.ln()).abs() < 1e-12);
    }

    #[test]
    fn a_vaal_orbs_average() {
        let ev = vaal_ev(&versions(), Some(1.), true).unwrap();
        assert_eq!((ev.start, ev.now), ((20, 20), 20.));
        assert!((ev.outcomes.iter().map(|o| o.chance).sum::<f64>() - 1.).abs() < 1e-9);
        // 15/4 + 30/4 + 60/8 + 1/8 + 40/10 + 15/40 + 1/8, less the orb.
        assert!((ev.ev - 22.375).abs() < 1e-9, "{}", ev.ev);
        assert_eq!(ev.outcomes[3].est.as_deref(), Some("priced as 1/0 clean"));
        assert_eq!(ev.outcomes[5].est.as_deref(), Some("priced as 20/20"));
        assert_eq!(vaal_ev(&versions(), None, false).unwrap().outcomes[0].label, "No change · no Vaal form");
        assert!(vaal_ev(&list(&[row("20/20", 5.)], &[], OWN), None, false).is_none());
    }

    #[test]
    fn targets_one_orb_can_reach() {
        let t = targets(&versions(), OWN);
        assert_eq!(t.iter().map(|t| (t.label.as_str(), t.chaos)).collect::<Vec<_>>(), [("21/20", 60.), ("20/23", 40.)]);
        assert!(targets(&versions(), Kind { corrupted: true, ..OWN }).is_empty());
        assert_eq!(signed(-12., |v| format!("{v} c")), "−12 c");
        assert_eq!(chance(0.0125), "1.3%");
    }
}
