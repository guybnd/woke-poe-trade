//! Which step an item shows at, and from what stack (currency-weights.ts
//! stacksFor and the rules around it).

use crate::cats::{Cat, Kind, Mode};
use crate::currency::{Eff, ItemEdit, poe2};
use crate::js;
use crate::rows::{Row, map_tier, mode_of};
use crate::tables::get;
use crate::tables_gen as t;

pub type Stacks = [Option<f64>; 5];

/// A stack of cheap things is worth less than its parts add up to.
fn pow_of(chaos: f64, full: f64, decent: f64) -> f64 {
    if chaos * full < decent { 0.75 } else { 1.0 }
}
pub fn pile_worth(chaos: f64, full: f64, stack: f64, decent: f64) -> f64 {
    chaos * js::pow(stack.max(1.0), pow_of(chaos, full, decent))
}
/// The smallest stack worth `at`; None when a full one isn't.
fn min_stack(chaos: f64, full: f64, at: f64, decent: f64) -> Option<f64> {
    if chaos <= 0.0 {
        return None;
    }
    let pow = pow_of(chaos, full, decent);
    let mut k = (js::pow(at / chaos, 1.0 / pow) - 1e-9).ceil().max(1.0);
    if pile_worth(chaos, full, k, decent) < at {
        k += 1.0;
    }
    (k <= full).then_some(k)
}

fn is_mechanic(r: &Row) -> bool {
    use Cat::*;
    get(t::SHARD_OF, &r.name).is_none()
        && (matches!(r.cat, Splinters | Harvest | Expedition | Splinters2 | Exped2 | Verisium2)
            || ((r.name.ends_with("Splinter") || r.name.starts_with("Splinter of ")) && matches!(r.cat.kind(), Kind::Currency | Kind::Fragments)))
}

