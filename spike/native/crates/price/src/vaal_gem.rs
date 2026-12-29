//! What corrupting did to a gem, as the tooltip look asks for it: each result by itself, and any that go together.
//! The trade site only knows a gem's total level, so the listings are looked through for the rest (`GemVaal`).
use crate::filters::types::*;
use crate::gem::{VersionFields, form};
use std::sync::Arc;
use woke_core::data::BaseType;
use woke_core::parser::item::ParsedItem;

/// One result of a Vaal Orb.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Vaal { Clean, Level(i32), Quality, Socket, Form }

/// The most quality a gem has without corruption, and the most sockets.
const QUALITY: f64 = 20.;
const SOCKETS: f64 = 5.;

/// The levels the item says corruption gave or took: "+1 Level from Corruption".
pub fn own_part(item: &ParsedItem) -> Option<f64> { item.raw_text.lines().find_map(woke_core::parser::gem_level::from_corruption) }

fn sockets_at(p: &FilterPreset) -> Option<usize> { p.stats.iter().position(|s| is_gem_sockets(s.head())) }
/// PoE 2's row for a gem's support sockets.
pub fn is_gem_sockets(f: &StatFilter) -> bool { f.trade_id.first().is_some_and(|id| id == "item.gem_sockets") }

/// Whether it's off, its min and its max.
type Row = (bool, Option<f64>, Option<f64>);

/// The gem in hand, and what it is searched as before anything is pressed.
#[derive(Debug, Clone)]
pub struct VaalGem {
    poe2: bool,
    /// Its level without corruption, where it has one.
    base: Option<f64>,
    /// Said by the item, in PoE 2 only.
    pub by: Option<f64>,
    pub sockets: Option<f64>,
    /// Nothing a Vaal Orb does shows on it: PoE 2's support gems.
    plain: bool,
    is_twice: bool,
    imbued: bool,
    forms: Option<(Arc<BaseType>, Arc<BaseType>)>,
    start: VersionFields,
    start_sockets: Option<Row>,
}

impl VaalGem {
    /// Asks for the gem as it is: 19 +1 isn't a 20, and 23% quality isn't 21%.
    pub fn new(item: &ParsedItem, p: &mut FilterPreset, poe2: bool, forms: Option<(Arc<BaseType>, Arc<BaseType>)>) -> VaalGem {
        let by = own_part(item).filter(|_| poe2);
        let f = &mut p.filters;
        let is_own = |n: Option<FilterNumeric>, own: Option<f64>| n.is_some_and(|n| Some(n.value) == own);
        let clean = f.corrupted.is_some_and(|k| k.search == CorruptedSearch::NotCorrupted);
        if by.is_some() && !clean && is_own(f.gem_level, item.gem_level) { set_part(f, by) }
        if !clean && is_own(f.quality, item.quality) && let Some(q) = f.quality.as_mut().filter(|q| q.value > QUALITY && !q.suggested) { (q.max, q.disabled) = (Some(q.value), false) }
        let base = item.gem_level.map(|l| match by {
            Some(by) => l - by,
            // PoE 1 doesn't say where a level came from: past the gem's own most it can only be corruption.
            None => item.info.gem.as_ref().and_then(|g| g.max_level).filter(|_| item.is_corrupted).map_or(l, |m| l.min(f64::from(m))),
        });
        VaalGem {
            poe2, base, by, sockets: item.gem_sockets.map(f64::from).filter(|n| *n > 0.), plain: poe2 && item.raw_text.contains("Item Class: Support Gems"),
            is_twice: item.is_twice_corrupted, imbued: item.imbued_gem, forms, start: VersionFields::of(&p.filters), start_sockets: row(p),
        }
    }
    /// The usual layout can't show what only this look asks for.
    pub fn leave(&self, p: &mut FilterPreset) {
        p.filters.gem_vaal = GemVaal::default();
        for n in [&mut p.filters.gem_level, &mut p.filters.quality].into_iter().flatten() { n.max = None }
    }

