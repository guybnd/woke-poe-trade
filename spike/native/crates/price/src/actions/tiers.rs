//! Every tier of a mod on this kind of item (TypeScript's ui/tooltip/mod-tiers.ts,
//! tier-ladder.ts and poe2/tier-data.ts), and how far a box's wheel goes.

mod table;
pub use table::{BenchCraft, TableStep, TierTable, may_have_tiers};

use super::Panel;
use crate::filters::eldritch::eldritch_steps;
use crate::filters::types::*;
use crate::tables::{TableError, Tables, read};
use serde::Deserialize;
use serde::de::{Deserializer, MapAccess, Visitor};
use std::fmt;
use std::marker::PhantomData;
use std::path::Path;
use std::sync::OnceLock;
use woke_core::Game;
use woke_core::js;
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::modifiers::ModifierType;
use woke_core::parser::mods::{Generation, ModOrigin, ParsedModifier};

/// A JSON object in the file's order: the first class that fits is the one.
struct InOrder<T>(Vec<(String, T)>);
impl<'de, T: Deserialize<'de>> Deserialize<'de> for InOrder<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for V<T> {
            type Value = InOrder<T>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str("an object") }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<InOrder<T>, A::Error> {
                let mut out = Vec::new();
                while let Some(entry) = map.next_entry()? { out.push(entry) }
                Ok(InOrder(out))
            }
        }
        d.deserialize_map(V(PhantomData))
    }
}

/// Prospero's Coins in the game's files.
pub(crate) const COIN: &str = "AssassinCoin";

struct RawMod { text: usize, family: String, prefix: bool, level: f64, /** Above others of its level: Prospero's Coins have every tier at 1. */ rank: f64 }

struct Class {
    key: String,
    /// PoE 2: the base's class, and the tags it must have.
    cls: String,
    tags: Vec<String>,
    raw: Vec<RawMod>,
    /// Read from the texts when first asked for.
    rows: OnceLock<Vec<Row>>,
}

struct Line { template: String, ranges: Vec<(f64, f64)> }
struct Row { lines: Vec<Line>, family: String, prefix: bool, level: f64, rank: f64 }
impl Row {
    /// The better tier has the higher.
    fn height(&self) -> f64 { self.level + self.rank / 100. }
    /// "elder" of "elder:IncreasedLife"; `None` for a plain mod.
    fn source(&self) -> Option<&str> {
        self.family.split_once(':').map(|f| f.0)
    }
    fn line(&self, template: &str, numbers: usize) -> Option<&Line> {
        self.lines.iter().find(|l| l.template == template && l.ranges.len() == numbers)
    }
}

#[derive(Deserialize)]
/// A line, its best text, what it costs (how many of which currency), its item classes and where it's unlocked.
struct Craft { f: String, r: Vec<(String, Vec<(f64, usize)>, Vec<usize>, String)> }
/// The crafting bench (PoE 1).
#[derive(Deserialize)]
struct Bench { cur: Vec<String>, cls: Vec<String>, bench: Vec<Craft> }

/// The tier tables. About 1 MB of JSON: read them off the window's thread.
pub struct Tiers { texts: Vec<String>, classes: Vec<Class>, poe2: bool, bench: Option<Bench> }

#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    /// 1 is the best.
    pub tier: usize,
    /// For "Adds # to #", the averages of its two ranges: what the row searches.
    pub min: f64,
    pub max: f64,
    /// The item level it needs.
    pub level: f64,
    /// Each range of a line with more than one number: "1–4 to 40–43".
    pub text: Option<String>,
}

/// A line a kind of gear rolls: "#% increased Attack Speed", and what each mod with it gives, best first.
#[derive(Debug, Clone, PartialEq)]
pub struct RolledLine {
    pub template: String,
    pub prefix: bool,
    pub steps: Vec<(f64, f64)>,
    /// The tiers of its plain mod, the best first, as an item with it counts them: no hybrids, no influences.
    pub tiers: Vec<(f64, f64)>,
}
fn near(v: f64) -> f64 { (v * 100.).round() / 100. }

