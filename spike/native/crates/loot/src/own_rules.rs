//! Rules you write yourself (rules.ts).

use crate::doc::{Block, Cond, Doc, Visibility};
use crate::items::Ns;
use crate::style::{self, Patch, num};
use crate::{Ctx, Str, act, js, l};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashSet;

pub const TYPE: Str = l!("woke->rule");

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OwnRule {
    #[serde(serialize_with = "num")]
    pub id: f64,
    pub name: Str,
    pub on: bool,
    pub conditions: Vec<Cond>,
    pub visibility: Visibility,
    pub patch: Patch,
}
impl OwnRule {
    pub fn read(v: &Value) -> Option<OwnRule> {
        Some(OwnRule {
            id: v["id"].as_f64()?,
            name: Str::from(v["name"].as_str()?),
            on: v["on"].as_bool()?,
            conditions: serde_json::from_value(v["conditions"].clone()).ok()?,
            visibility: serde_json::from_value(v["visibility"].clone()).ok()?,
            patch: Patch::read(&v["patch"])?,
        })
    }
}

/// A rule the app adds: silent when hidden.
pub fn added(kind: Str, tier: Str, note: &str, conditions: Vec<Cond>, visibility: Visibility, section: Str) -> Block {
    let actions = if visibility == Visibility::Hide { vec![act!("DisableDropSound", "True")] } else { vec![] };
    let comment = Str::from(format!("$type->{kind} $tier->{tier} woke: {note}"));
    Block { section, ..Block::made(visibility, comment, kind, tier, conditions, actions) }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Input {
    List,
    /// Lowest, highest.
    Number(f64, f64),
    Tier(f64, f64),
    Rarity,
    Bool,
    Influence,
}
use Input::*;
/// The conditions a rule of yours can have: key, label, what it takes.
pub type Kinds = &'static [(&'static str, &'static str, Input)];
pub static KINDS: Kinds = &[
    ("Class", "Item class", List),
    ("BaseType", "Base type", List),
    ("Rarity", "Rarity", Rarity),
    ("ItemLevel", "Item level", Number(1.0, 100.0)),
    ("AreaLevel", "Area level", Number(1.0, 100.0)),
    ("DropLevel", "Base drop level", Number(1.0, 100.0)),
    ("Quality", "Quality", Number(0.0, 30.0)),
    ("Sockets", "Sockets", Number(0.0, 6.0)),
    ("LinkedSockets", "Linked sockets", Number(0.0, 6.0)),
    ("StackSize", "Stack size", Number(1.0, 5000.0)),
    ("MapTier", "Map tier", Number(1.0, 17.0)),
    ("GemLevel", "Gem level", Number(1.0, 21.0)),
    ("Width", "Width", Number(1.0, 2.0)),
    ("Height", "Height", Number(1.0, 4.0)),
    ("Identified", "Identified", Bool),
    ("Corrupted", "Corrupted", Bool),
    ("Mirrored", "Mirrored", Bool),
    ("FracturedItem", "Fractured", Bool),
    ("SynthesisedItem", "Synthesised", Bool),
    ("HasInfluence", "Influence", Influence),
    ("UnidentifiedItemTier", "Item tier", Tier(2.0, 5.0)),
];
pub static KINDS2: Kinds = &[
    ("Class", "Item class", List),
    ("BaseType", "Base type", List),
    ("Rarity", "Rarity", Rarity),
    ("ItemLevel", "Item level", Number(1.0, 100.0)),
    ("AreaLevel", "Area level", Number(1.0, 100.0)),
    ("DropLevel", "Base drop level", Number(1.0, 100.0)),
    ("Quality", "Quality", Number(0.0, 30.0)),
    ("Sockets", "Rune sockets", Number(0.0, 6.0)),
    ("StackSize", "Stack size", Number(1.0, 5000.0)),
    ("WaystoneTier", "Waystone tier", Number(1.0, 16.0)),
    ("GemLevel", "Gem level", Number(1.0, 21.0)),
    ("UnidentifiedItemTier", "Item tier", Number(1.0, 5.0)),
    ("Width", "Width", Number(1.0, 2.0)),
    ("Height", "Height", Number(1.0, 4.0)),
    ("Identified", "Identified", Bool),
    ("Corrupted", "Corrupted", Bool),
    ("TwiceCorrupted", "Twice corrupted", Bool),
    ("Mirrored", "Mirrored", Bool),
    ("AnyEnchantment", "Enchanted", Bool),
    ("HasExplicitMod", "Explicit mod has", List),
    // Not in the rule builder: a rule from a share code may have it, and the game reads it.
    ("FracturedItem", "Fractured", Bool),
];
pub fn kinds(cx: &Ctx) -> Kinds {
    if cx.poe2() { KINDS2 } else { KINDS }
}
const RARITIES: [&str; 4] = ["Normal", "Magic", "Rare", "Unique"];
const INFLUENCES: [&str; 7] = ["Shaper", "Elder", "Crusader", "Hunter", "Redeemer", "Warlord", "None"];
/// Whether the game reads these values for this kind of condition.
fn takes(k: Input, c: &Cond) -> bool {
    let ordered = matches!(k, Number(..) | Tier(..) | Rarity);
    let op = matches!(c.op.as_str(), "" | "=" | "==" | "!" | "!=") || ordered && matches!(c.op.as_str(), ">=" | "<=" | ">" | "<");
    let among = |names: &[&str]| c.values.iter().all(|v| names.iter().any(|n| n.eq_ignore_ascii_case(v)));
    op
        && match k {
            List => true,
            Number(..) | Tier(..) => c.values.len() == 1,
            Bool => c.values.len() == 1 && among(&["True", "False"]),
            Rarity => among(&RARITIES),
            Influence => among(&INFLUENCES),
        }
}

/// Is a base in the game, by the data?
pub fn known_base(cx: &Ctx, name: &str) -> bool {
    let tier = || name.strip_prefix("Map (Tier ").and_then(|r| r.strip_suffix(')')).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    name == "Gold" || cx.facts.get(name).is_some() || [Ns::Item, Ns::Gem, Ns::Card].iter().any(|ns| cx.items.get(*ns, name).is_some()) || tier()
}
fn bases_in(doc: &Doc) -> HashSet<&str> {
    doc.blocks().flat_map(|b| &b.conditions).filter(|c| c.key == "BaseType").flat_map(|c| &c.values).map(|v| v.as_str()).collect()
}
fn clean(v: &str) -> bool {
    let space = |c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}';
    !v.is_empty() && !v.contains(['"', '\r', '\n', '\t']) && !v.starts_with(space) && !v.ends_with(space) && js::len(v) <= 120
}
/// Why a rule can't be used, None when it can.
pub fn problem(r: &OwnRule, known: Option<&dyn Fn(&str) -> bool>, kinds: Kinds) -> Option<String> {
    let kind = |c: &Cond| kinds.iter().find(|k| c.key == k.0);
    if r.conditions.iter().any(|c| kind(c).is_none() || c.values.iter().any(|v| !clean(v))) {
        return Some("A condition has a value the game can't read".into());
    }
    for c in &r.conditions {
        let k = kind(c)?;
        let Some(first) = c.values.first() else { return Some(format!("{} is empty", k.1)) };
        if !takes(k.2, c) {
            return Some(format!("{} has a value the game can't read", k.1));
        }
        if let Number(min, max) | Tier(min, max) = k.2 {
            let n = js::number(first);
            if !(n.fract() == 0.0 && n >= min && n <= max) {
                return Some(format!("{} must be a whole number from {min} to {max}", k.1));
            }
        }
    }
    // Without quotes these read as a count or a yes/no, not as a mod's name.
    let odd = |v: &Str| v == "True" || v == "False" || { let d = v.strip_prefix('-').unwrap_or(v); !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()) };
    if r.conditions.iter().any(|c| c.key == "HasExplicitMod" && c.values.iter().any(odd)) {
        return Some("An explicit mod needs its name, like Merciless".into());
    }
    let rare_no = |c: &Cond| (c.key == "TwiceCorrupted" || c.key == "AnyEnchantment") && c.values[0] == "False";
    if r.visibility == Visibility::Hide && !r.conditions.is_empty() && r.conditions.iter().all(rare_no) {
        return Some("This would hide nearly every drop: add another condition".into());
    }
    if let Some(known) = known {
        let unknown: Vec<&str> = r.conditions.iter().filter(|c| c.key == "BaseType").flat_map(|c| &c.values).map(|v| v.as_str()).filter(|v| !known(v)).take(3).collect();
        if !unknown.is_empty() {
            return Some(format!("The game doesn't know {}: check the base type", unknown.join(", ")));
        }
    }
    r.conditions.is_empty().then(|| "Add a condition: a rule with none would catch every item".into())
}

