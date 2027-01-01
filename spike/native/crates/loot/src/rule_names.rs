//! What the filter's own rules are called on screen, and why they do what they
//! do (rule-names.ts): their tags ("plaingear", "u-own6link", "s3") are names
//! for the code.
use crate::currency::STEP_NAMES;
use crate::doc::Cond;
use crate::js;
use crate::tuning::Game::{self, Poe2};

pub const REST: &str = "woke->rest";
/// Gear's steps, as Base ranks and the card name them.
pub const GEAR_STEPS: [&str; 5] = ["Hidden", "Small", "Normal", "Big", "Beam"];

fn number(s: &str) -> Option<f64> {
    (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())).then(|| js::number(s))
}
/// "s0" to "s5".
fn step(tier: &str) -> Option<usize> {
    match tier.as_bytes() {
        [b's', n @ b'0'..=b'5'] => Some((n - b'0') as usize),
        _ => None,
    }
}

/// Uniques kept above the priced ones ("u-own6link").
fn kept_uniques(game: Game, tier: &str) -> Option<String> {
    Some(match tier.strip_prefix("u-")? {
        "ownoverqual" => return Some(format!("Uniques with {}% Quality or More", if game == Poe2 { 21 } else { 27 })),
        "own6link" => "6-link Uniques",
        "ownsynth" => "Synthesised Uniques",
        "ownjewels" => "Unique Cobalt, Crimson and Viridian Jewels",
        "ownidols" => "Unique Idols",
        "ownheist" => "Unique Contracts and Blueprints",
        "ownreplicas" => "Replica Uniques",
        "own2xcorrupted" => "Twice Corrupted Uniques",
        "ownabyss" => "Uniques with Two Abyssal Sockets",
        "own5link" => "5-link Uniques",
        "ownvestige" => "Vestigial Uniques",
        _ => return None,
    }.to_string())
}

/// The filter's plain rules.
fn rest_name(game: Game, tier: &str) -> Option<String> {
    let p2 = game == Poe2;
    if let Some(n) = tier.strip_prefix("oversocket").filter(|n| n.len() == 1 && number(n).is_some()) {
        return Some(format!("Gear with an Extra Socket ({n}+)"));
    }
    if let Some(n) = tier.strip_prefix("mapsup").filter(|n| number(n).is_some()) {
        return Some(format!("Tier {n} Waystones, Above This Map"));
    }
    if let Some(from) = tier.strip_prefix("maps").and_then(number) {
        // The tiers one map rule covers, by its first ("maps6").
        let to = if from < 6. { 5 } else if from < 11. { 10 } else if p2 { 16 } else { 15 };
        let band = if from >= 16. { format!("tier {} and up", js::num(from)) } else { format!("tier {} to {to}", js::num(from)) };
        return Some(format!("{}, {band}", if p2 { "Waystones" } else { "Maps" }));
    }
    Some(match tier {
        "qualityflasks" if p2 => "Quality Flasks and Charms",
        "plainflasks" if p2 => "Plain Flasks and Charms",
        "idflasks" if p2 => "Identified Magic Flasks and Charms",
        "magicflasks" if p2 => "Unidentified Magic Flasks and Charms",
        "qualityflasks" | "campaignflasks" => "Flasks Outside Maps",
        "plainflasks" => "Plain Flasks",
        "idflasks" => "Identified Magic Flasks",
        "magicflasks" => "Unidentified Magic Flasks",
        "plaingear" => "White and Magic Gear",
        "exoticgear" => "Exotic Bases",
        "rares" => "Rare Gear",
        "newestflasks" => "Biggest Life and Mana Flasks",
        "rarejewels" => "Rare Jewels",
        "magicabyss" => "Magic Abyss Jewels",
        "plainjewels" => "White and Magic Jewels",
        "uniques" => "Uniques",
        "vaalmodunique" => "Uniques with a Vaal Mod",
        "vaaluniques" => "Vaal Uniques",
        "blightravaged" => "Blight-ravaged Maps",
        "blightedmaps" => "Blighted Maps",
        "mapsother" => "Maps with No Tier",
        "mapscorrupt7" => "Corrupted Waystones, 7+ Mods",
        "mapsenchanted" => "Enchanted Waystones",
        "mapsbelow" => "Waystones Under Your Lowest Tier",
        "mapsunder" => "Waystones Well Under This Map",
        "cheapstack" => "Cheapest Shards, Fragments and Essences",
        "gold" => "Gold",
        "wombgifts" => "Wombgifts",
        "currency" => "Currency",
        "cards" => "Divination Cards",
        "gems" => "Gems",
        "other" => "Other Items",
        "unknown" => "Items No Rule Covers",
        "questitems" => "Quest Items",
        "questlike" => "Bronze, Silver and Gold Keys",
        "campaigngear" => "White and Magic Gear Outside Maps",
        _ => return None,
    }.to_string())
}

