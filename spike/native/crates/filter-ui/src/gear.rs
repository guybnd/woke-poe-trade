//! The Gear page's rows and cards without a window (WeightsTab.vue's script):
//! what each row is called, wears and holds, and what a click on it changes.
use crate::look::c;
use gpui::Rgba;
use woke_loot::currency::Currency;
use woke_loot::doc::Block;
use woke_loot::matcher::Facts;
use woke_loot::tables::SetRow;
use woke_loot::weight_settings::{Look, Mult, Weights, Wk, Wk::*, default_mult, from_pts, pts};
use woke_loot::tuning::Game;
use woke_loot::weights::score::{Corrupt, Item, is_mark, mult_range, points_text, row_in_game};
use woke_loot::weights::{BaseRow, score};
use woke_loot::{Ctx, LEVEL_NAMES, Str, js, l, tables_gen as t};

pub const RANK: &[Wk] = &[X1, X2, R1, R2, R3, R0, Rj];
pub const RARITY: &[Wk] = &[Wr, Wm, Wn, Wc, W86];
pub const ILVL: &[Wk] = &[I68, I75, I83, I86];
pub const SIZE: &[Wk] = &[Big, Tiny, Old];
pub const CORR: &[Wk] = &[Cp, Ci, Dc, Mirr];
pub const ID_MODS: &[Wk] = &[Ig1, Ig2, Ig3, Idr, Idm];
pub const SPECIAL: &[Wk] = &[Xsock, Fract, Abyss, Strand, Ench, Infl, Eld];
pub const LINKS: &[Wk] = &[L4, L5, L6, Rgb];
pub const LEGACY: &[Wk] = &[Synth, Cruc, Fated];
pub const QUALITY: &[Wk] = &[Q21, Q22, Q23, Q24, Q25, Q26, Q27, Q28, Q29, Q30];
pub const TIERS: [(&str, u32, [Wk; 5]); 2] = [("Rare", 0xffff77, [T1, T2, T3, T4, T5]), ("Magic", 0x8888ff, [Mt1, Mt2, Mt3, Mt4, Mt5])];
pub const ORDERED: &[&[Wk]] = &[&[T1, T2, T3, T4, T5], &[Mt1, Mt2, Mt3, Mt4, Mt5], ILVL, &[Ig3, Ig2, Ig1], QUALITY];