#[derive(Debug, Clone, PartialEq)]
pub struct Ladder {
    pub steps: Vec<Step>,
    /// The item's own tier.
    pub mine: usize,
    /// "elder", "veiled", "desecrated"... `None` for a plain mod.
    pub source: Option<String>,
}

impl Tiers {
    /// `data` is the app's `data` folder.
    pub fn load(data: &Path, game: Game) -> Result<Tiers, TableError> {
        if game == Game::Poe2 { return load_poe2(data) }
        type Mod = (usize, String, u8, f64);
        #[derive(Deserialize)]
        struct File { texts: Vec<String>, classes: InOrder<Vec<Mod>>, more: Option<InOrder<Vec<Mod>>> }
        let file: File = read(data, "mod-tiers.json")?;
        let mut more = file.more.map_or(Vec::new(), |m| m.0);
        let classes = file.classes.0.into_iter().map(|(key, mods)| {
            let extra = more.iter_mut().find(|m| m.0 == key).map(|m| std::mem::take(&mut m.1));
            let raw = mods.into_iter().chain(extra.unwrap_or_default());
            let raw = raw.map(|(text, family, side, level)| RawMod { text, family, prefix: side == 1, level, rank: 0. }).collect();
            Class { key, cls: String::new(), tags: Vec::new(), raw, rows: OnceLock::new() }
        }).collect();
        // Without the bench the crafted rows' wheel stops at their own tier.
        let bench = read(data, "craft-data.json").ok();
        Ok(Tiers { texts: file.texts, classes, poe2: false, bench })
    }

    fn class_of(&self, item: &ParsedItem) -> Option<&Class> {
        if self.poe2 { return self.poe2_class_of(item) }
        let key = class_key(item)?;
        self.classes.iter().find(|c| c.key == key)
    }

    /// The data's name for the item's kind of gear.
    pub(crate) fn class_key(&self, item: &ParsedItem) -> Option<&str> { self.class_of(item).map(|c| c.key.as_str()) }

    /// Each of its kind of gear's mod families, with the item level its best tier needs.
    pub fn top_levels(&self, item: &ParsedItem) -> Vec<(&str, f64)> {
        self.class_of(item).map_or(vec![], |c| c.raw.iter().map(|m| (m.family.as_str(), m.level)).collect())
    }

