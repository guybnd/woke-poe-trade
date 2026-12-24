//! Which poe.ninja row is an item's.

use super::book::{Found, PriceBook, Query};
use super::variable::is_variable;
use crate::js;
use woke_core::GameData;
use woke_core::data::{BaseType, Namespace};
use woke_core::parser::item::{ItemInfluence, ItemRarity, ParsedItem};
use woke_core::parser::meta::ItemCategory;

pub const MAGEBLOOD: &str = "Mageblood";
pub const GRAND_SPECTRUM: &str = "Grand Spectrum";
pub const SCREAMS: &str = "Screams of the Desiccated";
pub const FORBIDDEN_JEWELS: [&str; 2] = ["Forbidden Flame", "Forbidden Flesh"];

/// Can level past 20/20's rules: their price is by level alone.
const SPECIAL_SUPPORTS: [&str; 3] = ["Empower Support", "Enlighten Support", "Enhance Support"];

/// The namespace as the price book names it.
pub fn ns_name(ns: Namespace) -> &'static str {
    match ns {
        Namespace::DivinationCard => "DIVINATION_CARD",
        Namespace::CapturedBeast => "CAPTURED_BEAST",
        Namespace::Unique => "UNIQUE",
        Namespace::Item => "ITEM",
        Namespace::Gem => "GEM",
        Namespace::Area => "AREA",
        Namespace::MercenaryBuild => "MERCENARY_BUILD",
    }
}

fn floor_to(value: f64, brackets: &[f64]) -> f64 {
    let at = brackets.iter().rposition(|b| *b <= value).unwrap_or(0);
    brackets[at]
}
/// PoE 1's Wombgifts have a row for each of these item levels ("Ancient
/// Wombgift", "40"): one goes with the highest it reaches.
pub fn wombgift_level(name: &str, item_level: f64) -> Option<String> {
    name.ends_with(" Wombgift").then(|| js::num(floor_to(item_level, &[40.0, 68.0, 75.0, 84.0])))
}
/// With only a name to go by, an item is taken as a drop in a tier 15 map.
pub const ASSUMED_LEVEL: f64 = 82.0;

/// A number in a row's variant; one the copy lacks finds no row.
fn shown(n: Option<f64>) -> String {
    n.map_or_else(|| "undefined".into(), js::num)
}

// ---- the mods a row can be named by. `lines`: a stat's own text, or a stash's mod line ----

fn first_of<'a>(lines: &[&'a str], prefix: &str, suffixes: &[&str]) -> Option<&'a str> {
    let read = |l: &&'a str| {
        let rest = l.strip_prefix(prefix)?;
        suffixes.iter().find_map(|s| rest.strip_suffix(s)).filter(|t| !t.is_empty())
    };
    lines.iter().find_map(read)
}

/// "Melee Splash", from an imbued gem's "Supported by Level 1 Melee Splash".
pub fn imbued_support<'a>(lines: &[&'a str]) -> Option<&'a str> {
    first_of(lines, "Supported by Level 1 ", &[""])
}

/// poe.ninja's word for each Grand Spectrum mod.
const GRAND_SPECTRUM_KINDS: [(&str, &str); 11] = [
    ("Minimum Endurance Charges per Grand Spectrum", "Endurance"),
    ("Minimum Frenzy Charges per Grand Spectrum", "Frenzy"),
    ("Minimum Power Charges per Grand Spectrum", "Power"),
    ("increased Maximum Life per Grand Spectrum", "Life"),
    ("to all Elemental Resistances per Grand Spectrum", "Elemental Resistances"),
    ("increased Elemental Damage per Grand Spectrum", "Elemental Damage"),
    ("Critical Strike Multiplier per Grand Spectrum", "Minion Critical Strike Multiplier"),
    ("increased Critical Strike Chance per Grand Spectrum", "Critical Strike Chance"),
    ("chance to Avoid Elemental Ailments per Grand Spectrum", "Avoid Elemental Ailments"),
    ("Armour per Grand Spectrum", "Armour"),
    ("Mana per Grand Spectrum", "Mana"),
];

