//! Rare, magic and white gear by weight: each mark multiplies, the total picks
//! a step, and the file gets one rule per way of reaching each step (weights.ts).

use crate::doc::{Action, Block, Cond, Doc, Visibility};
use crate::id_mods::{IdGroup, count_conds, minimal_counts};
use crate::weight_settings::{BaseMode, Channel, Look, Mult, RANKS, TYPE, Weights, Looks, Wk, Wk::*, from_pts, loud_default, pts};
use crate::{Ctx, Str, act, cond, js, l, tables_gen as t};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// 0 hidden, 1 small, 2 normal, 3 big with a sound, 4 beam.
pub type Step = u8;
pub const STEP_NAMES: [&str; 5] = ["Hidden", "Small", "Normal", "Big, sound", "Beam"];
const STEP_NOTES: [&str; 5] = ["hidden", "small", "normal", "big, sound", "beam"];
pub const SECTION: Str = l!("[[0050]] Rare weights (woke)");

pub fn loud_at(need: f64, loud: &[f64]) -> [f64; 3] {
    let n = loud[0].max(need);
    let b = loud[1].max(n);
    [n, b, loud[2].max(b)]
}
/// Saved lines and rows are rounded, so a line is reached from 0.05 points below it.
fn reached(at: f64) -> f64 {
    at * (1.0 - 3.5e-3)
}
pub fn step_of(weight: f64, need: f64, loud: &[f64]) -> Step {
    let at = loud_at(need, loud).map(reached);
    if !(weight >= reached(need)) {
        0
    } else if weight >= at[2] {
        4
    } else if weight >= at[1] {
        3
    } else if weight >= at[0] {
        2
    } else {
        1
    }
}
/// The step of a weight at the default loudness.
pub fn step_of_default(weight: f64, need: f64) -> Step {
    step_of(weight, need, &loud_default())
}
pub fn step_actions(step: Step) -> Vec<Action> {
    match step {
        0 => vec![act!("SetFontSize", "18"), act!("DisableDropSound", "True")],
        1 => vec![act!("SetFontSize", "32")],
        2 => vec![act!("SetFontSize", "38")],
        3 => vec![act!("SetFontSize", "42"), act!("PlayAlertSound", "3", "300"), act!("MinimapIcon", "1", "Green", "Hexagon")],
        _ => vec![act!("SetFontSize", "45"), act!("PlayAlertSound", "3", "300"), act!("PlayEffect", "Purple"), act!("MinimapIcon", "0", "Purple", "Hexagon")],
    }
}
/// The most valuable exotic bases: a red beam and icon.
fn top_actions(step: Step) -> Vec<Action> {
    let mut a = step_actions(step);
    a.retain(|x| x.key != "MinimapIcon" && x.key != "PlayEffect");
    a.push(act!("PlayEffect", "Red"));
    a.push(act!("MinimapIcon", "0", "Red", "Hexagon"));
    a
}

pub mod score;

struct Ilvl {
    i68: i64,
    i75: i64,
    i83: i64,
    i86: i64,
}
fn ilvl(cx: &Ctx) -> Ilvl {
    if cx.poe2() { Ilvl { i68: 65, i75: 75, i83: 81, i86: 82 } } else { Ilvl { i68: 68, i75: 75, i83: 83, i86: 86 } }
}
const POE1_ONLY: &[Wk] = &[L4, L5, L6, Rgb, Abyss, Infl, Eld, Synth, Fated, Strand, Cruc, Ci];
const POE2_ONLY: &[Wk] = &[Xsock];
const POE1_LOOKS: &[Look] = &[Look::Synth, Look::Infl, Look::Eld, Look::Abyss, Look::L6, Look::L5, Look::Cruc, Look::Strand, Look::Fated];

fn off_in(cx: &Ctx, w: &Weights, k: Wk) -> bool {
    w.off.contains(&k) || if cx.poe2() { POE1_ONLY } else { POE2_ONLY }.contains(&k)
}
/// The factors that count: rows turned off, or not in this game, are 1.
fn live_mult(cx: &Ctx, w: &Weights) -> Mult {
    let mut m = w.mult;
    for k in Wk::ALL {
        if off_in(cx, w, *k) {
            m[*k] = 1.0;
        }
    }
    if cx.poe2() && w.level.is_some_and(|l| l < 4) && w.mult[Big] < 1.0 {
        m[Big] = 1.0;
    }
    m
}
fn pinned(cx: &Ctx, w: &Weights, m: &Mult) -> Vec<Wk> {
    let mut out: Vec<Wk> = w.always.iter().copied().filter(|k| !off_in(cx, w, *k)).collect();
    let mut add = |k: Wk| {
        if !out.contains(&k) && !off_in(cx, w, k) && m[k] > 1.0 {
            out.push(k);
        }
    };
    add(L6);
    if w.level.is_some_and(|l| l as f64 <= cx.tuning.link5_until) {
        add(L5);
    }
    out
}
fn rare_kept_until(cx: &Ctx) -> f64 {
    if cx.poe2() { cx.tuning.rare_until.min(2.0) } else { cx.tuning.rare_until }
}

// ---- bases ---------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct BaseRow {
    pub name: Str,
    pub class: Str,
    pub rank: Wk,
    pub width: u16,
    pub height: u16,
    pub old: bool,
    /// Our rank, where you set another.
    pub was: Option<Wk>,
    /// Your extra points for it, and how many of them are its class's.
    pub extra: f64,
    pub extra_class: f64,
}
/// Extra points as a factor.
pub fn extra_mult(points: f64) -> f64 {
    if points == 0.0 { 1.0 } else { from_pts(points) }
}
fn extra_note(points: f64) -> String {
    format!("your {}{points}", if points > 0.0 { "+" } else { "" })
}
pub fn gear_classes(cx: &Ctx) -> &'static [Str] {
    if cx.poe2() { t::GEAR_CLASSES_POE2 } else { t::GEAR_CLASSES }
}