    /// Every line its kind of gear rolls as a prefix or suffix, with its tiers. A unique's too.
    pub fn lines_on(&self, item: &ParsedItem) -> Vec<RolledLine> { self.lines(item, false) }
    /// The same, a line that is a prefix and a suffix twice.
    pub fn lines_by_side(&self, item: &ParsedItem) -> Vec<RolledLine> { self.lines(item, true) }
    fn lines(&self, item: &ParsedItem, apart: bool) -> Vec<RolledLine> {
        let Some(class) = self.class_of(item) else { return vec![] };
        let mut out: Vec<RolledLine> = vec![];
        let mut at: std::collections::HashMap<(String, bool), usize> = Default::default();
        /// The tiers of one mod: its family, its side, how many lines it has, and the level and roll of each.
        struct Rolls<'r> { family: &'r str, prefix: bool, lines: usize, tiers: Vec<(f64, (f64, f64))> }
        let mut mods: Vec<Vec<Rolls>> = vec![];
        for r in self.rows(class) {
            for l in &r.lines {
                let n = l.ranges.len() as f64;
                let step = (!l.ranges.is_empty()).then(|| (near(l.ranges.iter().map(|x| x.0).sum::<f64>() / n), near(l.ranges.iter().map(|x| x.1).sum::<f64>() / n)));
                let i = *at.entry((l.template.clone(), apart && r.prefix)).or_insert_with(|| { out.push(RolledLine { template: l.template.clone(), prefix: r.prefix, steps: vec![], tiers: vec![] }); mods.push(vec![]); out.len() - 1 });
                let Some(s) = step else { continue };
                if !out[i].steps.contains(&s) { out[i].steps.push(s) }
                match mods[i].iter_mut().find(|m| (m.family, m.prefix, m.lines) == (&*r.family, r.prefix, r.lines.len())) {
                    Some(m) => m.tiers.push((r.height(), s)),
                    None => mods[i].push(Rolls { family: &r.family, prefix: r.prefix, lines: r.lines.len(), tiers: vec![(r.height(), s)] }),
                }
            }
        }
        for (l, mods) in out.iter_mut().zip(mods) {
            l.steps.sort_by(|a, b| b.1.total_cmp(&a.1));
            // A plain mod of just this line, and of those the one with the most tiers.
            let Some(mut m) = mods.into_iter().min_by_key(|m| (m.family.contains(':'), m.lines, std::cmp::Reverse(m.tiers.len()))) else { continue };
            m.tiers.sort_by(|a, b| b.0.total_cmp(&a.0));
            // Two at one level share a tier.
            m.tiers.dedup_by(|a, b| a.0 == b.0);
            l.tiers = m.tiers.into_iter().map(|t| t.1).collect();
        }
        out
    }

    /// PoE 2: by the base's own class and tags; jewels have a class per base.
    fn poe2_class_of(&self, item: &ParsedItem) -> Option<&Class> {
        let (name, category) = (&item.info.ref_name, item.info.craftable.as_ref()?.category.as_str());
        let cls = match category {
            "Jewel" => {
                let key = name.replace(' ', "_");
                return self.classes.iter().find(|c| c.key == key);
            }
            "Charm" => "UtilityFlask",
            "Flask" if name.ends_with("Mana Flask") => "ManaFlask",
            "Flask" => "LifeFlask",
            other => other,
        };
        let tags = item.info.tags.as_deref().unwrap_or_default();
        let mine = || self.classes.iter().filter(|c| c.cls == cls);
        mine().find(|c| !c.tags.is_empty() && c.tags.iter().all(|t| tags.contains(t)))
            .or_else(|| mine().find(|c| c.tags.is_empty()))
    }

    fn rows<'c>(&self, class: &'c Class) -> &'c [Row] {
        class.rows.get_or_init(|| {
            class.raw.iter().filter_map(|m| {
                let lines = self.texts.get(m.text)?.split('\n').map(|l| scan(l, '-')).collect();
                Some(Row { lines, family: m.family.clone(), prefix: m.prefix, level: m.level, rank: m.rank })
            }).collect()
        })
    }

    /// The class of a row whose one mod could have tiers: a rolled explicit with
    /// the copy's tier, searched for more or for less.
    fn row_class(&self, item: &ParsedItem, f: &StatFilter) -> Option<&Class> {
        let roll = f.roll.as_ref()?;
        let [s] = &f.sources[..] else { return None };
        if f.not || roll.is_negated || roll.better.unwrap_or(0) == 0 { return None }
        if f.tag == FilterTag::Property || item.rarity == Some(ItemRarity::Unique) { return None }
        if !matches!(s.modifier.info.kind, ModifierType::Explicit | ModifierType::Fractured) { return None }
        s.modifier.info.tier?;
        s.stat.roll.as_ref()?;
        self.class_of(item)
    }

    /// The tiers of the row's one mod, when the data agrees with the tier the
    /// item shows (if not, the data is out of date).
    pub fn ladder(&self, item: &ParsedItem, f: &StatFilter) -> Option<Ladder> {
        let class = self.row_class(item, f)?;
        let s = f.sources.first()?;
        let info = &s.modifier.info;
        let template = plain_signs(&s.stat.translation.string);
        let values = numbers_of(s.stat.roll.as_ref()?);
        if template.matches('#').count() != values.len() { return None }
        // The data lists a hybrid as a whole: its line reads among those.
        let others = other_lines(&s.modifier, &s.stat.stat.ref_);
        let source = if info.origin == Some(ModOrigin::Desecrated) {
            Some("desecrated")
        } else {
            info.mechanic.and_then(|m| m.as_str().strip_prefix("explicit-")).filter(|m| {
                ["veiled", "shaper", "elder", "crusader", "redeemer", "hunter", "warlord"].contains(m)
            })
        };
        let ladder = line_ladder(self.rows(class), &template, &values, info.generation, others, info.tier, source)?;
        (Some(ladder.mine as f64) == info.tier).then_some(ladder)
    }

    /// The best roll of the tiers the row's tooltip lists.
    fn best(&self, panel: &Panel, f: &StatFilter) -> Option<f64> {
        let s = f.sources.first()?;
        let top = |list: &mut dyn Iterator<Item = f64>| list.reduce(js::max);
        if f.sources.len() == 1 && s.modifier.info.eldritch.is_some() {
            let (steps, _) = eldritch_steps(panel.tables, panel.item, s)?;
            return top(&mut steps.iter().map(|s| s.max));
        }
        if s.modifier.info.kind == ModifierType::Crafted { return self.best_craft(panel.item, f) }
        if let Some(l) = self.ladder(panel.item, f) { return top(&mut l.steps.iter().map(|s| s.max)) }
        // A mod the data lacks: the copy's own range.
        self.row_class(panel.item, f)?;
        let ranges = s.stat.roll.as_ref()?.ranges.as_ref().filter(|r| !r.is_empty())?;
        Some(ranges.iter().map(|r| js::max(r.min.abs(), r.max.abs())).sum::<f64>() / ranges.len() as f64)
    }

    /// The bench's best craft of the row's line, when the item's own is one of its tiers.
    fn best_craft(&self, item: &ParsedItem, f: &StatFilter) -> Option<f64> {
        let (tiers, _) = self.bench_tiers(item, f)?;
        tiers.iter().map(|r| r.iter().map(|r| r.1).sum::<f64>() / r.len() as f64).reduce(js::max)
    }
    /// Each range of every tier the bench crafts of the row's line on this item
    /// class, best first, and the item's own.
    fn bench_tiers(&self, item: &ParsedItem, f: &StatFilter) -> Option<(Vec<Vec<(f64, f64)>>, usize)> {
        let bench = self.bench.as_ref().filter(|_| !f.not && f.roll.as_ref().is_some_and(|r| !r.is_negated))?;
        let s = f.sources.first()?;
        let cls = bench_class(item.category.as_ref()?.as_str())?;
        let cls = bench.cls.iter().position(|c| c == cls)?;
        let family = plain_signs(&s.stat.translation.string);
        let mut want = other_lines(&s.modifier, &s.stat.stat.ref_);
        want.push(family.clone());
        want.sort();
        let craft = bench.bench.iter().find(|b| {
            let mut have: Vec<&str> = b.f.split(" / ").collect();
            have.sort();
            have == want
        })?;
        let values: Vec<f64> = numbers_of(s.stat.roll.as_ref()?).iter().map(|v| v.abs()).collect();
        let mut tiers: Vec<Vec<(f64, f64)>> = craft.r.iter()
            .filter(|r| r.2.contains(&cls))
            .map(|r| {
                let mut lines = r.0.split('\n').map(|l| scan(l, '–'));
                lines.find(|l| plain_signs(&l.template) == family).map_or(Vec::new(), |l| l.ranges)
            })
            .filter(|r| r.len() == values.len())
            .collect();
        let sum = |r: &Vec<(f64, f64)>| r.iter().map(|r| r.1).sum::<f64>();
        tiers.sort_by(|a, b| sum(b).total_cmp(&sum(a)));
        let mine = tiers.iter().position(|r| holds(r, &values))? + 1;
        Some((tiers, mine))
    }
}