/// A row's Font Awesome sign and its colour.
pub fn sign(k: Wk) -> (char, Rgba) {
    let (s, ink) = match k {
        X1 => ('\u{f005}', 0xffd86a), X2 => ('\u{f005}', 0xc8a45c),
        R1 => ('\u{f3ed}', 0xe6c98a), R2 => ('\u{f3ed}', 0xb89a68), R3 => ('\u{f3ed}', 0x8a7650), R0 => ('\u{f3ed}', 0x5a5045), Rj => ('\u{f00d}', 0x8a7a6a),
        Wr => ('\u{f3a5}', 0xffff77), Wm => ('\u{f3a5}', 0x8888ff), Wn => ('\u{f3a5}', 0xc8c8c8), Wc => ('\u{f6e3}', 0xb0a08a),
        W86 | I86 => ('\u{f012}', 0x9adf6a), I68 => ('\u{f012}', 0x6d6458), I75 => ('\u{f012}', 0x9a8f80), I83 => ('\u{f012}', 0xd8cfc2),
        Big => ('\u{f009}', 0xb0a08a), Tiny => ('\u{f0c8}', 0xb0a08a), Old => ('\u{f1da}', 0xb0a08a),
        Cp => ('\u{f043}', 0x7a4a40), Ci => ('\u{f043}', 0xd04a3a), Dc => ('\u{f043}', 0xff4a2a),
        Mirr => ('\u{f24d}', 0xc0e0ff), Infl => ('\u{f521}', 0xc8a0ff), Eld => ('\u{f06e}', 0xe07a3a),
        Fract => ('\u{f0e7}', 0xc8b070), Synth => ('\u{f471}', 0x8ad0ff), Fated => ('\u{f005}', 0xe6a040), Abyss => ('\u{f192}', 0x6a9a5a),
        Strand => ('\u{f83e}', 0xb0d0ff), Ench => ('\u{f70e}', 0xb8b8ff), Xsock => ('\u{f055}', 0xf04040), Cruc => ('\u{f0e8}', 0xe07040),
        L4 => ('\u{f0c1}', 0x9a8f80), L5 => ('\u{f0c1}', 0xd8cfc2), L6 => ('\u{f0c1}', 0xffffff), Rgb => ('\u{f0c1}', 0xd07060),
        Ig1 => ('\u{f70e}', 0xe6c98a), Ig2 => ('\u{f70e}', 0xb89a68), Ig3 => ('\u{f70e}', 0x8a7650), Idr => ('\u{f70e}', 0xffff77), Idm => ('\u{f70e}', 0x8888ff),
        T1 | T2 | T3 | T4 | T5 | Mt1 | Mt2 | Mt3 | Mt4 | Mt5 => ('\u{f3a5}', 0xbcae95),
        _ => ('\u{f062}', 0xe6c98a),
    };
    (s, c(ink))
}
/// The game's own picture for a row.
pub fn art(k: Wk) -> Option<&'static str> {
    Some(match k {
        Wr => "Regal Orb", Wm => "Orb of Transmutation", Wn => "Orb of Scouring", Wc => "Armourer's Scrap", Mirr => "Mirror of Kalandra", Fract => "Fracturing Orb",
        Abyss => "Searching Eye Jewel", Ench => "Golden Oil", Infl => "Awakener's Orb", Eld => "Eldritch Chaos Orb", Synth => "/images/league/synthesised.png", Rgb => "Chromatic Orb",
        _ => return None,
    })
}
/// A row's name on a drop's chip.
pub fn chip_label(k: Wk, poe2: bool) -> String {
    match k {
        // PoE 2's item level bands are its own.
        W86 if poe2 => "Craft 82", I68 if poe2 => "ilvl 65-74", I75 if poe2 => "ilvl 75-80", I83 if poe2 => "ilvl 81", I86 if poe2 => "ilvl 82",
        Wr => "Rare", Wm => "Magic", Wn => "White", W86 => "Craft 86", X1 => "Exotic top", X2 => "Exotic", R1 => "Rank 1", R2 => "Rank 2", R3 => "Rank 3", R0 => "No rank", Rj => "Don't care",
        I68 => "ilvl 68-74", I75 => "ilvl 75-82", I83 => "ilvl 83-85", I86 => "ilvl 86", Cp => "Corrupted", Ci => "Corr. implicit", Dc => "Double corr.", Big => "Large", Tiny => "Tiny", Old => "Old base",
        Rgb => "R-G-B", Strand => "Strands 70+", Mt1 => "Tier 1", Mt2 => "Tier 2", Mt3 => "Tier 3", Mt4 => "Tier 4", Mt5 => "Tier 5",
        k if QUALITY.contains(&k) => return format!("Quality {}", k.label()),
        k => k.label(),
    }.to_string()
}
pub fn rank_text(k: Wk) -> &'static str { match k { X1 => "X1", X2 => "X2", R1 => "R1", R2 => "R2", R3 => "R3", Rj => "R✕", _ => "R–" } }

// ---- points --------------------------------------------------------------------

/// ×0 (never) shows as the floor.
pub const FLOOR: f64 = -99.;
pub fn points_of(m: &Mult, k: Wk) -> f64 { pts(m[k]).max(FLOOR) }
/// Typed points, kept inside the row's range.
pub fn set_points(m: &mut Mult, k: Wk, p: f64) {
    let (lo, hi) = mult_range(m, k);
    m[k] = if p <= FLOOR { 0. } else { js::precision(from_pts(p), 4) }.max(lo).min(hi);
}
pub fn is_ordered(k: Wk) -> bool { ORDERED.iter().any(|r| r.contains(&k)) }
/// An emptied box: the step before's value; the first step, its default.
pub fn clear_points(m: &mut Mult, k: Wk, dflt: &Mult) {
    let before = ORDERED.iter().find_map(|r| r.iter().position(|x| *x == k).map(|i| i.checked_sub(1).map(|i| r[i]))).flatten();
    m[k] = before.map_or(dflt[k], |b| m[b]);
}
pub fn flip<T: PartialEq>(list: &mut Vec<T>, v: T) { if let Some(i) = list.iter().position(|x| *x == v) { list.remove(i); } else { list.push(v) } }

