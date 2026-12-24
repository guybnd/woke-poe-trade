//! Checks the rules we changed before a filter is saved: one bad line and the
//! game refuses the whole file (validate.ts).

use crate::doc::{Block, Doc, Visibility, is_action};
use crate::js;
use crate::names::{UNTAGGED, rule_label};
use crate::tuning::Game;

pub struct Problem<'a> {
    game: Game,
    pub block: &'a Block,
    pub message: String,
}

#[rustfmt::skip]
const CONDITIONS: &[&str] = &[
    "Class", "BaseType", "Rarity", "ItemLevel", "DropLevel", "Quality", "AreaLevel", "MapTier", "GemLevel",
    "StackSize", "Width", "Height", "MemoryStrands", "CorruptedMods", "EnchantmentPassiveNum", "LinkedSockets",
    "Sockets", "SocketGroup", "Identified", "Corrupted", "Mirrored", "FracturedItem", "SynthesisedItem", "Replica",
    "Foulborn", "Vestigial", "TransfiguredGem", "BlightedMap", "Imbued", "HasCruciblePassiveTree", "UberBlightedMap",
    "AnyEnchantment", "HasImplicitMod", "HasInfluence", "HasExplicitMod", "HasEnchantment", "EnchantmentPassiveNode",
    "ElderItem", "ShaperItem", "ShapedMap", "ElderMap", "GemQualityType", "AlternateQuality", "Scourged",
    "HasSearingExarchImplicit", "HasEaterOfWorldsImplicit", "ArchnemesisMod", "BaseArmour", "BaseEnergyShield",
    "BaseEvasion", "BaseWard", "BaseDefencePercentile", "ZanaMemory", "Continue", "HasVaalUniqueMod", "IsVaalUnique",
    "TwiceCorrupted", "UnidentifiedItemTier", "WaystoneTier", "HasImplicitMods", "Sanctified", "Unmodifiable",
    "AlwaysShow", "Exceptional", "MirageMap", "Fated",
];
const COLOURS: [&str; 11] = ["Red", "Green", "Blue", "Brown", "White", "Yellow", "Cyan", "Grey", "Orange", "Pink", "Purple"];
const SHAPES: [&str; 12] = ["Circle", "Diamond", "Hexagon", "Square", "Star", "Triangle", "Cross", "Moon", "Raindrop", "Kite", "Pentagon", "UpsideDownHouse"];
const LISTS: [&str; 7] = ["Class", "BaseType", "HasExplicitMod", "HasEnchantment", "EnchantmentPassiveNode", "HasInfluence", "Rarity"];

fn int(v: &str, min: f64, max: f64) -> bool {
    let d = v.strip_prefix('-').unwrap_or(v);
    let n = js::number(v);
    !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()) && n >= min && n <= max
}
fn check(b: &Block) -> Vec<String> {
    let mut out = vec![];
    for c in &b.conditions {
        if !CONDITIONS.contains(&c.key.as_str()) {
            if b.raw.is_empty() && !b.inherited {
                out.push(format!("unknown condition \"{}\"", c.key));
            }
        } else if LISTS.contains(&c.key.as_str()) && c.values.is_empty() {
            out.push(format!("{} has no values", c.key));
        }
    }
    for a in &b.actions {
        let args: Vec<&str> = a.args.iter().map(|s| s.as_str()).collect();
        // "" for one that isn't there.
        let (x, y, z) = (args.first().copied().unwrap_or(""), args.get(1).copied().unwrap_or(""), args.get(2).copied().unwrap_or(""));
        let shown = if args.is_empty() { "(none)" } else { x };
        let mut bad = |wrong: bool, message: String| {
            if wrong {
                out.push(message);
            }
        };
        let key = a.key.as_str();
        if !is_action(key) {
            bad(true, format!("unknown action \"{key}\""));
            continue;
        }
        match key {
            "SetFontSize" => bad(!int(x, 1.0, 45.0), format!("font size {shown} is outside 1-45")),
            "SetTextColor" | "SetBorderColor" | "SetBackgroundColor" => {
                bad(!(3..=4).contains(&args.len()) || !args.iter().all(|v| int(v, 0.0, 255.0)), format!("{key} needs 3 or 4 numbers from 0 to 255"));
            }
            "PlayAlertSound" | "PlayAlertSoundPositional" => {
                let shaper = x.strip_prefix("Sh").is_some_and(|r| !r.is_empty() && r.bytes().all(|b| b.is_ascii_alphabetic()));
                bad(!(int(x, 1.0, 16.0) || x == "None" || shaper), format!("alert sound \"{x}\" isn't 1-16"));
                bad(args.len() > 1 && !int(y, 0.0, 300.0), format!("sound volume {y} is outside 0-300"));
            }
            "CustomAlertSound" | "CustomAlertSoundOptional" => {
                bad(x.is_empty(), "custom sound has no file name".to_string());
                bad(args.len() > 1 && !int(y, 0.0, 300.0), format!("sound volume {y} is outside 0-300"));
            }
            "PlayEffect" => {
                bad(x != "None" && !COLOURS.contains(&x), format!("beam colour \"{x}\" isn't a game colour"));
                bad(args.len() > 1 && y != "Temp", format!("beam option \"{y}\" should be Temp"));
            }
            "MinimapIcon" if x != "-1" => {
                bad(!int(x, 0.0, 2.0), format!("minimap icon size {shown} isn't 0, 1 or 2"));
                bad(!COLOURS.contains(&y), format!("minimap colour \"{y}\" isn't a game colour"));
                bad(!SHAPES.contains(&z), format!("minimap shape \"{z}\" isn't a game shape"));
            }
            _ => {}
        }
    }
    out
}
pub fn problems(game: Game, doc: &Doc) -> Vec<Problem<'_>> {
    let mut out = vec![];
    for block in doc.blocks().filter(|b| !b.disabled && b.dirty && !b.look_only) {
        if block.visibility == Visibility::Minimal && !doc.ruthless {
            out.push(Problem { game, block, message: "Minimal only works in a Ruthless filter; use Show or Hide".to_string() });
        }
        out.extend(check(block).into_iter().map(|message| Problem { game, block, message }));
    }
    out
}
/// Why it isn't saved: the first of them, and how many more.
pub fn why_not(game: Game, doc: &Doc) -> Option<String> {
    let all = problems(game, doc);
    let more = if all.len() > 1 { format!(" (and {} more)", all.len() - 1) } else { String::new() };
    all.first().map(|p| format!("{p}{more}"))
}
impl std::fmt::Display for Problem<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let b = self.block;
        if b.kind.is_empty() || b.kind.starts_with(UNTAGGED) {
            write!(f, "rule at line {}: {}", b.line, self.message)
        } else {
            write!(f, "{}: {}", rule_label(self.game, &b.kind, &b.tier), self.message)
        }
    }
}