fn load_poe2(data: &Path) -> Result<Tiers, TableError> {
    // Rows of numbers: side, family, level, text, then what isn't needed here.
    #[derive(Deserialize)]
    struct Gear { cls: String, tag: String, mods: Vec<Vec<f64>>, #[serde(default)] desecrated: Vec<Vec<f64>>, #[serde(default)] otherworldly: Vec<Vec<f64>> }
    #[derive(Deserialize)]
    struct File { texts: Vec<String>, words: Vec<String>, classes: InOrder<Gear>, coins: Option<Gear> }
    let mut file: File = read(data, "poe2/mod-tiers.json")?;
    // Apart from the gear: what Craft makes and the search answers with is the gear's.
    if let Some(c) = file.coins.take() { file.classes.0.push(("coins".into(), c)) }
    let raw = |row: &Vec<f64>, source: &str| {
        let [side, family, level, text, ..] = row[..] else { return None };
        let family = format!("{source}{}", file.words.get(family as usize)?);
        Some(RawMod { text: text as usize, family, prefix: side == 1.0, level, rank: 0. })
    };
    let classes = file.classes.0.iter().map(|(key, c)| Class {
        key: key.clone(),
        cls: c.cls.clone(),
        tags: c.tag.split(',').filter(|t| !t.is_empty()).map(Into::into).collect(),
        // Desecrated mods have tiers of their own, a ladder apart.
        raw: c.mods.iter().filter_map(|m| Some(RawMod { rank: if c.cls == COIN && let [.., tier, tiers] = m[..] { tiers - tier } else { 0. }, ..raw(m, "")? })).chain(c.desecrated.iter().filter_map(|m| raw(m, "desecrated:")))
            // An Altered Collarbone's: never tiers of a lord's mod with the same line.
            .chain(c.otherworldly.iter().filter_map(|m| raw(m, "desecrated:Otherworldly "))).collect(),
        rows: OnceLock::new(),
    }).collect();
    Ok(Tiers { texts: file.texts, classes, poe2: true, bench: None })
}

/// The PoE 1 table's name for an item's class: armour by what it defends with, a
/// jewel by its base.
fn class_key(item: &ParsedItem) -> Option<String> {
    let has = |v| js::truthy(v).is_some();
    gear_kind(item.category.as_ref()?.as_str(), &item.info.ref_name, [has(item.armour_ar), has(item.armour_ev), has(item.armour_es), has(item.armour_ward)])
}
/// `defends`: whether it has armour, evasion, energy shield and ward.
pub fn gear_kind(category: &str, name: &str, defends: [bool; 4]) -> Option<String> {
    let armour = match category {
        "Helmet" => "Helmets",
        "Gloves" => "Gloves",
        "Boots" => "Boots",
        "Body Armour" => "Body_Armours",
        "Shield" => "Shields",
        "Jewel" | "Abyss Jewel" => return Some(match name {
            "Crimson Jewel" => "Jewels_Crimson",
            "Viridian Jewel" => "Jewels_Viridian",
            "Cobalt Jewel" => "Jewels_Cobalt",
            "Prismatic Jewel" => "Jewels_Prismatic",
            "Murderous Eye Jewel" => "Abyss_Jewels_Murderous",
            "Searching Eye Jewel" => "Abyss_Jewels_Searching",
            "Hypnotic Eye Jewel" => "Abyss_Jewels_Hypnotic",
            "Ghastly Eye Jewel" => "Abyss_Jewels_Ghastly",
            _ => return None,
        }.into()),
        "Ring" => return Some("Rings".into()),
        "Amulet" => return Some("Amulets".into()),
        "Belt" => return Some("Belts".into()),
        "Quiver" => return Some("Quivers".into()),
        "One-Handed Sword" => return Some("One_Hand_Swords".into()),
        "Thrusting One-Handed Sword" => return Some("Thrusting_One_Hand_Swords".into()),
        "One-Handed Axe" => return Some("One_Hand_Axes".into()),
        "One-Handed Mace" => return Some("One_Hand_Maces".into()),
        "Sceptre" => return Some("Sceptres".into()),
        "Dagger" => return Some("Daggers".into()),
        "Rune Dagger" => return Some("Rune_Daggers".into()),
        "Claw" => return Some("Claws".into()),
        "Wand" => return Some("Wands".into()),
        "Two-Handed Sword" => return Some("Two_Hand_Swords".into()),
        "Two-Handed Axe" => return Some("Two_Hand_Axes".into()),
        "Two-Handed Mace" => return Some("Two_Hand_Maces".into()),
        "Staff" => return Some("Staves".into()),
        "Warstaff" => return Some("Warstaves".into()),
        "Bow" => return Some("Bows".into()),
        _ => return None,
    };
    // Ward bases roll their own mods.
    if defends[3] {
        return matches!(armour, "Helmets" | "Gloves" | "Boots").then(|| format!("{armour}_ward"));
    }
    let mut mine: Vec<&str> = ["str", "dex", "int"].into_iter().zip(defends).filter(|d| d.1).map(|d| d.0).collect();
    if mine.is_empty() { mine.push("str") }
    Some(format!("{armour}_{}", mine.join("_")))
}

fn bench_class(category: &str) -> Option<&str> {
    Some(match category {
        "Body Armour" | "Gloves" | "Boots" | "Helmet" | "Shield" | "Ring" | "Belt" | "Amulet" | "Quiver" => category,
        "One-Handed Sword" | "One-Handed Axe" | "One-Handed Mace" | "Sceptre" | "Dagger" | "Rune Dagger" | "Claw" => "One Hand Melee",
        "Wand" => "One Hand Ranged",
        "Two-Handed Sword" | "Two-Handed Axe" | "Two-Handed Mace" | "Staff" | "Warstaff" => "Two Hand Melee",
        "Bow" => "Two Hand Ranged",
        _ => return None,
    })
}

/// "+# to maximum Life" as the tables word it: "# to maximum Life".
fn plain_signs(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c == '#' && out.ends_with(['+', '-']) { out.pop(); }
        out.push(c);
    }
    out
}
fn other_lines(m: &ParsedModifier, own: &str) -> Vec<String> {
    if !(m.stats.len() >= 2) { return Vec::new() }
    m.stats.iter().filter(|s| s.stat.ref_ != own).map(|s| plain_signs(&s.translation.string)).collect()
}
fn numbers_of(roll: &woke_core::parser::stats::Roll) -> Vec<f64> {
    roll.pair.map_or_else(|| vec![roll.value], |p| p.to_vec())
}