/// What a weight row shows. `pins`: rows this level always shows.
pub struct RowFacts { pub label: &'static str, pub pts: f64, pub moved: bool, pub off: bool, pub pinned: bool, pub pinnable: bool, pub title: Option<String>, pub mark: bool, pub clearable: bool }
pub fn row(cx: &Ctx, w: &Weights, pins: &[Wk], level: usize, k: Wk) -> RowFacts {
    let (label, dflt) = (score::label(cx, k), default_mult(cx.game)[k]);
    let (own, pinned, moved) = (w.always.contains(&k), pins.contains(&k), w.mult[k] != dflt);
    let title = if !own && pinned { Some(format!("{label}: always shows at {}, set by Strictness", LEVEL_NAMES[level])) } else if moved { Some(format!("{label}: default {}", points_text(pts(dflt)))) } else { None };
    RowFacts { label, pts: points_of(&w.mult, k), moved, off: w.off.contains(&k), pinned, pinnable: score::can_pin(k) && (own || !pinned), title, mark: is_mark(k), clearable: is_ordered(k) }
}
pub fn rows_in(cx: &Ctx, keys: &'static [Wk]) -> impl Iterator<Item = Wk> { let cx = *cx; keys.iter().copied().filter(move |k| row_in_game(&cx, *k)) }

// ---- special cases ---------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group { Veiled, Temple, League, Kinds, Legacy, More }
pub fn group_of(r: &SetRow) -> Option<Group> {
    let (temple, haunted) = (r.name.contains("temple") || r.name.contains("Temple"), r.name.contains("Haunted"));
    Some(match r.cat.as_str() {
        "sgveil" => Group::Veiled,
        "sgmods" if temple => Group::Temple,
        "sgidol" => Group::Legacy,
        _ if haunted => Group::Legacy,
        "sgmods" => Group::League,
        "sgclass" | "sgshroud" => Group::Kinds,
        "sgvar" | "sginfl" => Group::More,
        _ => return None,
    })
}
/// PoE 2 has none of PoE 1's special gear.
pub fn cases(cx: &Ctx, g: Group) -> Vec<&'static SetRow> { if cx.poe2() { vec![] } else { t::SPECIAL_ROWS.iter().filter(|r| group_of(r) == Some(g)).collect() } }
pub fn case_points(r: &SetRow, w: &Weights, step: Option<i64>) -> f64 {
    let own = w.cases.iter().find(|x| x.0 == *r.name).map(|x| x.1);
    own.unwrap_or_else(|| [0., 42., 54., 56., 66., 80.][step.or(r.fixed).unwrap_or(0).clamp(0, 5) as usize])
}
pub fn set_case(w: &mut Weights, name: &Str, p: f64) {
    let p = js::round(p).clamp(-99., 300.);
    match w.cases.iter_mut().find(|x| x.0 == *name) { Some(x) => x.1 = p, None => w.cases.push((name.clone(), p)) }
}
pub fn case_sign(cat: &str) -> (char, Rgba) {
    let (s, ink) = match cat { "sgveil" => ('\u{f72b}', 0x00f0be), "sgmods" => ('\u{f521}', 0x82e696), "sgvar" => ('\u{f0e7}', 0x96beff), "sginfl" => ('\u{f521}', 0xc8a0ff), "sgclass" => ('\u{f005}', 0xffaa5a), "sgshroud" | "sgidol" => ('\u{f192}', 0xe6b478), _ => ('\u{f005}', 0xbcae95) };
    (s, c(ink))
}
pub const VEILED: &str = "/images/veiled.png";
pub const TEMPLE: &str = "/images/incursion.png";
pub const DELVE: &str = "/images/delve.png";
pub fn case_art(r: &SetRow) -> Option<&'static str> {
    let n = r.name.as_str();
    let has = |w: &str| n.contains(w);
    Some(if has("Temple") || has("temple") { TEMPLE } else if has("Imbued") { "Gemcutter's Prism" } else if has("Mercenary") { "/images/mercenary.png" } else if n.starts_with("Unique") { "Tabula Rasa" }
        else if has("Trinket") { "Thief's Trinket" } else if has("Fishing") { "Fishing Rod" } else if has("Relic") { "Urn Relic" } else if has("Delve") { DELVE } else if has("Haunted") { "Allflame Ember of the Gilded" }
        else if has("Double corrupted") { "Tainted Chaos Orb" } else if n.to_lowercase().contains("corrupt") { "Vaal Orb" } else if has("Enchanted") || has("Anointed") { "Golden Oil" } else if has("Fractured") { "Fracturing Orb" }
        else if has("Abyss") { "Searching Eye Jewel" } else if has("Synthesised") { "/images/league/synthesised.png" } else if has("Beast") { "/images/league/bestiary.png" }
        else { match r.cat.as_str() { "sgveil" => VEILED, "sginfl" => "Awakener's Orb", "sgidol" => "Minor Idol", "sgshroud" => "Enshrouded Quiver", _ => return None } })
}
/// A case's name inside its card.
pub fn case_short(name: &str) -> String {
    if name == "Imbued" { return "Imbued gem".into() }
    let n = name.strip_prefix("Temple ").unwrap_or(name);
    let n = n.strip_suffix(" with a veiled mod").or_else(|| n.strip_suffix(" with a temple mod")).unwrap_or(n);
    let n = n.strip_prefix("Veiled ").unwrap_or(n);
    for who in ["Beast", "Mercenary"] {
        if let Some(rest) = n.strip_prefix(who).and_then(|r| r.strip_prefix(" mods")).and_then(|r| r.strip_prefix(": ").or_else(|| r.strip_prefix(" on "))) { return format!("{who}: {rest}") }
    }
    n.to_string()
}

// ---- the page --------------------------------------------------------------------

/// Anything the Defaults button would take back. As today, that counts the
/// pin a fresh profile starts with, and takes it off.
pub fn is_changed(w: &Weights, d: &Weights, c: &Currency, game: Game) -> bool {
    w.need != d.need || w.always.len() != d.always.len() || w.always.iter().any(|k| !d.always.contains(k)) || !w.off.is_empty() || !w.cases.is_empty() || !w.case_off.is_empty() || !w.case_always.is_empty() || w.loud != d.loud || w.look != d.look || !w.ranks.is_empty() || !w.extra.is_empty() || steps_by_hand(c, game).next().is_some() || Wk::ALL.iter().any(|k| w.mult[*k] != d.mult[*k])
}
/// Special gear with a step set by hand (PoE 1's rows).
fn steps_by_hand(c: &Currency, game: Game) -> impl Iterator<Item = &'static Str> { t::SPECIAL_ROWS.iter().map(|r| r.name).filter(move |n| game == Game::Poe1 && c.items.get(n.as_str()).is_some_and(|e| e.step.is_some())) }
/// Back to its points: no step by hand.
pub fn clear_step(c: &mut Currency, name: &str) {
    let mut e = c.items.get(name).cloned().unwrap_or_default();
    e.step = None;
    crate::edit::set_item(&mut c.items, name, Some(e));
}
/// Weights on or off, single bases and flasks stay.
pub fn reset(w: &mut Weights, d: &Weights, c: &mut Currency, game: Game) {
    for n in steps_by_hand(c, game).collect::<Vec<_>>() { clear_step(c, n) }
    *w = Weights { on: w.on, flask_line: w.flask_line, flasks: w.flasks.clone(), v: w.v, bases: w.bases.clone(), level: w.level, ..d.clone() };
}
/// How many rules the weights write, and about how much of the file.
pub fn rules(blocks: &[&Block]) -> (usize, f64) {
    let size = |b: &&Block| 120 + b.conditions.iter().map(|x| x.key.len() + 12 + x.values.iter().map(|v| v.len() + 3).sum::<usize>()).sum::<usize>();
    (blocks.len(), blocks.iter().map(size).sum::<usize>() as f64 / 1024.)
}
pub fn size_text(kb: f64) -> String { if kb >= 1024. { format!("{:.1} MB", kb / 1024.) } else { format!("{} KB", js::round(kb)) } }
/// "12%", one decimal under 0.1%.
pub fn share(n: usize, all: usize) -> String {
    if all == 0 { return String::new() }
    let p = 100. * n as f64 / all as f64;
    if n > 0 && n * 1000 < all { format!("{p:.1}%") } else { format!("{}%", js::round(p)) }
}
/// How many cards go in each column, in order, so the tallest is as short as
/// can be (what a page's own columns do).
pub fn pack(heights: &[f32], columns: usize) -> Vec<usize> {
    let fill = |most: f32| {
        let (mut out, mut at) = (vec![0usize], 0f32);
        for h in heights {
            if at + h > most && *out.last().unwrap() > 0 { out.push(0); at = 0. }
            at += h;
            *out.last_mut().unwrap() += 1;
        }
        out
    };
    let (mut lo, mut hi) = (heights.iter().copied().fold(0., f32::max), heights.iter().sum::<f32>());
    while hi - lo > 0.5 { let mid = (lo + hi) / 2.; if fill(mid).len() <= columns { hi = mid } else { lo = mid } }
    fill(hi)
}

/// The look row moved to a place in a channel, out of any other.
pub fn move_look(w: &mut Weights, k: Look, ch: Option<woke_loot::weight_settings::Channel>, at: Option<usize>) {
    for c in woke_loot::weight_settings::Channel::ALL { w.look.get_mut(*c).retain(|x| *x != k) }
    if let Some(ch) = ch { let list = w.look.get_mut(ch); let i = at.unwrap_or(list.len()).min(list.len()); list.insert(i, k) }
}
/// Under the score step in the background, which it always paints.
pub fn is_dead(list: &[Look], ch: woke_loot::weight_settings::Channel, i: usize) -> bool {
    ch == woke_loot::weight_settings::Channel::Bg && list.iter().position(|k| *k == Look::Score).is_some_and(|at| i > at)
}
/// A look row's colours, left to right.
pub fn swatch(k: Look) -> &'static [u32] {
    match k {
        Look::Xsock => &[0xf00000], Look::Qual => &[0xff7ad9], Look::Synth => &[0x6eaaff], Look::Fract | Look::Exotop => &[0xffffff], Look::Infl => &[0xbe78ff], Look::Eld => &[0xff9628], Look::Abyss => &[0x3cc88c],
        Look::Ench => &[0xb4e1ff], Look::L6 => &[0xebffeb], Look::Cruc => &[0xff6e3c], Look::Strand => &[0x78e6e6], Look::L5 => &[0x82eb82], Look::Fated => &[0xffcd82], Look::Mirr => &[0xa0c8ff], Look::Corr => &[0xd22828],
        Look::Tier => &[0x5a501e, 0x968228, 0xd2b432, 0xffd700], Look::I86 => &[0xbeff00], Look::Exotic => &[0xff78b4, 0xff32c8], Look::Rarity => &[0xffa500, 0xffff77, 0xbeb43c, 0x3c64ff, 0x8888ff], Look::Score => &[0x232323, 0x141400, 0x003a48, 0x2f004a],
    }
}