pub fn grand_spectrum_kind(lines: &[&str]) -> Option<&'static str> {
    lines.iter().find_map(|line| {
        let is = |mod_text: &str, kind: &str| line.contains(mod_text) && (!kind.starts_with("Minion") || line.starts_with("Minions have "));
        GRAND_SPECTRUM_KINDS.iter().find(|(m, kind)| is(m, kind)).map(|(_, kind)| *kind)
    })
}

/// "5 Flasks", as poe.ninja lists a Mageblood.
pub fn flasks_variant(count: f64) -> String {
    format!("{} Flask{}", js::num(count), if count == 1.0 { "" } else { "s" })
}

/// The flask count on a Mageblood's own mod line.
pub fn mageblood_flasks(lines: &[&str]) -> Option<f64> {
    lines.iter().find_map(|l| {
        let (n, rest) = l.strip_prefix("Leftmost ")?.split_once(' ')?;
        let known = ["Magic Utility Flask constantly appl", "Magic Utility Flasks constantly appl"].iter().any(|t| rest.starts_with(t));
        n.parse::<u32>().ok().filter(|_| known).map(f64::from)
    })
}

/// An identified Forbidden Flame's or Flesh's row: its notable, with the jewel's name.
pub fn forbidden_query(jewel: &str, lines: &[&str]) -> Option<Query> {
    if !FORBIDDEN_JEWELS.contains(&jewel) {
        return None;
    }
    let ends = FORBIDDEN_JEWELS.map(|j| format!(" if you have the matching modifier on {j}"));
    let notable = first_of(lines, "Allocates ", &[&ends[0], &ends[1]])?;
    Some(Query::new("ITEM", notable, Some(&format!("{jewel}, {notable}"))))
}

/// The buffs Screams of the Desiccated can grant.
pub const SHRINE_BUFFS: [&str; 13] = [
    "Acceleration", "Brutal", "Diamond", "Echoing", "Gloom", "Greater Freezing", "Greater Shocking", "Greater Skeletal", "Impenetrable", "Massive",
    "Replenishing", "Resistance", "Resonating",
];

/// Screams of the Desiccated's row by its buffs. None with a buff not known:
/// the belt is priced as the plain one then.
pub fn shrine_belt_query(unique: &str, lines: &[&str]) -> Option<Query> {
    if unique != SCREAMS {
        return None;
    }
    let mut buffs: Vec<&str> = vec![];
    for line in lines {
        let rest = line.strip_prefix("You have ").or(line.strip_prefix("Players have "));
        let Some(buff) = rest.and_then(|r| r.strip_suffix(" Shrine Buff while affected by no Flasks")).filter(|b| !b.is_empty()) else { continue };
        if !SHRINE_BUFFS.contains(&buff) {
            return None;
        }
        if !buffs.contains(&buff) {
            buffs.push(buff);
        }
    }
    buffs.sort_unstable();
    (!buffs.is_empty()).then(|| Query::new("ITEM", SCREAMS, Some(&buffs.join(", "))))
}

// ---- gems ----

fn is_vaal(b: &BaseType) -> bool {
    b.gem.as_ref().is_some_and(|g| g.vaal == Some(true))
}
fn is_transfigured(b: &BaseType) -> bool {
    b.gem.as_ref().is_some_and(|g| g.transfigured == Some(true))
}

/// "Vaal Ice Nova (Ice Nova of Frostbolts)" for a transfigured gem whose own
/// gem has a Vaal form.
pub fn vaal_transfigured_name(data: &GameData, gem: &BaseType) -> Option<String> {
    let normal = gem.gem.as_ref().filter(|_| is_transfigured(gem))?.normal_variant.as_ref()?;
    let vaal = data.items_by_ref(Namespace::Gem, &format!("Vaal {normal}"))?.into_iter().next()?;
    is_vaal(&vaal).then(|| format!("{} ({})", vaal.ref_name, gem.ref_name))
}

