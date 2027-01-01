//! PoE 2's corruption currencies past the Vaal Orb, from poe2db
//! (poe2/corruption-special.json: its Vaal Cultivation Orb, Orb of Sacrifice and
//! Headhunter pages).
use crate::Random;
use crate::item::{CraftItem, Gone, ItemMod, Rarity};
use crate::pool::{Gen, ModPool};
use crate::sim::{Pressed, mod_text, one, rolled_mod};
use crate::text::{n, re, roll_keep, s};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use woke_base::num::round;
use woke_core::Game;
use woke_net::js::num;

#[derive(Deserialize)]
pub struct SpecialData {
    /// A Vaal unique's name, and the modifiers a Vaal Cultivation Orb can give it.
    pub cultivation: HashMap<String, Vec<String>>,
    /// Upgraded corruption enchantments, with the item tags that allow each.
    upgrades: Vec<Upgrade>,
    /// Headhunter's own corruption enchantments.
    pub headhunter: Vec<String>,
}
#[derive(Deserialize)]
struct Upgrade { text: String, on: Vec<String> }

/// The rare monster modifiers a Headhunter enchantment can name, one of them on each belt, in the
/// game's order (its IndexableMonsterMods, with the names of ArchnemesisMods; 1.0.1).
pub const STOLEN: [&str; 73] = [
    "Extra Fire Damage", "Extra Cold Damage", "Extra Lightning Damage", "Hasted", "Extra Crits", "Stuns", "Armoured", "Evasive", "Extra Energy Shield", "Always Poisons",
    "Always Bleeds", "Periodically unleashes Fire", "Periodically unleashes Ice", "Periodically unleashes Lightning", "Increased Stun Threshold", "Stun Resistant", "Fire Resistant", "Cold Resistant", "Lightning Resistant", "Breaks Armour",
    "Accurate", "Extra Chaos Damage", "Regenerates Life", "Additional Projectiles", "Increased Area of Effect", "All Damage Ignites", "All Damage Chills", "All Damage Shocks", "Trail of Fire", "Trail of Ice",
    "Trail of Lightning", "Slow Resistant", "Crit Resistant", "Chaos Resistant", "Periodic Fire Explosions", "Periodic Cold Explosions", "Periodic Lightning Explosions", "Periodic Elemental Explosions", "Extra Physical Damage Aura", "Haste Aura",
    "Energy Shield Aura", "Elemental Resistance Aura", "Temporal Bubble", "Hinder Aura", "Prevents Recovery Above 50%", "Periodic Invulnerability Aura", "Siphons Mana and Deals Lightning Damage", "Heals Allies and Suppresses Foe Recovery", "Siphons Flask Charges", "Reviving Minions",
    "Damage Taken From Minions First", "Shroud Walker", "Periodically Enrages", "Explodes Nearby Corpses", "Lightning Mirage When Hit", "Magma Barrier", "Conjures Ice Prisons", "Conjures Flamewalls", "Conjures Lightning Storms", "Volatile Crystals",
    "Volatile Plants", "Volatile Crag", "Proximal Tangibility", "Bombardier", "Soul Eater", "Empowered Periodic Invulnerability Aura", "Siphons Mana and Deals Lightning Damage", "Empowered Reviving Minions", "Shroud Walker", "Enraged",
    "Lightning Mirages When Hit", "Empowering Volatile Plants", "Empowering Volatile Crag",
];
/// The data has the modifier's place in that list; this is what stands there until one is rolled.
const ANY_STOLEN: &str = "a certain modifier";
pub fn stealing(line: &str) -> String { line.replace("(1-73)", ANY_STOLEN) }
pub fn stolen(line: &str, rnd: Random) -> String { if line.contains(ANY_STOLEN) { line.replace(ANY_STOLEN, one(&STOLEN, rnd)) } else { line.into() } }

