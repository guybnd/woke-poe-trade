//! One item's score as the Gear pages and the Alt+F card show it: the rows it
//! meets, which of them count, its step and its look (weights.ts), and the
//! made-up drops the pages show (weight-samples.ts).

use super::*;
use crate::matcher::Facts;
use crate::weight_settings::{ID_ROWS, MARK_ROWS, ORDERED};

/// 0 to 3: corruption as the weights see it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Corrupt {
    #[default]
    No,
    Plain,
    Implicit,
    Double,
}

/// A piece of gear, as the weights see it.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    /// Wr, Wm or Wn.
    pub rarity: Wk,
    pub rank: Wk,
    /// 0: no drop tier, counted as tier 1.
    pub tier: i64,
    pub ilvl: i64,
    pub influenced: bool,
    pub eldritch: bool,
    pub quality: i64,
    pub fractured: bool,
    pub synthesised: bool,
    pub fated: bool,
    pub mirrored: bool,
    pub abyssal: bool,
    pub strands: i64,
    pub enchanted: bool,
    pub crucible: bool,
    pub extra_socket: bool,
    pub links: usize,
    pub rgb: bool,
    pub corrupt: Corrupt,
    pub width: u16,
    pub height: u16,
    pub old: bool,
    /// Your extra points for its base.
    pub extra: f64,
}
impl Item {
    /// A plain rare of item level 83 on this base.
    pub fn plain(row: &BaseRow) -> Item {
        Item {
            rarity: Wr,
            rank: row.rank,
            tier: 1,
            ilvl: 83,
            influenced: false,
            eldritch: false,
            quality: 0,
            fractured: false,
            synthesised: false,
            fated: false,
            mirrored: false,
            abyssal: false,
            strands: 0,
            enchanted: false,
            crucible: false,
            extra_socket: false,
            links: 0,
            rgb: false,
            corrupt: Corrupt::No,
            width: row.width,
            height: row.height,
            old: row.old,
            extra: row.extra,
        }
    }
    pub fn rarity_name(&self) -> &'static str {
        match self.rarity {
            Wm => "Magic",
            Wn => "Normal",
            _ => "Rare",
        }
    }
    fn exotic(&self) -> bool {
        matches!(self.rank, X1 | X2)
    }
}

// ---- rows ----------------------------------------------------------------------

/// A row's name in this game.
pub fn label(cx: &Ctx, k: Wk) -> &'static str {
    match k {
        I68 if cx.poe2() => "65 to 74",
        I75 if cx.poe2() => "75 to 80",
        I83 if cx.poe2() => "81",
        I86 if cx.poe2() => "82",
        W86 if cx.poe2() => "White or magic, ilvl 82",
        _ => k.label(),
    }
}
/// Whether this game has the row at all.
pub fn row_in_game(cx: &Ctx, k: Wk) -> bool {
    !if cx.poe2() { POE1_ONLY } else { POE2_ONLY }.contains(&k)
}
pub fn look_in_game(cx: &Ctx, k: Look) -> bool {
    if cx.poe2() { !POE1_LOOKS.contains(&k) } else { k != Look::Xsock }
}
/// The item level the weights start at.
pub fn first_level(cx: &Ctx) -> i64 {
    ilvl(cx).i68
}
/// The item level the top row starts at: 86, or 82.
pub fn top_level(cx: &Ctx) -> i64 {
    ilvl(cx).i86
}
pub fn is_mark(k: Wk) -> bool {
    (Infl..=Cruc).contains(&k) || matches!(k, L4 | L5 | L6 | Rgb)
}
/// Rows a pin (always show) can go on.
pub fn can_pin(k: Wk) -> bool {
    crate::weight_settings::PINS.contains(&k)
}
/// The range one factor may take, given the others.
pub fn mult_range(m: &Mult, key: Wk) -> (f64, f64) {
    let mut lo: f64 = if MARK_ROWS.contains(&key) || ID_ROWS.contains(&key) { 1.0 } else { 0.0 };
    let mut hi: f64 = 1000.0;
    for row in ORDERED {
        let Some(i) = row.iter().position(|k| *k == key) else { continue };
        if i > 0 {
            lo = lo.max(m[row[i - 1]]);
        }
        if i + 1 < row.len() {
            hi = hi.min(m[row[i + 1]]);
        }
    }
    (lo, hi)
}

// ---- an item's score --------------------------------------------------------------