/// The gem's poe.ninja name. A Vaal gem's copy names both its forms.
pub fn gem_name(info: &BaseType, vaal_gem: Option<&BaseType>) -> String {
    if let Some(other) = vaal_gem {
        let forms = [info, other];
        if let (Some(vaal), Some(trans)) = (forms.iter().find(|b| is_vaal(b)), forms.iter().find(|b| is_transfigured(b))) {
            return format!("{} ({})", vaal.ref_name, trans.ref_name);
        }
    }
    info.ref_name.clone()
}

fn for_gem(item: &ParsedItem) -> Option<Query> {
    let name = gem_name(&item.info, item.vaal_gem.as_deref());
    // An imbued gem is priced by gem and support, whatever its level. With the
    // support unread there is no row: the plain gem's price is far off.
    if item.imbued_gem {
        return Some(Query::new("ITEM", &name, Some(imbued_support(&refs(item))?)));
    }
    let info = &item.info.ref_name;
    let special = SPECIAL_SUPPORTS.contains(&info.as_str());
    let ns = ns_name(item.info.namespace);
    let c = if item.is_corrupted { "c" } else { "" };
    let level_from = |min: f64| item.gem_level.is_some_and(|l| l >= min);
    // Awakened Empower and the like are listed at level 1 (with quality) and at
    // their top level (without).
    let max = item.info.gem.as_ref().and_then(|g| g.max_level).unwrap_or(20);
    if info.strip_prefix("Awakened ").is_some_and(|n| SPECIAL_SUPPORTS.contains(&n)) && level_from(f64::from(max)) {
        return Some(Query::new(ns, &name, Some(&format!("{}{c}", shown(item.gem_level)))));
    }
    let by_level = special || matches!(info.as_str(), "Portal" | "Brand Recall" | "Blood and Sand") || level_from(20.0);
    let mut variant = if by_level { shown(item.gem_level) } else { "1".into() };
    if let Some(q) = js::truthy(item.quality).filter(|_| !special && !(info == "Brand Recall" && item.is_corrupted)) {
        // Up to four Gemcutter's Prisms from 20.
        variant += &format!("/{}", js::num(if (16.0..=20.0).contains(&q) { 20.0 } else { q }));
    }
    if info != "Portal" {
        variant += c;
    }
    Some(Query::new(ns, &name, Some(&variant)))
}

// ---- uniques ----

/// Uniques listed by which mods they rolled: the first line whose stats are all there.
const BY_STATS: &[(&str, &[(&[&str], &str)])] = &[
    (
        "Atziri's Splendour",
        &[
            (&["#% increased Armour, Evasion and Energy Shield"], "Armour/Evasion/ES"),
            (&["#% increased Evasion and Energy Shield", "+# to maximum Energy Shield"], "Evasion/ES"),
            (&["#% increased Evasion and Energy Shield", "+# to maximum Life"], "Evasion/ES/Life"),
            (&["#% increased Armour and Energy Shield", "+# to maximum Energy Shield"], "Armour/ES"),
            (&["#% increased Armour and Energy Shield", "+# to maximum Life"], "Armour/ES/Life"),
            (&["#% increased Armour and Evasion", "+# to maximum Life"], "Armour/Evasion"),
            (&["+# to maximum Energy Shield", "#% increased Energy Shield"], "ES"),
            (&["#% increased Evasion Rating", "+# to maximum Life"], "Evasion"),
            (&["#% increased Armour", "+# to maximum Life"], "Armour"),
        ],
    ),
    (
        "Volkuur's Guidance",
        &[
            (&["Adds # to # Cold Damage to Spells and Attacks"], "Cold"),
            (&["Adds # to # Fire Damage to Spells and Attacks"], "Fire"),
            (&["Adds # to # Lightning Damage to Spells and Attacks"], "Lightning"),
        ],
    ),
    (
        "Doryani's Invitation",
        &[
            (&["#% increased Global Physical Damage"], "Physical"),
            (&["#% increased Fire Damage"], "Fire"),
            (&["#% increased Cold Damage"], "Cold"),
            (&["#% increased Lightning Damage"], "Lightning"),
        ],
    ),
    (
        "Impresence",
        &[
            (&["Adds # to # Cold Damage"], "Cold"),
            (&["Adds # to # Chaos Damage"], "Chaos"),
            (&["Adds # to # Fire Damage"], "Fire"),
            (&["Adds # to # Lightning Damage"], "Lightning"),
            (&["Adds # to # Physical Damage"], "Physical"),
        ],
    ),
    (
        "The First Crest",
        &[
            (&["Aureus Coins are converted to Experience upon defeating the Herald of the Scourge"], "Experience"),
            (&["Aureus Coins are converted to Relics upon defeating the Herald of the Scourge"], "Relics"),
            (&["Aureus Coins are converted to Tainted Currency upon defeating the Herald of the Scourge"], "Tainted Currency"),
        ],
    ),
];