/// The uniques only a Vaal Orb makes, and of what: a PoE 1 jewel that isn't unique becomes one of its
/// base's (Maxroll), a few uniques have their own (poedb, poe2db). The chance, where players counted it.
pub fn turns(item: &CraftItem) -> (&'static [&'static str], Option<f64>) {
    if item.rarity == Rarity::Unique {
        return match (item.game, item.name.as_str()) {
            (Game::Poe2, "Guiding Palm of the Heart" | "Guiding Palm of the Eye" | "Guiding Palm of the Mind") => (&["Palm of the Dreamer"], Some(0.027)),
            (Game::Poe1, "Tear of Purity") => (&["Blood of Corruption"], None),
            (Game::Poe1, "Voll's Vision") => (&["Malachai's Vision"], None),
            _ => (&[], None),
        };
    }
    if item.game != Game::Poe1 { return (&[], None) }
    (match item.base.as_str() {
        "Crimson Jewel" => &["Atziri's Reign", "Efficient Training", "Energised Armour", "Fragility", "Inertia", "Rain of Splinters"],
        "Cobalt Jewel" => &["Brute Force Solution", "Energy From Within", "Fertile Mind", "Fevered Mind", "Fortress Covenant", "Healthy Mind", "Powerlessness", "Reckless Defence", "To Dust"],
        "Viridian Jewel" => &["Careful Planning", "Chill of Corruption", "Fluid Motion", "Hidden Potential", "Pacifism", "Quickening Covenant", "Seething Fury", "Self-Flagellation", "The Golden Rule"],
        _ => &[],
    }, None)
}

/// What a Vaal Cultivation Orb can't take away: Redflare Conduit's by the notes of patch 1.0, and those the
/// game's data tags "unmutatable" (poe2db): of Quecholli, Atziri's Contempt and Mask of the Stitched Demon.
const STAYS: [&str; 4] = ["lose all power charges on reaching maximum", "hits with this weapon have no critical damage bonus", "spear skills inflict a bloodstone lance on hit", "cannot have energy shield"];
fn stays(line: &str) -> bool { let line = line.to_lowercase(); STAYS.iter().any(|s| line.contains(s)) }
/// "(10-15)% increased Cast Speed" and "(16-20)% increased Cast Speed" are one stat;
/// "an additional Arrow" and "2 additional Arrows" too.
fn skeleton(t: &str) -> String {
    let bare = re!(r"\(-?[0-9.]+--?[0-9.]+\)|-?[0-9]+(?:\.[0-9]+)?|(?-u:\b)an?(?-u:\b)").replace_all(t, "#");
    re!(r"([0-9A-Za-z_])s(?-u:\b)").replace_all(&bare, "$1").to_lowercase()
}

const ARMOUR: &[&str] = &["armour", "str_armour", "dex_armour", "int_armour", "str_dex_armour", "str_int_armour", "dex_int_armour"];
/// An item class's tags, for an upgrade's list. The enchantment's own words say which defence a
/// piece has ("increased Armour and Evasion"), so armour counts as every kind.
fn tagged(class: &str, tag: &str) -> bool {
    const ONE: &[&str] = &["weapon", "one_hand_weapon"];
    const TWO: &[&str] = &["weapon", "two_hand_weapon"];
    let (own, group) = match class {
        "Rings" => ("ring", &[][..]), "Amulets" => ("amulet", &[][..]), "Belts" => ("belt", &[][..]), "Quivers" => ("quiver", &[][..]), "Jewels" => ("jewel", &[][..]),
        "Body Armours" => ("body_armour", ARMOUR), "Helmets" => ("helmet", ARMOUR), "Gloves" => ("gloves", ARMOUR), "Boots" => ("boots", ARMOUR), "Shields" | "Bucklers" => ("shield", ARMOUR), "Foci" => ("focus", ARMOUR),
        "Wands" => ("wand", ONE), "Sceptres" => ("sceptre", ONE), "One Hand Maces" => ("mace", ONE), "One Hand Swords" => ("sword", ONE), "One Hand Axes" => ("axe", ONE),
        "Flails" => ("flail", ONE), "Daggers" => ("dagger", ONE), "Spears" => ("spear", ONE), "Claws" => ("claw", ONE),
        "Staves" => ("staff", TWO), "Bows" => ("bow", TWO), "Crossbows" => ("crossbow", TWO), "Quarterstaves" => ("warstaff", TWO), "Two Hand Maces" => ("mace", TWO), "Two Hand Swords" => ("sword", TWO), "Two Hand Axes" => ("axe", TWO),
        "Talismans" | "Traps" => ("weapon", TWO),
        _ => return false,
    };
    own == tag || group.contains(&tag)
}