    /// The Vaal form's name: "Vaal Spark".
    pub fn form(&self) -> Option<&str> { self.forms.as_ref().map(|f| f.1.name.as_str()) }
    pub fn buttons(&self, p: &FilterPreset) -> Vec<Vaal> {
        if self.plain { return vec![] }
        let mut out = vec![Vaal::Clean];
        if let Some(base) = self.base {
            if base > 1. { out.push(Vaal::Level(-1)) }
            out.push(Vaal::Level(1));
            // Only a second corruption gives a second level.
            let v = p.filters.gem_vaal;
            if self.poe2 && (self.is_twice || v.twice || v.by == Some(2.)) { out.push(Vaal::Level(2)) }
        }
        if p.filters.quality.is_some() { out.push(Vaal::Quality) }
        if self.poe2 && self.sockets.is_some() && sockets_at(p).is_some() { out.push(Vaal::Socket) }
        if !self.poe2 && self.forms.is_some() { out.push(Vaal::Form) }
        out
    }
    pub fn is_on(&self, p: &FilterPreset, v: Vaal) -> bool {
        let f = &p.filters;
        let clean = f.corrupted.is_some_and(|k| k.search == CorruptedSearch::NotCorrupted);
        match v {
            Vaal::Clean => clean && !self.any(p),
            Vaal::Level(n) if self.poe2 => f.gem_vaal.by == Some(f64::from(n)),
            Vaal::Level(n) => !clean && f.gem_level.zip(self.base).is_some_and(|(l, base)| !l.disabled && l.value == base + f64::from(n) && (n > 0 || l.max == Some(l.value))),
            Vaal::Quality => f.quality.is_some_and(|q| !q.disabled && q.value > QUALITY),
            Vaal::Socket => row(p).zip(self.sockets).is_some_and(|((off, min, _), own)| !off && min.is_some_and(|m| m > own)),
            Vaal::Form => self.forms.as_ref().is_some_and(|(base, vaal)| form(&f.search_exact, base, Some(vaal), true) == f.search_exact),
        }
    }
    fn any(&self, p: &FilterPreset) -> bool { [Vaal::Level(-1), Vaal::Level(1), Vaal::Level(2), Vaal::Quality, Vaal::Socket, Vaal::Form].into_iter().any(|v| self.is_on(p, v)) }
    /// How many corruptions it takes at least. Up to five sockets come from other orbs too.
    fn takes(&self, p: &FilterPreset) -> i32 {
        let level = p.filters.gem_vaal.by.map_or(0, |b| b.abs() as i32);
        level + i32::from(self.is_on(p, Vaal::Quality)) + i32::from(row(p).is_some_and(|(off, min, _)| !off && min.is_some_and(|m| m > SOCKETS)))
    }

