//! The item Craft works on: rarity, item level, kind of gear and its prefixes and
//! suffixes, read from the advanced copy. The copy heads each mod with
//! { Prefix Modifier "Name" (Tier: 3) — Tags } in both games.
use crate::Str;
use crate::catalysts::{Types, typed};
use crate::metamods::{Blocked, implicit_blocks};
use crate::pool::{CraftMod, Gen, ModFile, ModPool, Sides};
use crate::text::{clean, n, re};
use crate::weapon::{implicit_lines, implicit_ranges};
use std::sync::Arc;
use woke_core::parser::item::ItemInfluence;
use woke_core::Game;
use woke_core::parser::item::{ItemRarity, ParsedItem};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rarity { Normal, Magic, Rare, Unique }
impl Rarity {
    pub fn name(self) -> &'static str { match self { Rarity::Normal => "Normal", Rarity::Magic => "Magic", Rarity::Rare => "Rare", Rarity::Unique => "Unique" } }
    pub fn word(self) -> &'static str { match self { Rarity::Normal => "normal", Rarity::Magic => "magic", Rarity::Rare => "rare", Rarity::Unique => "unique" } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark { Forge, Upgrade, Blood }
/// A Forgemark on a mod (PoE 2): what the Reforging Bench turns it into. Forge and
/// blood replaced the mod (no lines); upgrade keeps it and raises its tier.
#[derive(Clone, Debug, PartialEq)]
pub struct Marked { pub kind: Mark, pub grade: Option<&'static str>, pub min_level: Option<i32>, pub vial: Option<&'static str> }
/// What the bone allows at the Well of Souls.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Veil { pub lord: Option<&'static str>, pub min_level: Option<i32>, /** An Altered Collarbone's. */ pub otherworldly: bool }

#[derive(Clone, Debug)]
pub struct ItemMod {
    pub side: Gen,
    pub name: Str,
    pub tier: Option<i32>,
    /// As the item shows them: "+94(85-99) to maximum Life".
    pub lines: Vec<String>,
    pub tags: Vec<String>,
    /// "— Unscalable Value": nothing raises it.
    pub unscalable: bool,
    /// The catalyst type its copy shows it raised by ("— 20% Increased").
    pub typed: Option<&'static str>,
    /// What its copy says it's raised by in all, until that is worked out (`CraftItem::told`).
    pub heading: Option<i32>,
    /// How much more its copy shows it raised by than the item's own lines and quality tell, in %.
    pub more: i32,
    /// Picked to stay for this press ("1 Prefix Modifier cannot be changed").
    pub stays: bool,
    pub fractured: bool,
    pub crafted: bool,
    pub desecrated: bool,
    /// By a Vaal Cultivation Orb.
    pub cultivated: bool,
    /// An unrevealed desecrated mod (PoE 2): takes a slot, no stats yet.
    pub unrevealed: bool,
    /// The data's mod, when found: its family keeps others of the family out.
    pub data: Option<Arc<CraftMod>>,
    /// A unique's own: fixed, no tier, no side.
    pub unique: bool,
    /// On an unrevealed mod a bone added here.
    pub veil: Option<Veil>,
    pub mark: Option<Marked>,
}
impl ItemMod {
    pub fn new(side: Gen) -> ItemMod {
        ItemMod { side, name: "".into(), tier: None, lines: vec![], tags: vec![], unscalable: false, typed: None, heading: None, more: 0, stays: false, fractured: false, crafted: false, desecrated: false, cultivated: false, unrevealed: false, data: None, unique: false, veil: None, mark: None }
    }
}

#[derive(Clone, Debug)]
pub struct CraftItem {
    pub game: Game,
    pub name: String,
    pub base: String,
    /// The copy's "Item Class:" ("Body Armours").
    pub class: Str,
    pub rarity: Rarity,
    pub level: i32,
    pub corrupted: bool,
    /// By an Omen of Sanctification (PoE 2): nothing changes it any more.
    pub sanctified: bool,
    pub mirrored: bool,
    pub fractured: bool,
    /// In %.
    pub quality: i32,
    /// The type of a catalyst's quality ("Mana"): it raises those mods and nothing else.
    pub catalyst: Option<&'static str>,
    /// What each mod counts as.
    pub types: Arc<Types>,
    pub mods: Vec<ItemMod>,
    /// The data's kind of gear ("Helmets_str_int"); none for one it has no list for.
    pub kind: Option<Str>,
    /// PoE 1: whose mods it rolls too ("Elder Item"), on another base as well.
    pub influences: Vec<ItemInfluence>,
    /// The room its base gives or takes, of an implicit ("-1 Prefix Modifier allowed" on a Gloam Ring).
    pub base_room: Option<Sides<i32>>,
    /// The types its implicit keeps off it (PoE 1: "Cannot roll Caster Modifiers" on a Kinetic Wand).
    pub cannot_roll: Vec<Blocked>,