impl SpecialData {
    /// An enchantment's upgraded version for this item class.
    pub fn upgrade(&self, enchant: &str, class: &str) -> Option<&str> {
        let key = skeleton(&re!(r"[0-9]+(?:\.[0-9]+)?\(([-0-9.]+-[-0-9.]+)\)").replace_all(enchant, "($1)"));
        let found = || self.upgrades.iter().filter(|u| skeleton(&u.text) == key);
        found().find(|u| u.on.iter().any(|t| tagged(class, t))).or_else(|| found().find(|u| u.on.is_empty())).map(|u| u.text.as_str())
    }
}

/// What a Vaal Cultivation Orb can take of a Vaal unique, and what it can put there. None for any other unique.
fn cultivable<'s>(item: &CraftItem, data: Option<&'s SpecialData>) -> Option<(Vec<usize>, Vec<&'s String>, usize)> {
    let own = data?.cultivation.get(&item.name)?;
    let has: HashSet<String> = item.mods.iter().flat_map(|m| &m.lines).map(|l| skeleton(l)).collect();
    let fresh = own.iter().filter(|t| !t.split('\n').any(|l| has.contains(&skeleton(l)))).collect();
    let can = item.mods.iter().enumerate().filter(|(_, m)| !m.unrevealed && !m.lines.iter().any(|l| stays(l))).map(|m| m.0).collect();
    Some((can, fresh, own.len()))
}
/// How likely it takes each: one or two go, as often. Any other unique is replaced whole.
pub fn cultivated(item: &CraftItem, data: Option<&SpecialData>) -> Vec<(usize, f64)> {
    let Some((can, fresh, _)) = cultivable(item, data) else { return (0..item.mods.len()).map(|i| (i, 1.)).collect() };
    let go = |k: usize| k.min(can.len()).min(fresh.len()) as f64;
    let p = (go(1) + go(2)) / 2. / can.len().max(1) as f64;
    can.into_iter().filter(|_| p > 0.).map(|i| (i, p)).collect()
}
/// Vaal Cultivation Orb on a corrupted unique.
pub fn cultivate(item: &CraftItem, data: Option<&SpecialData>, rnd: Random) -> Pressed {
    let Some((mut can, mut fresh, own)) = cultivable(item, data) else {
        return Pressed { item: CraftItem { gone: Some(Gone::Replaced), ..item.clone() }, note: "Vaal Cultivation Orb: replaced by another corrupted unique of its class, unknown which".into(), odds: "Not a Vaal unique: it is always replaced".into() };
    };
    let k = (1 + (rnd() * 2.) as usize).min(can.len()).min(fresh.len());
    let gone: Vec<usize> = (0..k).map(|_| can.remove((rnd() * can.len() as f64) as usize)).collect();
    let mut next = item.clone();
    for at in gone {
        let text = fresh.remove((rnd() * fresh.len() as f64) as usize);
        next.mods[at] = ItemMod { lines: text.split('\n').map(|l| roll_keep(l, rnd)).collect(), unique: true, cultivated: true, ..ItemMod::new(Gen::Prefix) };
    }
    Pressed { item: next, note: format!("Vaal Cultivation Orb: {k} modifier{} replaced", s(k)), odds: format!("1 or 2 replaced, each from {} in this unique's pool (equal odds taken)", own) }
}

