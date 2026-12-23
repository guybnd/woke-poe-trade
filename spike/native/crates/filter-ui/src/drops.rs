//! Pretend drops, for the Preview and for what a rule of yours catches: a
//! small table of PoE 1's common and notable drops, every base in PoE 2, and
//! what your filter does with them (drops.ts, step-pile.ts, shower.ts).
use crate::names::crafted;
use std::collections::{HashMap, HashSet};
use woke_loot::cats::{Cat, Kind};
use woke_loot::doc::{Block, Doc, Visibility};
use woke_loot::edits::signature;
use woke_loot::matcher::{Facts, Matcher};
use woke_loot::rows::Row;
use woke_loot::style::{self, Colour, Patch};
use woke_loot::{Ctx, Str, own_rules};

#[derive(Clone, Copy, PartialEq, Eq)]
enum What { Plain, Gear, Map, Gem, Unique }
use What::*;
/// `from`: base drop level of gear, or the lowest area it drops in. `to`: the
/// highest, 0 for none. `stack`: most in a pile. `tier`: the only item tier a
/// magic or rare one drops at.
struct Entry { name: &'static str, class: &'static str, size: (u8, u8), from: u16, weight: f64, to: u16, stack: u16, what: What, tier: u8 }
#[allow(clippy::too_many_arguments)]
const fn e(name: &'static str, class: &'static str, size: (u8, u8), from: u16, weight: f64, to: u16, stack: u16, what: What, tier: u8) -> Entry { Entry { name, class, size, from, weight, to, stack, what, tier } }
#[rustfmt::skip]
static TABLE: [Entry; 114] = [
    e("Portal Scroll", "Stackable Currency", (1, 1), 1, 60., 0, 3, Plain, 0),
    e("Scroll of Wisdom", "Stackable Currency", (1, 1), 1, 80., 0, 4, Plain, 0),
    e("Orb of Transmutation", "Stackable Currency", (1, 1), 1, 25., 0, 0, Plain, 0),
    e("Transmutation Shard", "Stackable Currency", (1, 1), 1, 20., 0, 6, Plain, 0),
    e("Orb of Augmentation", "Stackable Currency", (1, 1), 1, 20., 0, 0, Plain, 0),
    e("Armourer's Scrap", "Stackable Currency", (1, 1), 1, 30., 0, 3, Plain, 0),
    e("Blacksmith's Whetstone", "Stackable Currency", (1, 1), 1, 20., 0, 0, Plain, 0),
    e("Orb of Alteration", "Stackable Currency", (1, 1), 1, 18., 0, 0, Plain, 0),
    e("Chromatic Orb", "Stackable Currency", (1, 1), 1, 14., 0, 0, Plain, 0),
    e("Jeweller's Orb", "Stackable Currency", (1, 1), 1, 10., 0, 0, Plain, 0),
    e("Orb of Chance", "Stackable Currency", (1, 1), 1, 8., 0, 0, Plain, 0),
    e("Glassblower's Bauble", "Stackable Currency", (1, 1), 1, 6., 0, 0, Plain, 0),
    e("Orb of Fusing", "Stackable Currency", (1, 1), 10, 6., 0, 0, Plain, 0),
    e("Orb of Alchemy", "Stackable Currency", (1, 1), 10, 6., 0, 0, Plain, 0),
    e("Orb of Scouring", "Stackable Currency", (1, 1), 10, 5., 0, 0, Plain, 0),
    e("Blessed Orb", "Stackable Currency", (1, 1), 30, 3., 0, 0, Plain, 0),
    e("Chaos Orb", "Stackable Currency", (1, 1), 12, 4., 0, 0, Plain, 0),
    e("Regal Orb", "Stackable Currency", (1, 1), 30, 2.5, 0, 0, Plain, 0),
    e("Vaal Orb", "Stackable Currency", (1, 1), 30, 3., 0, 0, Plain, 0),
    e("Gemcutter's Prism", "Stackable Currency", (1, 1), 10, 2., 0, 0, Plain, 0),
    e("Orb of Regret", "Stackable Currency", (1, 1), 30, 1.5, 0, 0, Plain, 0),
    e("Orb of Unmaking", "Stackable Currency", (1, 1), 30, 1.2, 0, 0, Plain, 0),
    e("Enkindling Orb", "Stackable Currency", (1, 1), 68, 1.2, 0, 0, Plain, 0),
    e("Instilling Orb", "Stackable Currency", (1, 1), 68, 1.2, 0, 0, Plain, 0),
    e("Ancient Orb", "Stackable Currency", (1, 1), 60, 0.6, 0, 0, Plain, 0),
    e("Orb of Annulment", "Stackable Currency", (1, 1), 60, 0.3, 0, 0, Plain, 0),
    e("Exalted Orb", "Stackable Currency", (1, 1), 35, 0.3, 0, 0, Plain, 0),
    e("Divine Orb", "Stackable Currency", (1, 1), 35, 0.25, 0, 0, Plain, 0),
    e("Stacked Deck", "Stackable Currency", (1, 1), 30, 1., 0, 0, Plain, 0),
    e("Screaming Essence of Greed", "Stackable Currency", (1, 1), 30, 1.5, 75, 0, Plain, 0),
    e("Shrieking Essence of Wrath", "Stackable Currency", (1, 1), 60, 1.2, 0, 0, Plain, 0),
    e("Deafening Essence of Hatred", "Stackable Currency", (1, 1), 75, 0.4, 0, 0, Plain, 0),
    e("Clear Oil", "Stackable Currency", (1, 1), 60, 1.5, 0, 0, Plain, 0),
    e("Golden Oil", "Stackable Currency", (1, 1), 68, 0.1, 0, 0, Plain, 0),
    e("Rain of Chaos", "Divination Cards", (1, 1), 1, 2., 0, 0, Plain, 0),
    e("Her Mask", "Divination Cards", (1, 1), 30, 1.5, 0, 0, Plain, 0),
    e("The Gambler", "Divination Cards", (1, 1), 1, 1.5, 0, 0, Plain, 0),
    e("Emperor's Luck", "Divination Cards", (1, 1), 10, 1.2, 0, 0, Plain, 0),
    e("Humility", "Divination Cards", (1, 1), 10, 0.6, 0, 0, Plain, 0),
    e("The Hoarder", "Divination Cards", (1, 1), 40, 0.4, 0, 0, Plain, 0),
    e("The Apothecary", "Divination Cards", (1, 1), 68, 0.03, 0, 0, Plain, 0),
    e("The Doctor", "Divination Cards", (1, 1), 75, 0.03, 0, 0, Plain, 0),
    e("Abyss Thread", "Map Fragments", (1, 1), 68, 0.4, 0, 0, Plain, 0),
    e("Bestiary Thread", "Map Fragments", (1, 1), 68, 0.4, 0, 0, Plain, 0),
    e("Betrayal Thread", "Map Fragments", (1, 1), 68, 0.4, 0, 0, Plain, 0),
    e("Blight Thread", "Map Fragments", (1, 1), 68, 0.4, 0, 0, Plain, 0),
    e("Breach Thread", "Map Fragments", (1, 1), 68, 0.4, 0, 0, Plain, 0),
    e("Expedition Thread", "Map Fragments", (1, 1), 68, 0.4, 0, 0, Plain, 0),
    e("Incursion Thread", "Map Fragments", (1, 1), 68, 0.4, 0, 0, Plain, 0),
    e("Legion Thread", "Map Fragments", (1, 1), 68, 0.4, 0, 0, Plain, 0),
    e("Ritual Thread", "Map Fragments", (1, 1), 68, 0.4, 0, 0, Plain, 0),
    e("Ultimatum Thread", "Map Fragments", (1, 1), 68, 0.4, 0, 0, Plain, 0),
    e("Frayed Thread", "Stackable Currency", (1, 1), 68, 0.6, 0, 0, Plain, 0),
    e("Royal Visage", "Stackable Currency", (1, 1), 81, 0.02, 0, 0, Plain, 0),
    e("Simulacrum Splinter", "Stackable Currency", (1, 1), 68, 0.8, 0, 3, Plain, 0),
    e("Timeless Karui Splinter", "Stackable Currency", (1, 1), 68, 0.6, 0, 0, Plain, 0),
    e("Map", "Maps", (1, 1), 68, 6., 0, 0, Map, 0),
    e("Fireball", "Skill Gems", (1, 1), 1, 3., 0, 0, Gem, 0),
    e("Leap Slam", "Skill Gems", (1, 1), 10, 2., 0, 0, Gem, 0),
    e("Added Fire Damage Support", "Support Gems", (1, 1), 8, 2., 0, 0, Gem, 0),
    e("Empower Support", "Support Gems", (1, 1), 68, 0.08, 0, 0, Gem, 0),
    e("Small Life Flask", "Life Flasks", (1, 2), 1, 4., 30, 0, Gear, 0),
    e("Divine Life Flask", "Life Flasks", (1, 2), 60, 3., 0, 0, Gear, 0),
    e("Eternal Mana Flask", "Mana Flasks", (1, 2), 65, 2., 0, 0, Gear, 0),
    e("Quicksilver Flask", "Utility Flasks", (1, 2), 4, 2., 0, 0, Gear, 0),
    e("Granite Flask", "Utility Flasks", (1, 2), 27, 1.5, 0, 0, Gear, 0),
    e("Simple Robe", "Body Armours", (2, 3), 1, 3., 45, 0, Gear, 0),
    e("Plate Vest", "Body Armours", (2, 3), 1, 3., 45, 0, Gear, 0),
    e("Iron Hat", "Helmets", (2, 2), 1, 3., 45, 0, Gear, 0),
    e("Rusted Sword", "One Hand Swords", (1, 3), 1, 3., 45, 0, Gear, 0),
    e("Crude Bow", "Bows", (2, 3), 1, 2., 45, 0, Gear, 0),
    e("Driftwood Wand", "Wands", (1, 3), 1, 2., 45, 0, Gear, 0),
    e("Iron Ring", "Rings", (1, 1), 1, 2., 0, 0, Gear, 0),
    e("Coral Amulet", "Amulets", (1, 1), 1, 2., 0, 0, Gear, 0),
    e("Leather Belt", "Belts", (2, 1), 8, 2., 0, 0, Gear, 0),
    e("Holy Chainmail", "Body Armours", (2, 3), 35, 2., 72, 0, Gear, 0),
    e("Vaal Regalia", "Body Armours", (2, 3), 68, 2., 0, 0, Gear, 0),
    e("Astral Plate", "Body Armours", (2, 3), 62, 2., 0, 0, Gear, 0),
    e("Glorious Plate", "Body Armours", (2, 3), 68, 2., 0, 0, Gear, 0),
    e("Hubris Circlet", "Helmets", (2, 2), 69, 2., 0, 0, Gear, 0),
    e("Eternal Burgonet", "Helmets", (2, 2), 69, 2., 0, 0, Gear, 0),
    e("Sorcerer Boots", "Boots", (2, 2), 67, 2., 0, 0, Gear, 0),
    e("Two-Toned Boots", "Boots", (2, 2), 70, 1.5, 0, 0, Gear, 0),
    e("Sorcerer Gloves", "Gloves", (2, 2), 70, 2., 0, 0, Gear, 0),
    e("Fingerless Silk Gloves", "Gloves", (2, 2), 70, 1., 0, 0, Gear, 0),
    e("Stygian Vise", "Belts", (2, 1), 68, 0.5, 0, 0, Gear, 5),
    e("Cord Belt", "Belts", (2, 1), 68, 0.3, 0, 0, Gear, 0),
    e("Astrolabe Amulet", "Amulets", (1, 1), 75, 0.3, 0, 0, Gear, 0),
    e("Focused Amulet", "Amulets", (1, 1), 80, 0.2, 0, 0, Gear, 0),
    e("Simplex Amulet", "Amulets", (1, 1), 80, 0.1, 0, 0, Gear, 0),
    e("Cogwork Ring", "Rings", (1, 1), 68, 0.3, 0, 0, Gear, 0),
    e("Composite Ring", "Rings", (1, 1), 68, 0.3, 0, 0, Gear, 0),
    e("Geodesic Ring", "Rings", (1, 1), 68, 0.3, 0, 0, Gear, 0),
    e("Ratcheting Ring", "Rings", (1, 1), 68, 0.3, 0, 0, Gear, 0),
    e("Helical Ring", "Rings", (1, 1), 75, 0.3, 0, 0, Gear, 0),
    e("Manifold Ring", "Rings", (1, 1), 75, 0.3, 0, 0, Gear, 0),
    e("Crystal Belt", "Belts", (2, 1), 79, 1., 0, 0, Gear, 0),
    e("Two-Stone Ring", "Rings", (1, 1), 20, 2., 0, 0, Gear, 0),
    e("Vermillion Ring", "Rings", (1, 1), 80, 1., 0, 0, Gear, 0),
    e("Onyx Amulet", "Amulets", (1, 1), 20, 1.5, 0, 0, Gear, 0),
    e("Marble Amulet", "Amulets", (1, 1), 74, 1., 0, 0, Gear, 0),
    e("Spine Bow", "Bows", (2, 4), 64, 1.5, 0, 0, Gear, 0),
    e("Imbued Wand", "Wands", (1, 3), 59, 1.5, 0, 0, Gear, 0),
    e("Jewelled Foil", "Thrusting One Hand Swords", (1, 4), 68, 1.5, 0, 0, Gear, 0),
    e("Titanium Spirit Shield", "Shields", (2, 2), 68, 1.5, 0, 0, Gear, 0),
    e("Siege Axe", "One Hand Axes", (2, 3), 59, 1.5, 0, 0, Gear, 0),
    e("Cobalt Jewel", "Jewels", (1, 1), 1, 0.8, 0, 0, Gear, 0),
    e("Crimson Jewel", "Jewels", (1, 1), 1, 0.8, 0, 0, Gear, 0),
    e("Leather Belt", "Belts", (2, 1), 8, 0.4, 0, 0, Unique, 0),
    e("Simple Robe", "Body Armours", (2, 3), 1, 0.3, 0, 0, Unique, 0),
    e("Iron Ring", "Rings", (1, 1), 1, 0.5, 0, 0, Unique, 0),
    e("Sorcerer Boots", "Boots", (2, 2), 67, 0.3, 0, 0, Unique, 0),
    e("Hubris Circlet", "Helmets", (2, 2), 69, 0.3, 0, 0, Unique, 0),
    e("Plate Vest", "Body Armours", (2, 3), 1, 0.5, 0, 0, Unique, 0),
];
const MAPS: [&str; 10] = ["Strand Map", "Dunes Map", "Cemetery Map", "Toxic Sewer Map", "Crimson Township Map", "Burial Chambers Map", "Defiled Cathedral Map", "Mesa Map", "Jungle Valley Map", "Tower Map"];
const NO_SOCKETS: [&str; 7] = ["Rings", "Amulets", "Belts", "Jewels", "Life Flasks", "Mana Flasks", "Utility Flasks"];