/// Every stat of the item by its reference text.
fn refs(item: &ParsedItem) -> Vec<&str> {
    item.stats_by_type.iter().map(|s| s.stat.ref_.as_str()).collect()
}

fn roll(item: &ParsedItem, stat: &str, explicit: bool) -> Option<f64> {
    let s = item.stats_by_type.iter().find(|s| s.stat.ref_ == stat && (!explicit || s.kind.as_str() == "explicit"))?;
    Some(s.sources.first()?.contributes.as_ref()?.value)
}

fn unique_variant(item: &ParsedItem, poe2: bool) -> Option<String> {
    let name = item.info.ref_name.as_str();
    let have = refs(item);
    if let Some((_, kinds)) = BY_STATS.iter().find(|(n, _)| *n == name) {
        return kinds.iter().find(|(stats, _)| stats.iter().all(|s| have.contains(s))).map(|(_, v)| v.to_string());
    }
    match name {
        "Bubonic Trail" | "Lightpoacher" | "Shroud of the Lightless" | "Tombfist" => match roll(item, "Has # Abyssal Sockets", true) {
            Some(2.0) => Some("2 Jewels".into()),
            Some(1.0) => Some("1 Jewel".into()),
            _ => None,
        },
        "Voices" => {
            let n = roll(item, "Adds # Small Passive Skills which grant nothing", false).filter(|n| [7.0, 5.0, 3.0].contains(n))?;
            Some(format!("{n} passives"))
        }
        // An unread count finds no row, never the cheapest count's.
        MAGEBLOOD if !poe2 => roll(item, "Leftmost # Magic Utility Flask constantly applies its Flask Effect to you", false).map(flasks_variant),
        GRAND_SPECTRUM if !poe2 => grand_spectrum_kind(&have).map(String::from),
        _ => None,
    }
}

fn for_unique(item: &ParsedItem, poe2: bool) -> Option<Query> {
    let base = item.unique_base.as_ref()?;
    let base = match item.category {
        Some(ItemCategory::Flask) => None,
        Some(ItemCategory::SanctumRelic) => Some("Relic".into()),
        Some(ItemCategory::Tincture) => Some("Tincture".into()),
        _ => Some(base.ref_name.clone()),
    };
    let links = item.sockets.as_ref().and_then(|s| s.linked).filter(|n| *n > 0).map(|n| format!("{n}L"));
    let parts: Vec<String> = [unique_variant(item, poe2), base, links].into_iter().flatten().collect();
    let variant = (!parts.is_empty()).then(|| parts.join(", "));
    Some(Query { ns: ns_name(item.info.namespace), name: item.info.ref_name.clone(), variant })
}