/// Every row an item meets, its base rank first.
pub fn terms(cx: &Ctx, it: &Item) -> Vec<Wk> {
    let mut out = vec![it.rank];
    if it.width >= 2 && it.height >= 3 {
        if !it.exotic() {
            out.push(Big);
        }
    } else if it.height == 1 {
        out.push(Tiny);
    }
    if it.old && !it.exotic() {
        out.push(Old);
    }
    out.push(it.rarity);
    let tier = if (2..=5).contains(&it.tier) { it.tier as usize } else { 1 };
    out.push(if it.rarity == Wr { [T1, T2, T3, T4, T5] } else { [Mt1, Mt2, Mt3, Mt4, Mt5] }[tier - 1]);
    let iv = ilvl(cx);
    out.push(if it.ilvl >= iv.i86 {
        I86
    } else if it.ilvl >= iv.i83 {
        I83
    } else if it.ilvl >= iv.i75 {
        I75
    } else {
        I68
    });
    if it.rarity != Wr && it.ilvl >= iv.i86 {
        out.push(W86);
    }
    match it.corrupt {
        Corrupt::Double => out.push(Dc),
        Corrupt::Implicit => out.push(Ci),
        Corrupt::Plain => out.push(Cp),
        Corrupt::No => {}
    }
    match it.links {
        6.. => out.push(L6),
        5 => out.push(L5),
        4 => out.push(L4),
        _ => {}
    }
    let quality = (it.quality > 20).then(|| Wk::ALL[Q21 as usize + (it.quality.min(30) - 21) as usize]);
    let marks = [
        (it.influenced, Infl),
        (it.eldritch, Eld),
        (quality.is_some(), quality.unwrap_or(Q21)),
        (it.fractured, Fract),
        (it.synthesised, Synth),
        (it.fated, Fated),
        (it.enchanted, Ench),
        (it.extra_socket, Xsock),
        (it.strands >= 70, Strand),
        (it.crucible, Cruc),
        (it.abyssal, Abyss),
        (it.rgb, Rgb),
        (it.mirrored, Mirr),
    ];
    out.extend(marks.into_iter().filter(|m| m.0).map(|m| m.1));
    out
}