/// Every gear base with its rank, by name.
pub fn base_rows(cx: &Ctx, w: &Weights) -> Vec<BaseRow> {
    let extra = |k: &Str| w.extra.iter().find(|x| x.0 == *k).map_or(0.0, |x| x.1);
    let mut rank: HashMap<&Str, Wk> = HashMap::new();
    for (r, list) in [(X1, &cx.ranks.x1), (X2, &cx.ranks.x2), (R1, &cx.ranks.r1), (R2, &cx.ranks.r2), (R3, &cx.ranks.r3)] {
        for b in list {
            rank.entry(b).or_insert(r);
        }
    }
    let mut names: Vec<&Str> = rank.keys().copied().chain(cx.facts.names()).collect();
    names.sort();
    names.dedup();
    let mut out = Vec::with_capacity(names.len());
    for name in names {
        let Some(class) = cx.gear_class(name).filter(|c| gear_classes(cx).contains(c)) else { continue };
        let facts = cx.facts.get(name);
        let (drop, width, height) = facts.unwrap_or_default();
        let ours = rank.get(name).copied().unwrap_or(R0);
        let mine = w.ranks.iter().find(|r| r.0 == *name).map(|r| r.1).filter(|r| *r != ours);
        let extra_class = extra(&class);
        out.push(BaseRow {
            name: name.clone(),
            extra: extra_class + extra(name),
            extra_class,
            rank: mine.unwrap_or(ours),
            was: mine.map(|_| ours),
            width,
            height,
            old: facts.is_some() && drop < 40 && matches!(class.as_str(), "Body Armours" | "Boots" | "Gloves" | "Helmets"),
            class,
        });
    }
    out
}
fn base_terms(b: &BaseRow) -> Vec<Wk> {
    let mut out = vec![b.rank];
    let exotic = matches!(b.rank, X1 | X2);
    if b.width >= 2 && b.height >= 3 {
        if !exotic {
            out.push(Big);
        }
    } else if b.height == 1 {
        out.push(Tiny);
    }
    if b.old && !exotic {
        out.push(Old);
    }
    out
}

// ---- marks ---------------------------------------------------------------------

fn yes(key: Str) -> Cond {
    Cond::new(key, l!(""), [l!("True")])
}
fn no(key: Str) -> Cond {
    Cond::new(key, l!(""), [l!("False")])
}
fn influenced() -> Cond {
    cond!("HasInfluence", "", "Crusader", "Elder", "Hunter", "Redeemer", "Shaper", "Warlord")
}
fn quality_of(k: Wk) -> Option<i64> {
    (Q21..=Q30).contains(&k).then(|| 21 + k as i64 - Q21 as i64)
}

/// Every mark with its conditions, in the order they're weighed.
fn marks() -> Vec<(Wk, Vec<Cond>)> {
    let mut v = vec![
        (L6, vec![cond!("LinkedSockets", ">=", "6")]),
        (L5, vec![cond!("LinkedSockets", "", "5")]),
        (L4, vec![cond!("LinkedSockets", "", "4")]),
        (Infl, vec![influenced()]),
        (Eld, vec![cond!("HasSearingExarchImplicit", ">=", "1")]),
        (Eld, vec![cond!("HasEaterOfWorldsImplicit", ">=", "1")]),
    ];
    for k in [Q21, Q22, Q23, Q24, Q25, Q26, Q27, Q28, Q29, Q30] {
        let n = quality_of(k).unwrap();
        v.push((k, vec![if n == 30 { cond!("Quality", ">=", n) } else { cond!("Quality", "", n) }]));
    }
    v.push((Fract, vec![yes(l!("FracturedItem"))]));
    v.push((Synth, vec![yes(l!("SynthesisedItem"))]));
    v.push((Fated, vec![yes(l!("Fated"))]));
    v.push((Ench, vec![yes(l!("AnyEnchantment"))]));
    for (n, cls) in t::OVERSOCKET {
        v.push((Xsock, vec![cond!("Sockets", ">=", *n), cond!("Class", "==", ..*cls)]));
    }
    v.push((Strand, vec![cond!("MemoryStrands", ">=", "70")]));
    v.push((Cruc, vec![yes(l!("HasCruciblePassiveTree"))]));
    v.push((Abyss, vec![cond!("SocketGroup", "", "A")]));
    v.push((Rgb, vec![cond!("SocketGroup", "", "RGB")]));
    v
}
/// The marks that raise a weight, in mark order, each once.
fn up_marks(m: &Mult) -> Vec<Wk> {
    let mut out = Vec::new();
    for (k, _) in marks() {
        if m[k] > 1.0 && !out.contains(&k) {
            out.push(k);
        }
    }
    out
}
fn mark_not(k: Wk) -> Option<Vec<Cond>> {
    if let Some(n) = quality_of(k) {
        return Some(vec![cond!("Quality", "<", n)]);
    }
    Some(match k {
        L6 => vec![cond!("LinkedSockets", "<", "6")],
        L5 => vec![cond!("LinkedSockets", "<", "5")],
        L4 => vec![cond!("LinkedSockets", "<", "4")],
        Infl => vec![cond!("HasInfluence", "", "None")],
        Eld => vec![cond!("HasSearingExarchImplicit", "<", "1"), cond!("HasEaterOfWorldsImplicit", "<", "1")],
        Fract => vec![no(l!("FracturedItem"))],
        Synth => vec![no(l!("SynthesisedItem"))],
        Fated => vec![no(l!("Fated"))],
        Ench => vec![no(l!("AnyEnchantment"))],
        Strand => vec![cond!("MemoryStrands", "<", "70")],
        Cruc => vec![no(l!("HasCruciblePassiveTree"))],
        _ => return None,
    })
}
/// The conditions that say an item has none of the raising marks.
fn unmarked(m: &Mult) -> Vec<Cond> {
    let up: Vec<Wk> = up_marks(m).into_iter().filter(|k| mark_not(*k).is_some()).collect();
    let mut out = Vec::new();
    if let Some(k) = [L4, L5, L6].into_iter().find(|k| up.contains(k)) {
        out.extend(mark_not(k).unwrap());
    }
    if let Some(k) = up.iter().find(|k| quality_of(**k).is_some()) {
        out.extend(mark_not(*k).unwrap());
    }
    for k in up {
        if !matches!(k, L4 | L5 | L6) && quality_of(k).is_none() {
            out.extend(mark_not(k).unwrap());
        }
    }
    out
}

// ---- looks ---------------------------------------------------------------------

type Rgba = [i64; 4];
fn op(c: [i64; 3]) -> Rgba {
    [c[0], c[1], c[2], 255]
}
struct Alt {
    conds: Vec<Cond>,
    /// A long list's names, for quick checks.
    sets: Vec<Option<HashSet<Str>>>,
    rgb: Rgba,
}
impl Alt {
    fn new(conds: Vec<Cond>, rgb: Rgba) -> Alt {
        let sets = conds.iter().map(|c| (c.values.len() >= 16).then(|| c.values.iter().cloned().collect())).collect();
        Alt { conds, sets, rgb }
    }
}
const EXOTIC1: [i64; 3] = [255, 50, 200];
const EXOTIC2: [i64; 3] = [255, 120, 180];