/// The length of the number `s` starts with, and its value; `signs` can lead it.
fn number_at(s: &str, signs: &[char]) -> Option<(usize, f64)> {
    let sign = usize::from(s.starts_with(signs));
    let digits = |at: usize| at + s[at..].bytes().take_while(u8::is_ascii_digit).count();
    let mut end = digits(sign);
    if end == sign { return None }
    if s[end..].starts_with('.') && digits(end + 1) > end + 1 { end = digits(end + 1) }
    Some((end, s[..end].trim_start_matches('+').parse().ok()?))
}
/// "(25-39)", with a plus before it or not.
fn range_at(s: &str, dash: char) -> Option<(usize, f64, f64)> {
    let inner = s.strip_prefix('+').unwrap_or(s).strip_prefix('(')?;
    let (a, low) = number_at(inner, &['-'])?;
    let rest = inner[a..].strip_prefix(dash)?;
    let (b, high) = number_at(rest, &['-'])?;
    let tail = rest[b..].strip_prefix(')')?;
    Some((s.len() - tail.len(), low, high))
}
/// "+(25-39) to maximum Life" -> "# to maximum Life" and its ranges, by size.
/// Each number of a line, or its range.
pub(crate) fn ranges_in(text: &str) -> Vec<(f64, f64)> { scan(text, '-').ranges }
fn scan(text: &str, dash: char) -> Line {
    let (mut template, mut ranges, mut at) = (String::new(), Vec::new(), 0);
    while let Some(c) = text[at..].chars().next() {
        let here = &text[at..];
        let found = range_at(here, dash).or_else(|| number_at(here, &['+', '-']).map(|(n, v)| (n, v, v)));
        match found {
            Some((len, a, b)) => {
                let (a, b) = (a.abs(), b.abs());
                ranges.push((a.min(b), a.max(b)));
                template.push('#');
                at += len;
            }
            None => {
                template.push(c);
                at += c.len_utf8();
            }
        }
    }
    Line { template, ranges }
}
fn holds(ranges: &[(f64, f64)], values: &[f64]) -> bool {
    ranges.iter().zip(values).all(|((a, b), v)| v >= a && v <= b)
}

