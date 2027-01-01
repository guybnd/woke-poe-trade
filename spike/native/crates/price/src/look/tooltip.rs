//! The item as the game's own tooltip, for the price check's tooltip look: its lines in the game's order and
//! words, each with the search row it picks. A total stands where the first mod it adds up was.
use super::divine::{self, Divine};
use super::kind::{self, Kind};
use super::order::{AffixSide, AffixSlots, affix_slots, is_empty_row, is_header_box, is_socket_box, side_of};
use super::tiles::{self, Paint};
use super::text;
use crate::filters::pickers;
use crate::filters::types::*;
use std::collections::HashSet;
use std::sync::Arc;
use woke_core::GameData;
use woke_core::parser::item::ParsedItem;
use woke_core::parser::meta::ItemCategory;
use woke_core::parser::modifiers::{ModifierMechanic as M, ModifierType as T, StatSource};
use woke_core::js;
use woke_core::parser::mods::{Generation, ParsedModifier, incr_roll};
use woke_core::parser::stats::ParsedStat;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone { White, /** Raised by a mod or quality. */ Raised, Of(Paint) }

#[derive(Debug, Clone, PartialEq)]
pub enum Words {
    /// One of the item's numbers: "Physical Damage", "46-86" and its DPS. `key` as its tile's.
    Prop { label: String, value: Vec<(String, Tone)>, dps: Option<String>, key: &'static str },
    /// As the game writes it, its ranges with it: "+94(85-99) to maximum Life".
    Line(String),
    /// The row's own words: a total, or what the item has no line for.
    Row,
    /// A group of rows under one switch.
    Group,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TipLine {
    /// Its place in the preset's rows; none for a line the site can't search.
    pub row: Option<usize>,
    pub words: Words,
    pub kind: Kind,
    pub side: Option<AffixSide>,
    /// How many mods this adds up.
    pub adds: Option<usize>,
    /// One of the mods of the open total over it.
    pub part: bool,
    /// The percent a catalyst raises this mod by.
    pub raised: Option<f64>,
    /// A Vaal Orb gave it.
    pub vaal: bool,
    /// How good the rolls behind this number are.
    pub divine: Option<Box<Divine>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part { Props, Enchants, /** The skills it grants. */ Skills, Implicits, Mods }

#[derive(Debug, Clone, Default)]
pub struct Tip {
    pub sections: Vec<(Part, Vec<TipLine>)>,
    pub slots: Option<AffixSlots>,
    /// The rows for an open prefix and an open suffix.
    pub empty: [Option<usize>; 2],
    /// PoE 2's sockets row.
    pub sockets: Option<usize>,
    /// Rows of the search the tooltip has no line for, and that aren't shown.
    pub hidden: usize,
    /// The lines an item picker stands in for: the pick each one is, and its words.
    pub picks: Vec<(String, String)>,
}
impl Tip {
    pub fn lines(&self) -> impl Iterator<Item = &TipLine> { self.sections.iter().flat_map(|s| &s.1) }
}

const GRANTS: &str = "Grants Skill: ";
/// "Grants Skill: Level 17 Eternal Screams (Max Level 18)" is of "Eternal Screams".
pub fn skill_name(line: &str) -> &str {
    let rest = line.strip_prefix(GRANTS).unwrap_or(line);
    let rest = rest.strip_prefix("Level ").and_then(|r| r.split_once(' ')).filter(|r| r.0.bytes().all(|b| b.is_ascii_digit())).map_or(rest, |r| r.1);
    rest.split(" (").next().unwrap_or(rest).trim()
}
/// A total of one mod that asks for something else than the mod says: "38% total Elemental Resistance" for one to Lightning.
fn says_other(f: &StatFilter, words: &str) -> bool {
    let plain = |s: &str| bare(s).split_whitespace().filter(|w| !matches!(*w, "total" | "to" | "increased")).collect::<Vec<_>>().join(" ");
    plain(&text::row_text(f)) != plain(words)
}
const EXACT_ELEMENT: &str = "filters.hide_ele_res";

/// "+94(85-99) to maximum Life" is "# to maximum Life".
fn bare(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(c) = rest.chars().next() {
        let number = |s: &str| s.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ',')).unwrap_or(s.len());
        if c.is_ascii_digit() || c == '#' {
            let n = if c == '#' { 1 } else { rest[..number(rest)].trim_end_matches(['.', ',']).len() };
            rest = &rest[n..];
            if out.ends_with(['+', '-']) { out.pop(); }
            out.push('#');
            // Its range.
            if let Some(end) = rest.strip_prefix('(').and_then(|r| r.find(')')) && rest[1..=end].chars().all(|c| c.is_ascii_digit() || ".,-+".contains(c)) { rest = &rest[end + 2..] }
        } else {
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    out.trim().to_lowercase()
}
/// What the copy says after a line of its own: "(rune)", "(implicit)".
fn untagged(line: &str) -> &str {
    let line = line.split(" \u{2014} ").next().unwrap_or(line).trim();
    ["rune", "implicit", "enchant", "crafted", "fractured", "desecrated", "augmented", "scourge", "mutated"].iter().find_map(|t| line.strip_suffix(&format!(" ({t})"))).unwrap_or(line)
}
fn sections(raw: &str) -> Vec<Vec<&str>> {
    raw.split("--------").map(|s| s.lines().map(str::trim).filter(|l| !l.is_empty()).collect()).collect()
}

/// The words of a mod's stat as the copy has them; without a copy, or where it says it another way, put together again.
struct Copy<'a> { lines: Vec<(&'a str, String, bool)>, poe2: bool }
impl<'a> Copy<'a> {
    /// A rune's line is no mod's, though a mod can say the same.
    fn new(raw: &'a str, poe2: bool) -> Copy<'a> {
        let lines = sections(raw).into_iter().skip(1).flatten().filter(|l| !l.starts_with('{') && !l.ends_with(" (rune)")).map(untagged).map(|l| (l, bare(l), false)).collect();
        Copy { lines, poe2 }
    }
    fn words(&mut self, s: &ParsedStat) -> String {
        let want: Vec<String> = s.translation.string.lines().map(bare).collect();
        let mut all = (0..self.lines.len()).filter(|&i| i + want.len() <= self.lines.len() && want.iter().enumerate().all(|(k, w)| !self.lines[i + k].2 && self.lines[i + k].1 == *w));
        // Two mods can say the same: the one with this one's number.
        let value = s.roll.as_ref().map(|r| r.pair.map_or(r.value, |p| p[0]).abs());
        let first = all.next();
        let at = first.into_iter().chain(all).find(|&i| value.is_none_or(|v| self.lines[i].0.split(|c: char| !c.is_ascii_digit() && c != '.').any(|n| n.parse() == Ok(v)))).or(first);
        if let Some(at) = at {
            for l in &mut self.lines[at..at + want.len()] { l.2 = true }
            return self.lines[at..at + want.len()].iter().map(|l| l.0).collect::<Vec<_>>().join("\n");
        }
        said(s, self.poe2)
    }
}
/// A stat's words put together from its numbers.
fn said(s: &ParsedStat, poe2: bool) -> String {
        let roll = s.roll.as_ref();
        let ranges = roll.and_then(|r| r.ranges.as_ref()).map(|r| text::LineRanges { ranges: r.iter().map(|r| (r.min != r.max).then_some(Range { min: r.min, max: r.max })).collect(), top: false });
        text::line(&s.translation.string, roll.map(|r| if s.translation.negate == Some(true) { r.value.abs() } else { r.value }), roll.and_then(|r| r.pair), ranges.as_ref(), poe2).into_iter().map(|p| p.0).collect()
}
/// The percent a catalyst raises this stat by.
fn raise(of: &ParsedModifier, s: &ParsedStat) -> Option<f64> { js::truthy(of.info.roll_incr).filter(|_| s.roll.as_ref().is_some_and(|r| !r.unscalable)) }
/// The stat with every number raised: the copy has them as they were rolled.
fn raised(s: &ParsedStat, by: f64) -> ParsedStat {
    let mut s = s.clone();
    if let Some(r) = &mut s.roll {
        let decimals = if r.dp.is_on() { 2 } else { 0 };
        let up = |v: f64| incr_roll(v, by, decimals);
        (r.value, r.min, r.max) = (up(r.value), up(r.min), up(r.max));
        r.pair = r.pair.map(|p| p.map(up));
        for x in r.ranges.iter_mut().flatten() { (x.min, x.max) = (up(x.min), up(x.max)) }
    }
    s
}

/// One stat of one of the item's mods.
struct Own { of: Arc<ParsedModifier>, stat: ParsedStat, words: String }
impl Own {
    fn is(&self, s: &StatSource) -> bool {
        (Arc::ptr_eq(&self.of, &s.modifier) || self.of.info == s.modifier.info && self.of.stats.len() == s.modifier.stats.len()) && self.stat.stat.ref_ == s.stat.stat.ref_
            && self.stat.translation.string == s.stat.translation.string && self.stat.roll == s.stat.roll
    }
    fn part(&self) -> Part { part_as(self.of.info.kind) }
    fn vaal(&self) -> bool { self.of.info.mechanic == Some(M::Corruption) }
    fn side(&self) -> Option<AffixSide> {
        match self.of.info.generation? { Generation::Prefix => Some(AffixSide::Prefix), Generation::Suffix => Some(AffixSide::Suffix) }
    }
    fn kind(&self) -> Kind { kind_as(self.of.info.kind, self.of.info.mechanic) }
}
fn part_as(kind: T) -> Part { match kind { T::Enchant => Part::Enchants, T::Implicit => Part::Implicits, _ => Part::Mods } }
fn kind_as(kind: T, mechanic: Option<M>) -> Kind {
    match kind { T::Enchant => Kind::Enchant, T::Implicit => Kind::Implicit, T::Crafted => Kind::Crafted, T::Fractured => Kind::Fractured, T::Scourge => Kind::Scourge, _ if mechanic == Some(M::Cultivated) => Kind::Cultivated, _ => Kind::Explicit }
}

fn part_of(f: &StatFilter) -> Part {
    match kind::section(f) { kind::Section::Property => Part::Props, kind::Section::Enchant => Part::Enchants, kind::Section::Implicit => Part::Implicits, kind::Section::Explicit => Part::Mods }
}

const ELEMENTS: [(&str, Paint); 3] = [("Fire", Paint::Fire), ("Cold", Paint::Cold), ("Lightning", Paint::Lightning)];

fn dps_name(key: &str) -> &'static str { match key { "phys" => "Physical DPS", "ele" => "Elemental DPS", _ => "Chaos DPS" } }

/// The item's numbers, as the copy lists them.
fn props(item: &ParsedItem, stats: &[FilterOrGroup], tiles: Option<&tiles::Tiles>, as_it_is: bool) -> Vec<TipLine> {
    let mut out: Vec<TipLine> = vec![];
    let cells: Vec<&tiles::Cell> = tiles.iter().flat_map(|t| t.cells()).collect();
    let line = |row, label: &str, value, dps, key| TipLine { row, words: Words::Prop { label: label.into(), value, dps, key }, kind: Kind::Local, side: None, adds: None, part: false, raised: None, vaal: false, divine: None };
    let stops = |l: &str| l.starts_with(['{', '"']) || ["Requires", "Requirements", "Sockets", "Item Level", "Level", "Str", "Dex", "Int"].iter().any(|w| l.strip_prefix(w).is_some_and(|r| r.starts_with(':')));
    let all = sections(&item.raw_text);
    let own = all.iter().skip(1).take(2).take_while(|s| s.first().is_some_and(|l| !stops(l))).find(|s| s.iter().any(|l| l.contains(": ")));
    let by_label = |label: &str| stats.iter().position(|s| matches!(s, FilterOrGroup::Row(f) if !is_header_box(f) && text::row_text(f).split_once(':').is_some_and(|(l, _)| l == label || label == "Pack Size" && l == "Monster Pack Size")));
    let mut elements: Option<usize> = None;
    // A flask and a charm say what they do in whole sentences.
    let told = matches!(item.category, Some(ItemCategory::Flask | ItemCategory::Tincture | ItemCategory::Charm));
    let own = if told { all.iter().skip(1).take(2).find(|s| s.first().is_some_and(|l| !stops(l))) } else { own };
    for l in own.into_iter().flatten() {
        let Some((label, value)) = l.split_once(": ") else {
            if told && !l.starts_with("Currently has") { out.push(TipLine { row: None, words: Words::Line(l.replace(" (augmented)", "")), kind: Kind::Local, side: None, adds: None, part: false, raised: None, vaal: false, divine: None }) }
            continue
        };
        // It's in the name.
        if matches!(label, "Waystone Tier" | "Map Tier") { continue }
        let raised = value.contains("(augmented)");
        let element = label.strip_suffix(" Damage").and_then(|e| if e == "Elemental" { Some(Paint::Ele) } else { ELEMENTS.iter().find(|x| x.0 == e).map(|x| x.1) });
        let key = match label {
            _ if element.is_some() => "ele",
            "Physical Damage" => "phys", "Chaos Damage" => "chaos",
            "Critical Strike Chance" | "Critical Hit Chance" => "crit",
            "Attacks per Second" => "aps", "Reload Time" => "reload",
            "Armour" => "armour", "Evasion Rating" | "Evasion" => "evasion", "Energy Shield" => "es", "Ward" | "Runic Ward" => "ward",
            "Chance to Block" | "Block chance" | "Block Chance" | "Block" => "block",
            l if l.starts_with("Quality") => "quality",
            _ => "",
        };
        let cell = cells.iter().find(|c| !key.is_empty() && c.key == key);
        let row = match key { "chaos" | "quality" => by_label(label), "" => by_label(label), _ => cell.and_then(|c| c.row) };
        // Defences are searched as they are at 20% quality.
        let dps = match key {
            "armour" | "evasion" | "es" | "ward" if !as_it_is => cell.filter(|c| c.text != value.split(" (").next().unwrap_or(value).replace(',', "")).map(|c| format!("{} at 20%", c.text)),
            _ => None,
        };
        // A weapon says its DPS, which is what a click searches.
        if let ("phys" | "ele" | "chaos", Some(c)) = (key, cell) {
            if key == "ele" && elements.is_some() { continue }
            if key == "ele" { elements = Some(out.len()) }
            out.push(line(row, dps_name(key), vec![(c.text.clone(), Tone::White)], None, key));
            continue
        }
        // Which colour each of PoE 1's numbers has: the item's own mods, in the game's order.
        let added: Vec<Paint> = ELEMENTS.iter().filter(|(e, _)| item.new_mods.iter().flat_map(|m| &m.stats).any(|s| s.stat.ref_ == format!("Adds # to # {e} Damage"))).map(|x| x.1).collect();
        let pieces: Vec<&str> = if element.is_some() { value.split(", ").collect() } else { vec![value] };
        let many = pieces.len();
        let value: Vec<(String, Tone)> = pieces.into_iter().enumerate().map(|(i, v)| {
            let said = ELEMENTS.iter().find(|(e, _)| v.contains(&format!("({})", e.to_lowercase()))).map(|x| x.1);
            let tone = match element { Some(e) => Tone::Of(said.unwrap_or(if e != Paint::Ele { e } else if added.len() == many { added[i] } else { e })), _ if key == "chaos" => Tone::Of(Paint::Chaos), _ if raised => Tone::Raised, _ => Tone::White };
            let v = v.split(" (").next().unwrap_or(v).trim();
            (v.to_owned(), tone)
        }).collect();
        // One line for all of them, as they are searched together.
        if let Some(at) = elements.filter(|_| element.is_some()) {
            if let Words::Prop { label, value: v, .. } = &mut out[at].words { *label = "Elemental Damage".into(); v.extend(value) }
            continue;
        }
        if element.is_some() { elements = Some(out.len()) }
        out.push(line(row, label, value, dps, key));
    }
    // Several kinds of damage: what they come to.
    if let Some(all) = cells.iter().find(|c| c.key == "dps" && c.row.is_some()) {
        let last = out.iter().rposition(|l| matches!(&l.words, Words::Prop { key, .. } if matches!(*key, "phys" | "ele" | "chaos"))).map_or(0, |i| i + 1);
        let kinds = out.iter().filter(|l| matches!(&l.words, Words::Prop { key, .. } if matches!(*key, "phys" | "ele" | "chaos"))).count();
        if kinds == 1 { let l = &mut out[last - 1]; l.row = all.row; if let Words::Prop { label, value, key, .. } = &mut l.words { (*label, *value) = (dps_name(key).into(), vec![(all.text.clone(), Tone::White)]) } }
        else {
            // One made without a copy can have a single kind, and no line of its own for it.
            let of = all.row.and_then(|at| stats[at].head().trade_id.first()).map(String::as_str);
            let label = match of { Some("item.physical_dps") => "Physical DPS", Some("item.elemental_dps") => "Elemental DPS", _ => "Total DPS" };
            // A rune's chaos isn't counted: then it is the DPS of the other kind alone.
            let alone = match of { Some("item.physical_dps") => "phys", Some("item.elemental_dps") => "ele", _ => "" };
            if let Some(l) = out.iter_mut().find(|l| matches!(&l.words, Words::Prop { key, .. } if !alone.is_empty() && *key == alone)) {
                l.row = all.row;
                if let Words::Prop { label: l, value, .. } = &mut l.words { (*l, *value) = (label.into(), vec![(all.text.clone(), Tone::White)]) }
            } else { out.insert(last, line(all.row, label, vec![(all.text.clone(), Tone::White)], None, "dps")) }
        }
    }
    // What the game doesn't write on the item, and what was made without a copy.
    for c in cells.iter().filter(|c| c.row.is_some() && c.key != "chaos") {
        if out.iter().any(|l| l.row == c.row) { continue }
        let hidden = c.row.is_some_and(|at| stats[at].head().hidden.is_some() && stats[at].head().disabled);
        // Defences are searched as they are at 20% quality.
        let dps = (!as_it_is && matches!(c.key, "armour" | "evasion" | "es" | "ward")).then(|| "at 20%".to_owned());
        if !hidden { out.push(line(c.row, c.name, vec![(c.text.clone(), Tone::White)], dps, c.key)) }
    }
    out
}

/// `opened`: the totals that are open, each with the rows of its mods. `hidden_too`: those the item has no line for as well.
/// `before_catalyst`: each mod as it was rolled, not as a catalyst raised it.
pub fn tooltip(data: &GameData, item: &ParsedItem, stats: &[FilterOrGroup], opened: &[(RowId, Vec<RowId>)], hidden_too: bool, before_catalyst: bool) -> Tip {
    let tiles = tiles::build(data, item, stats);
    let mut head = props(item, stats, tiles.as_ref(), data.is_poe2() && item.is_corrupted);
    // One for a weapon, where all its damage is. A search for its base has no DPS, just the damage.
    let key = |l: &TipLine| match &l.words { Words::Prop { key, .. } => *key, _ => "" };
    let says_dps = |l: &TipLine| matches!(&l.words, Words::Prop { label, .. } if label.ends_with("DPS"));
    let whole = head.iter().position(|l| key(l) == "dps").or_else(|| head.iter().position(|l| matches!(key(l), "phys" | "ele" | "chaos") && says_dps(l)));
    for (i, l) in head.iter_mut().enumerate() {
        l.divine = if whole == Some(i) { divine::of_weapon(data, item) } else { divine::of_defence(data, item, key(l)) }.map(Box::new);
    }
    let mut used: HashSet<usize> = head.iter().filter_map(|l| l.row).collect();
    used.extend(tiles.iter().flat_map(|t| t.cells()).filter(|c| c.key != "chaos").filter_map(|c| c.row));
    let mut copy = Copy::new(&item.raw_text, data.is_poe2());
    let own: Vec<Own> = item.new_mods.iter().flat_map(|m| m.stats.iter().map(move |s| (m, s))).filter(|(_, s)| !s.stat.ref_.starts_with("Quality")).map(|(m, s)| Own { of: m.clone(), stat: s.clone(), words: { let own = copy.words(s); match raise(m, s) { Some(by) if !before_catalyst => { let up = said(&raised(s, by), data.is_poe2()); if own.starts_with('+') && !up.starts_with('+') { format!("+{up}") } else { up } } _ => own } } }).collect();

    let row = |at: usize| match &stats[at] { FilterOrGroup::Row(f) => Some(f), _ => None };
    let is_mod = |f: &StatFilter| f.tag != FilterTag::Property && !is_empty_row(f) && !is_header_box(f) && !f.room_strip;
    // A total of one mod stands for it where it asks for more than that mod.
    let alone = |f: &StatFilter| crate::actions::is_total(f) && f.sources.len() == 1 && f.hidden.is_none() && own.iter().any(|o| o.is(&f.sources[0]) && says_other(f, &o.words));
    // Each stat's own row; else the total it is in. One that is hidden only where nothing better is.
    let mut mine: Vec<Option<usize>> = vec![None; own.len()];
    for (at, f) in stats.iter().enumerate().filter_map(|(i, _)| row(i).map(|f| (i, f))).filter(|(_, f)| is_mod(f) && f.sources.len() == 1 && !alone(f)) {
        let Some(k) = own.iter().position(|o| o.is(&f.sources[0])) else { continue };
        let shown = |at: usize| row(at).is_some_and(|f| f.hidden.is_none() || !f.disabled);
        // A line of two stats has one row for both.
        if mine[k].is_none_or(|was| !shown(was) && shown(at)) { mine[k] = Some(at) }
    }
    // The best single element is hidden, as asking for it costs more: one of the lines the total of all three opens into.
    let exact = (0..stats.len()).filter(|i| !used.contains(i)).find_map(|i| {
        let f = row(i).filter(|f| f.hidden == Some(EXACT_ELEMENT) && f.disabled)?;
        let holds = |t: &StatFilter| f.sources.iter().all(|s| t.sources.iter().any(|x| Arc::ptr_eq(&s.modifier, &x.modifier) && s.stat.stat.ref_ == x.stat.stat.ref_));
        let total = (0..stats.len()).find(|&k| k != i && row(k).is_some_and(|t| crate::actions::is_total(t) && t.hidden.is_none() && (t.sources.len() > 1 || alone(t)) && holds(t)))?;
        Some((i, stats[total].head().id))
    });
    let totals: Vec<(usize, Vec<usize>)> = (0..stats.len()).filter(|i| !used.contains(i)).filter_map(|i| {
        let f = row(i).filter(|_| exact.is_none_or(|e| e.0 != i)).filter(|f| is_mod(f) && (f.sources.len() > 1 || alone(f)) && (f.hidden.is_none() || !f.disabled || hidden_too))?;
        let in_it: Vec<usize> = (0..own.len()).filter(|&k| f.sources.iter().any(|s| own[k].is(s))).collect();
        (!in_it.is_empty()).then_some((i, in_it))
    }).collect();
    let in_total = |k: usize| totals.iter().any(|t| t.1.contains(&k));
    let hidden_row = |at: usize| row(at).is_some_and(|f| f.hidden.is_some() && f.disabled);
    let mut done: HashSet<usize> = HashSet::new();
    let mut lines: Vec<(Part, TipLine)> = vec![];
    if let Some((at, _)) = exact { done.insert(at); }
    let of_row = |at: usize, words: Words, part: bool, side: Option<AffixSide>| {
        let f = stats[at].head();
        let adds = (f.sources.len() > 1 || alone(f)).then_some(f.sources.len());
        let kind = if crate::actions::is_total(f) && adds.is_some() { Kind::Pseudo } else { kind::look(f).kind };
        TipLine { row: Some(at), words, kind, side, adds, part, raised: None, vaal: kind::from_vaal(f), divine: None }
    };
    let seed_group = |o: &Own| stats.iter().position(|s| matches!(s, FilterOrGroup::Group(g) if g.kind == GroupKind::One && g.stats.iter().any(|f| f.sources.len() == 1 && o.is(&f.sources[0]))));
    let mine_is = |k: usize| mine[k].filter(|at| !used.contains(at));
    let place = |t: &(usize, Vec<usize>)| t.1.iter().copied().find(|&k| own[k].part() == Part::Mods).unwrap_or(t.1[0]);
    for (k, o) in own.iter().enumerate() {
        for t in totals.iter().filter(|t| place(t) == k) {
            lines.push((o.part(), of_row(t.0, Words::Row, false, o.side())));
            done.insert(t.0);
            let Some((_, parts)) = opened.iter().find(|p| p.0 == stats[t.0].head().id) else { continue };
            for id in parts {
                let Some(at) = stats.iter().position(|s| s.head().id == *id) else { continue };
                let words = mine.iter().position(|m| *m == Some(at)).map_or(Words::Row, |k| Words::Line(own[k].words.clone()));
                let raised = mine.iter().position(|m| *m == Some(at)).and_then(|k| raise(&own[k].of, &own[k].stat));
                lines.push((o.part(), TipLine { raised, ..of_row(at, words, true, o.side()) }));
                done.insert(at);
            }
            if let Some((at, _)) = exact.filter(|e| e.1 == stats[t.0].head().id) { lines.push((o.part(), of_row(at, Words::Row, true, o.side()))) }
        }
        match mine_is(k) {
            Some(at) if done.contains(&at) => {}
            // The total stands for it.
            Some(at) if in_total(k) && hidden_row(at) => {}
            Some(at) => { done.insert(at); lines.push((o.part(), TipLine { raised: raise(&o.of, &o.stat), ..of_row(at, Words::Line(o.words.clone()), false, o.side()) })) }
            None if in_total(k) => {}
            // A timeless jewel's own line, which its group asks for with any of the leaders.
            None if seed_group(o).is_some_and(|at| !done.contains(&at)) => { let at = seed_group(o); done.extend(at); lines.push((o.part(), TipLine { row: at, words: Words::Line(o.words.clone()), kind: o.kind(), side: o.side(), adds: None, part: false, raised: None, vaal: o.vaal(), divine: None })) }
            None => lines.push((o.part(), TipLine { row: None, words: Words::Line(o.words.clone()), kind: o.kind(), side: o.side(), adds: None, part: false, raised: raise(&o.of, &o.stat), vaal: o.vaal(), divine: None })),
        }
    }
    for l in item.granted_skills.iter().flatten() {
        let words = format!("{GRANTS}{l}");
        let at = (0..stats.len()).find(|&i| !done.contains(&i) && row(i).is_some_and(|f| f.fold == Some(Fold::Skill) && f.item_tip.as_deref() == Some(skill_name(&words))));
        if let Some(at) = at { done.insert(at); }
        lines.push((Part::Skills, TipLine { row: at, words: Words::Line(words), kind: Kind::Explicit, side: None, adds: None, part: false, raised: None, vaal: false, divine: None }));
    }
    // What the search asks for and no line of the item says.
    let mut hidden = 0;
    for (at, s) in stats.iter().enumerate().filter(|(at, _)| !done.contains(at) && !used.contains(at)) {
        match s {
            // A map's kind and its count of mods have chips of their own.
            FilterOrGroup::Row(f) if f.map_kind.is_some() || item.category == Some(ItemCategory::Map) && f.stat_ref == "# Modifiers" => {}
            // A number this map hasn't got shows once it is asked for.
            FilterOrGroup::Row(f) if f.map_extra => if f.disabled && !hidden_too { hidden += 1 } else {
                hidden += usize::from(f.disabled);
                lines.push((Part::Props, of_row(at, Words::Row, false, None)));
            },
            FilterOrGroup::Row(f) if !(is_mod(f) || f.tag == FilterTag::Property && !is_header_box(f)) => {}
            // A folded total's own row, hidden, is no filter of its own.
            _ if s.head().disabled && s.head().hidden.is_some() && !hidden_too => hidden += 1,
            FilterOrGroup::Row(f) => {
                hidden += usize::from(f.disabled && f.hidden.is_some());
                lines.push((part_of(f), of_row(at, Words::Row, false, side_of(f).filter(|s| *s != AffixSide::Both))));
            }
            FilterOrGroup::Group(_) => lines.push((Part::Mods, TipLine { row: Some(at), words: Words::Group, kind: Kind::Explicit, side: None, adds: None, part: false, raised: None, vaal: false, divine: None })),
        }
    }
    // A catalyst's quality is one of the item's numbers already.
    for l in super::unknown::listed(item).into_iter().filter(|l| !l.text.starts_with("Quality")) { lines.push((part_as(l.kind), TipLine { row: None, words: Words::Line(l.text.clone()), kind: kind_as(l.kind, l.mechanic), side: None, adds: None, part: false, raised: None, vaal: l.mechanic == Some(M::Corruption), divine: None })) }

    let slots = affix_slots(data, item);
    if slots.is_some() { lines.sort_by_key(|l| (l.0, if l.0 == Part::Mods { l.1.side.map_or(2, |s| s as usize) } else { 0 })) } else { lines.sort_by_key(|l| l.0) }
    let mut out: Vec<(Part, Vec<TipLine>)> = vec![];
    for (part, line) in head.into_iter().map(|l| (Part::Props, l)).chain(lines) {
        match out.last_mut() { Some(s) if s.0 == part => s.1.push(line), _ => out.push((part, vec![line])) }
    }
    let empty = [AffixSide::Prefix, AffixSide::Suffix].map(|side| stats.iter().position(|s| matches!(s, FilterOrGroup::Row(f) if is_empty_row(f) && side_of(f) == Some(side))));
    // Whole mods are told by their list instead, which has them in the item's own look.
    let kind = pickers::picker_of(item, data.is_poe2()).filter(|k| !k.is_mods());
    let picks = kind.map_or(vec![], |kind| own.iter().filter_map(|o| Some((pickers::pick_of_line(item, kind, &o.of, &o.stat)?, o.words.clone()))).collect());
    Tip { picks, sections: out, slots, empty, sockets: stats.iter().position(|s| is_socket_box(s.head())), hidden }
}

/// What it takes to wear it: "Level" "61", "Dex" "47".
pub fn needs(raw: &str) -> Vec<(String, String)> {
    let plain = |v: &str| v.split(" (").next().unwrap_or(v).trim().to_owned();
    for s in sections(raw) {
        let Some(first) = s.first() else { continue };
        if *first == "Requirements:" { return s[1..].iter().filter_map(|l| l.split_once(": ")).map(|(l, v)| (l.chars().take(if l == "Level" { 5 } else { 3 }).collect(), plain(v))).collect() }
        // "Level 78, 163 (unmet) Dex".
        if let Some(all) = first.strip_prefix("Requires: ") {
            return all.split(", ").filter_map(|p| {
                let number: String = p.chars().filter(char::is_ascii_digit).collect();
                let word = p.split(' ').find(|w| w.chars().all(char::is_alphabetic) && !w.is_empty())?;
                (!number.is_empty()).then(|| (word.to_owned(), number))
            }).collect()
        }
    }
    vec![]
}