fn paint(ch: Channel, c: Rgba) -> Action {
    let key = match ch {
        Channel::Border => l!("SetBorderColor"),
        Channel::Bg => l!("SetBackgroundColor"),
        Channel::Text => l!("SetTextColor"),
    };
    Action::new(key, c)
}
fn step_paint(ch: Channel, step: Step) -> Option<Rgba> {
    match (ch, step) {
        (Channel::Bg, 1) => Some([35, 35, 35, 230]),
        (Channel::Bg, 2) => Some([20, 20, 0, 255]),
        (Channel::Bg, 3) => Some([0, 58, 72, 255]),
        (Channel::Bg, 4) => Some([47, 0, 74, 255]),
        (Channel::Text, 3) => Some([0, 240, 190, 255]),
        (Channel::Text, 4) => Some([255, 255, 255, 255]),
        _ => None,
    }
}
const RARITIES: [(Str, Rgba, Rgba); 3] = [
    (l!("Normal"), [200, 200, 200, 255], [42, 42, 42, 255]),
    (l!("Magic"), [136, 136, 255, 255], [26, 26, 64, 255]),
    (l!("Rare"), [255, 255, 119, 255], [46, 42, 8, 255]),
];

fn look_alts(cx: &Ctx, k: Look, ch: Channel, named: &dyn Fn(Wk) -> Vec<Str>, ranked: bool) -> Vec<Alt> {
    if if cx.poe2() { POE1_LOOKS.contains(&k) } else { k == Look::Xsock } {
        return Vec::new();
    }
    let one = |c: Cond, rgb: [i64; 3]| vec![Alt::new(vec![c], op(rgb))];
    match k {
        Look::Qual => [(24, [200, 110, 175]), (26, [235, 115, 200]), (28, [255, 122, 217]), (30, [255, 60, 210])]
            .into_iter()
            .map(|(q, rgb): (i64, _)| Alt::new(vec![cond!("Quality", ">=", q)], op(rgb)))
            .collect(),
        Look::Synth => one(yes(l!("SynthesisedItem")), [110, 170, 255]),
        Look::Fract => one(yes(l!("FracturedItem")), [255, 255, 255]),
        Look::Infl => one(influenced(), [190, 120, 255]),
        Look::Eld => vec![
            Alt::new(vec![cond!("HasSearingExarchImplicit", ">=", "1")], op([255, 150, 40])),
            Alt::new(vec![cond!("HasEaterOfWorldsImplicit", ">=", "1")], op([255, 150, 40])),
        ],
        Look::Abyss => one(cond!("SocketGroup", "", "A"), [60, 200, 140]),
        Look::Ench => one(yes(l!("AnyEnchantment")), [180, 225, 255]),
        Look::Xsock => t::OVERSOCKET.iter().map(|(n, cls)| Alt::new(vec![cond!("Sockets", ">=", *n), cond!("Class", "==", ..*cls), no(l!("Corrupted"))], op([240, 0, 0]))).collect(),
        Look::L6 => one(cond!("LinkedSockets", ">=", "6"), [130, 235, 130]),
        Look::Cruc => one(yes(l!("HasCruciblePassiveTree")), [255, 110, 60]),
        Look::Strand => one(cond!("MemoryStrands", ">=", "70"), [120, 230, 230]),
        Look::L5 => one(cond!("LinkedSockets", "", "5"), [0, 240, 190]),
        Look::Fated => one(yes(l!("Fated")), [255, 205, 130]),
        Look::Mirr => one(yes(l!("Mirrored")), [160, 200, 255]),
        Look::Tier => [(2, [90, 80, 30]), (3, [150, 130, 40]), (4, [210, 180, 50]), (5, [255, 215, 0])]
            .into_iter()
            .map(|(n, rgb): (i64, _)| Alt::new(vec![cond!("UnidentifiedItemTier", ">=", n)], op(rgb)))
            .collect(),
        Look::I86 => vec![Alt::new(vec![cond!("Rarity", "", "Rare"), cond!("ItemLevel", ">=", ilvl(cx).i86)], op([190, 255, 0]))],
        Look::Corr => one(yes(l!("Corrupted")), if ch == Channel::Border { [210, 40, 40] } else { [90, 0, 0] }),
        Look::Exotop => {
            let names = named(X1);
            let rgb = if ch == Channel::Bg { [255, 255, 255] } else { EXOTIC1 };
            if names.is_empty() { vec![] } else { one(cond!("BaseType", "==", ..names), rgb) }
        }
        Look::Exotic => [(X2, EXOTIC2), (X1, EXOTIC1)].into_iter().filter_map(|(r, rgb)| {
            let names = named(r);
            (!names.is_empty()).then(|| Alt::new(vec![cond!("BaseType", "==", ..names)], op(rgb)))
        }).collect(),
        Look::Rarity => {
            let mut out = Vec::new();
            for (r, text, bg) in RARITIES {
                let is = || Cond::new(l!("Rarity"), l!(""), [r.clone()]);
                if ch != Channel::Text {
                    out.push(Alt::new(vec![is()], if ch == Channel::Bg { bg } else { text }));
                    continue;
                }
                let tints = crate::tables::get(t::RANK_TINT, &r).unwrap();
                let tint = |k: Wk| op(crate::tables::get(tints, k.as_str()).unwrap().map(|n| n as i64));
                out.push(Alt::new(vec![is()], tint(R0)));
                for k in [Rj, R3, R2, R1] {
                    let names = if ranked { named(k) } else { vec![] };
                    if !names.is_empty() {
                        out.push(Alt::new(vec![is(), cond!("BaseType", "==", ..names)], tint(k)));
                    }
                }
            }
            out
        }
        Look::Score => Vec::new(),
    }
}

// ---- what a rule already says about a mark --------------------------------------

fn is_eq(op: &str) -> bool {
    matches!(op, "" | "=" | "==")
}
fn n(v: &Str) -> f64 {
    js::number(v)
}
fn implies(r: &Cond, x: &Cond, has: &dyn Fn(&Str) -> bool) -> bool {
    if is_eq(&r.op) && is_eq(&x.op) {
        return r.values.iter().all(has);
    }
    if x.op == ">=" {
        let at = n(&x.values[0]);
        if r.op == ">=" {
            return n(&r.values[0]) >= at;
        }
        if is_eq(&r.op) {
            return r.values.iter().all(|v| n(v) >= at);
        }
    }
    false
}
fn clashes(r: &Cond, x: &Cond, has: &dyn Fn(&Str) -> bool) -> bool {
    if is_eq(&r.op) && is_eq(&x.op) {
        return !r.values.iter().any(has);
    }
    if x.op == ">=" && is_eq(&r.op) {
        let at = n(&x.values[0]);
        return r.values.iter().all(|v| n(v) < at);
    }
    if is_eq(&x.op) && r.op == ">=" {
        let at = n(&r.values[0]);
        return x.values.iter().all(|v| n(v) < at);
    }
    false
}
/// Whether a rule's items always have a mark, never, or it depends (None).
fn know<'a>(rule: impl Iterator<Item = &'a Cond> + Clone, alt: &Alt) -> Option<bool> {
    let mut all = true;
    for (x, set) in alt.conds.iter().zip(&alt.sets) {
        let has = |v: &Str| set.as_ref().map_or_else(|| x.values.contains(v), |s| s.contains(v));
        let mut implied = false;
        for r in rule.clone().filter(|r| r.key == x.key) {
            if clashes(r, x, &has) {
                return Some(false);
            }
            implied = implied || implies(r, x, &has);
        }
        all &= implied;
    }
    all.then_some(true)
}