    /// The runes socketed here, in order.
    pub runes: Vec<Str>,
    /// What each of those gives.
    pub rune_gives: Vec<Vec<String>>,
    /// Those the copy came with: their lines. Sockets with them are full.
    pub rune_lines: Vec<String>,
    pub sockets: i32,
    /// How many sockets those fill: all the copy had.
    pub rune_sockets: Option<i32>,
    /// Its implicits where Craft changed them (a PoE 1 Vaal Orb's, or the base's own once uncorrupted); else the copy's.
    pub implicits: Option<Vec<String>>,
    /// How many of those, the last ones, a Vaal Orb gave.
    pub vaal_implicits: usize,
    /// Its own implicits with their ranges ("+30(20-30)%"): what an Omen of the Blessed rolls.
    pub implicit_rolls: Vec<String>,
    /// The item just before Craft corrupted it: what Uncorrupt brings back.
    pub before: Option<Arc<CraftItem>>,
    /// Its corruption enchantment, and a second one from an Architect's Orb (PoE 2).
    pub enchant: Option<String>,
    pub enchant2: Option<String>,
    /// The notables its anoint allocates.
    pub anoints: Vec<String>,
    /// An Architect's Orb that failed, or a unique that a Vaal Cultivation Orb replaced.
    pub gone: Option<Gone>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gone { Destroyed, Replaced }

/// The game's class name in the data for a copy's: "Quarterstaves" is "Warstaff".
pub fn game_class(copy: &str) -> &str {
    match copy { "Quarterstaves" => "Warstaff", "Staves" => "Staff", "Foci" => "Focus", "Boots" => "Boots", "Gloves" => "Gloves", "Traps" => "TrapTool", c => c.strip_suffix('s').unwrap_or(c) }
}

/// A copy's lines, each trimmed; none for a section's end.
pub(crate) fn lines_of(text: &str) -> impl Iterator<Item = Option<&str>> { text.split('\n').map(|l| Some(woke_base::text::trim(l)).filter(|l| !l.is_empty() && !l.starts_with("--------"))) }

/// The prefixes and suffixes in an advanced copy, in its order.
pub fn read_mods(text: &str) -> Vec<ItemMod> {
    let mut out: Vec<ItemMod> = vec![];
    let mut on = false;
    for line in lines_of(text) {
        let Some(line) = line else { on = false; continue };
        if line.starts_with('{') {
            let head = re!(r#"^\{ (?<kinds>[^"{}]*?)(?-u:\b)(?<side>Prefix|Suffix|Unique) Modifier(?: "(?<name>[^"]*)")?(?: \((?:Tier|Rank): (?<tier>[0-9]+)\))?(?: [—-] (?<tags>[^}]*))? \}$"#);
            on = false;
            let Some(c) = head.captures(line) else { continue };
            let kinds = c["kinds"].to_lowercase();
            let get = |k: &str| c.name(k).map(|m| m.as_str());
            out.push(ItemMod {
                name: get("name").unwrap_or("").into(),
                tier: get("tier").and_then(|t| t.parse().ok()),
                tags: get("tags").map_or(vec![], |t| t.split(',').map(str::trim).filter(|t| !t.is_empty()).map(str::to_owned).collect()),
                unique: &c["side"] == "Unique",
                fractured: kinds.contains("fractured"),
                crafted: kinds.contains("crafted"),
                desecrated: kinds.contains("desecrated"),
                cultivated: kinds.contains("vaal"),
                unrevealed: kinds.contains("unrevealed"),
                ..ItemMod::new(if &c["side"] == "Suffix" { Gen::Suffix } else { Gen::Prefix })
            });
            on = true;
            continue;
        }
        // Reminder text "(Life Leech is ...)" is no mod line.
        if !on || line.starts_with('(') { continue }
        let m = out.last_mut().expect("just added");
        m.fractured |= line.ends_with(" (fractured)");
        m.desecrated |= line.ends_with(" (desecrated)");
        let bare = re!(r" \((?:fractured|crafted|desecrated|augmented)\)$").replace(line, "");
        // "— Unscalable Value": the copy's note on a fixed line of a unique, not its text.
        m.unscalable |= bare.ends_with(" — Unscalable Value");
        m.lines.push(bare.strip_suffix(" — Unscalable Value").unwrap_or(&bare).to_owned());
    }
    out
}

/// The corruption enchantments on a copy: a plain one's "(enchant)" lines, an advanced one's
/// under "{ Corruption Enhancement }"; not an anointment's "Allocates".
pub fn enchant_lines(text: &str) -> Vec<String> {
    let mut out = vec![];
    let mut on = false;
    for line in lines_of(text) {
        let Some(line) = line else { on = false; continue };
        if line.starts_with('{') { on = re!(r"^\{ Corruption Enhancement\b").is_match(line); continue }
        let bare = line.strip_suffix(" (enchant)");
        if (on || bare.is_some()) && !line.starts_with("Allocates ") && !line.starts_with('(') { out.push(bare.unwrap_or(line).to_owned()) }
    }
    out
}

/// Whether the item is still a fractured one with these mods: one of them is, or its copy
/// says "Fractured Item" without marking which.
pub fn still_fractured(item: &CraftItem, mods: &[ItemMod]) -> bool { mods.iter().any(|m| m.fractured) || (item.fractured && !mods.is_empty() && !item.mods.iter().any(|m| m.fractured)) }

/// PoE 1's jewels: a mod list per base.
pub fn jewel_kind(base: &str) -> Option<&'static str> {
    Some(match base {
        "Crimson Jewel" => "Jewels_Crimson", "Viridian Jewel" => "Jewels_Viridian", "Cobalt Jewel" => "Jewels_Cobalt", "Prismatic Jewel" => "Jewels_Prismatic",
        "Murderous Eye Jewel" => "Abyss_Jewels_Murderous", "Searching Eye Jewel" => "Abyss_Jewels_Searching", "Hypnotic Eye Jewel" => "Abyss_Jewels_Hypnotic", "Ghastly Eye Jewel" => "Abyss_Jewels_Ghastly",
        _ => return None,
    })
}
/// An item's kind of gear in the data ("Helmets_str_int").
pub fn kind_of(item: &ParsedItem, file: &ModFile) -> Option<Str> {
    if file.game == Game::Poe2 { return file.kind_of(&item.info.ref_name, item.info.craftable.as_ref()?.category.as_str(), item.info.tags.as_deref().unwrap_or(&[])).map(Str::from) }
    let has = |v| woke_net::js::truthy(v).is_some();
    let key = woke_price::actions::tiers::gear_kind(item.category.as_ref()?.as_str(), &item.info.ref_name, [has(item.armour_ar), has(item.armour_ev), has(item.armour_es), has(item.armour_ward)])?;
    file.has(&key).then(|| key.into())
}

fn at<'a>(re: &regex::Regex, text: &'a str) -> Option<&'a str> { re.captures(text)?.get(1).map(|m| m.as_str().trim()) }

pub fn read_item(game: Game, text: &str, item: &ParsedItem, file: &ModFile) -> CraftItem {
    let class = at(re!(r"(?m)^Item Class: (.+)$"), text).or(item.category.as_ref().map(|c| c.as_str())).unwrap_or("");
    // PoE 2 1.0 names three kinds of shield on a copy; the data lists them all as Shields.
    let class = if game == Game::Poe2 && matches!(class, "Tower Shields" | "Targes" | "Crest Shields") { "Shields" } else { class };
    let refname = item.info.ref_name.as_str();
    let unique = item.rarity == Some(ItemRarity::Unique);
    let rune_lines = item.rune_mods.clone().unwrap_or_default();
    let mut mods = read_mods(text);
    let quality = at(re!(r"(?m)^Quality(?: \([^)\n]+ Modifiers\))?: \+([0-9]+)%"), text).map_or(0, |q| n(q) as i32);
    let catalyst = at(re!(r"(?m)^Quality \(([^)\n]+) Modifiers\): \+"), text).and_then(|w| typed(game, w));
    // "Attack — 20% Increased": raised by its quality, by its other mods, or both.
    for m in &mut mods {
        let Some((tag, by)) = m.tags.last().and_then(|t| re!(r"^(?:(.*) [—-] )?([0-9]+)% Increased$").captures(t)).map(|c| (c.get(1).map(|t| t.as_str().to_owned()), n(&c[2]) as i32)) else { continue };
        m.heading = Some(by);
        m.tags.pop();
        m.tags.extend(tag);
    }
    let implicits = implicit_lines(text, false);
    CraftItem {
        game,
        // The line after "Rarity:": "Glyph Turn", "Crackling Temple Maul of the Brute".
        name: at(re!(r"(?m)^Rarity: .+\n(.+)$"), text).filter(|n| !n.is_empty()).unwrap_or(refname).to_owned(),
        base: if unique { at(re!(r"(?m)^Rarity: Unique\n.+\n(.+)$"), text) } else { None }.unwrap_or(refname).to_owned(),
        class: class.into(),
        rarity: match item.rarity { Some(ItemRarity::Magic) => Rarity::Magic, Some(ItemRarity::Rare) => Rarity::Rare, Some(ItemRarity::Unique) => Rarity::Unique, _ => Rarity::Normal },
        level: item.item_level.unwrap_or(1.) as i32,
        corrupted: item.is_corrupted,
        sanctified: item.is_sanctified,
        mirrored: item.is_mirrored,
        influences: item.influences.clone(),
        fractured: item.is_fractured,
        quality,
        catalyst,
        types: file.types.clone(),
        base_room: room_in(&implicits),
        mods,
        kind: kind_of(item, file),
        cannot_roll: implicit_blocks(game, &implicits),
        runes: vec![],
        rune_gives: vec![],
        sockets: if game == Game::Poe2 { item.rune_sockets.unwrap_or(0) as i32 } else { 0 },
        rune_sockets: None,
        rune_lines,
        implicits: None,
        vaal_implicits: 0,
        implicit_rolls: implicit_ranges(text),
        before: None,
        enchant: None,
        enchant2: None,
        anoints: vec![],
        gone: None,
    }.filled()
}
impl CraftItem {
    fn says(&self, line: &str) -> bool { self.mods.iter().flat_map(|m| &m.lines).any(|l| clean(l) == line) }
    /// Corrupted or sanctified, so no currency changes it: all but Glimpse of Chaos, in both games.
    pub fn locked(&self) -> bool { self.sanctified || (self.corrupted && !self.says("Can be modified while Corrupted")) }
    /// Nothing more is added to it, by hand either.
    pub fn finished(&self) -> bool { self.corrupted || self.sanctified }
    /// An Essence of Insanity's belt: corrupting it always gives two enchantments.
    pub fn gains_two(&self) -> bool { self.says("On Corruption, Item gains two Enchantments") }
    /// Corrupted a second time (by an Architect's Orb), not given both enchantments at once.
    pub fn twice(&self) -> bool { self.enchant2.is_some() && self.locked() && !self.gains_two() }
    fn filled(mut self) -> CraftItem { if !self.rune_lines.is_empty() { self.rune_sockets = Some(self.sockets) } self }
    /// Each mod with the data's it is, and that one's tier: the card, the lists and the rolls then say the same.
    pub fn matched(mut self, pool: &ModPool) -> CraftItem {
        for m in &mut self.mods {
            if m.data.is_some() { continue }
            if m.crafted && let Some(d) = crate::crafts::find(pool, m.side, &m.lines) { m.tier = Some(d.tier); m.data = Some(d); continue }
            if m.name.is_empty() { continue }
            // An essence's can read as a rune's (Soul's maximum Life): that one only by its own name.
            let found = pool.find(&m.name, m.side, m.tier, &m.lines).filter(|d| d.pool.is_none() || d.name == m.name || pool.essence_mod(m.side, &m.lines).is_none());
            if let Some(d) = found { m.tier = Some(d.tier); m.data = Some(d) } else if let Some(d) = pool.essence_mod(m.side, &m.lines) { m.data = Some(Arc::new(d)) }
        }
        self
    }
    /// The item with other mods.
    pub fn with(&self, mods: Vec<ItemMod>) -> CraftItem { CraftItem { mods, ..self.clone() } }
    /// With other mods, changed by hand: it's a fractured item only while one of them is.
    pub fn changed(&self, mods: Vec<ItemMod>) -> CraftItem { CraftItem { fractured: still_fractured(self, &mods), ..self.with(mods) } }
    /// Every line of the runes in it: those its copy came with, and those socketed here.
    pub fn rune_says(&self) -> impl Iterator<Item = &String> { self.rune_lines.iter().chain(self.rune_gives.iter().flatten()) }
    /// More room than the rarity gives: a rune's "1 Suffix Modifier allowed", a Liquid Emotion's mod.
    pub fn extra(&self) -> Sides<i32> { self.extra_with(&self.mods) }
    /// The same with only these of its mods.
    pub fn extra_with<'a>(&'a self, mods: impl IntoIterator<Item = &'a ItemMod>) -> Sides<i32> { room_in(mods.into_iter().flat_map(|m| &m.lines).chain(self.rune_says())).unwrap_or_default() }
    /// The mods its runes let it roll ("Soul").
    pub fn opens(&self) -> Vec<Str> { self.rune_says().filter_map(|l| crate::runes::unlocks(l)).collect() }
    /// Without the mod at this place.
    pub fn without(&self, at: usize) -> CraftItem { let mut i = self.clone(); i.mods.remove(at); i }
    /// The mods of these places, or the others.
    pub fn pick(&self, on: impl Fn(usize) -> bool) -> Vec<ItemMod> { self.mods.iter().enumerate().filter(|(i, _)| on(*i)).map(|(_, m)| m.clone()).collect() }
}

/// The room these lines give or take: a rune's "1 Suffix Modifier allowed", a crafted Liquid
/// Emotion's "+1 Prefix Modifier allowed", a base's "-3 Suffix Modifiers allowed".
pub fn room_in<'a>(lines: impl IntoIterator<Item = &'a String>) -> Option<Sides<i32>> {
    let mut out: Option<Sides<i32>> = None;
    for line in lines {
        let Some(c) = re!(r"^([+-]?[0-9]+) (Prefix|Suffix) Modifiers? allowed$").captures(line.trim()) else { continue };
        out.get_or_insert_default()[if &c[2] == "Prefix" { Gen::Prefix } else { Gen::Suffix }] += n(&c[1]) as i32;
    }
    out
}