/// Every tier of one line of a mod, best first, and the one the values sit in.
/// `others`: a hybrid's other lines. `tier` and `source`, the copy's, pick
/// between two mods that roll the same value.
fn line_ladder(
    rows: &[Row],
    template: &str,
    values: &[f64],
    side: Option<Generation>,
    others: Vec<String>,
    tier: Option<f64>,
    source: Option<&str>,
) -> Option<Ladder> {
    let mut want = others;
    want.push(template.to_owned());
    want.sort();
    let shaped: Vec<&Row> = rows.iter().filter(|r| {
        if side.is_some_and(|g| (g == Generation::Prefix) != r.prefix) || r.lines.len() != want.len() { return false }
        let mut have: Vec<&str> = r.lines.iter().map(|l| l.template.as_str()).collect();
        have.sort();
        have == want
    }).collect();
    let sizes: Vec<f64> = values.iter().map(|v| v.abs()).collect();
    let mut hits: Vec<&Row> = shaped.iter().copied()
        .filter(|r| r.line(template, sizes.len()).is_some_and(|l| holds(&l.ranges, &sizes)))
        .collect();
    // The copy's own source first, then plain mods, then the highest.
    hits.sort_by(|a, b| {
        let key = |r: &Row| (r.source() != source, r.family.contains(':'));
        key(a).cmp(&key(b)).then(b.height().total_cmp(&a.height()))
    });

    let mut first = None;
    for hit in hits {
        let mut family: Vec<(&Row, &Line)> = shaped.iter()
            .filter(|r| r.family == hit.family && r.prefix == hit.prefix)
            .filter_map(|r| Some((*r, r.line(template, sizes.len())?)))
            .collect();
        family.sort_by(|a, b| b.0.height().total_cmp(&a.0.height()));
        // Two mods at one level share a tier.
        family.dedup_by(|a, b| a.0.height() == b.0.height());
        let steps: Vec<Step> = family.iter().enumerate().map(|(i, (r, l))| step(i + 1, r.level, &l.ranges)).collect();
        let mine = family.iter().position(|(r, _)| r.height() == hit.height()).map_or(0, |i| i + 1);
        let ladder = Ladder { steps, mine, source: hit.source().map(Into::into) };
        if tier.is_none_or(|t| t == mine as f64) { return Some(ladder) }
        first.get_or_insert(ladder);
    }
    first
}

fn step(tier: usize, level: f64, ranges: &[(f64, f64)]) -> Step {
    let mean = |end: fn(&(f64, f64)) -> f64| ranges.iter().map(end).sum::<f64>() / ranges.len() as f64;
    let show = |(a, b): &(f64, f64)| if a == b { a.to_string() } else { format!("{a}–{b}") };
    let text = (ranges.len() > 1).then(|| ranges.iter().map(show).collect::<Vec<_>>().join(" to "));
    Step { tier, min: mean(|r| r.0), max: mean(|r| r.1), level, text }
}

impl Panel<'_> {
    /// Every tier of the row's one mod, when they're known.
    pub fn ladder(&self, f: &StatFilter) -> Option<Ladder> {
        self.tiers?.ladder(self.item, f)
    }

    /// How high the wheel takes a row's boxes: the top of the mod's best tier.
    /// `None` leaves it at the row's own range.
    pub fn wheel_top(&self, f: &StatFilter) -> Option<f64> {
        let roll = f.roll.as_ref().filter(|r| !r.is_negated)?;
        let own = roll.bounds.filter(|b| b.max > 0.0)?;
        Some(js::max(own.max, self.tiers?.best(self, f)?))
    }
}