/// A rule's own words, or None when it isn't one of ours (names.rs reads those).
pub fn own_tier_label(game: Game, kind: &str, tier: &str) -> Option<String> {
    let loot = step(tier).map(|n| STEP_NAMES[n].to_string());
    match kind {
        "woke->levelling" => loot,
        "woke->currency" => loot.or_else(|| match tier {
            "faint" => Some("Faint".into()),
            "mapfloor" => Some("Maps Under Your Lowest Tier".into()),
            _ => match tier.strip_prefix("map").filter(|n| number(n).is_some()) {
                Some(n) => Some(format!("Tier {n} Maps")),
                None => kept_uniques(game, tier),
            },
        }),
        "woke->weights" => match (step(tier), tier) {
            (Some(n), _) => GEAR_STEPS.get(n).map(|s| s.to_string()),
            (_, "faint") => Some("Faint".into()),
            (_, "deco") => Some("Border and Background".into()),
            _ => {
                let (set, n) = tier.split_at_checked(tier.len().checked_sub(1)?)?;
                let set = match set {
                    "flask" => "Utility Flasks",
                    "flasktinc" => "Tinctures",
                    "flaskcharm" => "Charms",
                    "flasklm" => "Life and Mana Flasks",
                    _ => return None,
                };
                Some(format!("{set}, {}", GEAR_STEPS.get(number(n)? as usize)?))
            }
        },
        REST => rest_name(game, tier),
        "woke->preset" => Some(match tier {
            "msboots" => "Boots with Movement Speed",
            "dust" => "Uniques Worth Their Dust",
            "sixsockets" => "6-socket Items",
            "vendorflasks" => "20% Quality Flasks",
            "otherweapons" => "Weapons for Other Builds",
            "otherweaponsrare" => "Rare Weapons for Other Builds",
            "hideflasks" => "Flasks Under 20% Quality",
            _ => return tier.strip_prefix("recipe").map(|n| format!("Chaos Recipe {n}")),
        }.into()),
        "woke->chancing" => match tier { "bases" => Some("Your Chancing List".into()), "chase" => Some("Chancing Bases with a Dear Unique".into()), _ => None },
        "woke->build" => Some(match tier {
            "gems" => "Gems",
            "uniques" => "Unique Bases",
            "bases" => "Rare Bases",
            "otherweapons" => "Weapons It Doesn't Use",
            _ => return tier.strip_prefix("links").map(|n| format!("{n}-links in Your Colours")),
        }.into()),
        _ => None,
    }
}

pub fn kept_unique_why(game: Game, tier: &str) -> String {
    match kept_uniques(game, tier) {
        Some(what) => format!("{what} always show, whatever their price."),
        None => "This kind of unique always shows, whatever its price.".into(),
    }
}

/// Whether the Loot tab's rules run where the item dropped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LootHere { On, Off, Later }
/// What a plain rule's reason depends on besides the rule.
#[derive(Debug, Clone, Copy)]
pub struct Plain { pub visible: bool, pub loot: LootHere, pub gear: bool, pub newest_flasks: bool, pub in_maps: bool }

