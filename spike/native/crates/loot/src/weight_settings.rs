//! The rare weights' settings: defaults, the Strictness ladder and reading a
//! saved config (weight-settings.ts).

use crate::tuning::{Game, Rung};
use crate::{Ctx, Str, js, words};
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};
use serde_json::Value;

pub const TYPE: &str = "woke->weights";

words! {
    /// One line of the weights editor.
    pub enum Wk {
        X1 "x1",
        X2 "x2",
        R1 "r1",
        R2 "r2",
        R3 "r3",
        R0 "r0",
        Rj "rj",
        Wr "wr",
        Wm "wm",
        Wn "wn",
        Wc "wc",
        W86 "w86",
        T1 "t1",
        T2 "t2",
        T3 "t3",
        T4 "t4",
        T5 "t5",
        Mt1 "mt1",
        Mt2 "mt2",
        Mt3 "mt3",
        Mt4 "mt4",
        Mt5 "mt5",
        I68 "i68",
        I75 "i75",
        I83 "i83",
        I86 "i86",
        Infl "infl",
        Eld "eld",
        Q21 "q21",
        Q22 "q22",
        Q23 "q23",
        Q24 "q24",
        Q25 "q25",
        Q26 "q26",
        Q27 "q27",
        Q28 "q28",
        Q29 "q29",
        Q30 "q30",
        Fract "fract",
        Synth "synth",
        Fated "fated",
        Abyss "abyss",
        Strand "strand",
        Ench "ench",
        Xsock "xsock",
        Cruc "cruc",
        Mirr "mirr",
        L4 "l4",
        L5 "l5",
        L6 "l6",
        Rgb "rgb",
        Cp "cp",
        Ci "ci",
        Dc "dc",
        Big "big",
        Tiny "tiny",
        Old "old",
        Ig1 "ig1",
        Ig2 "ig2",
        Ig3 "ig3",
        Idr "idr",
        Idm "idm",
    }
}
const N: usize = 62;
/// Label and default, by key.
const ROWS: [(&str, f64); N] = [
    ("Exotic base, top", 64.0),
    ("Exotic base, other", 56.0),
    ("Rank 1", 8.0),
    ("Rank 2", 4.0),
    ("Rank 3", 2.0),
    ("No rank", 0.5),
    ("Don't care", 0.1),
    ("Rare", 1.0),
    ("Magic", 1.0),
    ("White", 1.0),
    ("Plain crafting base, white", 0.25),
    ("White or magic, ilvl 86", 1.0),
    ("Tier 1", 1.0),
    ("Tier 2", 2.0),
    ("Tier 3", 3.0),
    ("Tier 4", 6.0),
    ("Tier 5", 8.0),
    ("Tier 1", 1.0),
    ("Tier 2", 1.25),
    ("Tier 3", 1.5),
    ("Tier 4", 2.0),
    ("Tier 5", 3.0),
    ("68 to 74", 0.5),
    ("75 to 82", 0.85),
    ("83 to 85", 1.0),
    ("86", 3.0),
    ("Influenced", 2.0),
    ("Eldritch implicit", 2.0),
    ("21%", 1.0),
    ("22%", 1.4),
    ("23%", 2.0),
    ("24%", 4.0),
    ("25%", 6.0),
    ("26%", 8.0),
    ("27%", 10.5),
    ("28%", 14.0),
    ("29%", 18.0),
    ("30%+", 24.0),
    ("Fractured", 8.0),
    ("Synthesised", 8.0),
    ("Fated", 2.0),
    ("Abyssal socket", 4.0),
    ("Memory strands 70+", 3.0),
    ("Enchanted or anointed", 3.0),
    ("Extra socket", 32.0),
    ("Crucible tree", 6.0),
    ("Mirrored", 0.5),
    ("4-link", 1.0),
    ("5-link", 2.0),
    ("6-link", 32.0),
    ("Red, green and blue linked", 1.2),
    ("No corrupted implicit", 0.35),
    ("Corrupted implicit", 2.0),
    ("Double corrupted", 8.0),
    ("Large (2×3 and up)", 0.7),
    ("Tiny (1 high)", 1.4),
    ("Old armour base (drop level under 40)", 0.25),
    ("Great mod", 3.0),
    ("Good mod", 2.0),
    ("Fair mod", 1.4),
    ("Identified rare", 1.5),
    ("Identified magic", 1.5),
];

use Wk::*;

