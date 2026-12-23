//! The number tiles over the list: DPS and its damage types, defences, and the
//! chips for runes, sockets and a granted skill.
use super::dps::{ADDS_CHAOS, Split, roll_fill, weapon_dps};
use crate::filters::types::{Fold, FilterOrGroup, FilterTag, Range, StatFilter};
use woke_core::parser::item::ParsedItem;
use woke_core::parser::modifiers::ModifierType as T;
use woke_core::parser::q20::trade_max_quality;
use woke_core::GameData;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paint { Plain, Phys, Fire, Cold, Lightning, /** Elemental, types not told apart. */ Ele, Chaos, Armour, Evasion, EnergyShield, Ward }

#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    pub key: &'static str,
    pub label: &'static str,
    /// What a click searches, for the hover text.
    pub name: &'static str,
    pub text: String,
    /// 0 to 1 up its range; `None` when nothing can roll it.
    pub fill: Option<f64>,
    /// One colour, or an elemental mix.
    pub paint: Vec<Paint>,
    /// The row it picks, by its place in the preset's rows.
    pub row: Option<usize>,
    /// The same on every copy of this unique unless something raised it.
    pub fixed: bool,
    pub range: Option<CellRange>,
}

/// The least and most the number could be, as shown.
#[derive(Debug, Clone, PartialEq)]
pub struct CellRange { pub min: String, pub max: String, pub note: String, pub at_max: bool }

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tiles {
    /// Each group is one strip: a weapon's DPS with its damage types, then each number alone.
    pub groups: Vec<Vec<Cell>>,
    /// Each damage type's share, for the DPS bar of a weapon with two or more.
    pub split: Vec<(Paint, f64)>,
}
impl Tiles {
    pub fn cells(&self) -> impl Iterator<Item = &Cell> {
        self.groups.iter().flatten()
    }
}

fn name(id: &str) -> Option<&'static str> {
    Some(match id {
        "item.total_dps" => "Total DPS",
        "item.physical_dps" => "Physical DPS",
        "item.elemental_dps" => "Elemental DPS",
        "item.aps" => "Attacks per Second",
        "item.crit" => "Critical Strike Chance",
        "item.armour" => "Armour",
        "item.evasion_rating" => "Evasion Rating",
        "item.energy_shield" => "Energy Shield",
        "item.ward" => "Ward",
        "item.block" => "Block",
        "item.base_percentile" => "Base Percentile",
        _ => return None,
    })
}

/// A property row a tile stands for.
pub fn is_header_row(f: &StatFilter) -> bool {
    f.tag == FilterTag::Property && f.trade_id.first().is_some_and(|id| name(id).is_some())
}

fn is_fixed(f: &StatFilter) -> bool {
    matches!(f.hidden, Some("filters.hide_const_roll" | "hide_variable_by_base_percentile_only"))
}

/// Picking a number: its row isn't a hidden one any more, and a fixed number
/// searches at least this item's.
pub fn pick_fixed(f: &mut StatFilter) {
    let fixed = is_fixed(f);
    f.hidden = None;
    if let Some(r) = f.roll.as_mut().filter(|r| fixed && r.min.is_none()) { r.min = Some(r.value) }
}

/// As JavaScript's toFixed: halves go up by the number's exact value.
fn fixed(n: f64, dp: usize) -> String {
    let text = format!("{n:.dp$}");
    // Rust rounds an exact half to even.
    let scale = 10f64.powi(dp as i32);
    if (n * scale).fract().abs() == 0.5 && (n * scale) / scale == n {
        let up = ((n * scale).abs() + 0.5).floor() * n.signum() / scale;
        return format!("{up:.dp$}");
    }
    text
}

/// A plain copy loses its roll ranges, so every mod reads as at its top: no range then.
fn has_roll_ranges(item: &ParsedItem) -> bool {
    let mut rolled = item.new_mods.iter().filter(|m| matches!(m.info.kind, T::Explicit | T::Crafted | T::Fractured)).peekable();
    rolled.peek().is_none() || rolled.any(|m| {
        m.info.tier.is_some() || m.info.rank.is_some()
            || m.stats.iter().any(|s| s.roll.as_ref().is_some_and(|r| r.min != r.max))
    })
}

type Found<'a> = Option<(usize, &'a StatFilter)>;

struct Making<'a> { found: Found<'a>, value: f64, dp: usize, suffix: &'static str, computed: Option<Range>, note: &'a str, quality: bool }