/// The first `n` UTF-16 units.
pub fn cut(s: &str, n: usize) -> &str {
    let mut left = n;
    let end = s.char_indices().find(|(_, c)| {
        let wide = c.len_utf16();
        let over = wide > left;
        left = left.saturating_sub(wide);
        over
    });
    end.map_or(s, |(i, _)| &s[..i])
}
pub fn blocks(cx: &Ctx, rules: &[OwnRule], doc: &Doc) -> Vec<Block> {
    if !rules.iter().any(|r| r.on) {
        return Vec::new();
    }
    let listed = bases_in(doc);
    let known = |v: &str| listed.contains(v) || known_base(cx, v);
    let mut out = Vec::new();
    for r in rules.iter().filter(|r| r.on && problem(r, Some(&known), kinds(cx)).is_none()) {
        let mut conds = r.conditions.clone();
        for c in conds.iter_mut().filter(|c| c.key == "HasExplicitMod" && c.op == "==" && c.count.is_none()) {
            c.op = Str::new();
        }
        let name = r.name.replace(['\r', '\n'], " ");
        let mut b = added(TYPE, Str::from(format!("r{}", js::num(r.id))), cut(&name, 60), conds, r.visibility, l!("Your rules"));
        if r.visibility != Visibility::Hide {
            style::apply(&mut b, &r.patch);
        }
        out.push(b);
    }
    out
}