impl Wk {
    pub fn label(self) -> &'static str {
        ROWS[self as usize].0
    }
    pub fn note(self) -> String {
        self.label().to_lowercase()
    }
}

/// A factor per key.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mult([f64; N]);
impl std::ops::Index<Wk> for Mult {
    type Output = f64;
    fn index(&self, k: Wk) -> &f64 {
        &self.0[k as usize]
    }
}
impl std::ops::IndexMut<Wk> for Mult {
    fn index_mut(&mut self, k: Wk) -> &mut f64 {
        &mut self.0[k as usize]
    }
}
impl Serialize for Mult {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_map(Some(N))?;
        for k in Wk::ALL {
            m.serialize_entry(k.as_str(), &Num(self[*k]))?;
        }
        m.end()
    }
}
/// A number as JavaScript writes it: 8, not 8.0.
pub struct Num(pub f64);
impl Serialize for Num {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        if self.0 == self.0.trunc() && self.0.abs() < 1e15 { s.serialize_i64(self.0 as i64) } else { s.serialize_f64(self.0) }
    }
}
fn num<S: Serializer>(v: &f64, s: S) -> Result<S::Ok, S::Error> {
    Num(*v).serialize(s)
}
fn nums<S: Serializer>(v: &[f64], s: S) -> Result<S::Ok, S::Error> {
    s.collect_seq(v.iter().map(|n| Num(*n)))
}
/// Pairs kept in their saved order, written as an object.
pub fn pairs<S: Serializer, T: Serialize>(v: &[(Str, T)], s: S) -> Result<S::Ok, S::Error> {
    s.collect_map(v.iter().map(|(k, v)| (k, v)))
}
fn num_pairs<S: Serializer>(v: &[(Str, f64)], s: S) -> Result<S::Ok, S::Error> {
    s.collect_map(v.iter().map(|(k, v)| (k, Num(*v))))
}

words! {
    pub enum Channel { Border "border", Bg "bg", Text "text" }
}
words! {
    pub enum Look {
        Xsock "xsock", Qual "qual", Synth "synth", Fract "fract", Infl "infl", Eld "eld", Abyss "abyss", Ench "ench", L6 "l6",
        Cruc "cruc", Strand "strand", L5 "l5", Fated "fated", Mirr "mirr", Corr "corr", Tier "tier", I86 "i86", Exotic "exotic",
        Rarity "rarity", Score "score", Exotop "exotop",
    }
}
impl Look {
    pub fn label(self) -> &'static str {
        match self {
            Look::Xsock => "Extra socket",
            Look::Qual => "Over-quality",
            Look::Synth => "Synthesised",
            Look::Fract => "Fractured",
            Look::Infl => "Influenced",
            Look::Eld => "Eldritch implicit",
            Look::Abyss => "Abyssal socket",
            Look::Ench => "Enchanted",
            Look::L6 => "6-link",
            Look::Cruc => "Crucible tree",
            Look::Strand => "Memory strands 70+",
            Look::L5 => "5-link",
            Look::Fated => "Fated",
            Look::Mirr => "Mirrored",
            Look::Corr => "Corrupted",
            Look::Tier => "Drop tier",
            Look::I86 => "Item level 86",
            Look::Exotic => "Exotic base",
            Look::Rarity => "Rarity",
            Look::Score => "Score step",
            Look::Exotop => "Valuable exotic",
        }
    }
}
words! {
    pub enum BaseMode { Always "always", Off "off", Never "never" }
}
words! {
    pub enum FlaskSet { Flasks "flasks", Tinctures "tinctures", Charms "charms", LifeMana "lifemana" }
}