impl Eff<'_> {
    /// The least a card or a unique has to be worth to show, however few slots it takes.
    pub fn kind_min(&self, cat: Cat) -> f64 {
        if matches!(cat, Cat::Uniqfoul | Cat::Uniqspec | Cat::Uniqrep | Cat::Uniqlinks) {
            return 0.0;
        }
        let (row, own) = match cat.kind() {
            Kind::Cards => (&self.cx.tuning.kind_min_cards, &poe2::MIN_CARDS),
            Kind::Uniques => (&self.cx.tuning.kind_min_uniques, &poe2::MIN_UNIQUES),
            _ => return 0.0,
        };
        if self.cx.poe2() && row.iter().any(|v| *v > 0.0) { own[self.level] } else { row[self.level] }
    }
    /// Shows one of it however cheap, on the softer levels.
    fn soft_shows(&self, r: &Row) -> bool {
        if r.kind == "gold" {
            return false;
        }
        let (tune, level, kind) = (self.cx.tuning, self.level as f64, r.cat.kind());
        if self.level == 0 && tune.soft_cards && matches!(kind, Kind::Currency | Kind::Fragments | Kind::Cards) {
            return true;
        }
        if kind == Kind::Fragments && tune.fragments_always {
            return true;
        }
        if is_mechanic(r) {
            return level <= tune.mechanic_kept_until;
        }
        if !matches!(kind, Kind::Currency | Kind::Fragments) || get(t::SHARD_OF, &r.name).is_some() || matches!(r.cat, Cat::Splinters | Cat::Harvest | Cat::Expedition) || r.name.ends_with("Splinter") {
            return false;
        }
        if kind == Kind::Currency && !r.est && !r.none && self.cx.poe2() {
            if let Some((at, own)) = tune.currency_kept_min2.filter(|x| x.0 == self.level as i64) {
                return r.chaos >= if at as usize == poe2::KEPT_MIN.0 { poe2::KEPT_MIN.1 } else { own };
            }
        }
        level <= if self.cx.poe2() { tune.currency_kept_until.min(2.0) } else { tune.currency_kept_until }
    }
    fn start_shows(&self, r: &Row) -> bool {
        self.start.is_some() && r.kind != "gold" && matches!(r.cat.kind(), Kind::Currency | Kind::Fragments)
    }
    fn no_price_shows(&self, r: &Row) -> bool {
        r.none && self.cx.poe2()
    }

    /// A plain map tier your own step or tick decides.
    pub fn map_own(&self, name: &str) -> bool {
        self.edit(name).is_some_and(|e| e.step.is_some() || e.supply == Some(1.0))
    }
    pub fn map_from(&self) -> i64 {
        match self.c.map_normal {
            Some(Mode::Always) => 1,
            Some(Mode::Off) => 17,
            _ => self.c.map_from,
        }
    }
    pub fn map_on(&self, name: &str) -> bool {
        let e = self.edit(name);
        let step = e.and_then(|e| e.step);
        if step == Some(0) {
            return false;
        }
        let from = self.map_from();
        step.is_some() || e.is_some_and(|e| e.supply == Some(1.0)) || (from <= 16 && map_tier(name).unwrap_or(0) >= from)
    }

    /// From Uber no currency shows Small, while its line is at Normal's price or over it.
    fn small_gone(&self, r: &Row) -> bool {
        let s = self.starts(r.cat);
        self.level >= 5 && r.cat.kind() == Kind::Currency && s[0] >= s[1]
    }
    /// The step from which a stack shows, by step; what a rule is made of.
    pub fn stacks(&self, r: &Row) -> Stacks {
        const NONE: Stacks = [None; 5];
        let one = |step: u8| std::array::from_fn(|i| (i + 1 == step as usize).then_some(1.0));
        let e = self.edit(&r.name);
        let edit = e.cloned().unwrap_or_default();
        if r.cat == Cat::Mapnormal && !(self.c.map_normal == Some(Mode::Auto) && !self.map_own(&r.name)) {
            return if self.map_on(&r.name) { one(edit.step.filter(|s| *s > 0).unwrap_or(2)) } else { NONE };
        }
        if let Some(s) = edit.step {
            return one(s);
        }
        let mode = mode_of(self, r);
        let kept = edit.supply == Some(1.0) || edit.min.is_some();
        if (mode == Mode::Off && !kept) || self.off_by_default(r, &edit, mode) {
            return NONE;
        }
        if let Some(fx) = fixed_of(r, &edit, mode) {
            if r.off_from.is_some_and(|f| self.level >= f) && edit.supply.is_none() && edit.min.is_none() {
                return NONE;
            }
            if !(fx == 0 && mode == Mode::Always) {
                return one(fx);
            }
        }
        let decent = self.from[1];
        let starts = self.starts(r.cat);
        let gold = r.kind == "gold";
        let mut out: Stacks = if gold { self.gold.map(Some) } else { starts.map(|at| min_stack(r.chaos, r.full, at, decent)) };
        let est_min = if self.cx.poe2() { poe2::EST_MIN } else { 1.0 };
        let least = |a: Option<f64>, b: f64| Some(a.map_or(b, |a| a.min(b)));
        if r.est && !gold && r.kind != "maps" && !self.small_gone(r) && r.chaos < est_min && r.chaos >= self.est_line {
            if let Some(at) = min_stack(est_min, r.full, starts[0], decent) {
                out[0] = least(out[0], at);
            }
        }
        let raise = |out: &mut [Option<f64>], at: f64| {
            let floor = min_stack(r.top_price(), r.full, at, decent);
            for x in out {
                *x = floor.and_then(|f| Some(x.as_ref()?.max(f)));
            }
        };
        if !gold && !r.est && r.slots() > 1.0 {
            let slots = if self.cx.poe2() { r.slots().sqrt() } else { r.slots() };
            raise(&mut out, starts[0] * slots);
        }
        let least_worth = self.kind_min(r.cat);
        if least_worth > 0.0 && !gold && !r.est {
            let to = if r.cat.kind() == Kind::Uniques { 1 } else { 5 };
            raise(&mut out[..to], least_worth);
        }
        let shows = || mode == Mode::Always || self.no_price_shows(r) || self.start_shows(r) || self.soft_shows(r) || (r.free && est_min >= starts[0]);
        if let Some(n) = edit.supply.or_else(|| shows().then_some(1.0)) {
            out[0] = least(out[0], n.min(r.full));
        }
        // Tink is for what is sure to be worth it.
        if self.unsure(r).is_some() {
            if let Some(tink) = out[4].take() {
                out[3] = least(out[3], tink);
            }
        }
        for i in (0..4).rev() {
            if let Some(louder) = out[i + 1] {
                out[i] = least(out[i], louder);
            }
        }
        if let Some(min) = edit.min {
            out[min as usize - 1] = Some(1.0);
        } else if let Some(f) = r.floor.filter(|f| *f > 0 && edit.price.is_none() && r.floor_to.is_none_or(|to| self.level <= to)) {
            out[f as usize - 1] = Some(1.0);
        }
        out
    }
    /// The unique that keeps a base from Tink: its average is worth it, but this one
    /// alone isn't, or has no price. The base stops at Big. A step or price of your own decides itself.
    pub fn unsure<'r>(&self, r: &'r Row) -> Option<(&'r crate::Str, Option<f64>)> {
        self.unsure_at(r, r.chaos, self.edit(&r.name).and_then(|e| e.mult).unwrap_or(1.0))
    }
    /// The same at another average and bias, both as `starts` counts.
    pub fn unsure_at<'r>(&self, r: &'r Row, avg: f64, mult: f64) -> Option<(&'r crate::Str, Option<f64>)> {
        if self.edit(&r.name).is_some_and(|e| e.step.is_some() || e.price.is_some()) {
            return None;
        }
        let tink = self.starts(r.cat)[4];
        let pool = r.pool.as_ref().filter(|_| avg >= tink)?;
        let counted = || pool.uniques.iter().filter(|u| u.counted && !u.no_drop && !u.out);
        let least = counted().min_by(|a, b| a.chaos.total_cmp(&b.chaos)).filter(|u| u.chaos * mult < tink && counted().count() > 1);
        least.map(|u| (&u.name, Some(u.chaos))).or_else(|| Some((pool.unpriced.as_ref()?, None)))
    }
    /// The section whose look it wears: such a base is one to identify, like High variance.
    /// Chase uniques keep their own.
    pub fn look_cat(&self, r: &Row) -> Cat {
        if r.cat != Cat::Uniqchase && self.unsure(r).is_some() { Cat::Uniqvar } else { r.cat }
    }
    fn off_by_default(&self, r: &Row, e: &ItemEdit, mode: Mode) -> bool {
        r.off && self.level != 0 && mode != Mode::Always && e.step.is_none() && e.price.is_none() && !e.priced && e.supply.is_none() && e.min.is_none()
    }
    /// Hidden by your own word, not by its price.
    pub fn forced_hidden(&self, r: &Row) -> bool {
        let e = self.edit(&r.name).cloned().unwrap_or_default();
        let mode = mode_of(self, r);
        e.step == Some(0)
            || self.off_by_default(r, &e, mode)
            || (mode == Mode::Off && e.supply != Some(1.0) && e.step.is_none() && e.min.is_none())
            || (fixed_of(r, &e, mode) == Some(0) && mode != Mode::Always)
    }
    /// The steps you switched off, where they count for this row.
    pub fn off_steps(&self, r: &Row) -> Vec<u8> {
        let e = self.edit(&r.name).cloned().unwrap_or_default();
        let mode = self.c.mode(r.cat);
        if e.step.is_some()
            || fixed_of(r, &e, mode).is_some_and(|f| f != 0)
            || self.start_shows(r)
            || (r.est && !r.own && t::SPECIAL_MAPS.iter().any(|m| m.cat == r.cat.as_str()))
            || (!e.priced && mode == Mode::Always)
            || (self.no_price_shows(r) && e.price.is_none() && !e.priced)
        {
            return vec![];
        }
        let floor = r.floor.filter(|_| e.price.is_none());
        self.off_in(r.cat).iter().copied().filter(|s| (1..=4).contains(s) && Some(*s) != e.min && Some(*s) != floor).collect()
    }
    /// Loudest first: the step, the stack it starts at, and whether you hid it.
    pub fn steps(&self, r: &Row) -> Vec<(u8, f64, bool)> {
        let (stacks, off) = (self.stacks(r), self.off_steps(r));
        let mut out = vec![];
        for s in (1..=5u8).rev() {
            let Some(k) = stacks[s as usize - 1] else { continue };
            if s < 5 && stacks[s as usize].is_some_and(|louder| louder <= k) {
                continue;
            }
            out.push((s, k, off.contains(&s)));
        }
        out
    }
    /// The step a stack shows at: 0 hidden to 5 Tink.
    pub fn step_of(&self, r: &Row, stack: f64) -> u8 {
        let stacks = self.stacks(r);
        match (1..=5u8).rev().find(|s| stacks[*s as usize - 1].is_some_and(|k| stack >= k)) {
            Some(s) if !self.off_steps(r).contains(&s) => s,
            _ => 0,
        }
    }
}
/// The step a row is set to when no price decides it.
pub fn fixed_of(r: &Row, e: &ItemEdit, mode: Mode) -> Option<u8> {
    r.fixed.filter(|_| mode != Mode::Auto && e.step.is_none() && e.price.is_none() && !e.priced && e.supply.is_none())
}