// ---- compiling ------------------------------------------------------------------

#[derive(Clone)]
struct Opt {
    mask: u32,
    conds: Vec<Cond>,
    factor: f64,
}
/// Best values first: "at least the k-th" for each prefix that's in order.
fn cumulative(factors: &[f64], cond: impl Fn(usize) -> Cond) -> Vec<Opt> {
    let mut order: Vec<usize> = (0..factors.len()).collect();
    order.sort_by(|a, b| factors[*b].total_cmp(&factors[*a]).then(a.cmp(b)));
    let mut out = Vec::new();
    let mut mask = 0;
    for (k, i) in order.iter().enumerate() {
        mask |= 1 << i;
        if k == order.len() - 1 {
            out.push(Opt { mask, conds: vec![], factor: factors[*i] });
        } else if order[..=k].iter().all(|x| *x <= k) {
            out.push(Opt { mask, conds: vec![cond(k)], factor: factors[*i] });
        }
    }
    out
}

#[derive(Clone, Copy, PartialEq)]
enum Tiers {
    Rare,
    Magic,
}
impl Tiers {
    fn keys(self) -> [Wk; 5] {
        match self {
            Tiers::Rare => [T5, T4, T3, T2, T1],
            Tiers::Magic => [Mt5, Mt4, Mt3, Mt2, Mt1],
        }
    }
}
struct Dims {
    opts: Vec<Vec<Opt>>,
    full: Vec<u32>,
    lo: Vec<f64>,
    hi: Vec<f64>,
}
#[derive(Clone)]
struct Part {
    conds: Vec<Cond>,
    factor: f64,
    note: String,
    tiers: Option<(Tiers, bool)>,
}
#[derive(Clone)]
struct Split {
    parts: Vec<Part>,
    rest: bool,
}
fn part(conds: Vec<Cond>, factor: f64, note: &str) -> Part {
    Part { conds, factor, note: note.to_string(), tiers: None }
}
fn notes(keys: &[Wk]) -> String {
    keys.iter().map(|k| k.note()).collect::<Vec<_>>().join(", ")
}
fn joined(list: &[&str]) -> String {
    list.iter().copied().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ")
}

fn splits(cx: &Ctx, bases: &[BaseRow], m: &Mult) -> [Split; 4] {
    let own = |keys: &[Wk]| keys.iter().fold(1.0, |p, k| p * m[*k]);
    struct Group {
        keys: Vec<Wk>,
        names: Vec<Str>,
        extra: f64,
    }
    let mut groups: Vec<Group> = Vec::new();
    for b in bases {
        let keys = base_terms(b);
        match groups.iter_mut().find(|g| g.keys == keys && g.extra == b.extra) {
            Some(g) => g.names.push(b.name.clone()),
            None => groups.push(Group { keys, names: vec![b.name.clone()], extra: b.extra }),
        }
    }
    let mut by_factor: Vec<(f64, Group)> = Vec::new();
    for g in groups {
        let f = own(&g.keys) * extra_mult(g.extra);
        match by_factor.iter_mut().find(|x| x.0 == f) {
            Some(into) => into.1.names.extend(g.names),
            None => by_factor.push((f, g)),
        }
    }
    let plain = own(&[R0]);
    by_factor.retain(|x| x.0 != plain);
    by_factor.sort_by(|a, b| b.0.total_cmp(&a.0));
    let tiered = |conds: Vec<Cond>, factor: f64, note: &str, tiers: Tiers| Part { tiers: Some((tiers, false)), ..part(conds, factor, note) };
    let mut rarity = vec![tiered(vec![cond!("Rarity", "", "Rare"), no(l!("Identified"))], m[Wr], "", Tiers::Rare)];
    if m[Wm] == m[Wn] {
        rarity.push(tiered(vec![cond!("Rarity", "", "Normal", "Magic")], m[Wm], "white or magic", Tiers::Magic));
    } else {
        rarity.push(tiered(vec![cond!("Rarity", "", "Magic")], m[Wm], "magic", Tiers::Magic));
        rarity.push(tiered(vec![cond!("Rarity", "", "Normal")], m[Wn], "white", Tiers::Magic));
    }
    let corrupted = || yes(l!("Corrupted"));
    let mut corruption = if cx.poe2() {
        vec![part(vec![corrupted(), yes(l!("TwiceCorrupted"))], m[Dc], "double corrupted"), part(vec![corrupted(), no(l!("TwiceCorrupted"))], m[Cp], "plain corrupted")]
    } else {
        vec![
            part(vec![corrupted(), cond!("CorruptedMods", ">=", "2")], m[Dc], "double corrupted"),
            part(vec![corrupted(), cond!("CorruptedMods", "", "1")], m[Ci], "corrupted implicit"),
            part(vec![corrupted(), cond!("CorruptedMods", "", "0")], m[Cp], "plain corrupted"),
        ]
    };
    corruption.push(part(vec![no(l!("Corrupted"))], 1.0, ""));
    let mut ranked: Vec<Part> = by_factor.into_iter().map(|(f, g)| {
        let extra = if g.extra == 0.0 { String::new() } else { extra_note(g.extra) };
        part(vec![cond!("BaseType", "==", ..g.names)], f, &joined(&[&notes(&g.keys), &extra]))
    }).collect();
    ranked.push(part(vec![], plain, ""));
    [
        Split { parts: rarity, rest: false },
        Split { parts: vec![part(vec![yes(l!("Mirrored"))], m[Mirr], "mirrored"), part(vec![no(l!("Mirrored"))], 1.0, "")], rest: false },
        Split { parts: corruption, rest: false },
        Split { parts: ranked, rest: true },
    ]
}

/// A rule set being written.
struct Build<'a> {
    cx: &'a Ctx<'a>,
    w: &'a Weights,
    m: Mult,
    base: Vec<Cond>,
    loud: [f64; 3],
    looks: [Vec<Look>; 3],
    alts: HashMap<(Look, Channel, bool), Rc<Vec<Alt>>>,
    named: HashMap<Wk, Vec<Str>>,
    pins: Vec<(Option<Wk>, Vec<Cond>, String)>,
    bare: Vec<Wk>,
    out: Vec<Block>,
}
struct Variant {
    conds: Vec<Cond>,
    acts: Vec<Action>,
    top: bool,
}