/// Which marks paint which channel, best first.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Looks {
    pub border: Vec<Look>,
    pub bg: Vec<Look>,
    pub text: Vec<Look>,
}
impl Looks {
    pub fn get(&self, c: Channel) -> &Vec<Look> {
        match c {
            Channel::Border => &self.border,
            Channel::Bg => &self.bg,
            Channel::Text => &self.text,
        }
    }
    pub fn get_mut(&mut self, c: Channel) -> &mut Vec<Look> {
        match c {
            Channel::Border => &mut self.border,
            Channel::Bg => &mut self.bg,
            Channel::Text => &mut self.text,
        }
    }
    fn has(&self, k: Look) -> bool {
        self.border.contains(&k) || self.bg.contains(&k) || self.text.contains(&k)
    }
}
impl Default for Looks {
    fn default() -> Looks {
        Looks {
            border: Look::ALL[..16].to_vec(),
            bg: vec![Look::Score],
            text: vec![Look::I86, Look::Exotic, Look::Rarity],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FlaskRanks {
    #[serde(serialize_with = "num")]
    pub r1: f64,
    #[serde(serialize_with = "num")]
    pub r2: f64,
    #[serde(serialize_with = "num")]
    pub r3: f64,
    #[serde(serialize_with = "num")]
    pub rj: f64,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FlaskSettings {
    pub rank: FlaskRanks,
    #[serde(serialize_with = "nums")]
    pub q: Vec<f64>,
    #[serde(serialize_with = "num")]
    pub i85: f64,
    #[serde(serialize_with = "num")]
    pub need: f64,
    #[serde(serialize_with = "nums")]
    pub loud: Vec<f64>,
    pub off: Vec<Str>,
}
impl Default for FlaskSettings {
    fn default() -> Self {
        FlaskSettings {
            rank: FlaskRanks { r1: 8.0, r2: 4.0, r3: 2.0, rj: 0.1 },
            q: (0..11).map(|i| js::fixed(from_pts(5.0 + 3.0 * i as f64), 2)).collect(),
            i85: 2.0,
            need: 4.0,
            loud: vec![2.0, 4.0, 8.0],
            off: Vec::new(),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct FlaskSets {
    pub flasks: FlaskSettings,
    pub tinctures: FlaskSettings,
    pub charms: FlaskSettings,
    pub lifemana: FlaskSettings,
}
impl FlaskSets {
    pub fn get(&self, set: FlaskSet) -> &FlaskSettings {
        match set {
            FlaskSet::Flasks => &self.flasks,
            FlaskSet::Tinctures => &self.tinctures,
            FlaskSet::Charms => &self.charms,
            FlaskSet::LifeMana => &self.lifemana,
        }
    }
    pub fn get_mut(&mut self, set: FlaskSet) -> &mut FlaskSettings {
        match set {
            FlaskSet::Flasks => &mut self.flasks,
            FlaskSet::Tinctures => &mut self.tinctures,
            FlaskSet::Charms => &mut self.charms,
            FlaskSet::LifeMana => &mut self.lifemana,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Weights {
    pub on: bool,
    #[serde(serialize_with = "num")]
    pub need: f64,
    pub mult: Mult,
    #[serde(serialize_with = "nums")]
    pub loud: Vec<f64>,
    pub always: Vec<Wk>,
    pub look: Looks,
    #[serde(serialize_with = "num")]
    pub flask_line: f64,
    #[serde(rename = "lineV")]
    pub line_v: u8,
    pub flasks: FlaskSets,
    pub v: u32,
    #[serde(serialize_with = "pairs")]
    pub ranks: Vec<(Str, Wk)>,
    #[serde(serialize_with = "pairs")]
    pub bases: Vec<(Str, BaseMode)>,
    /// Your own points for a base, or for every base of a class.
    #[serde(serialize_with = "num_pairs", skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<(Str, f64)>,
    pub off: Vec<Wk>,
    #[serde(serialize_with = "num_pairs")]
    pub cases: Vec<(Str, f64)>,
    pub case_off: Vec<Str>,
    pub case_always: Vec<Str>,
    /// The strictness level being built; never saved.
    #[serde(skip)]
    pub level: Option<usize>,
}

impl Weights {
    /// Bases an older version put in Never, unless you already set their mode here.
    pub fn with_never(&mut self, moves: &Value) {
        let old = moves.as_object().into_iter().flatten().filter(|(b, l)| *l == "never" && !b.is_empty() && crate::js::len(b) <= 200 && !b.contains(['"', '\r', '\n']));
        let mut out: Vec<(Str, BaseMode)> = old.map(|(b, _)| (Str::from(b.as_str()), BaseMode::Never)).collect();
        if out.is_empty() {
            return;
        }
        for (b, m) in std::mem::take(&mut self.bases) {
            match out.iter_mut().find(|x| x.0 == b) {
                Some(x) => x.1 = m,
                None => out.push((b, m)),
            }
        }
        self.bases = out;
    }
}

pub const NEED_MIN: f64 = 1.0 / 16.0;
pub const NEED_MAX: f64 = 1024.0;
const SAVED_NEED_MIN: f64 = NEED_MIN / 16.0;
const SAVED_NEED_MAX: f64 = NEED_MAX * 16.0;
pub const VERSION: u32 = 13;
pub const REF_LEVEL: usize = 3;
pub const STAGE_NEED: [f64; 7] = [0.25, 1.0, 2.0, 4.0, 8.0, 16.0, 48.0];
const REF: Rung = (Some(38.0), 50.0, 62.0, 80.0);
const POE2_LADDER: [Rung; 7] = [
    (Some(-10.0), 20.0, 40.0, 70.0),
    (Some(0.0), 25.0, 44.0, 70.0),
    (Some(10.0), 30.0, 47.0, 70.0),
    (Some(15.0), 34.0, 50.0, 70.0),
    (Some(25.0), 45.0, 58.0, 75.0),
    (Some(34.0), 50.0, 62.0, 78.0),
    (None, 55.0, 66.0, 80.0),
];
const POE2_MULT: [(Wk, f64); 11] =
    [(Wn, 0.5), (Mt2, 2.0), (Mt3, 3.0), (Mt4, 6.0), (Mt5, 8.0), (I68, 0.5743), (I75, 0.7071), (I86, 2.0), (R1, 5.278), (R2, 2.828), (R3, 1.2)];
/// The most an extra score adds or takes.
pub const EXTRA_MAX: f64 = 99.0;

pub const RANKS: [Wk; 7] = [X1, X2, R1, R2, R3, R0, Rj];
pub(crate) const PINS: &[Wk] = &[
    W86, X1, X2, R1, R2, R3, L6, L5, L4, Rgb, Infl, Eld, Q21, Q22, Q23, Q24, Q25, Q26, Q27, Q28, Q29, Q30, Fract, Synth, Fated, Mirr, Abyss,
    Strand, Ench, Xsock, Cruc, Cp, Ci, Dc, Ig1,
];
pub(crate) const MARK_ROWS: &[Wk] = &[
    W86, L6, L5, L4, Infl, Eld, Q21, Q22, Q23, Q24, Q25, Q26, Q27, Q28, Q29, Q30, Fract, Synth, Fated, Ench, Xsock, Strand, Cruc, Abyss, Rgb,
];
pub(crate) const ID_ROWS: &[Wk] = &[Ig1, Ig2, Ig3, Idr, Idm];
pub(crate) const ORDERED: &[&[Wk]] = &[
    &[T1, T2, T3, T4, T5],
    &[Mt1, Mt2, Mt3, Mt4, Mt5],
    &[I68, I75, I83, I86],
    &[Ig3, Ig2, Ig1],
    &[Q21, Q22, Q23, Q24, Q25, Q26, Q27, Q28, Q29, Q30],
];

pub fn from_pts(p: f64) -> f64 {
    js::pow(2.0, p / 10.0)
}
pub fn pts(x: f64) -> f64 {
    10.0 * js::log2(x)
}
fn clamp_line(n: f64) -> f64 {
    js::precision(n, 4).max(NEED_MIN).min(NEED_MAX)
}
fn clamp_saved(n: f64) -> f64 {
    js::precision(n, 4).max(SAVED_NEED_MIN).min(SAVED_NEED_MAX)
}
pub fn need_default() -> f64 {
    js::precision(from_pts(38.0), 4)
}
pub fn loud_default() -> Vec<f64> {
    [REF.1, REF.2, REF.3].map(|p| js::precision(from_pts(p), 4)).to_vec()
}
/// Flasks' line by level, from the plain stages.
pub fn line_at(need: f64, level: usize) -> f64 {
    clamp_line(need * STAGE_NEED[level.min(6)] / STAGE_NEED[REF_LEVEL])
}
/// The saved need that puts a flask line there at this level.
pub fn flask_need_at(line: f64, level: usize) -> f64 {
    clamp_saved(line * STAGE_NEED[REF_LEVEL] / STAGE_NEED[level.min(6)])
}
pub fn rung(cx: &Ctx, level: usize) -> &'static Rung {
    if cx.poe2() { &POE2_LADDER[level.min(6)] } else { &cx.tuning.gear_ladder[level.min(6)] }
}
fn three(r: &Rung) -> [f64; 3] {
    [r.1, r.2, r.3]
}
pub fn loud_of(cx: &Ctx, loud: &[f64], level: usize) -> Vec<f64> {
    let (r, base) = (three(rung(cx, level)), three(&REF));
    loud.iter().enumerate().map(|(i, x)| js::precision(x * from_pts(r[i] - base[i]), 4).max(NEED_MIN).min(NEED_MAX * 64.0)).collect()
}
/// The gear line at a level, from the saved (Strict) one.
pub fn line_of(cx: &Ctx, w: &Weights, level: usize) -> f64 {
    if w.line_v == 0 {
        return w.need;
    }
    let off = pts(w.need) - 38.0;
    match rung(cx, level).0 {
        None => clamp_line(loud_of(cx, &w.loud, level)[0] * from_pts(off.max(0.0))),
        Some(r) => clamp_line(from_pts(r + off)),
    }
}
/// The settings as one level builds them.
pub fn with_line(cx: &Ctx, w: &Weights, level: usize) -> Weights {
    Weights { need: line_of(cx, w, level), loud: loud_of(cx, &w.loud, level), level: Some(level), ..w.clone() }
}
fn need_at(cx: &Ctx, line: f64, loud: &[f64], level: usize, was: Option<f64>) -> f64 {
    match rung(cx, level).0 {
        None => {
            let over = pts(line) - pts(loud_of(cx, loud, level)[0]);
            if over <= 0.0 {
                return was.filter(|w| pts(*w) <= 38.0).unwrap_or_else(need_default);
            }
            clamp_saved(from_pts(38.0 + over))
        }
        Some(r) => clamp_saved(from_pts(38.0 + pts(line) - r)),
    }
}
/// Moves the line at one level, saved so the other levels follow.
pub fn set_line(cx: &Ctx, w: &mut Weights, line: f64, level: usize) {
    w.need = need_at(cx, line, &w.loud, level, (w.line_v == 1).then_some(w.need));
    w.line_v = 1;
}
/// Moves one step (0 Normal, 1 Big, 2 Beam) at one level. Only that one is
/// written, and the saved steps stay in order.
pub fn set_loud(cx: &Ctx, w: &mut Weights, i: usize, to: f64, level: usize) {
    let r = rung(cx, level);
    // Where Small is hidden a raised line lifts Normal with it; the drag takes that off.
    let to = if i == 0 && r.0.is_none() { to / from_pts((pts(w.need) - 38.0).max(0.0)) } else { to };
    let mut out = w.loud.clone();
    out[i] = js::precision(to * from_pts(three(&REF)[i] - three(r)[i]), 4);
    for j in i + 1..out.len() {
        out[j] = out[j].max(out[j - 1]);
    }
    for j in (0..i).rev() {
        out[j] = out[j].min(out[j + 1]);
    }
    w.loud = out;
}
/// Older saves kept the line of the level they were on.
pub fn line_follows(cx: &Ctx, w: &mut Weights, level: usize) {
    if w.line_v == 1 {
        return;
    }
    w.need = if w.need == STAGE_NEED[REF_LEVEL] { need_default() } else { need_at(cx, w.need, &w.loud, level, None) };
    w.line_v = 1;
}

pub fn default_mult(game: Game) -> Mult {
    let mut m = Mult(ROWS.map(|r| r.1));
    if game == Game::Poe2 {
        for (k, v) in POE2_MULT {
            m[k] = v;
        }
    }
    m
}
impl Weights {
    /// Your rank for a base; back to ours when it's the same.
    pub fn set_rank(&mut self, base: &str, ours: Wk, to: Wk) {
        self.ranks.retain(|r| r.0 != base);
        if to != ours {
            self.ranks.push((Str::from(base), to));
        }
    }
    pub fn defaults(game: Game) -> Weights {
        Weights {
            on: false,
            need: need_default(),
            mult: default_mult(game),
            loud: loud_default(),
            always: vec![Xsock, X1, X2],
            look: Looks::default(),
            flask_line: 4.0,
            line_v: 1,
            flasks: FlaskSets::default(),
            v: VERSION,
            ranks: Vec::new(),
            bases: Vec::new(),
            extra: Vec::new(),
            off: Vec::new(),
            cases: Vec::new(),
            case_off: Vec::new(),
            case_always: Vec::new(),
            level: None,
        }
    }
}

// ---- reading a saved config ----------------------------------------------------

/// A number in a range, else None.
pub fn within(v: &Value, lo: f64, hi: f64) -> Option<f64> {
    v.as_f64().filter(|n| *n >= lo && *n <= hi)
}
/// A list of three rising numbers.
fn rising(v: &Value, lo: f64, hi: f64) -> Option<Vec<f64>> {
    let list: Vec<f64> = v.as_array()?.iter().map(|x| within(x, lo, hi)).collect::<Option<_>>()?;
    (list.len() == 3 && list.is_sorted()).then_some(list)
}
pub fn names(v: &Value) -> Vec<Str> {
    js::unique(v.as_array().into_iter().flatten().filter_map(Value::as_str).filter(|n| js::len(n) < 80).map(Str::from))
}
fn read_flasks(v: &Value, d: FlaskSettings) -> FlaskSettings {
    if !v.is_object() {
        return d;
    }
    let r = |k: &str, was: f64| within(&v["rank"][k], 0.0, 1000.0).unwrap_or(was);
    let mut q: Vec<f64> = d.q.iter().enumerate().map(|(i, was)| within(&v["q"][i], 1.0, 1000.0).unwrap_or(*was)).collect();
    for i in 1..q.len() {
        q[i] = q[i].max(q[i - 1]);
    }
    let known = |k: &str| matches!(k, "r1" | "r2" | "r3" | "rj" | "q30" | "i85") || (k.len() == 3 && k.starts_with("q2") && k.as_bytes()[2].is_ascii_digit());
    FlaskSettings {
        rank: FlaskRanks { r1: r("r1", d.rank.r1), r2: r("r2", d.rank.r2), r3: r("r3", d.rank.r3), rj: r("rj", d.rank.rj) },
        q,
        i85: within(&v["i85"], 1.0, 1000.0).unwrap_or(d.i85),
        need: within(&v["need"], NEED_MIN, NEED_MAX).unwrap_or(d.need),
        loud: rising(&v["loud"], 1.0, 4096.0).unwrap_or(d.loud),
        off: v["off"].as_array().map_or(Vec::new(), |l| l.iter().filter_map(Value::as_str).filter(|k| known(k)).map(Str::from).collect()),
    }
}

fn read_look(v: &Value, version: f64) -> Looks {
    let mut out = Looks { border: vec![], bg: vec![], text: vec![] };
    if Channel::ALL.iter().all(|c| v[c.as_str()].is_array()) {
        for c in Channel::ALL {
            for k in v[c.as_str()].as_array().unwrap().iter().filter_map(Value::as_str).filter_map(Look::parse) {
                if k != Look::Exotop && !out.has(k) {
                    out.get_mut(*c).push(k);
                }
            }
        }
    } else {
        out = Looks::default();
    }
    if version < 4.0 {
        if out.bg.contains(&Look::Corr) {
            out.bg.retain(|k| *k != Look::Corr);
            out.border.push(Look::Corr);
        }
        if !out.has(Look::Tier) {
            out.border.push(Look::Tier);
        }
    }
    if version < 5.0 && !out.has(Look::I86) {
        out.text.insert(0, Look::I86);
    }
    out
}

/// A saved settings object made whole, as today's app does on load.
/// `restored`: from a backup or share code, so one-time changes don't run again.
pub fn normalize(w: &Value, game: Game, restored: bool) -> Weights {
    let d = Weights::defaults(game);
    let version = w["v"].as_f64().unwrap_or(0.0);
    let once = |v: f64| !restored && version < v;
    let saved = w["mult"].is_object();
    let mut m = d.mult;
    for k in Wk::ALL {
        if let Some(v) = within(&w["mult"][k.as_str()], 0.0, 1000.0) {
            m[*k] = v;
        }
    }
    if saved && version < 1.0 {
        if m[R0] == 1.0 {
            m[R0] = 0.5;
        }
        if m[Big] == 1.0 || m[Big] == 0.85 {
            m[Big] = 0.7;
        }
    }
    if saved && version < 2.0 {
        for (k, was, now) in [(Wm, 0.1, 1.0), (Wn, 0.1, 1.0), (Idm, 1.0, 1.5)] {
            if m[k] == was {
                m[k] = now;
            }
        }
    }
    if let Some(q) = within(&w["mult"]["qual"], 1.0, 1000.0)
        && q != 8.0
        && version < 6.0
        && w["mult"]["q24"].is_null()
    {
        for k in [Q24, Q25, Q26, Q27, Q28, Q29, Q30] {
            m[k] = if k == Q24 { q } else { q.max(m[k]) };
        }
    }
    if saved && version < 8.0 && m[X2] == 8.0 {
        m[X2] = d.mult[X2];
    }
    if game == Game::Poe2 && saved && version < 11.0 {
        for (k, now) in POE2_MULT {
            if m[k] == ROWS[k as usize].1 {
                m[k] = now;
            }
        }
    }
    let mut need = within(&w["need"], SAVED_NEED_MIN, SAVED_NEED_MAX).unwrap_or(d.need);
    // Very strict's line went up a point in PoE 2: one dragged there is the default now.
    if game == Game::Poe2 && w["lineV"].as_f64() == Some(1.0) && version < 12.0 && js::round(pts(need) - 38.0) == 1.0 {
        need = d.need;
    }
    for k in MARK_ROWS.iter().chain(ID_ROWS) {
        m[*k] = m[*k].max(1.0);
    }
    for row in ORDERED {
        for i in 1..row.len() {
            m[row[i]] = m[row[i]].max(m[row[i - 1]]);
        }
    }
    let flask_line = within(&w["flaskLine"], NEED_MIN, NEED_MAX);
    let fresh = if w["flasks"].is_null() && version >= 7.0 {
        FlaskSettings::default()
    } else {
        FlaskSettings { rank: FlaskRanks { r1: m[R1], r2: m[R2], r3: m[R3], rj: m[Rj] }, need: flask_line.unwrap_or(4.0), ..Default::default() }
    };
    let mut look = read_look(&w["look"], version);
    if once(10.0) && !look.has(Look::Xsock) {
        look.border.insert(0, Look::Xsock);
    }
    let always = match w["always"].as_array() {
        None => d.always.clone(),
        Some(list) => {
            let mut out: Vec<Wk> = Vec::new();
            let mut add = |k: Wk| {
                if PINS.contains(&k) && !out.contains(&k) {
                    out.push(k)
                }
            };
            for k in list.iter().filter_map(Value::as_str) {
                if k == "qual" {
                    [Q24, Q25, Q26, Q27, Q28, Q29, Q30].into_iter().for_each(&mut add);
                } else if let Some(k) = Wk::parse(k) {
                    add(k);
                }
            }
            if once(10.0) {
                add(Xsock);
            }
            if once(13.0) {
                add(X1);
                add(X2);
            }
            out
        }
    };
    let entries = |k: &str| w[k].as_object().into_iter().flatten().filter(|(n, _)| js::len(n) < 80);
    Weights {
        on: w["on"].as_bool().is_some_and(|on| on || once(9.0)),
        need,
        mult: m,
        loud: rising(&w["loud"], NEED_MIN, NEED_MAX * 64.0).unwrap_or(d.loud),
        always,
        look,
        flask_line: flask_line.filter(|l| !(*l == 8.0 && version < 3.0)).unwrap_or(d.flask_line),
        line_v: (w.is_null() || w["lineV"].as_f64() == Some(1.0)) as u8,
        flasks: FlaskSets {
            flasks: read_flasks(&w["flasks"]["flasks"], fresh.clone()),
            tinctures: read_flasks(&w["flasks"]["tinctures"], fresh),
            charms: read_flasks(&w["flasks"]["charms"], FlaskSettings::default()),
            lifemana: read_flasks(&w["flasks"]["lifemana"], FlaskSettings::default()),
        },
        v: VERSION,
        ranks: entries("ranks").filter_map(|(n, r)| Some((Str::from(n.as_str()), r.as_str().and_then(Wk::parse).filter(|r| RANKS.contains(r))?))).collect(),
        bases: entries("bases").filter_map(|(n, m)| Some((Str::from(n.as_str()), m.as_str().and_then(BaseMode::parse)?))).collect(),
        extra: entries("extra").filter_map(|(n, p)| Some((Str::from(n.as_str()), js::round(p.as_f64().filter(|p| p.abs() <= EXTRA_MAX)?)))).filter(|x| x.1 != 0.0).collect(),
        off: {
            let mut out = Vec::new();
            for k in w["off"].as_array().into_iter().flatten().filter_map(Value::as_str).filter_map(Wk::parse) {
                if !out.contains(&k) {
                    out.push(k);
                }
            }
            out
        },
        cases: entries("cases").filter_map(|(n, p)| Some((Str::from(n.as_str()), within(p, -99.0, 300.0)?))).collect(),
        case_off: names(&w["caseOff"]),
        case_always: names(&w["caseAlways"]),
        level: None,
    }
}
