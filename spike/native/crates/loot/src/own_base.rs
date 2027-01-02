//! The skeleton both games' filters are built on (own-base.ts, own-base2.ts).

use crate::doc::{self, Block, Cond, Doc};
use crate::tables_gen as t;
use crate::{Ctx, Str, js, l};
use std::fmt::Write;

pub const REST: &str = "woke->rest";
const FLASKS: &[Str] = &[l!("Life Flasks"), l!("Mana Flasks"), l!("Hybrid Flasks")];
const FLASKS2: &[Str] = &[l!("Life Flasks"), l!("Mana Flasks")];
const FLASKS2_CHARMS: &[Str] = &[l!("Life Flasks"), l!("Mana Flasks"), l!("Charms")];

pub fn quoted(names: &[Str]) -> String {
    let mut out = String::new();
    for n in names {
        let _ = write!(out, "{}\"{n}\"", if out.is_empty() { "" } else { " " });
    }
    out
}

pub fn joined(c: &[f64]) -> String {
    c.iter().map(|n| js::num(*n).to_string()).collect::<Vec<_>>().join(" ")
}

/// The strictness level a header names (0 Soft .. 6 Uber plus), 2 when none.
pub fn level_in(strictness: Option<&str>) -> usize {
    let mut c = strictness.unwrap_or("").chars();
    match c.next().and_then(|c| c.to_digit(10)) {
        Some(n) if n <= 6 => n as usize,
        _ => 2,
    }
}

/// `cap`: league start mode's strictest level; the header keeps the filter's
/// own level, the rules read the capped one.
pub fn text(cx: &Ctx, strictness: Option<&str>, cap: Option<usize>, waystones_from: f64) -> String {
    let own = level_in(strictness);
    let level = cap.map_or(own, |c| c.min(own));
    let tune = cx.tuning;
    let soft = level == 0 && tune.soft_shows_all;
    let poe2 = cx.poe2();
    let template = if poe2 { include_str!("own_base2.tmpl") } else { include_str!("own_base.tmpl") };
    let mut out = String::with_capacity(24 * 1024);
    let mut skip = false;
    for (i, line) in template.lines().enumerate() {
        match line {
            "{IF NEWEST}" => {
                skip = level as f64 > tune.newest_flasks_until;
                continue;
            }
            "{END}" => {
                skip = false;
                continue;
            }
            _ if skip => continue,
            "{MAPS}" => {
                if poe2 { waystones(&mut out, waystones_from, level) } else { maps(&mut out) }
                continue;
            }
            _ => {}
        }
        if i > 0 {
            out.push('\n');
        }
        let Some((before, rest)) = line.split_once('{') else {
            out.push_str(line);
            continue;
        };
        let (token, after) = rest.split_once('}').unwrap();
        out.push_str(before);
        match token {
            "TYPE" => out.push_str(strictness.unwrap_or("2-SEMI-STRICT")),
            "HIDE" => out.push_str(if soft { "Show" } else { "Hide" }),
            "SMALL" => out.push_str(if soft { "26" } else { "18" }),
            "FLASKRARITY" => out.push_str(if level as f64 >= tune.flasks_off_from { "<= Magic" } else { "Normal" }),
            "JEWELS" => out.push_str(if level as f64 >= tune.rare_jewels_off_from { "Hide" } else { "Show" }),
            _ => out.push_str(&quoted(match token {
                "GEAR" => if poe2 { t::GEAR_CLASSES_2 } else { t::OWN_GEAR_CLASSES },
                "FLASKS" => if poe2 { FLASKS2 } else { FLASKS },
                "FLASKS+" => FLASKS2_CHARMS,
                "CURRENCY" => if poe2 { t::OWN_CURRENCY2 } else { t::OWN_CURRENCY },
                "OTHER" => if poe2 { t::OWN_OTHER2 } else { t::OWN_OTHER },
                "GEMS" => t::GEM_CLASSES_2,
                "CHEAP" => t::CHEAP_STACKS,
                "NEWEST" => t::NEWEST_FLASKS,
                _ => unreachable!("{token}"),
            })),
        }
        out.push_str(after);
    }
    // The template's last line is the empty one its joined lines end with.
    out.push('\n');
    out
}