// ---- a drop ----------------------------------------------------------------------

/// A made-up drop as the filter's rules read it.
pub fn facts_of(cx: &Ctx, row: &BaseRow, it: &Item) -> Facts {
    let mut groups: Vec<Str> = vec![];
    if it.links > 0 { groups.push(format!("{}{}", &(if it.rgb { "RGB" } else { "RRR" })[..it.links.min(3)], "R".repeat(it.links.saturating_sub(3))).into()) }
    if it.abyssal { groups.push(l!("A")) }
    let yes = Some;
    Facts {
        name: row.name.clone(), base_type: Some(row.name.clone()), item_class: Some(row.class.clone()), rarity: Some(it.rarity_name().into()), item_level: Some(it.ilvl as f64),
        drop_level: cx.facts.get(&row.name).map(|k| f64::from(k.0)), area_level: Some(83.), quality: Some(it.quality as f64), width: Some(f64::from(row.width)), height: Some(f64::from(row.height)),
        memory_strands: Some(it.strands as f64), socket_groups: Some(groups), identified: yes(it.rarity == Wn), corrupted: yes(it.corrupt != Corrupt::No),
        corrupted_mods: Some(match it.corrupt { Corrupt::Double => 2., Corrupt::Implicit => 1., _ => 0. }), mirrored: yes(it.mirrored), fractured: yes(it.fractured), synthesised: yes(it.synthesised), fated: yes(it.fated),
        any_enchantment: yes(it.enchanted), crucible_tree: yes(it.crucible), exarch_tier: Some(if it.eldritch { 2. } else { 0. }), eater_tier: Some(0.), unidentified_item_tier: (it.tier > 0).then_some(it.tier as f64),
        influences: if it.influenced { vec![l!("Shaper")] } else { vec![] }, ..Facts::default()
    }
}
/// The lines of its tooltip: what it is, then its marks.
pub fn drop_lines(it: &Item) -> (Vec<String>, Vec<String>) {
    let mut top = vec![format!("Item Level: {}", it.ilvl)];
    if it.quality > 0 { top.push(format!("Quality: +{}%", it.quality)) }
    if it.links > 0 || it.abyssal {
        let s = if it.links > 0 { format!("{}{}", &(if it.rgb { "R-G-B" } else { "R-R-R" })[..(it.links * 2 - 1).min(5)], "-R".repeat(it.links.saturating_sub(3))) } else { String::new() };
        top.push(format!("Sockets: {s}{}", if it.abyssal { if s.is_empty() { "A" } else { " A" } } else { "" }));
    }
    let mut out = vec![];
    if it.eldritch { out.push("Searing Exarch implicit".to_string()) }
    for _ in 0..match it.corrupt { Corrupt::Double => 2, Corrupt::Implicit => 1, _ => 0 } { out.push("Corrupted implicit".into()) }
    for (on, name) in [(it.fractured, "Fractured"), (it.synthesised, "Synthesised"), (it.fated, "Fated"), (it.abyssal, "Abyssal socket")] { if on { out.push(name.into()) } }
    if it.strands >= 70 { out.push(format!("Memory Strands: {}", it.strands)) }
    if it.enchanted { out.push("Enchanted".into()) }
    if it.crucible { out.push("Crucible passive tree".into()) }
    if it.influenced { out.push("Shaper Item".into()) }
    if it.rarity != Wn { out.push(if it.tier > 0 { format!("Unidentified (Tier {})", it.tier) } else { "Unidentified".into() }) }
    if it.corrupt != Corrupt::No { out.push(if it.corrupt == Corrupt::Double { "Twice Corrupted" } else { "Corrupted" }.into()) }
    if it.mirrored { out.push("Mirrored".into()) }
    (top, out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use woke_loot::tuning::Game;
    use woke_loot::weight_settings::Channel;
    #[test]
    fn typed_points() {
        let d = default_mult(Game::Poe1);
        let mut m = d.clone();
        set_points(&mut m, R1, 40.);
        assert_eq!(m[R1], 16.);
        set_points(&mut m, R1, -99.);
        assert_eq!((m[R1], points_of(&m, R1)), (0., FLOOR));
        // Tiers stay in order; an emptied one takes the one before's.
        set_points(&mut m, T2, 100.);
        assert_eq!(m[T2], m[T3]);
        clear_points(&mut m, T4, &d);
        assert_eq!(m[T4], m[T3]);
        clear_points(&mut m, T1, &d);
        assert_eq!(m[T1], d[T1]);
        // A mark never costs.
        set_points(&mut m, Fract, -20.);
        assert_eq!(m[Fract], 1.);
    }
    #[test]
    fn cases_have_a_card_each() {
        let n = t::SPECIAL_ROWS.iter().filter(|r| group_of(r).is_none()).map(|r| r.name.as_str()).collect::<Vec<_>>();
        assert!(n.is_empty(), "{n:?}");
        assert_eq!(case_short("Imbued"), "Imbued gem");
        assert_eq!(case_short("Fractured with a veiled mod"), "Fractured");
        assert_eq!(case_short("Beast mods on rings"), "Beast: rings");
    }
    #[test]
    fn columns() {
        assert_eq!(pack(&[5., 5., 5., 5.], 4), [1, 1, 1, 1]);
        assert_eq!(pack(&[8., 4., 4., 6., 2.], 3), [1, 2, 2]);
    }
    #[test]
    fn shares_and_looks() {
        assert_eq!((share(1, 2000), share(500, 2000), share(0, 2000)), ("0.1%".into(), "25%".into(), "0%".into()));
        let (mut w, mut cur) = (Weights::defaults(Game::Poe1), Currency::read(&serde_json::Value::Null, Game::Poe1));
        let d = Weights::defaults(Game::Poe1);
        assert!(!is_changed(&w, &d, &cur, Game::Poe1));
        move_look(&mut w, Look::Fract, Some(Channel::Text), Some(0));
        assert!(w.look.text[0] == Look::Fract && !w.look.border.contains(&Look::Fract));
        assert!(is_changed(&w, &d, &cur, Game::Poe1));
        reset(&mut w, &d, &mut cur, Game::Poe1);
        assert!(!is_changed(&w, &d, &cur, Game::Poe1));
        // A step set by hand counts, and Reset clears it.
        let name = t::SPECIAL_ROWS[0].name.clone();
        crate::always::set_step(&mut cur, &name, 3);
        assert!(is_changed(&w, &d, &cur, Game::Poe1) && !is_changed(&w, &d, &cur, Game::Poe2));
        reset(&mut w, &d, &mut cur, Game::Poe1);
        assert!(!is_changed(&w, &d, &cur, Game::Poe1));
    }
}
