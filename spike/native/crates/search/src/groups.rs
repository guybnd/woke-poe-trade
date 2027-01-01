//! Which groups of results show, and how much of each: open shows every row,
//! folded the first three and how many more, off none.
use crate::found::{Entry, Section};
use crate::text::Typed;
use serde_json::Value;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode { Open, Folded, Off }
impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Open, Mode::Folded, Mode::Off];
    pub fn id(self) -> &'static str { match self { Mode::Open => "open", Mode::Folded => "folded", Mode::Off => "off" } }
}
/// Rows a folded group shows.
pub const CAP: usize = 3;
pub const MODS: &str = "Uniques with This Mod";
pub const WEB: &str = "Search the Web";
pub const CLOSEST: &str = "Closest Name";

/// The groups a game's search can show, in the order they come, with what some
/// need to be told.
pub fn all(poe2: bool) -> &'static [(&'static str, &'static str)] { if poe2 { &POE2 } else { &POE1 } }
const POE1: [(&str, &str); 41] = [
    (MODS, "type part of a mod, Foulborn and Vestigial too"), ("Other Items", "items with no price"), ("Keywords", "a tooltip keyword, and what mentions it"),
    ("Tools", ""), ("Bosses", ""), ("Where It Drops", ""), ("Countdowns", ""), ("Div Card Sets", ""), ("Div Cards by Map", ""), ("Vendor Recipes", ""), ("Flips", ""),
    ("Atlas", ""), ("Valdo Map", "price check by reward"), ("Where to Get Gems", ""), ("Vaal It?", ""), ("Passive Tree", ""), ("Amulet Anoints", "oil cost, cheapest first"),
    ("Ring Anoints", ""), ("Megalomaniac", ""), ("Forbidden Pairs", ""), ("Watcher's Eye Mods", ""), ("Pantheon", ""), ("Zones", ""), ("Quest Items", ""),
    ("Your Saved Items", ""), ("Your Sales", ""), ("Crafting Bench", ""), ("Harvest Crafts", ""), ("Blood Altar", ""), ("Betrayal", ""), ("Viscera", "Wickerman"),
    ("Uniques", ""), ("Bases", ""), ("Mods", ""), ("Gems", ""), ("Passives", ""), ("Trade", ""), ("Do It Now", ""), ("Settings", ""), (WEB, "poewiki and poedb"), ("Your Build", "")];
const POE2: [(&str, &str); 49] = [
    ("Uniques", ""), ("Base Types", ""), ("Gems", ""), ("Waystones", ""), ("Runes and Soul Cores", ""), ("Omens", ""), ("Currency", ""), ("More Items", ""),
    ("Where to Get Gems", ""), (MODS, "type part of a mod"), (RUNE_MODS, "type part of a mod"), ("Mod Tiers", ""), ("Tools", ""), ("Currency Exchange", ""), ("Atlas", ""),
    ("Maps", ""), ("Uncut Gems", ""), ("Countdowns", ""), ("Vendor Recipes", ""), ("Omen Guide", ""), ("Essences", ""), ("Vaal Orb Outcomes", ""), ("Socketables", ""),
    ("Your Sales", ""), ("Juice", ""), ("Deaths", ""), ("Bases", ""), ("Mods", ""), ("Trade", ""), ("Items", "charms and flasks"), ("Trials", ""),
    ("Unidentified", "what an unidentified unique can be"), ("Instilling", "emotion cost, cheapest first"), ("Keywords", "a tooltip keyword, and what mentions it"),
    ("Quest Items", ""), ("Passives", ""), ("Passive Tree", ""), ("Megalomaniac", ""), ("Mageblood Lookup", ""), ("Campaign Zones", ""), ("Run Timer", ""), ("Loot Filter", ""),
    ("Bosses", ""), ("Where It Drops", ""), ("Your Build", ""), ("Your Saved Items", ""), ("Do It Now", ""), ("Settings", ""), (WEB, "poe2wiki and poe2db")];
/// A rune's or soul core's mod had the words typed.
pub const RUNE_MODS: &str = "Runes and Cores with This Mod";
/// PoE 2's groups of items.
pub const POE2_ITEMS: [&str; 9] = ["Uniques", "Base Types", "Gems", "Waystones", "Runes and Soul Cores", "Omens", "Currency", "More Items", RUNE_MODS];