/// The settings of one level, worked out once for many items.
pub struct Scorer<'a> {
    cx: Ctx<'a>,
    pub mult: Mult,
    pub need: f64,
    pub loud: Vec<f64>,
    level: Option<usize>,
    pins: Vec<Wk>,
}
impl<'a> Scorer<'a> {
    /// `w`: the settings as this level builds them (`with_line`).
    pub fn new(cx: Ctx<'a>, w: &Weights) -> Scorer<'a> {
        let mult = live_mult(&cx, w);
        Scorer { pins: pinned(&cx, w, &w.mult), mult, need: w.need, loud: w.loud.clone(), level: w.level, cx }
    }
    /// The rows this level always shows, yours and its own.
    pub fn pins(&self) -> &[Wk] {
        &self.pins
    }
    /// The rows that count: of the marks only the biggest, and none on a
    /// corrupted or mirrored item.
    pub fn counted(&self, it: &Item) -> Vec<Wk> {
        let all = terms(&self.cx, it);
        let mut best: Option<Wk> = None;
        if it.corrupt == Corrupt::No && !it.mirrored {
            for k in all.iter().copied().filter(|k| is_mark(*k) && self.mult[*k] > 1.0) {
                if best.is_none_or(|b| self.mult[k] > self.mult[b]) {
                    best = Some(k);
                }
            }
        }
        let mut out: Vec<Wk> = all.into_iter().filter(|k| !is_mark(*k) || Some(*k) == best).collect();
        if it.rarity == Wn && best.is_none() && !it.exotic() {
            out.push(Wc);
        }
        out
    }
    pub fn weight(&self, it: &Item) -> f64 {
        self.counted(it).into_iter().fold(extra_mult(it.extra), |w, k| w * self.mult[k])
    }
    pub fn step_of(&self, weight: f64) -> Step {
        step_of(weight, self.need, &self.loud)
    }
    /// Through some levels every rare, or every good drop tier, shows.
    pub fn kept(&self, it: &Item) -> bool {
        let Some(level) = self.level else { return false };
        let t = self.cx.tuning;
        (it.rarity == Wr && level as f64 <= rare_kept_until(&self.cx)) || self.tier_kept(it) || (it.rarity != Wr && level == 0 && t.soft_shows_all)
    }
    pub fn tier_kept(&self, it: &Item) -> bool {
        self.level.is_some_and(|l| l as f64 <= self.cx.tuning.tier_kept_until) && (it.rarity == Wr && it.tier >= 3 || it.rarity == Wm && it.tier >= 4)
    }
    /// A pinned row this item meets.
    pub fn pin(&self, it: &Item) -> Option<Wk> {
        let has = terms(&self.cx, it);
        self.pins.iter().copied().find(|k| has.contains(k))
    }
    /// The step it lands on: its score's, or Small at least where something
    /// always shows it.
    pub fn step(&self, it: &Item) -> Step {
        let step = self.step_of(self.weight(it));
        if step == 0 && (self.kept(it) || self.pin(it).is_some()) { 1 } else { step }
    }
}

/// An identified rare: its base rank and the better of its mods and its mark.
pub struct IdParts {
    pub mark: Option<Wk>,
    pub by_mark: bool,
    pub weight: f64,
}
pub fn id_rare(s: &Scorer, it: &Item, mods: f64) -> IdParts {
    let mark = s.counted(it).into_iter().find(|k| is_mark(*k));
    let by_mark = mark.is_some_and(|k| s.mult[k] > mods);
    IdParts { mark, by_mark, weight: s.mult[it.rank] * extra_mult(it.extra) * s.mult[Idr] * if by_mark { s.mult[mark.unwrap()] } else { mods } }
}

// ---- its look -------------------------------------------------------------------

/// The last colour of a look row this item meets.
fn alt_colour(cx: &Ctx, it: &Item, k: Look, ch: Channel, ranked: bool) -> Option<Rgba> {
    if !look_in_game(cx, k) {
        return None;
    }
    let bands = |at: i64, list: &[(i64, [i64; 3])]| list.iter().rfind(|b| at >= b.0).map(|b| op(b.1));
    let when = |yes: bool, c: [i64; 3]| yes.then(|| op(c));
    match k {
        Look::Qual => bands(it.quality, &[(24, [200, 110, 175]), (26, [235, 115, 200]), (28, [255, 122, 217]), (30, [255, 60, 210])]),
        Look::Tier => bands(it.tier, &[(2, [90, 80, 30]), (3, [150, 130, 40]), (4, [210, 180, 50]), (5, [255, 215, 0])]),
        Look::Synth => when(it.synthesised, [110, 170, 255]),
        Look::Fract => when(it.fractured, [255, 255, 255]),
        Look::Infl => when(it.influenced, [190, 120, 255]),
        Look::Eld => when(it.eldritch, [255, 150, 40]),
        Look::Abyss => when(it.abyssal, [60, 200, 140]),
        Look::Ench => when(it.enchanted, [180, 225, 255]),
        Look::Xsock => when(it.extra_socket, [240, 0, 0]),
        Look::L6 => when(it.links >= 6, [130, 235, 130]),
        Look::L5 => when(it.links == 5, [0, 240, 190]),
        Look::Cruc => when(it.crucible, [255, 110, 60]),
        Look::Strand => when(it.strands >= 70, [120, 230, 230]),
        Look::Fated => when(it.fated, [255, 205, 130]),
        Look::Mirr => when(it.mirrored, [160, 200, 255]),
        Look::I86 => when(it.rarity == Wr && it.ilvl >= ilvl(cx).i86, [190, 255, 0]),
        Look::Corr => when(it.corrupt != Corrupt::No, if ch == Channel::Border { [210, 40, 40] } else { [90, 0, 0] }),
        Look::Exotop => when(it.rank == X1, if ch == Channel::Bg { [255, 255, 255] } else { EXOTIC1 }),
        Look::Exotic => match it.rank {
            X1 => Some(op(EXOTIC1)),
            X2 => Some(op(EXOTIC2)),
            _ => None,
        },
        Look::Rarity => {
            let r = it.rarity_name();
            let (_, text, bg) = RARITIES.into_iter().find(|x| x.0 == r)?;
            match ch {
                Channel::Bg => Some(bg),
                Channel::Border => Some(text),
                Channel::Text => {
                    let tints = crate::tables::get(t::RANK_TINT, r)?;
                    let k = if ranked && matches!(it.rank, R1 | R2 | R3 | Rj) { it.rank } else { R0 };
                    Some(op(crate::tables::get(tints, k.as_str())?.map(|n| n as i64)))
                }
            }
        }
        Look::Score => None,
    }
}
fn with_top(look: &Looks, ch: Channel) -> impl Iterator<Item = Look> {
    std::iter::once(Look::Exotop).chain(look.get(ch).iter().copied())
}
/// The colour this item gets in one channel at a step.
fn colour(cx: &Ctx, it: &Item, look: &Looks, ch: Channel, step: Step) -> Option<Rgba> {
    let score = look.get(ch).iter().position(|k| *k == Look::Score);
    for (i, k) in with_top(look, ch).enumerate() {
        if k == Look::Score {
            if let Some(c) = step_paint(ch, step) {
                return Some(c);
            }
            continue;
        }
        let split = score.is_some_and(|s| i <= s) && step_paint(ch, step).is_some();
        if let Some(c) = alt_colour(cx, it, k, ch, !split) {
            return Some(c);
        }
    }
    None
}
/// The look the filter gives this item at this step.
pub fn look_of(cx: &Ctx, it: &Item, look: &Looks, step: Step) -> Vec<Action> {
    if step == 0 {
        return step_actions(0);
    }
    let mut out: Vec<Action> = Channel::ALL.iter().filter_map(|ch| Some(paint(*ch, colour(cx, it, look, *ch, step)?))).collect();
    let splits = Channel::ALL.iter().any(|ch| look.get(*ch).contains(&Look::Score) && step_paint(*ch, step).is_some());
    out.extend(if it.rank == X1 && splits { top_actions(step) } else { step_actions(step) });
    out
}
/// The look row a channel shows for this item, if any.
pub fn look_key(cx: &Ctx, it: &Item, look: &Looks, ch: Channel, step: Step) -> Option<Look> {
    with_top(look, ch).find(|k| if *k == Look::Score { step_paint(ch, step).is_some() } else { alt_colour(cx, it, *k, ch, true).is_some() })
}

// ---- points ----------------------------------------------------------------------

/// "never", "+12", "0" or "-8".
pub fn points_text(p: f64) -> String {
    if !p.is_finite() {
        return "never".into();
    }
    let r = js::round(p);
    if r > 0.0 { format!("+{r}") } else { format!("{}", if r == 0.0 { 0.0 } else { r }) }
}
/// A score's parts as whole points that add up to the rounded total.
pub fn fit_points(parts: &[f64], total: f64) -> Vec<f64> {
    let sum: f64 = parts.iter().sum();
    if !total.is_finite() || !parts.iter().all(|p| p.is_finite()) || (sum - total).abs() > 0.01 {
        return parts.to_vec();
    }
    let mut out: Vec<f64> = parts.iter().map(|p| (p + 1e-9).floor()).collect();
    let mut left = js::round(total) - out.iter().sum::<f64>();
    let mut order: Vec<usize> = (0..parts.len()).collect();
    order.sort_by(|a, b| (parts[*b] - out[*b]).total_cmp(&(parts[*a] - out[*a])));
    for i in order {
        if left <= 0.0 {
            break;
        }
        out[i] += 1.0;
        left -= 1.0;
    }
    out
}

// ---- made-up drops ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
enum Size {
    Any,
    Big,
    Tiny,
}
pub struct Sample {
    pub label: &'static str,
    rank: Wk,
    size: Size,
    old: bool,
    set: fn(&mut Item),
}
macro_rules! sample {
    ($label:literal, $rank:ident, $size:ident, $old:literal, $i:ident => $set:block) => {
        Sample { label: $label, rank: $rank, size: Size::$size, old: $old, set: |$i: &mut Item| $set }
    };
}
/// One of each kind, then mixes that show how marks combine.
pub static SAMPLES: &[Sample] = &[
    sample!("Plain base", R0, Any, false, i => { i.ilvl = 75 }),
    sample!("Rank 1, tier 1", R1, Any, false, _i => {}),
    sample!("Rank 1, tier 4", R1, Any, false, i => { i.tier = 4 }),
    sample!("Rank 1, tier 5, ilvl 86", R1, Any, false, i => { i.tier = 5; i.ilvl = 86 }),
    sample!("Top exotic base", X1, Any, false, i => { i.ilvl = 75 }),
    sample!("Other exotic base", X2, Any, false, i => { i.tier = 3 }),
    sample!("Rank 2, large", R2, Big, false, i => { i.tier = 2; i.ilvl = 75 }),
    sample!("Rank 3, tiny", R3, Tiny, false, i => { i.tier = 3; i.ilvl = 70 }),
    sample!("Old armour, tier 5", R0, Any, true, i => { i.tier = 5 }),
    sample!("Plain corrupted", R1, Any, false, i => { i.tier = 3; i.corrupt = Corrupt::Plain }),
    sample!("Corrupted implicit", R2, Any, false, i => { i.tier = 2; i.corrupt = Corrupt::Implicit }),
    sample!("Double corrupted", R1, Any, false, i => { i.tier = 2; i.corrupt = Corrupt::Double }),
    sample!("6-link", R0, Big, false, i => { i.links = 6; i.ilvl = 75 }),
    sample!("5-link", R2, Big, false, i => { i.links = 5; i.ilvl = 82 }),
    sample!("Red, green and blue linked", R0, Any, false, i => { i.links = 4; i.rgb = true; i.ilvl = 75 }),
    sample!("Influenced", R3, Any, false, i => { i.tier = 2; i.influenced = true }),
    sample!("Eldritch implicit", R1, Any, false, i => { i.tier = 2; i.ilvl = 86; i.eldritch = true }),
    sample!("Fractured", R0, Any, false, i => { i.fractured = true }),
    sample!("Synthesised", R2, Any, false, i => { i.synthesised = true; i.ilvl = 75 }),
    sample!("Quality 25%", R0, Any, false, i => { i.quality = 25; i.ilvl = 75 }),
    sample!("Abyssal socket", R0, Any, false, i => { i.abyssal = true }),
    sample!("Memory strands 80", R0, Any, false, i => { i.strands = 80; i.ilvl = 75 }),
    sample!("Crucible tree", R0, Any, false, i => { i.crucible = true; i.ilvl = 75 }),
    sample!("Enchanted", R0, Any, false, i => { i.enchanted = true; i.ilvl = 75 }),
    sample!("Fated", R1, Any, false, i => { i.tier = 3; i.fated = true }),
    sample!("Mirrored", R1, Any, false, i => { i.tier = 4; i.ilvl = 86; i.mirrored = true }),
    sample!("Fractured and influenced", R2, Any, false, i => { i.tier = 2; i.fractured = true; i.influenced = true }),
    sample!("6-link, corrupted implicit", R1, Big, false, i => { i.tier = 2; i.links = 6; i.corrupt = Corrupt::Implicit }),
    sample!("White, rank 1, ilvl 86", R1, Any, false, i => { i.rarity = Wn; i.tier = 0; i.ilvl = 86 }),
    sample!("White exotic base", X1, Any, false, i => { i.rarity = Wn; i.tier = 0; i.ilvl = 84 }),
    sample!("White, influenced", R2, Any, false, i => { i.rarity = Wn; i.tier = 0; i.ilvl = 85; i.influenced = true }),
    sample!("White, fractured", R0, Any, false, i => { i.rarity = Wn; i.tier = 0; i.fractured = true }),
    sample!("White, plain", R0, Any, false, i => { i.rarity = Wn; i.tier = 0; i.ilvl = 75 }),
    sample!("Magic, rank 1, tier 5", R1, Any, false, i => { i.rarity = Wm; i.tier = 5; i.ilvl = 84 }),
    sample!("Magic, plain", R2, Any, false, i => { i.rarity = Wm; i.ilvl = 75 }),
    sample!("Magic, Eldritch", R1, Any, false, i => { i.rarity = Wm; i.tier = 2; i.ilvl = 86; i.eldritch = true }),
];

/// The first base (by name) that fits a sample, and the item on it.
pub fn sample_on(cx: &Ctx, s: &Sample, bases: &[BaseRow]) -> Option<(BaseRow, Item)> {
    let near = |b: &&BaseRow| b.rank == s.rank && b.old == s.old && cx.facts.get(&b.name).is_some();
    let size = |b: &&BaseRow| match s.size {
        Size::Any => true,
        Size::Big => b.width >= 2 && b.height >= 3,
        Size::Tiny => b.height == 1,
    };
    let row = bases.iter().find(|b| near(b) && size(b)).or_else(|| bases.iter().find(near))?;
    let mut it = Item::plain(row);
    (s.set)(&mut it);
    Some((row.clone(), it))
}

/// A made-up pile of endgame gear with rough odds for each mark: the same
/// seed gives the same pile. Row is a place in `bases`.
pub fn pile(cx: &Ctx, bases: &[BaseRow], n: usize, seed: u64) -> Vec<(usize, Item)> {
    let mut s = seed;
    let mut r = move || {
        s = s * 16807 % 2147483647;
        s as f64 / 2147483647.0
    };
    let pool: Vec<usize> = (0..bases.len()).filter(|i| cx.facts.get(&bases[*i].name).is_some()).collect();
    if pool.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let at = pool[(r() * pool.len() as f64) as usize];
        let row = &bases[at];
        let lx = r();
        let links = match lx {
            _ if row.height < 2 => 0,
            x if x < 0.001 => 6,
            x if x < 0.011 => 5,
            x if x < 0.09 => 4,
            x if x < 0.4 => 3,
            _ => 0,
        };
        let cx_ = r();
        let rx = r();
        let mut it = Item::plain(row);
        it.rarity = if rx < 0.5 { Wm } else if rx < 0.83 { Wr } else { Wn };
        it.tier = if it.rarity == Wn {
            0
        } else {
            let x = r();
            [0.3, 0.55, 0.75, 0.87, 0.95].iter().filter(|b| x >= **b).count() as i64
        };
        it.ilvl = 68 + (r() * 19.0) as i64;
        it.influenced = r() < 0.03;
        it.eldritch = r() < 0.03;
        it.quality = if r() < 0.005 { 25 } else { 0 };
        it.fractured = r() < 0.02;
        it.synthesised = r() < 0.005;
        it.fated = r() < 0.002;
        it.mirrored = r() < 0.001;
        it.abyssal = r() < 0.03;
        it.strands = if r() < 0.01 { 80 } else { 0 };
        it.enchanted = r() < 0.005;
        it.crucible = r() < 0.01;
        it.links = links;
        it.rgb = links >= 3 && r() < 0.15;
        it.corrupt = match cx_ {
            x if x < 0.06 => Corrupt::Plain,
            x if x < 0.09 => Corrupt::Implicit,
            x if x < 0.1 => Corrupt::Double,
            _ => Corrupt::No,
        };
        out.push((at, it));
    }
    out
}