#[derive(Debug, Clone, PartialEq)]
pub struct Drop { pub label: String, pub facts: Facts }

/// Today's seededRandom.
pub fn random(seed: f64) -> impl FnMut() -> f64 {
    let mut a = (seed as i64) as u32;
    move || {
        a = a.wrapping_add(0x6D2B79F5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4294967296.
    }
}
fn whole(n: f64) -> f64 { n.floor() }

impl Entry {
    fn level(&self, cx: &Ctx) -> Option<u16> { if matches!(self.what, Gear | Unique) { cx.facts.get(self.name).map(|f| f.0) } else { None } }
    /// Never below its base's own level: the game never drops one under it.
    fn drops_in(&self, cx: &Ctx, area: u16) -> bool { area >= self.from.max(self.level(cx).unwrap_or(0)) && (self.to == 0 || area <= self.to) }
    fn tier_of(&self, rarity: &str) -> Option<f64> { (self.tier > 0 && matches!(rarity, "Magic" | "Rare")).then_some(f64::from(self.tier)) }
    fn sockets(&self, r: &mut dyn FnMut() -> f64) -> Option<Vec<Str>> {
        if NO_SOCKETS.contains(&self.class) { return None }
        let area = self.size.0 * self.size.1;
        let max = if area >= 6 { 6. } else if area >= 4 { 4. } else { 3. };
        let n = if max == 6. && r() < 0.06 { 6 } else { 1 + whole(r() * f64::min(max, 4.)) as usize };
        let colours: Vec<char> = (0..n).map(|_| ['R', 'G', 'B'][whole(r() * 3.) as usize]).collect();
        let linked = if r() < 0.3 { n } else { (whole(r() * n as f64) as usize).max(1) };
        let mut out = vec![Str::from(colours[..linked].iter().collect::<String>())];
        out.extend(colours[linked..].iter().map(|c| Str::from(c.to_string())));
        Some(out)
    }
    fn make(&self, cx: &Ctx, area: u16, r: &mut dyn FnMut() -> f64) -> Drop {
        let mut f = fresh(self.name, Some(self.class.into()), if self.what == Unique { "Unique" } else { "Normal" }, area);
        f.drop_level = Some(f64::from(self.level(cx).unwrap_or(self.from)));
        (f.width, f.height) = (Some(f64::from(self.size.0)), Some(f64::from(self.size.1)));
        // Every drop has a quality, 0 unless it rolled some.
        f.quality = Some(0.);
        let mut label = self.name.to_string();
        if self.stack > 0 {
            let n = 1. + whole(r() * f64::from(self.stack));
            f.stack_size = Some(n);
            if n > 1. { label = format!("{n}x {label}") }
        } else if matches!(self.class, "Stackable Currency" | "Divination Cards" | "Map Fragments") { f.stack_size = Some(1.) }
        if self.what == Gear {
            let roll = r();
            f.rarity = Some(if roll < 0.12 { "Rare" } else if roll < 0.5 { "Magic" } else { "Normal" }.into());
            f.socket_groups = self.sockets(r);
        }
        f.unidentified_item_tier = self.tier_of(f.rarity.as_deref().unwrap_or_default());
        if self.what == Unique { f.socket_groups = self.sockets(r) }
        if self.what == Map {
            let tier = (f64::from(area) - 67. + whole(r() * 3.) - 1.).clamp(1., 16.);
            let name = MAPS[whole(r() * 10.) as usize];
            (f.name, f.base_type, label) = (name.into(), Some(name.into()), name.into());
            (f.map_tier, f.drop_level) = (Some(tier), Some(67. + tier));
            let roll = r();
            f.rarity = Some(if roll < 0.3 { "Rare" } else if roll < 0.65 { "Magic" } else { "Normal" }.into());
        }
        if self.what == Gem {
            let k = r();
            f.gem_level = Some(1. + whole(k * if r() < 0.1 { 20. } else { 8. }));
            f.quality = Some(if r() < 0.2 { 1. + whole(r() * 20.) } else { 0. });
            if f.quality != Some(0.) { label = format!("Superior {label}") }
        }
        Drop { label, facts: f }
    }
}
/// A drop nobody touched: none of the special states, and known to have none.
fn fresh(name: &str, class: Option<Str>, rarity: &str, area: u16) -> Facts {
    let (no, area) = (Some(false), Some(f64::from(area)));
    Facts {
        name: name.into(), item_class: class, base_type: Some(name.into()), rarity: Some(rarity.into()), item_level: area, area_level: area,
        identified: no, corrupted: no, mirrored: no, fractured: no, synthesised: no, foulborn: no, ..Facts::default()
    }
}

/// PoE 1: `count` drops of an area, the same pile for the same seed.
pub fn roll(cx: &Ctx, area: u16, seed: u32, count: usize) -> Vec<Drop> {
    let mut r = random(f64::from(seed) * 7919. + f64::from(area));
    let pool: Vec<&Entry> = TABLE.iter().filter(|e| e.drops_in(cx, area)).collect();
    let total: f64 = pool.iter().map(|e| e.weight).sum();
    (0..count).filter_map(|_| {
        let mut pick = r() * total;
        let e = pool.iter().find(|e| { pick -= e.weight; pick <= 0. }).or(pool.last())?;
        Some(e.make(cx, area, &mut r))
    }).collect()
}
/// PoE 1: every kind of drop once for each rarity it can have. `here`: only
/// what drops in that area.
pub fn every(cx: &Ctx, area: u16, here: bool) -> Vec<Drop> {
    let mut r = random(f64::from(area));
    let mut out = vec![];
    for e in TABLE.iter().filter(|e| !here || e.drops_in(cx, area)) {
        let all = ["Normal", "Magic", "Rare"];
        if e.what == Map {
            for name in &MAPS[..3] {
                for rarity in all {
                    let mut d = e.make(cx, area, &mut r);
                    (d.facts.name, d.facts.base_type, d.facts.rarity, d.label) = ((*name).into(), Some((*name).into()), Some(rarity.into()), (*name).into());
                    out.push(d);
                }
            }
            continue;
        }
        let one = [if e.what == Unique { "Unique" } else { "Normal" }];
        for rarity in if e.what == Gear { &all[..] } else { &one[..] } {
            let mut d = e.make(cx, area, &mut r);
            d.facts.rarity = Some((*rarity).into());
            d.facts.unidentified_item_tier = e.tier_of(rarity);
            out.push(d);
        }
    }
    out
}
/// PoE 2: every base an area drops, white, magic and rare, and its waystones.
pub fn gear2(cx: &Ctx, area: u16) -> Vec<Drop> {
    let mut out = vec![];
    for name in cx.facts.names() {
        let (Some((level, w, h)), Some(class)) = (cx.facts.get(name), cx.gear_class(name)) else { continue };
        if level > area { continue }
        let flask = matches!(class.as_str(), "Life Flasks" | "Mana Flasks" | "Charms");
        for rarity in &["Normal", "Magic", "Rare"][..if flask { 2 } else { 3 }] {
            let f = fresh(name, Some(class.clone()), rarity, area);
            out.push(Drop { label: name.to_string(), facts: Facts { drop_level: Some(level.into()), width: Some(w.into()), height: Some(h.into()), ..f } });
        }
    }
    if area >= 65 {
        let t = (area - 64).clamp(1, 16);
        let mut tiers = vec![(t - 1).max(1), t, (t + 1).min(16)];
        tiers.dedup();
        for tier in tiers {
            let name = format!("Waystone (Tier {tier})");
            for rarity in ["Normal", "Magic", "Rare"] {
                out.push(Drop { label: name.clone(), facts: Facts { waystone_tier: Some(tier.into()), width: Some(1.), height: Some(1.), ..fresh(&name, Some("Waystones".into()), rarity, area) } });
            }
        }
    }
    out
}

/// The Loot rows that are one plain item, alone and in stacks, with their worth.
fn priced(cx: &Ctx, rows: &[Row], area: u16, classes: &HashMap<Str, Str>) -> Vec<(Drop, f64)> {
    let mut out = vec![];
    for it in rows {
        let kind = it.cat.kind();
        if !matches!(kind, Kind::Currency | Kind::Fragments | Kind::Cards | Kind::Uniques) || matches!(it.cat, Cat::Uniqfoul | Cat::Uniqspec | Cat::Uniqrep | Cat::Uniqlinks)
            || crafted(it.cat) || it.conds.as_ref().is_some_and(|c| !c.is_empty()) || it.bts.as_ref().is_some_and(|b| !b.is_empty()) || it.kind == "gold" { continue }
        let unique = kind == Kind::Uniques;
        let base = it.bt.as_ref().unwrap_or(&it.name);
        // An old name the game dropped: its new one is a row of its own.
        if cx.names.as_ref().is_some_and(|n| n.renamed_away(base)) { continue }
        let class = classes.get(base).cloned().or_else(|| (!unique).then(|| it.cls.split('|').next().unwrap_or_default().into()));
        let (w, h) = it.size.unwrap_or((1, 1));
        let full = if it.full > 0. { it.full.max(1.) } else { 1. };
        let mut stacks: Vec<f64> = vec![];
        for n in if unique { vec![1.] } else { vec![1., full.min(4.), full.min(12.), full] } { if !stacks.contains(&n) { stacks.push(n) } }
        for n in stacks {
            let f = fresh(base, class.clone(), if unique { "Unique" } else { "Normal" }, area);
            out.push((Drop {
                label: if n > 1. { format!("{n}x {base}") } else { base.to_string() },
                facts: Facts { drop_level: cx.facts.get(base).map(|x| x.0.into()), width: Some(w.max(1).into()), height: Some(h.max(1).into()), stack_size: (!unique).then_some(n), ..f },
            }, it.chaos * n));
        }
    }
    out
}
/// The class the filter itself gives each base.
fn classes(doc: &Doc) -> HashMap<Str, Str> {
    let (mut single, mut several) = (HashMap::new(), HashMap::new());
    for b in doc.blocks() {
        let Some(class) = b.conditions.iter().find(|c| c.key == "Class" && c.op == "==" && !c.values.is_empty()) else { continue };
        let into = if class.values.len() == 1 { &mut single } else { &mut several };
        for v in b.conditions.iter().filter(|c| c.key == "BaseType" && c.op == "==").flat_map(|c| &c.values) { into.entry(v.clone()).or_insert_with(|| class.values[0].clone()); }
    }
    for (k, v) in several { single.entry(k).or_insert(v); }
    single
}
/// PoE 2's real pile: about how often each kind falls.
pub fn real2(cx: &Ctx, rows: &[Row], area: u16, seed: u32, count: usize) -> Vec<Drop> {
    let mut r = random(f64::from(seed) * 7919. + f64::from(area));
    let gear = gear2(cx, area);
    let stack: Vec<(Drop, f64)> = priced(cx, rows, area, &HashMap::new()).into_iter().filter(|c| c.0.facts.stack_size.is_none_or(|n| n <= 1.)).collect();
    let pools = [("Normal", 40.), ("Magic", 25.), ("Rare", 7.)].map(|(rarity, w)| (w, gear.iter().filter(|d| d.facts.rarity.as_deref() == Some(rarity)).collect::<Vec<_>>()));
    let weights: Vec<f64> = stack.iter().map(|c| 1. / (c.1 + 0.05)).collect();
    let total: f64 = weights.iter().sum();
    (0..count).filter_map(|_| {
        let (roll, mut upto) = (r() * 100., 0.);
        for (w, list) in &pools {
            upto += w;
            if roll < upto && !list.is_empty() { return Some(list[whole(r() * list.len() as f64) as usize].clone()) }
        }
        if stack.is_empty() { return None }
        let mut x = r() * total;
        let at = weights.iter().position(|w| { x -= w; x <= 0. }).unwrap_or(stack.len() - 1);
        Some(stack[at].0.clone())
    }).collect()
}

/// Drops wanted of each step, Hidden first.
pub const QUOTA: [usize; 6] = [6, 6, 6, 5, 4, 3];
const TRIES: usize = 900;
/// A few drops of every step, the same for the same seed.
pub fn steps(cx: &Ctx, doc: &Doc, rows: &[Row], area: u16, seed: u32) -> Vec<Drop> {
    let mut r = random(f64::from(seed) * 104729. + f64::from(area));
    let mut all: Vec<(Drop, f64)> = if cx.poe2() { gear2(cx, area) } else { every(cx, area, true) }.into_iter().map(|d| (d, 0.)).collect();
    all.extend(priced(cx, rows, area, &classes(doc)));
    all.sort_by(|a, b| a.1.total_cmp(&b.1));
    // Six groups by worth, each shuffled; one from each in turn.
    let n = all.len();
    let mut groups: [Vec<Drop>; 6] = Default::default();
    for (i, (d, _)) in all.into_iter().enumerate() { groups[(i * 6 / n).min(5)].push(d) }
    for g in &mut groups { shuffle(g, &mut r) }
    let m = Matcher::new(cx.game, doc);
    let (mut left, mut picked, mut seen, mut tries) = (QUOTA, vec![], HashSet::new(), 0);
    let mut k = 0;
    while tries < TRIES && left.iter().any(|n| *n > 0) {
        let Some(d) = groups[k % 6].pop() else {
            if groups.iter().all(Vec::is_empty) { break }
            k += 1;
            continue;
        };
        k += 1;
        tries += 1;
        if seen.contains(&d.label) { continue }
        let s = run(&m, d);
        let step = s.step() as usize;
        if left[step] == 0 { continue }
        left[step] -= 1;
        seen.insert(s.drop.label.clone());
        picked.push(s.drop);
    }
    shuffle(&mut picked, &mut r);
    picked
}
fn shuffle<T>(v: &mut [T], r: &mut impl FnMut() -> f64) { for i in (1..v.len()).rev() { v.swap(i, whole(r() * (i + 1) as f64) as usize) } }

/// A drop with what the filter does to it.
#[derive(Debug, Clone)]
pub struct Shown {
    pub drop: Drop,
    pub visibility: Visibility,
    pub look: Patch,
    /// Of the rule it hit; empty for none.
    pub kind: Str,
    pub tier: Str,
    pub conditions: Vec<woke_loot::doc::Cond>,
    /// The rule's conditions as an edit on it names them, and the edit that made it.
    pub anchor: String,
    pub edit: Option<f64>,
    /// Shown by a levelling rule, not by its price or Strictness.
    pub levelling: bool,
}
pub fn run(m: &Matcher, drop: Drop) -> Shown {
    let hit = m.find(&drop.facts);
    let actions: Vec<_> = hit.actions().into_iter().cloned().collect();
    let b = hit.rule;
    Shown {
        visibility: hit.visibility, look: style::read(&actions), kind: b.map(|b| b.kind.clone()).unwrap_or_default(), tier: b.map(|b| b.tier.clone()).unwrap_or_default(),
        conditions: b.map(|b| b.conditions.clone()).unwrap_or_default(), anchor: b.map(signature).unwrap_or_default(), edit: b.and_then(|b| b.edit_id), levelling: hit.visibility != Visibility::Hide && b.is_some_and(levels), drop,
    }
}
fn levels(b: &Block) -> bool {
    b.kind == "woke->levelling" || b.comment.split_once(" woke: currency weights, ").and_then(|(_, r)| r.split_once(':')).is_some_and(|(_, r)| r.starts_with(" levelling: "))
}
impl Shown {
    pub fn hidden(&self) -> bool { self.visibility == Visibility::Hide }
    /// The step one of Woke's rules puts it on; None for any other rule.
    pub fn known(&self) -> Option<u8> {
        if self.hidden() { return Some(0) }
        if !self.kind.starts_with("woke->") { return None }
        if self.tier == "faint" { return Some(0) }
        let n = self.tier.strip_prefix('s')?.parse::<u8>().ok().filter(|n| *n <= 5 && self.tier.len() == 2)?;
        // Rare gear has five steps, and its loudest is as loud as Tink.
        Some(if self.kind == "woke->weights" { [0, 1, 2, 4, 5][n.min(4) as usize] } else { n })
    }
    /// Any other rule is judged by how loud its look is.
    pub fn step(&self) -> u8 {
        self.known().unwrap_or_else(|| {
            let size = self.look.font_size.unwrap_or(32.);
            let set = |on: bool, n: u8| if on { n } else { 0 };
            (1 + set(self.look.effect.clone().flatten().is_some(), 2) + set(self.look.sound.clone().flatten().is_some(), 1) + set(size >= 40., 1) + set(size >= 45., 1)).min(5)
        })
    }
    /// The colour the game writes it in when no rule sets one.
    pub fn plain_colour(&self) -> Colour {
        let f = &self.drop.facts;
        let class = f.item_class.as_deref().unwrap_or_default();
        let rgb = match f.rarity.as_deref() {
            _ if matches!(class, "Stackable Currency" | "Map Fragments") => [170., 158., 130.],
            _ if class == "Divination Cards" => [14., 186., 255.],
            _ if class.ends_with("Gems") => [27., 162., 155.],
            Some("Magic") => [136., 136., 255.],
            Some("Rare") => [255., 255., 119.],
            Some("Unique") => [175., 96., 37.],
            _ => [200., 200., 200.],
        };
        Colour::new(rgb, 255.)
    }
}

/// What a rule of yours catches of a pretend map's loot: how many, of how
/// many, and up to four of them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Catch { pub count: usize, pub total: usize, pub examples: Vec<String> }
/// PoE 1's whole table at T16; every third PoE 2 base at area level 80.
pub fn caught(cx: &Ctx, doc: &Doc, tier: &str) -> Catch {
    let set = if cx.poe2() { gear2(cx, 80).into_iter().step_by(3).collect() } else { every(cx, 83, false) };
    let m = Matcher::new(cx.game, doc);
    let mut out = Catch { total: set.len(), ..Catch::default() };
    for d in set {
        if !m.find(&d.facts).rule.is_some_and(|b| b.kind == own_rules::TYPE && b.tier == tier) { continue }
        out.count += 1;
        let rarity = d.facts.rarity.as_deref().unwrap_or_default();
        let base = d.facts.base_type.as_deref().unwrap_or(&d.label);
        let name = if matches!(rarity, "" | "Normal") || d.facts.item_class.as_deref() == Some("Stackable Currency") { base.to_string() } else { format!("{} {base}", rarity.to_lowercase()) };
        if out.examples.len() < 4 && !out.examples.contains(&name) { out.examples.push(name) }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn steps_of_rules() {
        let s = |kind: &str, tier: &str, look: Patch| Shown { drop: Drop { label: String::new(), facts: Facts::default() }, visibility: Visibility::Show, look, kind: kind.into(), tier: tier.into(), conditions: vec![], anchor: String::new(), edit: None, levelling: false }.step();
        assert_eq!(s("woke->currency", "s3", Patch::default()), 3);
        assert_eq!(s("woke->weights", "s3", Patch::default()), 4);
        assert_eq!(s("woke->currency", "faint", Patch::default()), 0);
        assert_eq!(s("", "", Patch::default()), 1);
        assert_eq!(s("currency", "t1", Patch { font_size: Some(45.), ..Patch::default() }), 3);
    }
}