    /// A press on a button: that result too, or no longer.
    pub fn press(&self, p: &mut FilterPreset, v: Vaal) {
        if self.is_on(p, v) {
            if v == Vaal::Clean { return self.restore(p) }
            let took = self.takes(p);
            let mine = self.mine(v);
            self.take_off(p, v);
            if took > 1 && self.takes(p) < 2 { p.filters.gem_vaal.twice = false }
            // Nothing else is asked for: the gem in hand again.
            if !mine && !self.any(p) { return self.restore(p) }
            return self.settle(p)
        }
        if v == Vaal::Clean { return self.clean(p) }
        match v {
            Vaal::Level(n) => {
                let total = self.base.unwrap_or(1.) + f64::from(n);
                p.filters.gem_level = Some(FilterNumeric { value: total, max: (self.poe2 || n < 0).then_some(total), disabled: false, suggested: false });
                if self.poe2 { p.filters.gem_vaal.by = Some(f64::from(n)) }
            }
            Vaal::Quality => {
                let own = self.start.quality().filter(|q| q.value > QUALITY && !q.suggested);
                p.filters.quality = Some(own.map_or(FilterNumeric { value: QUALITY + 1., max: None, disabled: false, suggested: false }, |q| FilterNumeric { disabled: false, ..q }));
            }
            Vaal::Socket => if let Some(own) = self.sockets { set_row(p, (false, Some(own + 1.), None)) },
            Vaal::Form => self.to_form(p, true),
            Vaal::Clean => {}
        }
        if let Some(k) = &mut p.filters.corrupted { k.search = CorruptedSearch::Corrupted }
        // No gem is corrupted three times.
        for other in [Vaal::Socket, Vaal::Quality] { if self.poe2 && other != v && self.takes(p) > 2 && self.is_on(p, other) { self.take_off(p, other) } }
        if self.takes(p) > 2 && let Some(by) = p.filters.gem_vaal.by.filter(|b| b.abs() > 1.) { self.press(p, Vaal::Level(by.signum() as i32)) }
        if self.poe2 && self.takes(p) > 1 { p.filters.gem_vaal.twice = true }
        self.settle(p)
    }
    /// The gem in hand has this result itself.
    fn mine(&self, v: Vaal) -> bool {
        match v {
            Vaal::Level(n) if self.poe2 => self.by == Some(f64::from(n)),
            Vaal::Level(n) => self.start.level().zip(self.base).is_some_and(|(l, base)| l.value == base + f64::from(n)),
            Vaal::Quality => self.start.quality().is_some_and(|q| q.value > QUALITY && !q.suggested),
            Vaal::Form => self.start.is_form(self.forms.as_ref()),
            Vaal::Clean | Vaal::Socket => false,
        }
    }
    fn take_off(&self, p: &mut FilterPreset, v: Vaal) {
        let mine = self.mine(v);
        match v {
            Vaal::Level(_) if mine => { p.filters.gem_vaal.by = None; if let Some(l) = &mut p.filters.gem_level { l.max = None; if !self.poe2 && let Some(b) = self.base { l.value = b } } }
            Vaal::Level(_) => (p.filters.gem_level, p.filters.gem_vaal.by) = (self.start.level(), self.by),
            Vaal::Quality if mine => p.filters.quality = Some(FilterNumeric { value: QUALITY, max: None, disabled: false, suggested: false }),
            Vaal::Quality => p.filters.quality = self.start.quality(),
            Vaal::Socket => if let Some(r) = self.start_sockets { set_row(p, r) },
            Vaal::Form => self.to_form(p, false),
            Vaal::Clean => {}
        }
    }
    fn to_form(&self, p: &mut FilterPreset, vaal: bool) {
        let Some((base, v)) = &self.forms else { return };
        p.filters.search_exact = form(&p.filters.search_exact, base, Some(v), vaal);
        p.filters.search_relaxed = None;
    }
    fn restore(&self, p: &mut FilterPreset) {
        self.start.clone().put(&mut p.filters);
        if let Some(r) = self.start_sockets { set_row(p, r) }
    }
    /// The gem before any Vaal Orb.
    fn clean(&self, p: &mut FilterPreset) {
        self.restore(p);
        self.to_form(p, false);
        p.filters.gem_vaal = GemVaal::default();
        if let (Some(l), Some(base)) = (&mut p.filters.gem_level, self.base) { (l.value, l.max) = (base, None) }
        if let Some(q) = &mut p.filters.quality { (q.value, q.max) = (q.value.min(QUALITY), None) }
        if let Some(k) = &mut p.filters.corrupted { k.search = CorruptedSearch::NotCorrupted }
        self.settle(p)
    }
    /// PoE 1: a corrupted gem of 20 or more can be imbued, which this one isn't.
    fn settle(&self, p: &mut FilterPreset) {
        let f = &mut p.filters;
        let clean = f.corrupted.is_some_and(|k| k.search == CorruptedSearch::NotCorrupted);
        f.imbued_gem = !self.poe2 && !self.imbued && !clean && f.gem_level.is_some_and(|l| l.value >= 20.);
    }