// ---- the rest ----

/// Gear poe.ninja prices by its base: a normal, magic or rare weapon, armour,
/// jewellery or quiver.
pub fn is_valuable_base(item: &ParsedItem) -> bool {
    matches!(item.rarity, Some(ItemRarity::Normal | ItemRarity::Magic | ItemRarity::Rare))
        && item.category.as_ref().is_some_and(|c| c.is_jewellery() || c.is_armour() || c.is_weapon() || *c == ItemCategory::Quiver)
}

fn influence(i: &ItemInfluence) -> (u8, &'static str) {
    match i {
        ItemInfluence::Shaper => (0, "Shaper"),
        ItemInfluence::Elder => (1, "Elder"),
        ItemInfluence::Crusader => (2, "Crusader"),
        ItemInfluence::Redeemer => (3, "Redeemer"),
        ItemInfluence::Warlord => (4, "Warlord"),
        ItemInfluence::Hunter => (5, "Hunter"),
    }
}

fn for_base(item: &ParsedItem) -> Option<Query> {
    if item.influences.len() > 2 {
        return None;
    }
    // poe.ninja's own order: "83, Shaper/Elder".
    let mut influences: Vec<_> = item.influences.iter().map(influence).collect();
    influences.sort_unstable();
    let level = if item.item_level.is_some_and(|l| l >= 86.0) { "86+".into() } else { shown(item.item_level) };
    let names: Vec<_> = influences.iter().map(|i| i.1).collect();
    let variant = if names.is_empty() { level } else { format!("{level}, {}", names.join("/")) };
    Some(Query::new(ns_name(item.info.namespace), &item.info.ref_name, Some(&variant)))
}

/// A normal cluster jewel's row is its enchant, two lines joined, with passive
/// count and level band: "8 passives, 84".
fn for_cluster(item: &ParsedItem) -> Option<Query> {
    let level = js::truthy(item.item_level)?;
    let enchant = |line: &str, start: &str| line.strip_prefix(start)?.strip_suffix(" (enchant)").map(String::from);
    let mut passives = None;
    let mut grants = vec![];
    for line in item.raw_text.lines() {
        if let Some(count) = enchant(line, "Adds ")
            && let Some(n) = count.strip_suffix(" Passive Skills").or(count.strip_suffix(" Passive Skill"))
            && !n.is_empty()
            && n.bytes().all(|b| b.is_ascii_digit())
        {
            passives = Some(n.to_string());
        }
        grants.extend(enchant(line, "Added Small Passive Skills grant: ").filter(|g| !g.is_empty()));
    }
    let band = js::num(floor_to(level, &[1.0, 50.0, 68.0, 75.0, 84.0]));
    let passives = passives.filter(|_| !grants.is_empty())?;
    Some(Query::new(ns_name(item.info.namespace), &grants.join(", "), Some(&format!("{passives} passives, {band}"))))
}