/// Maps and waystones drop often: 30% quieter than the other sounds (Guy, 1 Jan 2027).
const MAP_VOLUME: i64 = 210;
fn maps(out: &mut String) {
    for (i, band) in t::MAP_BANDS.iter().enumerate() {
        let _ = write!(out, "\nShow # $type->woke->rest $tier->maps{}\n\tClass == \"Maps\"\n\tMapTier >= {}", band.from, band.from);
        if i > 0 {
            let _ = write!(out, "\n\tMapTier < {}", t::MAP_BANDS[i - 1].from);
        }
        let size = if band.from >= 11 { 45 } else if band.from >= 6 { 40 } else { 35 };
        let _ = write!(out, "\n\tSetFontSize {size}\n\tSetTextColor {}\n\tSetBorderColor {}\n\tSetBackgroundColor {}", joined(band.text), joined(band.border), joined(band.background));
        if band.from >= 6 {
            let _ = write!(out, "\n\tPlayAlertSound {} {MAP_VOLUME}", if band.from >= 11 { 5 } else { 4 });
        }
        let _ = write!(out, "\n\tMinimapIcon {} White Square", if band.from >= 11 { 1 } else { 2 });
        out.push('\n');
    }
    // Maps with no tier (Valdo, Nightmare, Shaper guardian, Vaal Temple...).
    let b = &t::MAP_BANDS[0];
    let _ = write!(
        out,
        "\nShow # $type->woke->rest $tier->mapsother\n\tClass == \"Maps\"\n\tSetFontSize 45\n\tSetTextColor {}\n\tSetBorderColor {}\n\tSetBackgroundColor {}\n\tPlayAlertSound 5 {MAP_VOLUME}\n\tMinimapIcon 1 White Square\n",
        joined(b.text), joined(b.border), joined(b.background)
    );
}

struct Band {
    from: i64,
    size: i64,
    border: [f64; 3],
    bg: [f64; 3],
    sound: Option<&'static str>,
    icon: u8,
}
const WAYSTONE_BANDS: [Band; 3] = [
    Band { from: 11, size: 45, border: [255.0, 170.0, 90.0], bg: [104.0, 40.0, 0.0], sound: Some("5"), icon: 1 },
    Band { from: 6, size: 40, border: [255.0, 205.0, 60.0], bg: [74.0, 56.0, 0.0], sound: Some("4"), icon: 2 },
    Band { from: 1, size: 35, border: [225.0; 3], bg: [44.0, 48.0, 56.0], sound: None, icon: 2 },
];

/// The area level a waystone tier plays at.
pub fn waystone_area(tier: i64) -> i64 {
    if tier == 0 { 0 } else { 64 + tier }
}
const WAYSTONE_GAP: [i64; 7] = [0, 0, 0, 0, 0, 5, 4];

