//! What a mod row's tooltip says of its tiers (TypeScript's mod-tip.ts): every
//! tier on this kind of item with the row's own, what this item can roll, and
//! the crafting bench's version of the line. No trade search.

use super::*;
use woke_core::parser::mods::{Eldritch, incr_roll};

#[derive(Debug, Clone, PartialEq)]
pub struct TableStep {
    pub tier: usize,
    /// Its values: "110–119", "1–4 to 40–43".
    pub range: String,
    /// The item level it needs.
    pub level: Option<f64>,
    /// An eldritch tier's name.
    pub label: Option<&'static str>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct BenchCraft { pub text: String, pub cost: String, pub place: String }

#[derive(Debug, Clone, PartialEq)]
pub struct TierTable {
    /// The row's line with its roll.
    pub title: String,
    /// "Prefix · Body Armour".
    pub sub: String,
    /// Best first.
    pub steps: Vec<TableStep>,
    pub mine: usize,
    pub item_level: Option<f64>,
    /// "Raised 20% on this item: 132–143".
    pub raised: Option<String>,
    /// The data doesn't have the mod: the copy's own tier alone.
    pub only: bool,
    pub bench: Option<BenchCraft>,
}

const ELDRITCH_TIERS: [&str; 6] = ["Lesser", "Greater", "Grand", "Exceptional", "Exquisite", "Perfect"];

fn range(a: f64, b: f64) -> String { if a == b { a.to_string() } else { format!("{a}–{b}") } }
fn mean(ranges: &[(f64, f64)], end: fn(&(f64, f64)) -> f64) -> f64 { ranges.iter().map(end).sum::<f64>() / ranges.len() as f64 }
fn ranges_text(ranges: &[(f64, f64)]) -> String {
    if ranges.len() > 1 { ranges.iter().map(|(a, b)| range(*a, *b)).collect::<Vec<_>>().join(" to ") } else { range(mean(ranges, |r| r.0), mean(ranges, |r| r.1)) }
}
fn joined(parts: [Option<&str>; 3]) -> String { parts.into_iter().flatten().collect::<Vec<_>>().join(" · ") }

/// "total" as a word of its own.
fn is_total(text: &str) -> bool {
    text.to_lowercase().split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(|w| w == "total")
}

/// "Adds # to # Lightning Damage" -> "Adds 2 to 41 Lightning Damage": the copy's numbers.
fn with_roll(line: &str, f: &StatFilter) -> String {
    let Some(roll) = f.sources.first().and_then(|s| s.stat.roll.as_ref()) else { return line.to_owned() };
    let values = numbers_of(roll);
    let mut out = String::with_capacity(line.len() + 4);
    let mut nth = 0;
    for c in line.chars() {
        if c == '#' { out += &values[nth.min(values.len() - 1)].to_string(); nth += 1 } else { out.push(c) }
    }
    out
}

/// The row's tier as this item rolls it, when a catalyst or a magnitude implicit raises it.
fn raised(f: &StatFilter) -> Option<String> {
    let s = f.sources.first()?;
    let p = js::truthy(s.modifier.info.roll_incr)?;
    let roll = s.stat.roll.as_ref().filter(|r| !r.unscalable)?;
    let dp = if roll.dp.is_on() { 2 } else { 0 };
    let ranges: Vec<(f64, f64)> = match &roll.ranges { Some(r) => r.iter().map(|r| (r.min, r.max)).collect(), None => vec![(roll.min, roll.max)] };
    let shown: Vec<String> = ranges.into_iter().map(|(a, b)| {
        let (a, b) = (incr_roll(a.abs(), p, dp), incr_roll(b.abs(), p, dp));
        range(a.min(b), a.max(b))
    }).collect();
    Some(format!("Raised {p}% on this item: {}", shown.join(" to ")))
}

fn source_word(source: &str) -> Option<&'static str> {
    Some(match source {
        "veiled" => "Unveiled",
        "shaper" => "Shaper",
        "elder" => "Elder",
        "crusader" => "Crusader",
        "redeemer" => "Redeemer",
        "hunter" => "Hunter",
        "warlord" => "Warlord",
        "delve" => "Delve",
        "incursion" => "Temple",
        "essence" => "Essence",
        "desecrated" => "Desecrated",
        _ => return None,
    })
}

/// A row that may have tiers: one rolled mod, not a property or a mercenary's gem.
pub fn may_have_tiers(f: &StatFilter) -> bool {
    f.mercenary.is_none() && f.roll.is_some() && f.sources.len() == 1 && f.tag != FilterTag::Property
}