/// What poe.ninja's row for the item is named, or None when it can have none.
pub fn query_for(item: &ParsedItem, poe2: bool) -> Option<Query> {
    let info = &item.info;
    let ns = ns_name(info.namespace);
    let plain = || Some(Query::new(ns, &info.ref_name, None));
    let unique = item.rarity == Some(ItemRarity::Unique);
    let gem_or_map = matches!(item.category, Some(ItemCategory::Gem | ItemCategory::Map));
    if poe2 && gem_or_map {
        return plain();
    }
    if item.category == Some(ItemCategory::Gem) {
        return for_gem(item);
    }
    if item.category == Some(ItemCategory::Map) {
        // "Map (Tier 16)", "T0, Gen-24".
        if unique {
            return Some(Query::new(ns, &info.ref_name, Some("T0")));
        }
        let name = item.map_tier.map_or(info.ref_name.clone(), |t| format!("{} (Tier {})", info.ref_name, js::num(t)));
        let kind = if js::truthy(item.map_tier).is_some() { "T0, Gen-24" } else { "T0, Atlas" };
        return Some(Query::new(ns, &name, Some(kind)));
    }
    // By name alone, unique beasts too.
    if info.namespace == Namespace::CapturedBeast {
        return plain();
    }
    if unique {
        if !poe2 {
            let lines = refs(item);
            // poe.ninja has no rows for a Foulborn belt's buffs.
            let belt = || if item.is_foulborn { None } else { shrine_belt_query(&info.ref_name, &lines) };
            if let Some(q) = forbidden_query(&info.ref_name, &lines).or_else(belt) {
                return Some(q);
            }
        }
        return for_unique(item, poe2);
    }
    if is_valuable_base(item) {
        return for_base(item);
    }
    if info.ref_name == "Scrying Orb"
        && !poe2
        && let Some(area) = &item.map_area
    {
        // One row a map area, named by the area.
        return Some(Query::item(&area.ref_name));
    }
    if info.ref_name == "Filled Coffin" {
        let stat = item.stats_by_type.first()?;
        let value = stat.sources.first()?.contributes.as_ref().map(|c| c.value);
        let name = stat.stat.ref_.replacen('#', &shown(value), 1);
        return Some(Query::new(ns, &name, Some(&js::num(floor_to(item.item_level?, &[1.0, 70.0, 80.0, 84.0])))));
    }
    if item.category == Some(ItemCategory::ClusterJewel) && item.rarity == Some(ItemRarity::Normal) {
        return for_cluster(item);
    }
    // PoE 1's go by item level; one checked by name has none and is a map drop's.
    if !poe2 && let Some(level) = wombgift_level(&info.ref_name, item.item_level.unwrap_or(ASSUMED_LEVEL)) {
        return Some(Query::new(ns, &info.ref_name, Some(&level)));
    }
    plain()
}

/// The row for this exact item: none where poe.ninja prices only its base
/// (rares) or a map tier.
pub fn exact_query(item: &ParsedItem, poe2: bool) -> Option<Query> {
    if is_valuable_base(item) || item.category == Some(ItemCategory::Map) { None } else { query_for(item, poe2) }
}

impl PriceBook {
    /// The item's price, or its base's.
    pub fn for_item(&self, item: &ParsedItem) -> Option<Found> {
        self.find(&query_for(item, self.poe2)?)
    }
    /// The price of the exact item, or a Chaos Orb's own (`chaos_orb`).
    pub fn for_exact_item(&self, item: &ParsedItem) -> Option<Found> {
        exact_query(item, self.poe2).and_then(|q| self.find(&q)).or_else(|| self.chaos_orb(item))
    }
}

// ---- which items poe.ninja's price is enough for ----

/// Priced by what their text says, not by name.
const PRICED_BY_TEXT: [&str; 5] = ["Chronicle of Atzoatl", "Expedition Logbook", "Mercenary Warrant", "Filled Coffin", "Inscribed Ultimatum"];

/// Raise Spectre corpses, each also "Perfect" and "Imperfect". The item data has no class for them.
const CORPSES: [&str; 34] = [
    "Adherent of Zarokh", "Astral Lich", "Blasphemer", "Blood Demon", "Conjuror of Rot", "Dancing Sword", "Dark Marionette", "Dark Reaper",
    "Druidic Alchemist", "Eldritch Eye", "Fiery Cannibal", "Forest Tiger", "Forest Warrior", "Frozen Cannibal", "Guardian Turtle",
    "Half-remembered Goliath", "Hulking Miscreation", "Hydra", "Judgemental Spirit", "Meatsack", "Naval Officer", "Needle Horror", "Pain Artist",
    "Primal Demiurge", "Primal Thunderbird", "Runic Skeleton", "Sanguimancer Demon", "Sawblade Horror", "Serpent Warrior", "Shadow Construct",
    "Slashing Horror", "Spider Matriarch", "Spirit of Fortune", "Warlord",
];

