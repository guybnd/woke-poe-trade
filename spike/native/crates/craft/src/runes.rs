//! PoE 2's runes, soul cores, idols and Legacy runes: what each gives on this
//! item's class, from the item list's `augment` field (the game's SoulCores tables).
use crate::Str;
use crate::item::game_class;
use crate::pool::Sides;
use crate::text::{n, re};
use std::collections::HashMap;
use woke_core::{BaseType, GameData};
use woke_net::js::num;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RuneGroup { Special, Legacy, Rune, Named, Core, Other }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RuneEffect {
    /// "1 Suffix Modifier allowed": one more of that side.
    pub extra: Option<Sides<i32>>,
    /// Aldur's: "Transforms all Fire and Cold modifiers ... into equivalent Lightning modifiers", once, when it goes in.
    pub transform: HashMap<String, String>,
    /// "Can roll Destruction modifiers".
    pub unlocks: Option<Str>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Rune { pub name: Str, pub group: RuneGroup, /** What it gives on this class, numbers filled in. */ pub lines: Vec<String>, pub effect: RuneEffect }
impl Rune {
    /// Every line only changes what the item can roll, or goes in a Rare weapon only (Aldur's, by their own text): no use on a unique.
    pub fn craft_only(&self) -> bool {
        !self.lines.is_empty() && self.lines.iter().all(|l| re!(r"^(?i-u:[0-9]+ (?:Prefix|Suffix) Modifiers? allowed)$|^(?i-u:Can roll [0-9a-z_]+ modifiers)$|^(?i-u:Can have [0-9]+ additional Crafted Modifiers?)$|^(?:When socketed, )?Transforms all ").is_match(l))
    }
}

/// "Can roll Destruction modifiers": Destruction.
pub fn unlocks(line: &str) -> Option<Str> { re!(r"^Can roll ([0-9A-Za-z_]+) modifiers$").captures(line).map(|c| c[1].into()) }
pub fn effect_of(lines: &[String]) -> RuneEffect {
    let mut e = RuneEffect::default();
    for l in lines {
        if let Some(c) = re!(r"^([0-9]+) (Prefix|Suffix) Modifiers? allowed$").captures(l) {
            let x = e.extra.get_or_insert_default();
            *if &c[2] == "Prefix" { &mut x.prefix } else { &mut x.suffix } = n(&c[1]) as i32;
        }
        if let Some(c) = re!(r"^(?i-u:(?:When socketed, )?Transforms all )(.+?)(?i-u: modifiers ).*?(?i-u:(?:into|to) equivalent ([0-9A-Za-z_]+) modifiers)").captures(l) {
            e.transform = re!(r", | and ").split(&c[1]).map(|from| (from.trim().to_owned(), c[2].to_owned())).collect();
        }
        if let Some(to) = unlocks(l) { e.unlocks = Some(to) }
    }
    e
}
fn rank(tags: &[String]) -> usize { tags.iter().filter_map(|t| ["rune_lesser", "rune_normal", "rune_greater", "rune_perfect"].iter().position(|r| r == t)).max().map_or(0, |i| i + 1) }

/// Every socketable that fits this class, the best tier of each plain rune.
pub fn runes_for<'a>(class: &str, all: impl IntoIterator<Item = &'a BaseType>) -> Vec<Rune> {
    let class = game_class(class);
    let mut out: Vec<Rune> = vec![];
    let mut best: HashMap<&str, (usize, usize)> = HashMap::new();
    for s in all {
        let lines: Vec<String> = s.augment.iter().flatten().filter(|a| a.categories.iter().any(|c| c == class)).map(|a| {
            let mut values = a.values.iter();
            a.string.chars().map(|c| if c == '#' { values.next().map_or("#".into(), |v| num(*v)) } else { c.into() }).collect()
        }).collect();
        if lines.is_empty() { continue }
        let effect = effect_of(&lines);
        let tags = s.tags.as_deref().unwrap_or(&[]);
        let rank = rank(tags);
        let group = if effect != RuneEffect::default() { RuneGroup::Special }
            else if tags.iter().any(|t| t.starts_with("aldurs_legacy")) { RuneGroup::Legacy }
            else if rank > 0 { RuneGroup::Rune }
            else if tags.iter().any(|t| t == "soul_core") { RuneGroup::Core }
            else if tags.iter().any(|t| t == "rune") { RuneGroup::Named }
            else { RuneGroup::Other };
        let rune = Rune { name: s.name.as_str().into(), group, lines, effect };
        if rank == 0 { out.push(rune); continue }
        // Lesser, plain, Greater and Perfect are one rune: keep the best.
        let family = ["Lesser ", "Greater ", "Perfect "].iter().find_map(|p| s.name.strip_prefix(p)).unwrap_or(&s.name);
        match best.get_mut(family) {
            Some(had) if had.0 >= rank => {}
            Some(had) => { had.0 = rank; out[had.1] = rune }
            None => { best.insert(family, (rank, out.len())); out.push(rune) }
        }
    }
    out
}
/// The game's socketables.
pub fn socketables(data: &GameData) -> Vec<BaseType> { data.items("\"augment\"", &[]).collect() }