impl Build<'_> {
    fn at(&self, step: Step) -> f64 {
        reached(if step == 1 { self.w.need } else { self.loud[step as usize - 2] })
    }
    /// The steps some weight can land on: one whose line is the next one's is empty.
    fn steps(&self) -> Vec<(Step, f64)> {
        [4, 3, 2, 1].into_iter().filter(|s| *s == 4 || self.at(*s) != self.at(s + 1)).map(|s| (s, self.at(s))).collect()
    }
    fn alts(&mut self, k: Look, ch: Channel, ranked: bool) -> Rc<Vec<Alt>> {
        let (cx, named) = (self.cx, &self.named);
        self.alts.entry((k, ch, ranked)).or_insert_with(|| Rc::new(look_alts(cx, k, ch, &|r| named.get(&r).cloned().unwrap_or_default(), ranked))).clone()
    }
    fn variants(&mut self, conds: Vec<Cond>, step: Step, chans: &[Channel]) -> Vec<Variant> {
        let Some((ch, more)) = chans.split_first() else { return vec![Variant { conds, acts: vec![], top: false }] };
        let list: Vec<Look> = self.looks[*ch as usize].iter().copied().take_while(|k| *k != Look::Score).collect();
        let mut out = Vec::new();
        let tail = |me: &mut Self, conds: Vec<Cond>, rgb: Rgba, top: bool| {
            let mut v = me.variants(conds, step, more);
            for x in &mut v {
                x.acts.insert(0, paint(*ch, rgb));
                x.top |= top;
            }
            v
        };
        for k in list {
            for alt in self.alts(k, *ch, false).iter().rev() {
                match know(self.base.iter().chain(&conds), alt) {
                    Some(false) => {}
                    Some(true) => {
                        out.extend(tail(self, conds, alt.rgb, k == Look::Exotop));
                        return out;
                    }
                    None => {
                        let with = conds.iter().chain(&alt.conds).cloned().collect();
                        out.extend(tail(self, with, alt.rgb, k == Look::Exotop));
                    }
                }
            }
        }
        out.extend(tail(self, conds, step_paint(*ch, step).unwrap(), false));
        out
    }
    fn emit(&mut self, conds: Vec<Cond>, step: Step, note: &str) {
        let chans: Vec<Channel> = Channel::ALL.iter().copied().filter(|c| self.looks[*c as usize].contains(&Look::Score) && step_paint(*c, step).is_some()).collect();
        let list = if step == 0 { vec![Variant { conds, acts: vec![], top: false }] } else { self.variants(conds, step, &chans) };
        for v in list {
            let listed = v.conds.iter().any(|x| x.key == "BaseType" || x.key == "Class");
            let mut all: Vec<Cond> = self.base.iter().filter(|x| !(listed && x.key == "Class")).cloned().collect();
            all.extend(v.conds);
            let mut acts = v.acts;
            acts.extend(if v.top { top_actions(step) } else { step_actions(step) });
            let comment = format!("$type->{TYPE} $tier->s{step} woke: rare weights, {}{}{note}", STEP_NOTES[step as usize], if note.is_empty() { "" } else { ": " });
            self.push(step > 0, Str::from(comment), Str::from(format!("s{step}")), all, acts);
        }
    }
    fn push(&mut self, show: bool, comment: Str, tier: Str, conds: Vec<Cond>, acts: Vec<Action>) {
        let b = Block::made(if show { Visibility::Show } else { Visibility::Hide }, comment, l!("woke->weights"), tier, conds, acts);
        self.out.push(Block { section: SECTION, ..b });
    }

    fn dims(&self, tiers: Tiers, no_tier: bool) -> Dims {
        let m = &self.m;
        let keys = tiers.keys();
        let craft = if tiers == Tiers::Magic { m[W86] } else { 1.0 };
        let iv = ilvl(self.cx);
        let mut opts = Vec::new();
        if !no_tier {
            opts.push(cumulative(&keys.map(|k| m[k]), |k| cond!("UnidentifiedItemTier", ">=", 5 - k as i64)));
        }
        let from = [iv.i86, iv.i83, iv.i75, iv.i68];
        opts.push(cumulative(&[m[I86] * craft, m[I83] * 1.0, m[I75] * 1.0, m[I68] * 1.0], |k| cond!("ItemLevel", ">=", from[k])));
        let t1 = if no_tier { m[keys[4]] } else { 1.0 };
        let mut lo = vec![t1; opts.len() + 1];
        let mut hi = lo.clone();
        for i in (0..opts.len()).rev() {
            lo[i] = lo[i + 1] * opts[i].iter().map(|o| o.factor).fold(f64::INFINITY, f64::min);
            hi[i] = hi[i + 1] * opts[i].iter().map(|o| o.factor).fold(f64::NEG_INFINITY, f64::max);
        }
        Dims { full: opts.iter().map(|o| o.last().unwrap().mask).collect(), opts, lo, hi }
    }

    /// Every way a prefix of conditions reaches each step, loosest first.
    fn part(&mut self, prefix: &[Cond], start: f64, note: &str, d: &Dims) {
        if start * d.hi[0] < self.at(1) {
            return;
        }
        struct Rule {
            masks: Vec<u32>,
            conds: Vec<Cond>,
        }
        fn walk(d: &Dims, at: f64, i: usize, weight: f64, picked: &mut Vec<usize>, rules: &mut Vec<Rule>) {
            if weight * d.hi[i] < at {
                return;
            }
            if weight * d.lo[i] >= at {
                for j in 0..i {
                    let o = &d.opts[j][picked[j]];
                    let looser = d.opts[j][picked[j] + 1..].iter().find(|x| x.mask & o.mask == o.mask);
                    if looser.is_some_and(|x| weight / o.factor * x.factor * d.lo[i] >= at) {
                        return;
                    }
                }
                rules.push(Rule {
                    masks: picked.iter().enumerate().map(|(j, k)| d.opts[j][*k].mask).chain(d.full[i..].iter().copied()).collect(),
                    conds: picked.iter().enumerate().flat_map(|(j, k)| d.opts[j][*k].conds.iter().cloned()).collect(),
                });
                return;
            }
            for k in (0..d.opts[i].len()).rev() {
                let f = d.opts[i][k].factor;
                if weight * f * d.hi[i + 1] < at {
                    continue;
                }
                picked.push(k);
                walk(d, at, i + 1, weight * f, picked, rules);
                picked.pop();
            }
        }
        for (step, at) in self.steps() {
            let mut rules = Vec::new();
            walk(d, at, 0, start, &mut Vec::new(), &mut rules);
            rules.sort_by_key(|r| std::cmp::Reverse(r.masks.iter().map(|x| x.count_ones()).sum::<u32>()));
            let mut kept: Vec<Rule> = Vec::new();
            for r in rules {
                if !kept.iter().any(|k| k.masks.iter().zip(&r.masks).all(|(x, y)| x & y == *y)) {
                    kept.push(r);
                }
            }
            for r in kept {
                self.emit(prefix.iter().cloned().chain(r.conds).collect(), step, note);
            }
        }
    }

    /// Hides what's left of a prefix, the pinned marks shown small first.
    fn hide(&mut self, pre: &[Cond], note: &str) {
        let has = |key: &str, v: &str| pre.iter().any(|x| x.key == key && x.values[0] == v);
        let plain = has("Corrupted", "False") && has("Mirrored", "False") && !has("Identified", "True");
        for i in 0..self.pins.len() {
            let (k, conds, label) = &self.pins[i];
            if plain && k.is_some_and(|k| self.bare.contains(&k)) {
                continue;
            }
            let Some(conds) = join_conds(pre, conds) else { continue };
            let label = format!("{note}{}always: {label}", if note.is_empty() { "" } else { ", " });
            let same = conds == pre;
            self.emit(conds, 1, &label);
            if same {
                return;
            }
        }
        self.emit(pre.to_vec(), 0, note);
    }

    fn walk(&mut self, list: &[Split], prefix: &[Cond], start: f64, note: &[&str], dims: &Dims) {
        let Some((sp, more)) = list.split_first() else {
            self.part(prefix, start, &joined(note), dims);
            return;
        };
        let rest = sp.parts.last().unwrap().factor;
        for (k, p) in sp.parts.iter().enumerate() {
            let pre: Vec<Cond> = prefix.iter().chain(&p.conds).cloned().collect();
            let note: Vec<&str> = note.iter().copied().chain([p.note.as_str()]).collect();
            match p.tiers {
                Some((tiers, no_tier)) => self.walk(more, &pre, start * p.factor, &note, &self.dims(tiers, no_tier)),
                None => self.walk(more, &pre, start * p.factor, &note, dims),
            }
            if sp.rest && k < sp.parts.len() - 1 && p.factor < rest {
                self.hide(&pre, &joined(&note));
            }
        }
    }

    /// Colours a channel by its marks alone, for the channels the step doesn't own.
    fn decorations(&mut self, ids: bool) {
        for ch in Channel::ALL.iter().copied() {
            let list = self.looks[ch as usize].clone();
            if list.contains(&Look::Score) && (1..=4).all(|s| step_paint(ch, s).is_some()) {
                continue;
            }
            for k in list.into_iter().rev().filter(|k| *k != Look::Score) {
                for alt in self.alts(k, ch, true).iter() {
                    for scope in scopes(ids) {
                        if know(self.base.iter().chain(&scope), alt) == Some(false) {
                            continue;
                        }
                        let conds = self.base.iter().chain(&scope).chain(&alt.conds).cloned().collect();
                        let channel = if ch == Channel::Bg { "background" } else { ch.as_str() };
                        let comment = format!("$type->{TYPE} $tier->deco woke: rare weights, {channel} for {}", k.label().to_lowercase());
                        self.push(true, Str::from(comment), l!("deco"), conds, vec![paint(ch, alt.rgb)]);
                        self.out.last_mut().unwrap().goes_on = true;
                    }
                }
            }
        }
    }

    /// Identified rares: the base, the mods that count and one mark.
    fn identified_rares(&mut self, bases: &[BaseRow], ids: &[IdGroup], ups: &[(Wk, Vec<Cond>)]) {
        let m = self.m;
        let pts_of = |x: f64| if x > 0.0 { pts(x) } else { f64::NEG_INFINITY };
        let idc = vec![cond!("Rarity", "", "Rare"), yes(l!("Identified"))];
        let mut marks: Vec<(Vec<Cond>, f64, String)> = ups
            .iter()
            .map(|(k, y)| (y.iter().cloned().chain([no(l!("Corrupted")), no(l!("Mirrored"))]).collect(), pts_of(m[*k]), k.note()))
            .collect();
        marks.push((vec![], 0.0, String::new()));
        let mut by: Vec<(f64, Vec<Str>, Vec<String>)> = Vec::new();
        for r in RANKS {
            for b in bases.iter().filter(|b| b.rank == r) {
                let f = m[r] * extra_mult(b.extra);
                if f == m[R0] {
                    continue;
                }
                let note = if b.extra == 0.0 { r.note() } else { format!("{} {}", r.note(), extra_note(b.extra)) };
                match by.iter_mut().find(|x| x.0 == f) {
                    Some(g) => {
                        g.1.push(b.name.clone());
                        if !g.2.contains(&note) {
                            g.2.push(note);
                        }
                    }
                    None => by.push((f, vec![b.name.clone()], vec![note])),
                }
            }
        }
        by.sort_by(|a, b| b.0.total_cmp(&a.0));
        let class: HashMap<&Str, &Str> = bases.iter().map(|b| (&b.name, &b.class)).collect();
        // A group's bases of some classes: None when it has none, empty when it's every base.
        let in_classes = |names: &[Str], classes: &[Str]| -> Option<Vec<Cond>> {
            if names.is_empty() {
                return Some(vec![]);
            }
            let left: Vec<Str> = names.iter().filter(|n| class.get(n).is_some_and(|c| classes.contains(c))).cloned().collect();
            (!left.is_empty()).then(|| vec![cond!("BaseType", "==", ..left)])
        };
        let rules = |me: &mut Self, names: &[Str], gpts: f64, gnote: &str| {
            let mut done = vec![false; marks.len()];
            let group: Vec<Cond> = if names.is_empty() { vec![] } else { vec![cond!("BaseType", "==", ..names)] };
            for (step, at) in me.steps() {
                for (i, (mark, mpts, mnote)) in marks.iter().enumerate() {
                    if done[i] {
                        continue;
                    }
                    let need = pts_of(at) - pts_of(m[Idr]) - gpts - mpts;
                    let note = joined(&["identified rare", gnote, mnote]);
                    if need <= 1e-9 {
                        me.emit(idc.iter().chain(&group).chain(mark).cloned().collect(), step, &note);
                        done[i] = true;
                        continue;
                    }
                    if *mpts != 0.0 {
                        continue;
                    }
                    for g in ids {
                        let Some(gc) = in_classes(names, &g.classes) else { continue };
                        let levels: Vec<f64> = g.levels.iter().map(|x| x.pts).collect();
                        for counts in minimal_counts(&levels, need, 6) {
                            let n = counts[counts.len() - 1];
                            let mut c = idc.clone();
                            c.push(cond!("Class", "==", ..&g.classes));
                            c.extend(gc.iter().chain(mark).cloned());
                            c.extend(count_conds(&g.levels, &counts));
                            me.emit(c, step, &format!("{note}, {n} mod{}", if n == 1 { "" } else { "s" }));
                        }
                    }
                }
            }
            if !me.w.always.contains(&Ig1) || me.off(Ig1) {
                return;
            }
            for g in ids {
                let k = me.great(g);
                if let Some(gc) = in_classes(names, &g.classes).filter(|_| k > 0) {
                    let mut c = idc.clone();
                    c.push(cond!("Class", "==", ..&g.classes));
                    c.extend(gc);
                    c.extend(count_conds(&g.levels[..k], &one_of(k)));
                    me.emit(c, 1, "identified rare, always: great mod");
                }
            }
        };
        let plain = m[R0];
        for (f, names, said) in by.iter().filter(|p| p.0 > plain) {
            rules(self, names, pts_of(*f), &said.join(", "));
        }
        for (f, names, said) in by.iter().filter(|p| p.0 < plain) {
            let said = said.join(", ");
            rules(self, names, pts_of(*f), &said);
            let pre: Vec<Cond> = idc.iter().cloned().chain([cond!("BaseType", "==", ..names)]).collect();
            self.hide(&pre, &format!("identified rare, {said}"));
        }
        rules(self, &[], pts_of(plain), "");
    }
    fn off(&self, k: Wk) -> bool {
        off_in(self.cx, self.w, k)
    }
    /// How many of a group's levels are great mods.
    fn great(&self, g: &IdGroup) -> usize {
        let at = if self.m[Ig1] > 0.0 { pts(self.m[Ig1]) } else { f64::NEG_INFINITY };
        g.levels.iter().filter(|x| x.pts >= at - 1e-6).count()
    }

    fn identified_magic(&mut self, ids: &[IdGroup]) {
        let m = self.m;
        let pts_of = |x: f64| if x > 0.0 { pts(x) } else { f64::NEG_INFINITY };
        let unmarked = unmarked(&m);
        for g in ids {
            let levels: Vec<f64> = g.levels.iter().map(|x| x.pts).collect();
            let mut pre = vec![cond!("Rarity", "", "Magic"), yes(l!("Identified")), cond!("Class", "==", ..&g.classes)];
            pre.extend(unmarked.iter().cloned());
            for (step, at) in self.steps() {
                let need = (pts_of(at) - pts_of(m[Idm])).max(1e-3);
                for counts in minimal_counts(&levels, need, 2) {
                    let n = counts[counts.len() - 1];
                    if n == 0 {
                        continue;
                    }
                    let mut c = pre.clone();
                    if m[W86] > 1.0 {
                        c.push(cond!("ItemLevel", "<", ilvl(self.cx).i86));
                    }
                    c.extend(count_conds(&g.levels, &counts));
                    self.emit(c, step, &format!("identified magic, {n} mod{}", if n == 1 { "" } else { "s" }));
                }
            }
            let k = self.great(g);
            if self.w.always.contains(&Ig1) && !self.off(Ig1) && k > 0 {
                let mut c = pre;
                c.extend(count_conds(&g.levels[..k], &one_of(k)));
                self.emit(c, 1, "identified magic, always: great mod");
            }
        }
    }
}
fn one_of(k: usize) -> Vec<usize> {
    (0..k).map(|j| (j == k - 1) as usize).collect()
}
fn scopes(ids: bool) -> Vec<Vec<Cond>> {
    let mut v = vec![vec![cond!("Rarity", "", "Rare"), no(l!("Identified"))], vec![cond!("Rarity", "", "Normal", "Magic")]];
    if ids {
        v.push(vec![cond!("Rarity", "", "Rare"), yes(l!("Identified"))]);
    }
    v
}