/// Why one of the filter's plain rules shows or hides the item.
pub fn rest_why(game: Game, tier: &str, conds: &[Cond], p: Plain) -> Option<String> {
    let (p2, visible) = (game == Poe2, p.visible);
    let first = |key: &str| conds.iter().find(|c| c.key == key).and_then(|c| c.values.first()).map(|v| v.as_str());
    // Where the rule applies, by its area level.
    let place = match conds.iter().find(|c| c.key == "AreaLevel" && c.op == ">=").and_then(|c| c.values.first()).map(|v| js::number(v)) {
        None => String::new(),
        Some(n) if n >= if p2 { 65. } else { 68. } => " in maps".into(),
        Some(n) => format!(" from area level {}", js::num(n)),
    };
    let does = if visible { "show small".to_string() } else { format!("hide{place}") };
    let flasks = if p2 { "flasks and charms" } else { "life, mana and hybrid flasks" };
    let quality = first("Quality").unwrap_or("undefined");
    let look = |what: &str| {
        let no = match p.loot { LootHere::Off => "Loot is off", LootHere::Later => "Loot's rules don't run in this area yet", LootHere::On => "No rule on the Loot tab takes it" };
        format!("{no}, so it shows in the plain {what} look.")
    };
    Some(match tier {
        "plaingear" if visible => "White and magic gear shows small at this Strictness.".into(),
        "plaingear" => format!("White and magic gear hides{place}, except bases worth picking up."),
        "exoticgear" => "Exotic bases like this one show even when white or magic.".into(),
        "campaigngear" if p.in_maps => "No rule hides this white or magic gear, so it shows plain.".into(),
        "campaigngear" => "White and magic gear shows outside maps.".into(),
        "rares" if p.gear => "Gear doesn't score this rare, so it shows in the plain rare look.".into(),
        "rares" => "Gear is off, so this rare shows in the plain rare look.".into(),
        "qualityflasks" if p2 => format!("White and magic flasks and charms with {quality}% quality or more show."),
        "qualityflasks" => "Life, mana and hybrid flasks no levelling rule takes show outside maps.".into(),
        "campaignflasks" if p.in_maps => "No rule hides this flask, so it shows plain.".into(),
        "campaignflasks" => "Life and mana flasks no levelling rule takes show outside maps.".into(),
        "newestflasks" => "Divine and Eternal flasks still show in maps at this Strictness.".into(),
        "plainflasks" => {
            let what = if conds.iter().any(|c| c.key == "Rarity" && c.op == "<=") { "White and Magic" } else { "White" };
            format!("{what} {flasks} under {quality}% quality {does}{}.", if p.newest_flasks { ", except Divine and Eternal" } else { "" })
        }
        "idflasks" => format!("An identified magic flask{} like this one shows small, for its mods.", if p2 { " or charm" } else { "" }),
        "magicflasks" => format!("Unidentified magic {flasks} under {quality}% quality {does}."),
        "plainjewels" => format!("{} {does}.", if p2 { "White and Magic Jewels" } else { "Unidentified white and magic Cobalt, Crimson and Viridian Jewels" }),
        "rarejewels" => format!("Rare jewels {} at this Strictness.", if visible { "show" } else { "hide" }),
        "cheapstack" => format!("Shards, Scroll Fragments and essences worth almost nothing {does}."),
        "mapsbelow" if first("WaystoneTier").is_some_and(|t| js::number(t) > 16.) => "Every plain waystone hides (Loot › Waystones).".into(),
        "mapsbelow" => "It's under the lowest waystone tier you show (Loot › Waystones).".into(),
        "mapsunder" => "White and magic waystones well under the map you're in hide at this Strictness.".into(),
        "questlike" => "Bronze, Silver and Gold Keys always show.".into(),
        "unknown" => "No rule covers this item, so it shows in pink rather than go missing.".into(),
        "uniques" => look("unique"),
        "gold" => look("gold"),
        "wombgifts" => look("Wombgift"),
        "currency" => look("currency"),
        "cards" => look("card"),
        "gems" => look("gem"),
        "other" => look("grey"),
        t if t.strip_prefix("mapsup").is_some_and(|n| number(n).is_some()) => "Its tier is above the area you're in, so it stands out.".into(),
        t => {
            let name = rest_name(game, t)?;
            if t.starts_with("oversocket") { format!("{name} always shows while it isn't corrupted.") }
                else if t.strip_prefix("maps").is_some_and(|n| number(n).is_some()) { format!("{name}, show in the look of their tier.") }
                else { format!("{name} always {}.", if visible { "show" } else { "hide" }) }
        }
    })
}

/// Flasks, tinctures and charms Gear hides whatever their score.
pub fn plain_flask_why(note: &str) -> Option<String> {
    let (head, area) = note.rsplit_once(" from area ")?;
    number(area)?;
    let what = &head[head.find(", plain ")? + 8..];
    (!what.is_empty()).then(|| format!("From Strict up, white and magic {what} under 20% quality hide from area level {area}, whatever their score."))
}
/// A base worth chancing: what its uniques are worth, or that you added it.
pub fn chancing_why(note: &str, added: bool) -> String {
    if let Some(one) = note.strip_suffix(" or more").and_then(|n| n.split_once("a unique on them is worth ")).map(|n| n.1).filter(|n| !n.is_empty()) {
        return format!("Worth chancing: one unique on this base is worth {one} or more.");
    }
    let worth = note.strip_suffix(" or more").and_then(|n| n.split_once("average ")).map(|n| n.1).filter(|n| !n.is_empty() && !added);
    match worth {
        Some(worth) => format!("Worth chancing: the uniques on this base average {worth} or more."),
        None => "You added this base to the ones worth chancing.".into(),
    }
}
/// The note a rule carries ("boots with movement speed while levelling").
pub fn rule_note(comment: &str) -> &str {
    let note = comment.split_once(" woke: ").map_or("", |n| n.1);
    note.strip_suffix(')').and_then(|n| n.split_once(" (build: ")).map_or(note, |n| n.0)
}

/// A condition's name in words: "WaystoneTier" is waystone tier.
pub fn key_word(key: &str) -> String {
    match key {
        "HasVaalUniqueMod" | "IsVaalUnique" => "Vaal".into(),
        "Foulborn" => "Foulborn".into(),
        "HasExplicitMod" => "certain mods".into(),
        "AnyEnchantment" => "enchanted".into(),
        "FracturedItem" => "fractured".into(),
        "SynthesisedItem" => "synthesised".into(),
        "HasInfluence" => "influence".into(),
        "UnidentifiedItemTier" => "item tier".into(),
        _ => {
            let mut out = String::new();
            let mut small = false;
            for c in key.chars() {
                if small && c.is_ascii_uppercase() { out.push(' ') }
                small = c.is_ascii_lowercase();
                out.extend(c.to_lowercase());
            }
            out
        }
    }
}
