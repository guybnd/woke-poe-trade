//! What the filter's build rules read of the Path of Building build in use
//! (build-input.ts, build-model.ts): the set of gear and gems for your level or
//! act, its bases, gems, link colours and uniques. Reading a build isn't for
//! the window's thread.
use regex::Regex;
use std::sync::LazyLock;
use woke_core::{GameData, Namespace};
use woke_loot::Str;
use woke_loot::build_rules::BuildInput;
pub use woke_pob::in_use::{Gems, Live, Progress, Using, no_points};
use woke_pob::in_use::{Reader, live_gems, main_group, real};
use woke_pob::parse::details;

/// None for a file that can't be read, as with no build.
pub fn read(b: &Using, data: &GameData, poe2: bool) -> Option<BuildInput> {
    Some(input(&(b.xml)().ok()?, &b.rel, &b.now, b.live.as_ref(), (!poe2).then(Gems::load), data, poe2))
}

// ---- gear ----

macro_rules! re { ($name:ident, $text:literal) => { static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($text).unwrap()); } }
/// No weapon you swap to, no abyssal sockets.
fn gear(slot: &str) -> bool {
    re!(SKIP, r"(?i)Swap|Set [0-9]|Abyssal|Socket|Graft");
    !SKIP.is_match(slot)
}
fn unique(rarity: &str) -> bool { rarity == "UNIQUE" || rarity == "RELIC" }
/// Guides write a note after some bases: "Two-Stone Ring (Fire/Cold)".
fn base_of(item: &woke_pob::item::Item) -> String {
    re!(AFTER, r"\s+\([^()]*\)\s*$");
    let base = if !item.base.is_empty() { &item.base } else if item.rarity == "NORMAL" { &item.name } else { "" };
    AFTER.replace(base, "").into_owned()
}
fn classes(category: &str, poe2: bool) -> &'static [&'static str] {
    match (poe2, category) {
        (_, "Bow") => &["Bows"],
        (_, "Sceptre") => &["Sceptres"],
        (_, "Wand") => &["Wands"],
        (_, "Dagger") => &["Daggers"],
        (false, "Claw") => &["Claws"],
        (false, "Rune Dagger") => &["Rune Daggers"],
        (false, "One-Handed Axe") => &["One Hand Axes"],
        (false, "One-Handed Mace") => &["One Hand Maces"],
        (false, "One-Handed Sword") => &["One Hand Swords", "Thrusting One Hand Swords"],
        (false, "Staff" | "Warstaff") => &["Staves", "Warstaves"],
        (false, "Two-Handed Axe") => &["Two Hand Axes"],
        (false, "Two-Handed Mace") => &["Two Hand Maces"],
        (false, "Two-Handed Sword") => &["Two Hand Swords"],
        (true, "Crossbow") => &["Crossbows"],
        (true, "Flail") => &["Flails"],
        (true, "One Hand Mace") => &["One Hand Maces"],
        (true, "Warstaff") => &["Quarterstaves"],
        (true, "Spear") => &["Spears"],
        (true, "Staff") => &["Staves"],
        (true, "Talisman") => &["Talismans"],
        (true, "Two Hand Mace") => &["Two Hand Maces"],
        (true, "One Hand Axe") => &["One Hand Axes"],
        (true, "Two Hand Axe") => &["Two Hand Axes"],
        (true, "One Hand Sword") => &["One Hand Swords"],
        (true, "Two Hand Sword") => &["Two Hand Swords"],
        (true, "TrapTool") => &["Traps"],
        _ => &[],
    }
}
fn add(list: &mut Vec<Str>, s: &str) { if !list.iter().any(|x| x == s) { list.push(s.into()) } }

/// The rares and magic items the build wears, as the game's text: each one's slot
/// ("Jewel" for the tree's and the abyssal sockets'). Reads the build's file.
pub fn worn(b: &Using, poe2: bool) -> Vec<(String, String)> {
    re!(ABYSS, r"(?i)Abyssal");
    let Ok(xml) = (b.xml)() else { return vec![] };
    let d = details(&xml);
    let r = Reader { poe2, now: &b.now, live: b.live.as_ref().filter(|_| !poe2) };
    let (_, set, tree) = r.loadout(&d);
    let gear = set.into_iter().flat_map(|s| &s.slots).filter(|s| gear(&s.slot) || ABYSS.is_match(&s.slot))
        .map(|s| (if ABYSS.is_match(&s.slot) { "Jewel" } else { s.slot.as_str() }, &s.item));
    let jewels = tree.into_iter().flat_map(|t| &t.jewels).map(|j| ("Jewel", j));
    gear.chain(jewels).filter(|(_, i)| matches!(i.rarity.as_str(), "RARE" | "MAGIC")).map(|(slot, i)| (slot.into(), i.game_text())).collect()
}

/// `rel`: the build's file under PoB's builds folder. `gems`: PoE 1 only; PoE 2's
/// drop uncut and its sockets have no colours.
pub fn input(xml: &str, rel: &str, now: &Progress, live: Option<&Live>, gems: Option<&Gems>, data: &GameData, poe2: bool) -> BuildInput {
    let d = details(xml);
    let r = Reader { poe2, now, live: live.filter(|_| !poe2) };
    let (skills, worn, _) = r.loadout(&d);
    let name = rel.rsplit('/').next().unwrap_or_default();
    let name = match name.len().checked_sub(4) { Some(n) if name.is_char_boundary(n) && name[n..].eq_ignore_ascii_case(".xml") => &name[..n], _ => name };
    let main_skill = d.summary.main_skill.as_str();
    let mut out = BuildInput { build_name: [name, main_skill, "build"].into_iter().find(|n| !n.is_empty()).unwrap_or_default().into(), ..BuildInput::default() };
    // Uniques from every set of gear, levelling ones and endgame ones.
    let mut uniques: Vec<&str> = vec![];
    for s in real(&d.item_sets).into_iter().flat_map(|s| &s.slots).filter(|s| gear(&s.slot) && unique(&s.item.rarity)) {
        if uniques.contains(&s.item.name.as_str()) { continue }
        uniques.push(&s.item.name);
        if !s.item.base.is_empty() { add(&mut out.unique_bases, &s.item.base) }
    }
    for s in worn.into_iter().flat_map(|s| &s.slots).filter(|s| gear(&s.slot)) {
        let base = base_of(&s.item);
        if base.is_empty() { continue }
        if matches!(s.slot.as_str(), "Weapon 1" | "Weapon 2") {
            let item = data.items_by_ref(Namespace::Item, &base).and_then(|l| l.first().cloned());
            if let Some(c) = item.as_ref().and_then(|b| b.craftable.as_ref()) { for k in classes(c.category.as_str(), poe2) { add(&mut out.weapon_classes, k) } }
        }
        if !unique(&s.item.rarity) { add(&mut out.rare_bases, &base) }
    }
    if let Some(gems) = gems.filter(|_| !poe2) {
        for g in real(&d.skill_sets).into_iter().flat_map(|s| s.groups.iter()).filter(|g| g.enabled).flat_map(live_gems) {
            if let Some(k) = gems.find(&g.name) { add(&mut out.gems, &k.name) }
        }
        if let Some(main) = skills.and_then(|s| main_group(&s.item.groups)) {
            let colour = |g: &woke_pob::parse::Gem| Str::from(gems.find(&g.name).map_or("w", |k| k.colour));
            out.link_colours = live_gems(main).filter(|g| !g.support).chain(live_gems(main).filter(|g| g.support)).map(colour).collect();
        }
    }
    out
}