impl Making<'_> {
    fn cell(self, key: &'static str, label: &'static str, paint: Vec<Paint>, fill: Option<f64>) -> Cell {
        let row = self.found.map(|f| f.1);
        let mut c = Cell {
            key, label, name: label, text: fixed(self.value, self.dp) + self.suffix, fill, paint,
            row: self.found.map(|f| f.0), fixed: row.is_some_and(is_fixed), range: None,
        };
        if fill.is_some() && !self.note.is_empty() { c.range = self.range(&c) }
        c
    }

    fn range(&self, c: &Cell) -> Option<CellRange> {
        let roll = self.found.map(|f| f.1).filter(|f| is_header_row(f)).and_then(|f| f.roll.as_ref());
        let own = roll.and_then(|r| r.bounds);
        let range = own.or(self.computed)?;
        let value: f64 = c.text.trim_end_matches('%').parse().ok()?;
        // One unit of the value's real precision: a row's decimals go from 10 up.
        let places = match (own.is_some(), roll.is_some_and(|r| r.dp)) {
            (true, true) => if range.max.abs() >= 10. { 0 } else if range.max.abs() < 2.3 { 2 } else { 1 },
            (true, false) => 0,
            _ => self.dp,
        };
        let step = 10f64.powi(-(places.min(self.dp) as i32));
        // Over the max: something not counted here raised it. No max rather than a wrong one.
        if value > range.max + step + 1e-9 { return None }
        let at_max = value >= range.max - if self.quality { 2. } else { 1. } * step - 1e-9;
        let show = |n: f64| fixed(n, self.dp) + self.suffix;
        Some(CellRange { min: show(range.min.min(value)), max: show(range.max.max(value)), note: self.note.into(), at_max })
    }
}

fn ele_paint(s: &Split) -> Vec<Paint> {
    let has: Vec<Paint> = [(s.fire, Paint::Fire), (s.cold, Paint::Cold), (s.lightning, Paint::Lightning)]
        .into_iter().filter(|p| p.0 > 0.).map(|p| p.1).collect();
    if has.is_empty() { vec![Paint::Ele] } else { has }
}

pub fn build(data: &GameData, item: &ParsedItem, stats: &[FilterOrGroup]) -> Option<Tiles> {
    let category = item.category.as_ref()?;
    let rows = || stats.iter().enumerate().filter_map(|(i, s)| match s { FilterOrGroup::Row(f) => Some((i, f)), _ => None });
    let prop = |id: &str| rows().find(|(_, f)| is_header_row(f) && f.trade_id[0] == id);
    if !rows().any(|(_, f)| is_header_row(f)) { return None }

    let note = "these mods at their top rolls";
    let quality = trade_max_quality(item);
    let note_q = if quality > 0. { format!("{note}, at {quality}% quality") } else { note.into() };
    let note_base = format!("the base and {note_q}");
    let bounds_fill = |f: Found| {
        let r = f?.1.roll.as_ref()?;
        roll_fill(r.value, r.bounds?.min, r.bounds?.max)
    };
    // A number with its own row shows the row's value, so the two match.
    let shown = |computed: f64, f: Found| f.filter(|f| is_header_row(f.1)).and_then(|f| f.1.roll.as_ref()).map_or(computed, |r| r.value);
    let value = |f: Found| f.and_then(|f| f.1.roll.as_ref()).map(|r| r.value);

    let mut out = Tiles::default();
    if category.is_weapon() {
        let d = weapon_dps(data, item).ok()?;
        let chaos_row = rows().find(|(_, f)| f.stat_ref == ADDS_CHAOS && f.tag != FilterTag::Property && f.tag != FilterTag::Type(T::Pseudo));
        let parts = [
            ("phys", d.phys, prop("item.physical_dps"), vec![Paint::Phys]),
            ("ele", d.ele, prop("item.elemental_dps"), ele_paint(&d.split)),
            ("chaos", d.chaos, chaos_row, vec![Paint::Chaos]),
        ];
        let present: Vec<_> = parts.into_iter().filter(|p| p.1.value > 0.).collect();
        // The big number of a weapon with one damage type picks that type's row.
        let big = prop("item.total_dps").or_else(|| match &present[..] { [only] => only.2, _ => None });
        let phys = d.phys.value > 0.;
        let mut strip = vec![Making {
            found: big, value: shown(d.total.value, big), dp: 0, suffix: "",
            computed: Some(Range { min: d.total.min, max: d.total.max }), note: if phys { &note_q } else { note }, quality: phys,
        }.cell("dps", "DPS", vec![Paint::Plain], roll_fill(d.total.value, d.total.min, d.total.max))];
        if present.len() > 1 {
            for (key, roll, found, paint) in present {
                let phys = key == "phys";
                strip.push(Making {
                    found, value: shown(roll.value, found), dp: 0, suffix: "",
                    computed: Some(Range { min: roll.min, max: roll.max }), note: if phys { &note_q } else { note }, quality: phys,
                }.cell(key, key, paint, roll_fill(roll.value, roll.min, roll.max)));
            }
        }
        out.groups.push(strip);
        let aps = prop("item.aps");
        if let Some(v) = value(aps) {
            out.groups.push(vec![Making { found: aps, value: v, dp: 2, suffix: "", computed: Some(Range { min: d.aps.min, max: d.aps.max }), note, quality: false }
                .cell("aps", "aps", vec![Paint::Plain], roll_fill(d.aps.value, d.aps.min, d.aps.max))]);
        }
        let crit = prop("item.crit");
        if let Some(v) = value(crit) {
            out.groups.push(vec![Making { found: crit, value: v, dp: 1, suffix: "%", computed: None, note, quality: false }
                .cell("crit", "crit", vec![Paint::Plain], bounds_fill(crit))]);
        }
        let s = d.split;
        out.split = [(Paint::Phys, s.phys), (Paint::Fire, s.fire), (Paint::Cold, s.cold), (Paint::Lightning, s.lightning), (Paint::Ele, s.ele), (Paint::Chaos, s.chaos)]
            .into_iter().filter(|p| p.1 > 0.).collect();
        if out.split.len() < 2 { out.split.clear() }
    } else if category.is_armour() {
        for (id, key, label, paint) in [
            ("item.armour", "armour", "AR", Paint::Armour),
            ("item.evasion_rating", "evasion", "EV", Paint::Evasion),
            ("item.energy_shield", "es", "ES", Paint::EnergyShield),
            ("item.ward", "ward", "ward", Paint::Ward),
        ] {
            let found = prop(id);
            if let Some(v) = value(found) {
                out.groups.push(vec![Making { found, value: v, dp: 0, suffix: "", computed: None, note: &note_base, quality: true }.cell(key, label, vec![paint], bounds_fill(found))]);
            }
        }
        let block = prop("item.block");
        if let Some(v) = value(block) {
            out.groups.push(vec![Making { found: block, value: v, dp: 0, suffix: "%", computed: None, note, quality: false }.cell("block", "block", vec![Paint::Plain], bounds_fill(block))]);
        }
        let base = prop("item.base_percentile");
        if let Some(v) = value(base) {
            out.groups.push(vec![Making { found: base, value: v, dp: 0, suffix: "%", computed: None, note: "", quality: false }.cell("base", "base", vec![Paint::Plain], roll_fill(v, 0., 100.))]);
        }
    }
    if out.groups.is_empty() { return None }

    let ranges = has_roll_ranges(item);
    for c in out.groups.iter_mut().flatten() {
        c.name = match c.row {
            Some(i) => name(&stats[i].head().trade_id[0]).unwrap_or("the chaos damage mod"),
            None if c.key == "dps" => "Total DPS",
            None => c.label,
        };
        if c.fixed || !ranges { c.range = None }
    }
    Some(out)
}