/// A copied item as the weights see it: None when it isn't white, magic or
/// rare gear on a base we know.
pub fn copied(cx: &Ctx, f: &Facts, bases: &[BaseRow]) -> Option<(BaseRow, Item)> {
    let rarity = match f.rarity.as_deref()? {
        "Rare" => Wr,
        "Magic" => Wm,
        "Normal" => Wn,
        _ => return None,
    };
    let base = f.base_type.as_ref()?;
    let row = bases.iter().find(|b| b.name == *base)?.clone();
    let none = Vec::new();
    let groups = f.socket_groups.as_ref().unwrap_or(&none);
    let sockets = |g: &Str| g.chars().filter(|c| *c != 'A').count();
    let links = groups.iter().map(sockets).max().unwrap_or(0);
    let yes = |v: Option<bool>| v == Some(true);
    let int = |v: Option<f64>, or: i64| v.map_or(or, |n| n as i64);
    let corrupted = yes(f.corrupted);
    let count = f.socket_count.map_or_else(|| groups.iter().map(sockets).sum(), |n| n as usize);
    let over = t::OVERSOCKET.iter().any(|(n, cls)| count >= *n as usize && cls.contains(&row.class));
    let it = Item {
        rarity,
        tier: int(f.unidentified_item_tier, 0),
        ilvl: int(f.item_level, 68),
        influenced: !f.influences.is_empty(),
        eldritch: int(f.exarch_tier, 0) > 0 || int(f.eater_tier, 0) > 0,
        quality: int(f.quality, 0),
        fractured: yes(f.fractured),
        synthesised: yes(f.synthesised),
        fated: yes(f.fated),
        mirrored: yes(f.mirrored),
        abyssal: groups.iter().any(|g| g.contains('A')),
        strands: int(f.memory_strands, 0),
        enchanted: yes(f.any_enchantment),
        crucible: yes(f.crucible_tree),
        extra_socket: cx.poe2() && !corrupted && over,
        links: if links >= 3 { links } else { 0 },
        rgb: links >= 3 && groups.iter().any(|g| g.contains('R') && g.contains('G') && g.contains('B')),
        corrupt: match (corrupted, int(f.corrupted_mods, 0)) {
            (false, _) => Corrupt::No,
            (_, 2..) => Corrupt::Double,
            (_, 1) => Corrupt::Implicit,
            _ => Corrupt::Plain,
        },
        ..Item::plain(&row)
    };
    Some((row, it))
}
