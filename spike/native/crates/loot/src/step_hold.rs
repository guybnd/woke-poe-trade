//! Keeps an item's step still while its price only wobbles, and asks before a
//! move when you want that (step-hold.ts).

use crate::cats::Cat;
use crate::currency::{Eff, PerUnit, Unit};
use crate::rows::{Held, Row};
use crate::steps::Stacks;
use crate::Str;
use indexmap::{IndexMap, IndexSet};
use serde::Serialize;
use serde_json::{Map, Value};

const UP: f64 = 0.2;
const DOWN: f64 = 0.5;
pub const HOLD_MS: f64 = 24.0 * 3_600_000.0;
const JUMP: f64 = 3.0;
const DOUBT_JUMP: f64 = 10.0;
pub const DOUBT_MS: f64 = 3.0 * HOLD_MS;
pub const SNOOZE_MS: f64 = 24.0 * 3_600_000.0;
const OTHER_LEAGUES: usize = 4;

pub type Nums = IndexMap<Str, f64>;
/// What is kept of one league, by item.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct League {
    /// The price its step comes from.
    pub p: Nums,
    /// Since when the live price is past the step's line: above 0 going up.
    pub s: Nums,
    /// Held now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h: Option<Nums>,
    /// Waits for an answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r: Option<Nums>,
    /// Kept by you at this live price; when; and from which price.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub k: Option<Nums>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kt: Option<Nums>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kf: Option<Nums>,
    /// Ask again after this time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub z: Option<Nums>,
    /// Held because kept, because put off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hk: Option<Nums>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hz: Option<Nums>,
    /// What an exalt and a divine cost when its price was kept, where a step is set in them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ex: Option<Nums>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub div: Option<Nums>,
}
impl League {
    fn read(v: &Value) -> Option<League> {
        v["p"].as_object().map(|_| ()).or(v["p"].as_array().map(|_| ()))?;
        let nums = |v: &Value, ok: fn(f64) -> bool| -> Nums {
            v.as_object().into_iter().flatten().filter_map(|(k, v)| Some((Str::from(k.as_str()), v.as_f64().filter(|n| ok(*n))?))).collect()
        };
        let truthy = |v: &Value| !(v.is_null() || *v == false || *v == 0 || *v == "");
        let some = |k: &str, ok: fn(f64) -> bool| truthy(&v[k]).then(|| nums(&v[k], ok));
        let one = |n: f64| n == 1.0;
        let over = |n: f64| n > 0.0;
        Some(League {
            p: nums(&v["p"], over),
            s: nums(&v["s"], |n| n != 0.0),
            h: Some(nums(&v["h"], one)),
            r: some("r", one),
            k: some("k", over),
            kt: some("kt", over),
            kf: some("kf", over),
            z: some("z", over),
            hk: some("hk", one),
            hz: some("hz", one),
            ex: some("ex", over),
            div: some("div", over),
        })
    }
    fn parts(&mut self) -> [(&'static str, Option<&mut Nums>); 12] {
        [
            ("p", Some(&mut self.p)),
            ("s", Some(&mut self.s)),
            ("h", self.h.as_mut()),
            ("r", self.r.as_mut()),
            ("k", self.k.as_mut()),
            ("kt", self.kt.as_mut()),
            ("kf", self.kf.as_mut()),
            ("z", self.z.as_mut()),
            ("hk", self.hk.as_mut()),
            ("hz", self.hz.as_mut()),
            ("ex", self.ex.as_mut()),
            ("div", self.div.as_mut()),
        ]
    }
    fn rate(&mut self, unit: Unit) -> &mut Nums {
        match unit { Unit::Exalt => &mut self.ex, Unit::Divine => &mut self.div }.get_or_insert_default()
    }
    /// Every part there, so answers can be written into them.
    fn open(&mut self) {
        for x in [&mut self.h, &mut self.r, &mut self.k, &mut self.kt, &mut self.kf, &mut self.z, &mut self.hk, &mut self.hz] {
            x.get_or_insert_default();
        }
    }
}
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct StepHold {
    pub league: Str,
    #[serde(flatten)]
    pub now: League,
    /// The leagues played before, put aside.
    #[serde(skip_serializing_if = "IndexMap::is_empty")]
    pub o: IndexMap<Str, League>,
}
impl StepHold {
    pub fn read(v: &Value) -> Option<StepHold> {
        let league = Str::from(v["league"].as_str()?);
        let now = League::read(v)?;
        let o = v["o"].as_object().into_iter().flatten().filter(|(l, _)| **l != *league).filter_map(|(l, v)| Some((Str::from(l.as_str()), League::read(v)?))).collect();
        Some(StepHold { league, now, o })
    }
    fn of(&self, league: &str) -> Option<&League> {
        if self.league == league { Some(&self.now) } else { self.o.get(league) }
    }
}

/// Whether a price move waits for you.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Review {
    #[default]
    Off,
    On,
    /// Only the drops.
    Drops,
}
impl Review {
    pub fn read(v: Option<&Value>) -> Review {
        match v {
            Some(Value::Bool(true)) => Review::On,
            Some(Value::String(s)) if s == "drops" => Review::Drops,
            _ => Review::Off,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PriceReview {
    pub key: Str,
    pub name: Str,
    pub cat: Cat,
    /// The price it's held at, and today's.
    #[serde(rename = "ref")]
    pub was: f64,
    pub live: f64,
    pub from: u8,
    pub to: u8,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub kept: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kept_at: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snoozed: Option<f64>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub doubt: bool,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StepMove {
    pub key: Str,
    pub name: Str,
    pub cat: Cat,
    #[serde(rename = "ref")]
    pub was: f64,
    pub live: f64,
    pub from: u8,
    pub to: u8,
    /// When it moved, or will.
    pub at: f64,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub doubt: bool,
}

pub fn big_jump(was: f64, live: f64) -> bool {
    was > 0.0 && live > 0.0 && live >= was * DOUBT_JUMP
}
pub fn big_drop(was: f64, live: f64) -> bool {
    was > 0.0 && live > 0.0 && live * DOUBT_JUMP <= was
}
pub fn hold_key(r: &Row) -> Str {
    let mut out: Vec<&str> = r.pool.iter().flat_map(|p| &p.uniques).filter(|u| u.out || u.boss_in).map(|u| u.name.as_str()).collect();
    out.sort();
    let own = out.join(",");
    Str::from(if own.is_empty() { format!("{}|{}", r.cat.as_str(), r.name) } else { format!("{}|{}|{own}", r.cat.as_str(), r.name) })
}
fn holdable(r: &Row) -> bool {
    !r.est && !r.own && !r.none && !r.free && r.fixed.is_none() && r.kind != "gold" && r.chaos > 0.0 && !matches!(r.cat, Cat::Legacy2 | Cat::Uniqcraft2)
}
/// The step one of it shows at.
pub fn one_step(s: &Stacks) -> u8 {
    (0..5).rev().find(|i| s[*i].is_some_and(|k| k <= 1.0)).map_or(0, |i| i as u8 + 1)
}

/// What holding needs to know besides the rows.
pub struct Input<'a> {
    pub hold: Option<&'a StepHold>,
    pub league: &'a str,
    pub now: f64,
    pub review: Review,
    /// Is a row's price doubtful by poe.ninja's own signs?
    pub doubt: &'a dyn Fn(&Row) -> bool,
    pub rates: PerUnit,
}
#[derive(Debug, Default)]
pub struct Output {
    pub next: StepHold,
    pub review: Vec<PriceReview>,
    pub moved: Vec<StepMove>,
    pub soon: Vec<StepMove>,
}

/// The units this row's steps are set in, and what one costs now.
fn with_rates(r: &Row, eff: &Eff, rates: PerUnit) -> [Option<(Unit, f64)>; 2] {
    let units = if eff.c.starts_in.is_empty() { [None; 5] } else { eff.c.units_of(r.cat) };
    [(Unit::Exalt, rates.exalt), (Unit::Divine, rates.divine)].map(|(u, p)| p.filter(|p| *p > 0.0 && p.is_finite() && units.contains(&Some(u))).map(|p| (u, p)))
}

/// The steps as they were when an exalt and a divine cost this much less: `by` times today's.
fn eff_then<'a>(eff: &Eff<'a>, by: [f64; 2]) -> Eff<'a> {
    let mut e = eff.clone();
    for (k, l) in &eff.c.starts_in {
        for (i, t) in l.iter().enumerate() {
            let Some(t) = t else { continue };
            let by = by[(t.unit == Unit::Divine) as usize];
            match (k.as_str(), i) {
                ("all", 0) => (e.line, e.est_line) = (e.line / by, e.est_line / by),
                ("all", i) => e.from[i - 1] /= by,
                _ => if let Some(r) = e.rulers.get_mut(k) { r[i] /= by },
            }
        }
    }
    e
}

/// Puts the held price on rows that must not move yet (holdSteps).
pub fn hold(rows: Vec<Row>, eff: &Eff, x: &Input) -> (Vec<Row>, Output) {
    let empty = League::default();
    let before = x.hold.and_then(|h| h.of(x.league));
    let prev = before.unwrap_or(&empty);
    let get = |m: &Option<Nums>, k: &str| m.as_ref().and_then(|m| m.get(k).copied());
    let asks = x.review != Review::Off;
    let mut n = League { p: prev.p.clone(), h: Some(Nums::new()), ex: prev.ex.clone(), div: prev.div.clone(), ..League::default() };
    if asks {
        n.open();
    } else {
        (n.k, n.kt, n.kf) = (prev.k.clone(), prev.kt.clone(), prev.kf.clone());
    }
    let mut out = Output::default();
    let mut seen: std::collections::HashSet<Str> = Default::default();
    let mut result = Vec::with_capacity(rows.len());
    let mut that_day: Option<([f64; 2], Eff)> = None;
    for mut it in rows {
        if !holdable(&it) {
            result.push(it);
            continue;
        }
        let mult = eff.edit(&it.name).and_then(|e| e.mult).unwrap_or(1.0);
        let key = hold_key(&it);
        let live = it.chaos / mult;
        seen.insert(key.clone());
        // With a step set in exalts: what one cost when this price was kept, and costs now.
        let rates = with_rates(&it, eff, x.rates);
        let units = eff.c.units_of(it.cat);
        for (i, unit) in [Unit::Exalt, Unit::Divine].into_iter().enumerate() {
            if !units.contains(&Some(unit)) {
                if let Unit::Exalt = unit { &mut n.ex } else { &mut n.div }.as_mut().map(|m| m.shift_remove(&key));
            } else if let Some((_, now)) = rates[i] {
                n.rate(unit).entry(key.clone()).or_insert(now);
            }
        }
        let at_now = |n: &mut League| for (unit, now) in rates.iter().flatten() {
            n.rate(*unit).insert(key.clone(), *now);
        };
        let Some(was) = prev.p.get(&key).copied().filter(|w| *w > 0.0 && *w != live) else {
            at_now(&mut n);
            n.p.insert(key, live);
            result.push(it);
            continue;
        };
        let doubt = big_jump(was, live) || (x.doubt)(&it);
        let stacks = |chaos: f64| eff.stacks(&Row { chaos: chaos * mult, ..it.clone() });
        // A step set in exalts moves with the exalt's price, and what is worth just enough with it. Held at
        // its old price it would be under a step that only followed the exalt.
        // The step it had that day says which price keeps it there; one in chaos keeps its chaos.
        let one = |chaos: f64| one_step(&stacks(chaos));
        let by = [(0, &prev.ex), (1, &prev.div)].map(|(i, prev)| rates[i].and_then(|(_, now)| Some(now / get(prev, &key)?)).unwrap_or(1.0));
        let scale = if by == [1.0; 2] { 1.0 } else {
            if !matches!(&that_day, Some((of, _)) if *of == by) { that_day = Some((by, eff_then(eff, by))); }
            let then = &that_day.as_ref().unwrap().1;
            let (had, now) = (one_step(&then.stacks(&Row { chaos: was * mult, ..it.clone() })) as usize, one(live) as usize);
            let edge = if now > had { had } else { had.max(1) - 1 };
            let by = match eff.c.units_of(it.cat)[edge] { Some(Unit::Exalt) => by[0], Some(Unit::Divine) => by[1], None => 1.0 };
            // Only to keep it on its step: else a steady price would drift with the exalt, and its stacks with it.
            // Never over a step in chaos on the way.
            if (one(was) as usize != had || now != had) && one(was * by) as usize == had { by } else { 1.0 }
        };
        let was = was * scale;
        let kept_at = |m: &Option<Nums>| get(m, &key).map(|v| v * scale);
        if scale != 1.0 {
            at_now(&mut n);
            if !asks {
                for (old, new) in [(&prev.k, &mut n.k), (&prev.kf, &mut n.kf)] {
                    if let (Some(v), Some(new)) = (kept_at(old), new.as_mut()) { new.insert(key.clone(), v); }
                }
            }
        }
        let (from, to) = (one(was), one(live));
        let row = |at: f64| (from != to).then(|| StepMove { key: key.clone(), name: it.name.clone(), cat: it.cat, was, live, from, to, at, doubt });
        if asks {
            let passes = x.review == Review::Drops && to > from && !doubt;
            if passes {
                for (old, new) in [(kept_at(&prev.k), &mut n.k), (get(&prev.kt, &key), &mut n.kt), (kept_at(&prev.kf), &mut n.kf)] {
                    if let Some(v) = old {
                        new.as_mut().unwrap().insert(key.clone(), v);
                    }
                }
                if let Some(until) = get(&prev.z, &key).filter(|u| *u > x.now) {
                    n.z.as_mut().unwrap().insert(key.clone(), until);
                }
            } else if from != to {
                let put = |m: &mut Option<Nums>, v: f64| m.as_mut().unwrap().insert(key.clone(), v);
                n.p.insert(key.clone(), was);
                put(&mut n.h, 1.0);
                let mut r = PriceReview { key: key.clone(), name: it.name.clone(), cat: it.cat, was, live, from, to, kept: false, kept_at: None, snoozed: None, doubt };
                let mut held = Held { live, ..Held::default() };
                let kept_from = kept_at(&prev.kf);
                let kept = kept_at(&prev.k).filter(|k| one(*k) == to && kept_from.is_none_or(|f| one(f) == from));
                if let Some(kept) = kept {
                    put(&mut n.k, kept);
                    r.kept = true;
                    r.kept_at = get(&prev.kt, &key);
                    if let Some(at) = r.kept_at {
                        put(&mut n.kt, at);
                    }
                    if let Some(f) = kept_from {
                        put(&mut n.kf, f);
                    }
                    put(&mut n.hk, 1.0);
                    held.kept = true;
                } else if let Some(until) = get(&prev.z, &key).filter(|u| *u > x.now) {
                    put(&mut n.z, until);
                    put(&mut n.hz, 1.0);
                    r.snoozed = Some(until);
                    held.snoozed = Some(until);
                } else {
                    put(&mut n.r, 1.0);
                    held.review = true;
                }
                out.review.push(r);
                it.chaos = was * mult;
                it.held = Some(Box::new(held));
                result.push(it);
                continue;
            }
        }
        let mut moves = |out: &mut Output| {
            out.moved.extend(row(x.now));
            at_now(&mut n);
            n.p.insert(key.clone(), live);
        };
        if !doubt && !big_drop(was, live) && (live >= was * JUMP || live * JUMP <= was) {
            moves(&mut out);
            result.push(it);
            continue;
        }
        let old = stacks(was);
        if stacks(live) == old {
            let follow = live > was * (1.0 + UP) || live * (1.0 + DOWN) < was;
            if follow { at_now(&mut n) }
            n.p.insert(key, if follow { live } else { was });
            result.push(it);
            continue;
        }
        let up = live > was;
        let edge = if up { live / (1.0 + UP) } else { live * (1.0 + DOWN) };
        let cleared = (if up { edge > was } else { edge < was }) && stacks(edge) != old;
        let since = cleared.then(|| prev.s.get(&key).filter(|m| (**m > 0.0) == up).map_or(x.now, |m| m.abs()));
        let wait = if doubt { DOUBT_MS } else { HOLD_MS };
        if since.is_some_and(|s| x.now - s >= wait) {
            moves(&mut out);
            result.push(it);
            continue;
        }
        if let Some(s) = since {
            out.soon.extend(row(s + wait));
            n.s.insert(key.clone(), if up { s } else { -s });
        }
        n.h.as_mut().unwrap().insert(key.clone(), 1.0);
        n.p.insert(key, was);
        it.chaos = was * mult;
        it.held = Some(Box::new(Held { live, since, doubt, ..Held::default() }));
        result.push(it);
    }
    let unseen = |from: &Nums, to: &mut Nums, ok: &dyn Fn(f64) -> bool| to.extend(from.iter().filter(|(k, v)| !seen.contains(*k) && ok(**v)).map(|(k, v)| (k.clone(), *v)));
    unseen(&prev.s, &mut n.s, &|_| true);
    if asks {
        for (from, to) in [(&prev.k, &mut n.k), (&prev.kt, &mut n.kt), (&prev.kf, &mut n.kf)] {
            unseen(from.as_ref().unwrap_or(&Nums::new()), to.as_mut().unwrap(), &|_| true);
        }
        unseen(prev.z.as_ref().unwrap_or(&Nums::new()), n.z.as_mut().unwrap(), &|until| until > x.now);
    }
    for m in [&mut n.ex, &mut n.div] {
        *m = m.take().filter(|m| !m.is_empty());
    }
    let mut o = IndexMap::new();
    if let Some(h) = x.hold {
        o.extend(h.o.iter().filter(|(l, _)| **l != *x.league && **l != h.league).map(|(l, v)| (l.clone(), v.clone())));
        if h.league != x.league {
            o.insert(h.league.clone(), h.now.clone());
        }
        let drop = o.len().saturating_sub(OTHER_LEAGUES);
        o.drain(..drop);
    }
    out.next = StepHold { league: Str::from(x.league), now: n, o };
    (result, out)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Answer {
    Apply,
    Keep,
    Unkeep,
    Snooze,
}
/// Your answer to price moves, by key and live price (answerReview).
pub fn answer(hold: &StepHold, moves: &[(Str, f64)], how: Answer, now: f64) -> StepHold {
    let mut next = hold.clone();
    let n = &mut next.now;
    n.open();
    if how == Answer::Apply {
        n.p.extend(moves.iter().cloned());
    }
    let keys: IndexSet<&Str> = moves.iter().map(|m| &m.0).collect();
    for (part, m) in n.parts() {
        let clear = match part {
            "r" | "z" | "hk" | "hz" => true,
            "k" | "kt" | "kf" => how != Answer::Keep,
            "h" | "s" => how == Answer::Apply,
            _ => false,
        };
        if let Some(m) = m.filter(|_| clear) {
            m.retain(|k, _| !keys.contains(k));
        }
    }
    let put = |m: &mut Option<Nums>, k: &Str, v: f64| m.as_mut().unwrap().insert(k.clone(), v);
    for (key, live) in moves {
        match how {
            Answer::Keep => {
                put(&mut n.k, key, *live);
                put(&mut n.kt, key, now);
                if let Some(at) = hold.now.p.get(key).filter(|p| **p > 0.0) {
                    put(&mut n.kf, key, *at);
                }
                put(&mut n.hk, key, 1.0);
            }
            Answer::Snooze => {
                put(&mut n.z, key, now + SNOOZE_MS);
                put(&mut n.hz, key, 1.0);
            }
            _ => {}
        }
    }
    next
}
/// What an answer changed, to take it back.
#[derive(Debug, Clone, PartialEq)]
pub struct Undo {
    pub league: Str,
    keys: Vec<Str>,
    was: Vec<(&'static str, Nums)>,
}
pub fn undo_point(hold: &StepHold, keys: Vec<Str>) -> Undo {
    let was = hold.now.clone().parts().into_iter().map(|(part, m)| (part, keys.iter().filter_map(|k| Some((k.clone(), *m.as_ref()?.get(k)?))).collect())).collect();
    Undo { league: hold.league.clone(), keys, was }
}
pub fn undo(hold: &StepHold, u: &Undo) -> Option<StepHold> {
    if hold.league != u.league {
        return None;
    }
    let mut next = hold.clone();
    next.now.open();
    for ((_, m), (_, was)) in next.now.parts().into_iter().zip(&u.was) {
        let Some(m) = m else { continue };
        m.retain(|k, _| !u.keys.contains(k));
        m.extend(was.iter().map(|(k, v)| (k.clone(), *v)));
    }
    Some(next)
}

/// The saved form: PoE 2 marks its prices' unit.
pub fn save(hold: &StepHold, poe2: bool) -> Value {
    let mut v = serde_json::to_value(hold).unwrap_or(Value::Object(Map::new()));
    if poe2 {
        v["u"] = 2.into();
    }
    v
}