    /// A click on the word: any, corrupted, twice corrupted, not corrupted.
    pub fn next_word(&self, p: &mut FilterPreset) {
        let Some(k) = p.filters.corrupted else { return };
        let twice = p.filters.gem_vaal.twice;
        let to = match k.search {
            CorruptedSearch::NotCorrupted => CorruptedSearch::Any,
            CorruptedSearch::Any => CorruptedSearch::Corrupted,
            CorruptedSearch::Corrupted if self.poe2 && !self.plain && !twice => { p.filters.gem_vaal.twice = true; return }
            CorruptedSearch::Corrupted => return self.clean(p),
        };
        if let Some(k) = &mut p.filters.corrupted { k.search = to }
    }
    /// The line of the level's total: any gem of that level, however it got there.
    pub fn press_total(&self, p: &mut FilterPreset) {
        if p.filters.gem_vaal.by.is_some() { p.filters.gem_vaal.by = None; if let Some(l) = &mut p.filters.gem_level { (l.max, l.disabled) = (None, false) } }
        else if let Some(l) = &mut p.filters.gem_level { l.disabled = !l.disabled }
    }
    /// The two lines under it, which go together: so many of its own, so many from corruption.
    pub fn press_parts(&self, p: &mut FilterPreset) {
        let by = if p.filters.gem_vaal.by.is_some() { None } else { self.by };
        set_part(&mut p.filters, by);
    }
    /// Its own levels and those from corruption, as they are asked for.
    pub fn parts(&self, p: &FilterPreset) -> Option<(f64, f64)> {
        let by = p.filters.gem_vaal.by.or(self.by)?;
        Some((p.filters.gem_level?.value - by, by))
    }
    /// One of the two typed or dragged.
    pub fn set_parts(&self, p: &mut FilterPreset, own: Option<f64>, by: Option<f64>) {
        let Some((o, b)) = self.parts(p) else { return };
        let (own, by) = (own.unwrap_or(o).max(1.), by.unwrap_or(b).clamp(-2., 2.));
        if let Some(l) = &mut p.filters.gem_level { l.value = own + by }
        set_part(&mut p.filters, Some(by));
    }
}
/// The level is of these parts, and just this many; or any.
fn set_part(f: &mut ItemFilters, by: Option<f64>) {
    f.gem_vaal.by = by;
    if let Some(l) = &mut f.gem_level { (l.max, l.disabled) = (by.map(|_| l.value), false) }
    // A gem with a level from corruption is corrupted.
    if let Some(k) = f.corrupted.as_mut().filter(|k| by.is_some_and(|b| b != 0.) && k.search == CorruptedSearch::NotCorrupted) { k.search = CorruptedSearch::Corrupted }
}
fn row(p: &FilterPreset) -> Option<Row> {
    let f = p.stats[sockets_at(p)?].head();
    f.roll.as_ref().map(|r| (f.disabled, r.min, r.max))
}
fn set_row(p: &mut FilterPreset, (off, min, max): Row) {
    let Some(at) = sockets_at(p) else { return };
    let f = p.stats[at].head_mut();
    f.disabled = off;
    if let Some(r) = &mut f.roll { (r.min, r.max) = (min, max) }
}

impl GemVaal {
    pub fn is_none(&self) -> bool { *self == GemVaal::default() }
    /// It can only be a corrupted one.
    pub fn needs_corrupted(&self) -> bool { self.twice || self.by.is_some_and(|b| b != 0.) }
    /// A listing with this level from corruption.
    pub fn fits_level(&self, by: Option<f64>) -> bool { self.by.is_none_or(|b| b == by.unwrap_or(0.)) }
    pub fn fits(&self, by: Option<f64>, twice: bool) -> bool { self.fits_level(by) && (twice || !self.twice) }
}