fn pin_conds(cx: &Ctx, k: Wk, named: &HashMap<Wk, Vec<Str>>) -> Vec<Vec<Cond>> {
    let corrupted = || yes(l!("Corrupted"));
    match k {
        X1 | X2 | R1 | R2 | R3 => named.get(&k).filter(|n| !n.is_empty()).map(|n| vec![cond!("BaseType", "==", ..n)]).into_iter().collect(),
        W86 => vec![vec![cond!("Rarity", "", "Normal", "Magic"), cond!("ItemLevel", ">=", ilvl(cx).i86)]],
        Dc if cx.poe2() => vec![vec![corrupted(), yes(l!("TwiceCorrupted"))]],
        Cp if cx.poe2() => vec![vec![corrupted(), no(l!("TwiceCorrupted"))]],
        Dc => vec![vec![corrupted(), cond!("CorruptedMods", ">=", "2")]],
        Ci => vec![vec![corrupted(), cond!("CorruptedMods", "", "1")]],
        Cp => vec![vec![corrupted(), cond!("CorruptedMods", "", "0")]],
        Mirr => vec![vec![yes(l!("Mirrored"))]],
        _ => marks()
            .into_iter()
            .filter(|x| x.0 == k)
            .map(|(_, mut y)| {
                if k == Xsock {
                    y.push(no(l!("Corrupted")));
                }
                y
            })
            .collect(),
    }
}

