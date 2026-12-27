//! Liquid Emotions on PoE 2 jewels. Each removes a random modifier from a rare jewel
//! and adds one crafted modifier, which depends on the jewel: Ruby, Emerald, Sapphire
//! or Diamond. Basic emotions go on basic jewels, Ancient ones on Time-Lost jewels.
//! poe2/emotions.json is the game's LiquidEmotionOutcomes table.
use crate::Str;
use crate::pool::{Emotion, Essence, Gen, ModPool, Sides};
use crate::text::template;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
pub struct EmotionFile { emotions: Vec<Row> }
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Row { name: Str, time_lost: bool, /** By the jewel's colour; two: one or the other. */ adds: HashMap<String, Vec<Add>> }
#[derive(Deserialize)]
#[serde(untagged)]
enum Add { /** Side (1 prefix, 2 suffix), name, text, the game's families joined by "+". */ Own(u8, Str, Str, Str), Plain(u8, Str, Str) }

/// Weakest first: the list's groups.
pub const GRADES: [&str; 4] = ["Diluted", "Liquid", "Concentrated", "Potent"];
fn grade_of(name: &str) -> usize { ["Diluted Liquid", "\0", "Concentrated Liquid", "Potent Liquid"].iter().position(|g| name.contains(g)).unwrap_or(1) }

/// One emotion on this jewel.
#[derive(Clone, Debug)]
pub struct EmotionRow { pub name: Str, /** Its place in GRADES. */ pub grade: usize, /** What it adds here: one mod, or two it picks between. Empty: nothing on this colour. */ pub adds: Vec<Essence> }

/// A PoE 2 jewel's colour, and whether it's Time-Lost, from its kind ("Time-Lost_Ruby").
pub fn jewel_of(kind: &str) -> Option<(&str, bool)> {
    let (colour, lost) = kind.strip_prefix("Time-Lost_").map_or((kind, false), |k| (k, true));
    matches!(colour, "Ruby" | "Emerald" | "Sapphire" | "Diamond").then_some((colour, lost))
}

/// Every emotion this jewel takes, by grade.
pub fn emotion_rows(file: &EmotionFile, pool: &ModPool) -> Vec<EmotionRow> {
    let Some((colour, lost)) = jewel_of(&pool.kind) else { return vec![] };
    // The mod's family, from the jewel's own list: one of a family per item.
    let families: HashMap<(Gen, &str), &Str> = pool.mods.iter().map(|m| ((m.side, &*m.words), &m.family)).collect();
    let mut rows: Vec<EmotionRow> = file.emotions.iter().filter(|e| e.time_lost == lost).map(|e| {
        let adds = e.adds.get(colour).into_iter().flatten().map(|a| {
            let (g, name, text, own) = match a { Add::Own(g, n, t, f) => (g, n, t, Some(f)), Add::Plain(g, n, t) => (g, n, t, None) };
            let side = if *g == 1 { Gen::Prefix } else { Gen::Suffix };
            // The game's own family; else the jewel's mod of that text; else one of its own.
            let family = own.filter(|f| !f.is_empty()).or_else(|| families.get(&(side, template(text).as_str())).copied()).cloned().unwrap_or_else(|| format!("Emotion: {}|{colour}|{}", e.name, side.word()).into());
            let slots = match &**text { "+1 Prefix Modifier allowed" => Some(Sides { prefix: 1, suffix: 0 }), "+1 Suffix Modifier allowed" => Some(Sides { prefix: 0, suffix: 1 }), _ => None };
            // Potent Liquid Contempt's mod is fractured as well as crafted (its own text).
            let emotion = Emotion { name: name.clone(), fractured: e.name.ends_with("Liquid Contempt"), slots, alts: vec![] };
            Essence { emotion: Some(emotion), ..Essence::new(e.name.clone(), side, family, 1, text.clone()) }
        }).collect();
        EmotionRow { name: e.name.clone(), grade: grade_of(&e.name), adds }
    }).collect();
    rows.sort_by_key(|r| r.grade);
    rows
}
impl EmotionRow {
    /// What holding it holds: its first mod (with `side`, that side's: the row clicked under
    /// Suffixes holds the suffix), the others as alternatives.
    pub fn held(&self, side: Option<Gen>) -> Option<Essence> {
        let mut adds: Vec<Essence> = self.adds.clone();
        if let Some(s) = side { adds.sort_by_key(|a| a.side != s) }
        let mut adds = adds.into_iter();
        let mut first = adds.next()?;
        first.emotion.as_mut()?.alts = adds.collect();
        Some(first)
    }
    /// It with only its mods of one side: whether its row in that side's group can go on the item
    /// is judged by these alone.
    pub fn only(&self, side: Gen) -> EmotionRow { EmotionRow { adds: self.adds.iter().filter(|a| a.side == side).cloned().collect(), ..self.clone() } }
}
/// The rows by the side each adds to, weakest first; one that can add to either is in both with
/// that side's mod; those that add nothing here last.
pub fn emotion_sides(rows: &[EmotionRow]) -> Vec<(Option<Gen>, Vec<EmotionRow>)> {
    let side = |g| (Some(g), rows.iter().map(|r| r.only(g)).filter(|r| !r.adds.is_empty()).collect::<Vec<_>>());
    let none = (None, rows.iter().filter(|r| r.adds.is_empty()).cloned().collect());
    [side(Gen::Prefix), side(Gen::Suffix), none].into_iter().filter(|g| !g.1.is_empty()).collect()
}