/// No text colour: the game's own shows a waystone's rarity. Its tier is the box, size and sound;
/// a red outline and icon say corrupted.
fn waystones(out: &mut String, from: f64, level: usize) {
    const RED: [f64; 3] = [255.0, 35.0, 35.0];
    let rule = |out: &mut String, tier: &str, conds: &str, b: &Band, red: bool, (size, sound, icon): (i64, Option<&str>, u8)| {
        let _ = write!(out, "\nShow # $type->woke->rest $tier->{tier}\n\tClass == \"Waystones\"{conds}");
        let _ = write!(out, "\n\tSetFontSize {size}\n\tSetBorderColor {} 255\n\tSetBackgroundColor {} 255", joined(if red { &RED } else { &b.border }), joined(&b.bg));
        if let Some(s) = sound {
            let _ = write!(out, "\n\tPlayAlertSound {s} {MAP_VOLUME}");
        }
        let _ = write!(out, "\n\tMinimapIcon {icon} {} Square", if red { "Red" } else { "White" });
    };
    let span = |i: usize| {
        let mut s = format!("\n\tWaystoneTier >= {}", WAYSTONE_BANDS[i].from);
        if i > 0 {
            let _ = write!(s, "\n\tWaystoneTier < {}", WAYSTONE_BANDS[i - 1].from);
        }
        s
    };
    for (tier, conds, sound, icon) in [("mapscorrupt7", "\n\tCorrupted True\n\tHasExplicitMod >= 7 \"a\" \"e\" \"i\" \"o\" \"u\" \"y\"", "5", 0), ("mapsenchanted", "\n\tAnyEnchantment True", "4", 1)] {
        for (i, b) in WAYSTONE_BANDS.iter().enumerate() {
            rule(out, tier, &format!("{conds}{}", span(i)), b, true, (b.size, Some(sound), icon));
            out.push('\n');
        }
    }
    if from > 1.0 {
        let _ = write!(out, "\nHide # $type->woke->rest $tier->mapsbelow\n\tClass == \"Waystones\"\n\tWaystoneTier < {}\n\tSetFontSize 18\n", js::num(from.min(17.0)));
    }
    let gap = WAYSTONE_GAP[level];
    if gap > 0 {
        for tier in (1..=16).rev().filter(|x| x - gap >= 1) {
            let _ = write!(out, "\nHide # $type->woke->rest $tier->mapsunder\n\tClass == \"Waystones\"\n\tRarity Normal Magic\n\tWaystoneTier <= {}\n\tAreaLevel >= {}\n\tSetFontSize 18\n", tier - gap, waystone_area(tier));
        }
    }
    let corrupted = [("\n\tCorrupted True", true), ("", false)];
    for tier in (1..=16).rev().filter(|x| *x as f64 >= from) {
        // An upgrade: its own colours, a band louder, with a beam.
        let at = WAYSTONE_BANDS.iter().position(|b| tier >= b.from).unwrap();
        let up = &WAYSTONE_BANDS[at.saturating_sub(1)];
        for (more, red) in corrupted {
            let conds = format!("\n\tWaystoneTier == {tier}\n\tAreaLevel < {}{more}", waystone_area(tier));
            rule(out, &format!("mapsup{tier}"), &conds, &WAYSTONE_BANDS[at], red, ((up.size + 2).min(45), Some(up.sound.unwrap_or("4")), 0));
            out.push_str("\n\tPlayEffect White Temp\n");
        }
    }
    for (i, b) in WAYSTONE_BANDS.iter().enumerate() {
        for (more, red) in corrupted {
            rule(out, &format!("maps{}", b.from), &format!("{}{more}", span(i)), b, red, (b.size, b.sound, b.icon));
            out.push('\n');
        }
    }
}

/// Rules written as text, for the few that are easier to read that way.
pub fn rules(text: &str) -> Vec<Block> {
    doc::parse(text).chunks.into_iter().filter_map(|c| match c {
        doc::Chunk::Block(b) => Some(*b),
        doc::Chunk::Raw(_) => None,
    }).collect()
}

/// The rolls a unique shows for whatever its base is worth.
pub fn unique_specials(cx: &Ctx) -> Vec<Block> {
    let mut s = String::new();
    for (tier, conds) in if cx.poe2() { t::UNIQUE_SPECIALS2 } else { t::UNIQUE_SPECIALS } {
        let _ = write!(s, "Show # $type->uniques $tier->own{tier}\n\tRarity Unique\n");
        for c in *conds {
            let _ = writeln!(s, "\t{c}");
        }
        s.push_str("\tSetFontSize 45\n");
        s.push_str(match tier.as_str() {
            "6link" => "\tSetTextColor 175 96 37 255\n\tSetBorderColor 130 235 130 255\n\tSetBackgroundColor 53 13 13 255\n\tPlayEffect Green\n\tMinimapIcon 0 Green Star\n",
            "5link" => "\tSetTextColor 175 96 37 255\n\tSetBorderColor 0 240 190 255\n\tSetBackgroundColor 53 13 13 255\n\tPlayEffect Cyan Temp\n\tMinimapIcon 1 Cyan Star\n",
            _ => "\tSetBorderColor 255 255 255 255\n\tSetBackgroundColor 53 13 13 255\n\tMinimapIcon 1 Brown Star\n",
        });
        s.push_str("\tPlayAlertSound 3 300\n\n");
    }
    s.pop();
    rules(&s)
}

pub fn bottom(doc: &Doc) -> Option<usize> {
    doc.at(|b| b.kind == REST)
}