/// `w` is as one level builds it (weight_settings::with_line).
pub fn compile(cx: &Ctx, w: &Weights, bases: &[BaseRow], ids: &[IdGroup]) -> Vec<Block> {
    let m = live_mult(cx, w);
    let mut named: HashMap<Wk, Vec<Str>> = HashMap::new();
    for r in RANKS {
        named.insert(r, bases.iter().filter(|b| b.rank == r).map(|b| b.name.clone()).collect());
    }
    let pinned = pinned(cx, w, &m);
    let mut pins: Vec<(Option<Wk>, Vec<Cond>, String)> = Vec::new();
    for k in &pinned {
        pins.extend(pin_conds(cx, *k, &named).into_iter().map(|c| (Some(*k), c, score::label(cx, *k).to_lowercase())));
    }
    let of_mode = |mode: BaseMode| -> Vec<Str> { w.bases.iter().filter(|b| b.1 == mode).map(|b| b.0.clone()).collect() };
    let always = of_mode(BaseMode::Always);
    if !always.is_empty() {
        pins.push((None, vec![cond!("Rarity", "", "Rare"), cond!("BaseType", "==", ..always)], "this base".into()));
    }
    let until = |at: f64| w.level.is_some_and(|l| l as f64 <= at);
    if until(cx.tuning.socket6_until) {
        pins.push((None, vec![cond!("Sockets", ">=", "6")], "6 sockets".into()));
    }
    if until(rare_kept_until(cx)) {
        pins.push((None, vec![cond!("Rarity", "", "Rare")], "every rare at this Strictness".into()));
    }
    if until(cx.tuning.tier_kept_until) {
        pins.push((None, vec![cond!("Rarity", "", "Rare"), cond!("UnidentifiedItemTier", ">=", "3")], "rare of drop tier 3+".into()));
        pins.push((None, vec![cond!("Rarity", "", "Magic"), cond!("UnidentifiedItemTier", ">=", "4")], "magic of drop tier 4+".into()));
    }
    if w.level == Some(0) && cx.tuning.soft_shows_all {
        pins.push((None, vec![cond!("Rarity", "", "Normal", "Magic")], "white and magic at Soft".into()));
    }
    let looks = [&w.look.border, &w.look.bg, &w.look.text].map(|l| std::iter::once(Look::Exotop).chain(l.iter().copied()).collect());
    let mut b = Build {
        cx,
        w,
        m,
        base: vec![cond!("Rarity", "", "Normal", "Magic", "Rare"), cond!("ItemLevel", ">=", ilvl(cx).i68), cond!("Class", "==", ..gear_classes(cx))],
        loud: loud_at(w.need, &w.loud),
        looks,
        alts: HashMap::new(),
        named,
        pins,
        bare: Vec::new(),
        out: Vec::new(),
    };
    b.decorations(!ids.is_empty());
    let up = up_marks(&m);
    let mut ups: Vec<(Wk, Vec<Cond>)> = marks().into_iter().filter(|x| up.contains(&x.0)).collect();
    ups.sort_by(|p, q| m[q.0].total_cmp(&m[p.0]));
    let never = of_mode(BaseMode::Never);
    if !never.is_empty() {
        b.emit(vec![cond!("Rarity", "", "Normal", "Magic", "Rare"), cond!("BaseType", "==", ..never)], 0, "never: these bases");
    }
    let off = of_mode(BaseMode::Off);
    if !off.is_empty() {
        b.emit(vec![cond!("Rarity", "", "Rare"), cond!("BaseType", "==", ..off)], 0, "always hide: these bases");
    }
    if !ids.is_empty() {
        b.identified_rares(bases, ids, &ups);
    }
    b.identified_magic(ids);

    let ss = splits(cx, bases, &m);
    let rare = b.dims(Tiers::Rare, false);
    let clean = || [no(l!("Corrupted")), no(l!("Mirrored"))];
    for (i, (k, y)) in ups.iter().enumerate() {
        let pre: Vec<Cond> = y.iter().cloned().chain(clean()).collect();
        let note = k.note();
        b.walk(&[ss[0].clone(), ss[3].clone()], &pre, m[*k], &[&note], &rare);
        let last = ups.get(i + 1).is_none_or(|next| next.0 != *k);
        let mine: Vec<Vec<Cond>> = marks().into_iter().filter(|z| z.0 == *k).map(|z| z.1.into_iter().chain(clean()).collect()).collect();
        if pinned.contains(k) && last {
            for y in &mine {
                for p in &ss[0].parts {
                    let label = format!("{}{}always: {note}", p.note, if p.note.is_empty() { "" } else { ", " });
                    b.emit(y.iter().chain(&p.conds).cloned().collect(), 1, &label);
                }
            }
            b.bare.push(*k);
        }
        if m[*k] < m[Wc] && last {
            for y in mine {
                let pre: Vec<Cond> = y.into_iter().chain([cond!("Rarity", "", "Normal")]).collect();
                b.hide(&pre, &format!("{note}, white"));
            }
        }
    }
    let magic = Part { tiers: Some((Tiers::Magic, false)), ..part(vec![cond!("Rarity", "", "Magic")], m[Wm], "magic") };
    let white = Part { tiers: Some((Tiers::Magic, true)), ..part(vec![cond!("Rarity", "", "Normal")], m[Wn], "white") };
    let first = Split { parts: vec![ss[0].parts[0].clone(), magic], rest: false };
    b.walk(&[&[first], &ss[1..]].concat(), &[], 1.0, &[], &rare);
    // Plain white bases, worth less as crafting bases.
    let mut craft = m;
    for k in [R0, R1, R2, R3, Rj] {
        craft[k] = m[k] * m[Wc];
    }
    let craft = splits(cx, bases, &craft);
    b.walk(&[&[Split { parts: vec![white], rest: false }], &craft[1..]].concat(), &[], 1.0, &[], &rare);
    for scope in scopes(!ids.is_empty()) {
        b.hide(&scope, "the rest");
    }
    b.out
}