impl TierTable {
    /// What the item's level lets it roll.
    pub fn reach(&self) -> Option<String> {
        let level = self.item_level?;
        let best = self.steps.iter().find(|s| s.level.is_some_and(|l| l <= level))?;
        Some(if best.tier == 1 { format!("Item level {level}: can roll every tier") } else {
            format!("Item level {level}: T{} is the best it can roll (T1 needs {})", best.tier, self.steps[0].level.unwrap_or_default())
        })
    }
    pub fn note(&self) -> Option<&'static str> {
        self.only.then_some("Only this item's tier: the tier list doesn't have this mod yet")
    }
}

impl Tiers {
    /// Whether `table` could have one: cheap enough to ask at every drawing.
    pub fn may_have(&self, item: &ParsedItem, f: &StatFilter) -> bool {
        let [s] = &f.sources[..] else { return false };
        s.modifier.info.eldritch.is_some() || if s.modifier.info.kind == ModifierType::Crafted { self.bench.is_some() } else { self.row_class(item, f).is_some() }
    }
    /// The row's table, or `None` when the data doesn't know its tiers.
    pub fn table(&self, tables: &Tables, item: &ParsedItem, f: &StatFilter) -> Option<TierTable> {
        let s = f.sources.first()?;
        let info = &s.modifier.info;
        let category = item.category.as_ref().map(|c| c.as_str());
        if f.sources.len() == 1 && let Some(altar) = info.eldritch {
            let (steps, mine) = eldritch_steps(tables, item, s)?;
            let altar = if altar == Eldritch::Exarch { "Searing Exarch implicit" } else { "Eater of Worlds implicit" };
            let title = match &f.roll { Some(r) => f.text.replacen('#', &r.value.to_string(), 1), None => f.text.clone() };
            let steps = steps.iter().rev().map(|s| TableStep { tier: s.rank as usize, range: range(s.min, s.max), level: None, label: ELDRITCH_TIERS.get(s.rank as usize - 1).copied() });
            return Some(TierTable { title, sub: joined([Some(altar), category, None]), steps: steps.collect(), mine: mine.rank as usize, item_level: None, raised: None, only: false, bench: None });
        }
        let text = &s.stat.translation.string;
        if info.kind == ModifierType::Crafted {
            let (steps, mine) = self.bench_tiers(item, f)?;
            let steps = steps.iter().enumerate().map(|(i, r)| TableStep { tier: i + 1, range: ranges_text(r), level: None, label: None }).collect();
            return Some(TierTable { title: with_roll(text, f), sub: joined([Some("Crafted"), category, None]), steps, mine, item_level: None, raised: raised(f), only: false, bench: None });
        }
        let ladder = self.ladder(item, f);
        let (steps, mine, source, only) = match ladder {
            Some(l) => (l.steps.into_iter().map(|s| TableStep { tier: s.tier, range: s.text.unwrap_or_else(|| range(s.min, s.max)), level: Some(s.level), label: None }).collect(), l.mine, l.source, false),
            // The copy's own range, only where a table could be.
            None => {
                self.row_class(item, f)?;
                let (tier, ranges) = (info.tier? as usize, s.stat.roll.as_ref()?.ranges.as_ref().filter(|r| !r.is_empty())?);
                let sizes: Vec<(f64, f64)> = ranges.iter().map(|r| (r.min.abs().min(r.max.abs()), r.min.abs().max(r.max.abs()))).collect();
                (vec![TableStep { tier, range: ranges_text(&sizes), level: None, label: None }], tier, None, true)
            }
        };
        // A total's one source is that mod's own line, whose tiers these are.
        let line = if !is_total(&f.text) { f.text.clone() } else if f.text.starts_with('+') && !text.starts_with(['+', '-']) { format!("+{text}") } else { text.clone() };
        let side = info.generation.and_then(|g| match g { Generation::Prefix => Some("Prefix"), Generation::Suffix => Some("Suffix"), #[allow(unreachable_patterns)] _ => None });
        Some(TierTable {
            title: with_roll(&line, f), sub: joined([source.as_deref().and_then(source_word), side, category]), steps, mine, item_level: item.item_level, raised: raised(f), only,
            bench: self.bench_craft(category, text),
        })
    }

    /// The bench's best craft of a line on this item class.
    fn bench_craft(&self, category: Option<&str>, text: &str) -> Option<BenchCraft> {
        let bench = self.bench.as_ref()?;
        let class = bench_class(category?)?;
        let class = bench.cls.iter().position(|c| c == class)?;
        let family = plain_signs(text);
        let (text, cost, _, place) = bench.bench.iter().find(|b| b.f == family)?.r.iter().rfind(|r| r.2.contains(&class))?;
        let cost: Vec<String> = cost.iter().map(|(n, c)| format!("{n} {}", bench.cur.get(*c).map_or("?", |c| c))).collect();
        Some(BenchCraft { text: text.clone(), cost: cost.join(" + "), place: if place == "Default" { "known from the start".into() } else { format!("unlocked in {place}") } })
    }
}