/// A rune line, gem sockets or a granted skill, as a chip.
#[derive(Debug, Clone, PartialEq)]
pub struct Chip {
    /// "Skill", "Rune", "Not" or nothing.
    pub kind: &'static str,
    /// Beside its icon: the skill's level, the rune line's number.
    pub num: String,
    /// The whole line, for the hover text.
    pub full: String,
    /// A granted skill's gem, for its tooltip.
    pub item_tip: Option<String>,
}

pub fn chip(f: &StatFilter) -> Chip {
    let n = f.roll.as_ref().map_or(String::new(), |r| r.value.to_string());
    let sockets = |kind: &str, full: &str| Chip {
        kind: "", num: format!("{n} {kind}{}", if n == "1" { "socket" } else { "sockets" }), full: format!("{full}: {n}"), item_tip: None,
    };
    match f.trade_id.first().map(String::as_str) {
        Some("item.rune_sockets") => return sockets("", "Augmentable Sockets"),
        Some("item.gem_sockets") => return sockets("gem ", "Gem Sockets"),
        _ => {}
    }
    if f.fold == Some(Fold::Skill) {
        let name = f.item_tip.clone().unwrap_or_else(|| f.text.strip_prefix("Grants Skill: ").unwrap_or(&f.text).into());
        return Chip { kind: "Skill", full: format!("Grants Skill: Level {n} {name}"), num: n, item_tip: f.item_tip.clone() };
    }
    let full = if f.roll.is_some() { f.text.replacen('#', &n, 1) } else { f.text.clone() };
    let kind = if f.not && !f.disabled { "Not" } else if f.tag == FilterTag::Type(T::Enchant) { "Rune" } else { "" };
    Chip { kind, num: line_number(&full).into(), full, item_tip: None }
}

/// "54%" of "54% increased Armour", "+9" of "+9 to Dexterity".
fn line_number(line: &str) -> &str {
    let Some(digit) = line.find(|c: char| c.is_ascii_digit()) else { return "" };
    let from = if line[..digit].ends_with(['+', '-']) { digit - 1 } else { digit };
    let digits = |at: usize| at + line[at..].bytes().take_while(u8::is_ascii_digit).count();
    let mut to = digits(digit);
    if line[to..].starts_with('.') && digits(to + 1) > to + 1 { to = digits(to + 1) }
    if line[to..].starts_with('%') { to += 1 }
    &line[from..to]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lines_number() {
        let got = ["54% increased Armour", "+9 to Dexterity", "Gain 1.5% of Life", "Level 3. Then", "No number"].map(line_number);
        assert_eq!(got, ["54%", "+9", "1.5%", "3", ""]);
    }
    #[test]
    fn rounds_as_javascript() {
        assert_eq!([fixed(2.5, 0), fixed(1.005, 2), fixed(0.5, 0), fixed(1234.4, 0)], ["3", "1.00", "1", "1234"]);
    }
}