pub fn is_corpse(name: &str) -> bool {
    CORPSES.contains(&name.strip_prefix("Perfect ").or(name.strip_prefix("Imperfect ")).unwrap_or(name))
}

/// Not on the exchange, but one fixed thing poe.ninja prices by name: cards,
/// beasts, keys, corpses. Not one whose price follows its area level,
/// experience or item level.
pub fn is_fixed_price(item: &ParsedItem, poe2: bool) -> bool {
    let info = &item.info;
    let name = info.ref_name.as_str();
    if info.trade_tag.as_ref().is_some_and(|t| !t.is_empty()) || PRICED_BY_TEXT.contains(&name) {
        return false;
    }
    match info.namespace {
        Namespace::DivinationCard | Namespace::CapturedBeast => return true,
        Namespace::Item if info.craftable.is_none() => {}
        _ => return false,
    }
    // A Scrying Orb is priced by its map area.
    if name == "Scrying Orb" && item.map_area.is_some() && !poe2 {
        return true;
    }
    if item.area_level.is_some() || item.stored_experience.is_some_and(|x| x > 0.0) || item.map_area.is_some() {
        return false;
    }
    item.item_level.is_none() || name.ends_with("Wombgift") || is_corpse(name)
}

/// The row is the gem's own level: a 15/20 is looked up as "1/20", whose price isn't its.
pub fn gem_row_is_own(gem_level: Option<f64>, variant: Option<&str>) -> bool {
    let v = variant.unwrap_or("");
    let digits = &v[..v.find(|c: char| !c.is_ascii_digit()).unwrap_or(v.len())];
    digits.parse::<f64>().is_ok_and(|n| n == gem_level.unwrap_or(1.0))
}

/// Whether poe.ninja's price alone answers a check of this item, when it has
/// its row (`variant`: the row's).
pub fn is_instant_kind(item: &ParsedItem, variant: Option<&str>, poe2: bool) -> bool {
    if item.info.trade_tag.as_ref().is_some_and(|t| !t.is_empty()) || is_fixed_price(item, poe2) {
        return true;
    }
    if item.category != Some(ItemCategory::Gem) {
        return false;
    }
    if item.imbued_gem {
        return !poe2 && variant.is_some();
    }
    // PoE 2's gem rows are its lineage supports, one each by name.
    (poe2 && variant.is_none()) || gem_row_is_own(item.gem_level, variant)
}

fn is_unid_unique(item: &ParsedItem) -> bool {
    item.rarity == Some(ItemRarity::Unique) && item.is_unidentified && item.unique_base.is_some()
}
/// An unidentified unique jewel with a unique picked or guessed.
pub fn is_unid_unique_jewel(item: &ParsedItem) -> bool {
    is_unid_unique(item) && matches!(item.category, Some(ItemCategory::Jewel | ItemCategory::AbyssJewel))
}
/// Its price is the unidentified trade price, on a click.
pub fn is_unid_variable_unique(item: &ParsedItem, poe2: bool) -> bool {
    is_unid_unique(item) && is_variable(&item.info.ref_name, poe2)
}
/// PoE 2: poe.ninja's price is the verdict, and live offers wait for a click.
pub fn is_poe2_unid_unique(item: &ParsedItem, poe2: bool) -> bool {
    poe2 && is_unid_unique(item)
}

/// Whether the first search waits for a click, poe.ninja's price standing in.
/// `enabled`: the setting. `live`: asked for from inside the overlay, so
/// listings are wanted. `bulk`: searched on the exchange. `fixed`: `is_fixed_price`.
pub fn hold_search(enabled: bool, live: bool, bulk: bool, fixed: bool, chaos: Option<f64>) -> bool {
    enabled && !live && (bulk || fixed) && chaos.is_some_and(|c| c > 0.0)
}