const NUMERIC: [&str; 8] = ["LinkedSockets", "ItemLevel", "Quality", "MemoryStrands", "CorruptedMods", "AreaLevel", "HasSearingExarchImplicit", "HasEaterOfWorldsImplicit"];

/// Both sets of conditions at once, or None when nothing can meet both.
pub fn join_conds(pre: &[Cond], add: &[Cond]) -> Option<Vec<Cond>> {
    let mut out = pre.to_vec();
    for a in add {
        let same = |x: &&Cond| x.key == a.key;
        if (a.key == "BaseType" && a.op == "==") || (a.key == "Rarity" && a.op.is_empty()) {
            let mut had = false;
            for x in out.iter_mut().filter(|x| x.key == a.key && x.op == a.op) {
                had = true;
                x.values.retain(|v| a.values.contains(v));
                if x.values.is_empty() {
                    return None;
                }
            }
            if had {
                continue;
            }
        } else if NUMERIC.contains(&a.key.as_str()) {
            let (mut lo, mut hi) = (f64::NEG_INFINITY, f64::INFINITY);
            for x in out.iter().filter(same).chain([a]) {
                let v = n(&x.values[0]);
                match x.op.as_str() {
                    ">=" => lo = lo.max(v),
                    ">" => lo = lo.max(v + 1.0),
                    "<=" => hi = hi.min(v),
                    "<" => hi = hi.min(v - 1.0),
                    _ => {
                        lo = lo.max(v);
                        hi = hi.min(v);
                    }
                }
            }
            if lo > hi {
                return None;
            }
        } else if a.values.len() == 1 && (a.values[0] == "True" || a.values[0] == "False") {
            if out.iter().filter(same).any(|x| x.values.len() == 1 && x.values[0] != a.values[0]) {
                return None;
            }
            if out.iter().filter(same).any(|x| x.values[0] == a.values[0]) {
                continue;
            }
        } else if a.key == "HasInfluence" {
            let none = |x: &Cond| x.values.len() == 1 && x.values[0] == "None";
            if out.iter().filter(same).any(|x| none(x) != none(a)) {
                return None;
            }
        }
        out.push(a.clone());
    }
    Some(out)
}

/// Puts the weights' rules on top of the file.
pub fn apply(cx: &Ctx, doc: &mut Doc, w: &Weights, ids: &[IdGroup]) {
    let bases = base_rows(cx, w);
    if w.on && !bases.is_empty() {
        doc.insert_top(compile(cx, w, &bases, ids));
    }
}
/// The lowest item level the weights score from.
pub fn first_ilvl(cx: &Ctx) -> f64 {
    ilvl(cx).i68 as f64
}