/// Where plain and magic gear starts hiding: in maps only, unless our
/// levelling rules are on (`lv`, their area conditions).
pub fn gear_hide_from(cx: &Ctx, doc: &mut Doc, lv: Option<&[Cond]>) {
    let Some(at) = doc.at(|b| b.kind == REST && b.tier == "plaingear") else { return };
    let ge = lv.and_then(|l| l.iter().find(|c| c.key == "AreaLevel" && c.op == ">=")).map(|c| js::number(c.first()));
    let from = match lv {
        None => Some(if cx.poe2() { 65.0 } else { 68.0 }),
        Some(_) => ge.filter(|n| *n >= 60.0),
    };
    let b = doc.chunks[at].block_mut().unwrap();
    b.conditions.retain(|c| c.key != "AreaLevel");
    if let Some(from) = from {
        b.conditions.insert(0, crate::cond!("AreaLevel", ">=", from));
    }
    b.dirty = true;
    let line = b.line;
    let exotic = js::unique(cx.ranks.x1.iter().chain(&cx.ranks.x2).cloned());
    if exotic.is_empty() || doc.at(|x| x.kind == REST && x.tier == "exoticgear").is_some() {
        return;
    }
    let mut add = rules(&format!(
        "Show # $type->woke->rest $tier->exoticgear\n\tRarity Normal Magic\n\tBaseType == {}\n\tSetFontSize 45\n\tSetTextColor 0 240 190 255\n\tSetBorderColor 0 240 190 255\n\tSetBackgroundColor 20 20 0 255\n\tPlayAlertSound 3 300\n\tMinimapIcon 1 Blue Diamond\n",
        quoted(&exotic)
    ));
    for x in &mut add {
        x.line = line;
        x.dirty = true;
    }
    doc.splice(at, add);
}

/// PoE 2: Vaal uniques.
pub fn vaal_uniques() -> Vec<Block> {
    let mut v = rules("Show # $type->woke->rest $tier->vaalmodunique\n\tHasVaalUniqueMod True\n\tRarity Unique\n\tSetFontSize 45\n\tSetTextColor 0 0 0 255\n\tSetBorderColor 0 240 190 255\n\tSetBackgroundColor 188 96 37 255\n\tPlayAlertSound 3 300\n\tPlayEffect Purple\n\tMinimapIcon 0 Purple Star\n\nShow # $type->woke->rest $tier->vaaluniques\n\tIsVaalUnique True\n\tRarity Unique\n\tSetFontSize 42\n\tSetTextColor 188 96 37 255\n\tSetBorderColor 188 96 37 255\n\tSetBackgroundColor 53 13 13 255\n\tPlayAlertSound 3 300\n\tPlayEffect Brown\n\tMinimapIcon 1 Brown Star\n");
    for b in &mut v {
        b.dirty = true;
        b.added = true;
    }
    v
}

/// PoE 2: gear with a socket more than its class can have. `weights`: the
/// classes the rare weights score, and from which item level.
pub fn oversocketed(weights: Option<(&[Str], f64)>) -> Vec<Block> {
    let skip = weights.map_or(&[][..], |w| w.0);
    let mut s = String::new();
    let mut put = |n: i64, cls: Vec<Str>, only: &[&str], any_rarity: bool| {
        if cls.is_empty() {
            return;
        }
        let _ = write!(s, "Show # $type->woke->rest $tier->oversocket{n}\n\tCorrupted False\n\tSockets >= {n}\n");
        if !any_rarity {
            s.push_str("\tRarity Normal Magic Rare\n");
        }
        for o in only {
            let _ = writeln!(s, "\t{o}");
        }
        let _ = write!(s, "\tClass == {}\n\tSetFontSize 42\n\tSetTextColor 240 0 0 255\n\tSetBorderColor 240 0 0 255\n\tSetBackgroundColor 70 0 20 255\n\tPlayAlertSound 3 300\n\tPlayEffect Orange\n\tMinimapIcon 0 Orange Pentagon\n\n", quoted(&cls));
    };
    for (n, all) in t::OVERSOCKET {
        put(*n, all.iter().filter(|x| !skip.contains(x)).cloned().collect(), &[], false);
        if let Some((_, from)) = weights {
            let mine: Vec<Str> = all.iter().filter(|x| skip.contains(x)).cloned().collect();
            put(*n, mine.clone(), &[&format!("ItemLevel < {}", js::num(from))], false);
            put(*n, mine, &["Identified True", "Rarity Rare"], true);
        }
    }
    s.pop();
    let mut v = rules(&s);
    for b in &mut v {
        b.dirty = true;
        b.added = true;
    }
    v
}