/// Always in full: what was searched for, and the empty box's lists.
fn is_locked(label: &str) -> bool { matches!(label, "Answer" | CLOSEST | "Prices" | "Recent" | "Saved" | "Things to Try") || ["Uniques on ", "Lineage Gems, Top "].iter().any(|l| label.starts_with(l)) }
/// `picks`: the settings' own, by the group's name, in whatever capitals it had when it was set.
pub fn mode(label: &str, picks: &Value) -> Mode {
    if is_locked(label) { return Mode::Open }
    let set = picks.as_object().and_then(|p| p.iter().find(|(k, _)| k.eq_ignore_ascii_case(label))).map_or(&Value::Null, |p| p.1);
    Mode::ALL.into_iter().find(|m| *set == m.id()).unwrap_or(Mode::Folded)
}
/// `picks` with one group set; only what differs from folded is kept.
pub fn with_mode(picks: &Value, label: &str, mode: Mode) -> Value {
    let mut out = picks.as_object().cloned().unwrap_or_default();
    out.retain(|k, _| k == label || !k.eq_ignore_ascii_case(label));
    if mode == Mode::Folded { out.shift_remove(label); } else { out.insert(label.into(), mode.id().into()); }
    Value::Object(out)
}

/// A group as shown. `hidden`: rows left out, and the first of them.
#[derive(Debug)]
pub struct Shown<'a> { pub section: &'a Section, pub entries: Vec<&'a Entry>, pub hidden: usize, pub first_hidden: Option<&'a Entry> }

/// What each group shows; `open` groups show everything, even one that's off. A
/// folded group's rows named like the search come first. A row tucked under the
/// one before it moves, counts and folds with it. Then the groups that are off.
pub fn shape<'a>(typed: &Typed, sections: &'a [Section], picks: &Value, open: &HashSet<String>) -> (Vec<Shown<'a>>, Vec<&'a Section>) {
    let (mut out, mut off) = (vec![], vec![]);
    for section in sections.iter().filter(|s| !s.entries.is_empty()) {
        let set = mode(&section.label, picks);
        if set == Mode::Open {
            out.push(Shown { section, entries: section.entries.iter().collect(), hidden: 0, first_hidden: None });
            continue;
        }
        let mut units: Vec<Vec<&Entry>> = vec![];
        for e in &section.entries {
            match units.last_mut() { Some(u) if e.under => u.push(e), _ => units.push(vec![e]) }
        }
        let (mut ordered, rest): (Vec<_>, Vec<_>) = units.into_iter().partition(|u| typed.on(&u[0].name) == Some(0));
        ordered.extend(rest);
        let opened = open.contains(&section.label);
        if set == Mode::Off && !opened { off.push(section); continue }
        let rest = if opened { vec![] } else { ordered.split_off(ordered.len().min(CAP)) }.concat();
        out.push(Shown { section, entries: ordered.concat(), hidden: rest.len(), first_hidden: rest.first().copied() });
    }
    (out, off)
}

/// One kind of result at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chip { All, Prices, Items, Facts, Tools, Settings, Web }
impl Chip {
    pub const ALL: [Chip; 7] = [Chip::All, Chip::Prices, Chip::Items, Chip::Facts, Chip::Tools, Chip::Settings, Chip::Web];
    pub fn label(self) -> &'static str { match self { Chip::All => "All", Chip::Prices => "Prices", Chip::Items => "Items", Chip::Facts => "Facts", Chip::Tools => "Tools", Chip::Settings => "Settings", Chip::Web => "Web" } }
    pub fn of(label: &str, poe2: bool) -> Chip {
        match label {
            "Answer" | "Prices" | MODS => Chip::Prices,
            _ if label.starts_with("Uniques on ") => Chip::Prices,
            "Other Items" | CLOSEST => Chip::Items,
            _ if poe2 && POE2_ITEMS.contains(&label) => Chip::Items,
            "Tools" | "Do It Now" => Chip::Tools,
            "Settings" => Chip::Settings,
            WEB => Chip::Web,
            _ => Chip::Facts,
        }
    }
}
/// The kinds a search has, and how many of each; All counts what All lists.
pub fn chips(sections: &[Section], picks: &Value, poe2: bool) -> Vec<(Chip, usize)> {
    let count = |c: Chip| sections.iter().filter(|s| if c == Chip::All { mode(&s.label, picks) != Mode::Off } else { Chip::of(&s.label, poe2) == c }).map(|s| s.entries.len()).sum();
    Chip::ALL.into_iter().map(|c| (c, count(c))).filter(|(c, n)| *c == Chip::All || *n > 0).collect()
}