/// The mods an Orb of Sacrifice or a Vaal Siphoner picks from, each as likely.
pub fn pickable(item: &CraftItem) -> Vec<usize> { item.mods.iter().enumerate().filter(|(_, m)| !m.fractured && !m.unrevealed).map(|m| m.0).collect() }
/// An Orb of Sacrifice: the corruption enchantment upgraded, a random modifier gone.
pub fn sacrifice(item: &CraftItem, data: Option<&SpecialData>, rnd: Random) -> Option<Pressed> {
    let second = item.enchant2.is_some() && rnd() < 0.5;
    let now = if second { item.enchant2.as_ref() } else { item.enchant.as_ref() }?;
    let up = data.and_then(|d| d.upgrade(now, &item.class));
    let can = pickable(item);
    let gone = (!can.is_empty()).then(|| *one(&can, rnd));
    let mut next = gone.map_or_else(|| item.clone(), |g| item.without(g));
    if let Some(up) = up { *(if second { &mut next.enchant2 } else { &mut next.enchant }) = Some(roll_keep(up, rnd)) }
    Some(Pressed {
        item: next,
        note: if up.is_some() { format!("Orb of Sacrifice: {} upgraded, a modifier removed", re!(r"\(.*?\)").replace_all(now, "")) } else { "Orb of Sacrifice: a modifier removed, enchantment upgraded, unknown to what".into() },
        odds: if can.is_empty() { String::new() } else { format!("Which modifier: 1 in {}", can.len()) },
    })
}

/// The tier under a mod's own.
pub fn tier_down<'p>(was: &ItemMod, pool: &'p ModPool) -> Option<&'p std::sync::Arc<crate::pool::CraftMod>> { was.data.as_ref().and_then(|d| pool.all().filter(|m| m.side == d.side && m.family == d.family && m.words == d.words && m.pool == d.pool && m.level < d.level).max_by_key(|m| m.level)) }
/// A Vaal Siphoner once it has its kills: a random modifier gone (the game's own text), the other
/// numbers anywhere from what they are to 10% past their best (poe2db).
pub fn siphon(item: &CraftItem, pool: &ModPool, rnd: Random) -> Option<Pressed> {
    let can = pickable(item);
    if can.is_empty() { return None }
    let at = *one(&can, rnd);
    let mut next = item.clone();
    for (_, m) in next.mods.iter_mut().enumerate().filter(|m| m.0 != at) { for l in &mut m.lines { *l = improved(l, rnd) } }
    // "The tier of a random modifier on the item will be downgraded" (poe2db). At its lowest: open, taken as staying.
    let was = &item.mods[at];
    let lower = tier_down(was, pool);
    if let Some(low) = lower { next.mods[at] = ItemMod { crafted: was.crafted, desecrated: was.desecrated, ..rolled_mod(low, rnd) } }
    let says = if lower.is_some() { format!("{} down to {}", mod_text(was), mod_text(&next.mods[at])) } else { format!("{} stays, at its lowest", mod_text(was)) };
    Some(Pressed { item: next, note: format!("Vaal Siphoner: {says}, the others' numbers up"), odds: format!("Which modifier: 1 in {}", can.len()) })
}
fn improved(line: &str, rnd: Random) -> String {
    re!(r"([0-9]+(?:\.[0-9]+)?)(\(([0-9]+(?:\.[0-9]+)?)-([0-9]+(?:\.[0-9]+)?)\))").replace_all(line, |c: &regex::Captures| {
        let (now, best) = (n(&c[1]), n(&c[3]).max(n(&c[4])) * 1.1);
        let f = if c[2].contains('.') { 10f64.powi(c[3].split('.').nth(1).map_or(1, str::len) as i32) } else { 1. };
        format!("{}{}", num((round((now + rnd() * (best - now).max(0.)) * f) / f).max(now)), &c[2])
    }).into_owned()
}
