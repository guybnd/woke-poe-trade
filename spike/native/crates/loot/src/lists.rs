//! What can drop and what it's usually worth (own-lists.ts, own-rules.ts,
//! own-lists2.ts, uniques-on-base.ts, random-drops.ts, card-facts.ts): the
//! rows of the Loot tab before any price of today.

use crate::cats::Cat;
use crate::items::{Item, Items, Ns};
use crate::ranks::json;
use crate::{Str, l, tables_gen as t, tuning::Game};
use serde::Deserialize;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::io::Result;
use std::path::Path;

/// An item that can drop by itself.
pub struct ListRow {
    pub name: Str,
    pub cls: Str,
    /// The kind of rule it belongs to; empty when none lists it.
    pub kind: Str,
    /// What it's usually worth.
    pub guess: Option<f64>,
    /// No longer drops: listed only while it has a price.
    pub retired: bool,
    /// Of a divination card: a full stack, and what it gives.
    pub card: Option<(u16, Cat)>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Guess {
    pub chaos: f64,
    /// In a league's first days.
    pub first: f64,
    pub early: bool,
}
pub struct UniqueBase {
    pub base: Str,
    pub names: Vec<Str>,
    pub guess: Option<Guess>,
    /// Its uniques that are worth more or less by their roll.
    pub variable: Vec<Str>,
    /// One of them was picked for its top roll: listed without a price too.
    pub picked: bool,
}
/// The bases uniques drop on, in the data's order.
pub struct Bases {
    pub list: Vec<UniqueBase>,
    at: HashMap<Str, u32>,
}
impl Bases {
    fn new(items: &Items) -> Bases {
        let (mut list, mut at) = (Vec::<UniqueBase>::new(), HashMap::<Str, u32>::new());
        for i in items.iter().filter(|i| i.ns == Ns::Unique) {
            let Some(base) = i.base.as_ref().filter(|b| !b.is_empty()) else { continue };
            let k = *at.entry(base.clone()).or_insert_with(|| {
                list.push(UniqueBase { base: base.clone(), names: Vec::new(), guess: None, variable: Vec::new(), picked: false });
                list.len() as u32 - 1
            });
            let names = &mut list[k as usize].names;
            if !names.contains(&i.name) {
                names.push(i.name.clone());
            }
        }
        Bases { list, at }
    }
    pub fn get(&self, base: &str) -> Option<&UniqueBase> {
        self.at.get(base).map(|i| &self.list[*i as usize])
    }
    pub fn on(&self, base: &str) -> &[Str] {
        self.get(base).map_or(&[], |b| &b.names)
    }
    /// Bases that also have a Replica unique, sorted.
    pub fn replicas(&self) -> Vec<Str> {
        let mut v: Vec<Str> = self.list.iter().filter(|b| b.names.iter().any(|n| n.starts_with("Replica "))).map(|b| b.base.clone()).collect();
        v.sort();
        v
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct Drop {
    tier: Option<u8>,
    /// Not a random drop.
    special: bool,
    boss: bool,
    restricted: bool,
    never: bool,
}
/// How uniques drop: anywhere, from a boss, or not at all.
#[derive(Default)]
pub struct Drops {
    at: HashMap<Str, Drop>,
    listed: HashSet<Str>,
    /// PoE 2's released uniques: the game's files name more.
    known: HashSet<Str>,
}
impl Drops {
    fn of(&self, name: &str) -> Drop {
        let plain = || name.strip_prefix("Foulborn ").and_then(|n| self.at.get(n));
        self.at.get(name).filter(|_| self.listed.is_empty() || self.listed.contains(name)).or_else(plain).copied().unwrap_or_default()
    }
    pub fn random(&self, name: &str) -> bool {
        !self.of(name).special
    }
    pub fn boss(&self, name: &str) -> bool {
        self.of(name).boss
    }
    pub fn tier(&self, name: &str) -> Option<u8> {
        self.at.get(name)?.tier
    }
    /// PoE 2: only from one boss or place.
    pub fn restricted(&self, name: &str) -> bool {
        self.at.get(name).is_some_and(|d| d.restricted)
    }
    pub fn known(&self, name: &str) -> bool {
        self.known.is_empty() || self.known.contains(name)
    }
    pub fn never(&self, name: &str) -> bool {
        self.at.get(name).is_some_and(|d| d.never)
    }
}

fn truthy(v: &serde_json::Value) -> bool {
    !(v.is_null() || *v == false || *v == 0 || *v == "")
}

pub struct Lists {
    pub rows: Vec<ListRow>,
    pub uniques: Bases,
    pub drops: Drops,
}

type Priced = HashMap<Str, f64>;
fn first_prices<'a>(rows: impl Iterator<Item = (&'a str, &'a str, f64)>, share: &dyn Fn(&str) -> Str) -> Priced {
    let mut m = Priced::new();
    for (name, variant, chaos) in rows {
        if variant.is_empty() && chaos > 0.0 {
            m.entry(share(name)).or_insert(chaos);
        }
    }
    m
}
fn base_guesses(b: &mut Bases, usual: &Priced, day1: &Priced, early_min: f64, hidden: &[Str], picked: &[Str]) {
    let mean = |v: Vec<f64>| if v.is_empty() { None } else { Some(v.iter().fold(0.0, |a, x| a + x) / v.len() as f64) };
    for u in &mut b.list {
        let of = |m: &Priced| mean(u.names.iter().filter_map(|n| m.get(n).copied()).collect());
        u.guess = of(usual).map(|chaos| {
            let first = of(day1).unwrap_or(0.0);
            Guess { chaos, first, early: first >= early_min && first >= chaos * 3.0 }
        });
        u.variable = u.names.iter().filter(|n| hidden.contains(n) || picked.contains(n)).cloned().collect();
        u.picked = u.names.iter().any(|n| picked.contains(n));
    }
}

impl Lists {
    /// `renderer`: the app's renderer folder.
    pub fn load(renderer: &Path, game: Game, items: &Items) -> Result<Lists> {
        if game == Game::Poe2 { Lists::poe2(renderer, items) } else { Lists::poe1(renderer, items) }
    }

    fn poe1(renderer: &Path, items: &Items) -> Result<Lists> {
        #[derive(Deserialize)]
        struct File {
            classes: Vec<Str>,
            items: Vec<(Str, serde_json::Value, String)>,
        }
        #[derive(Deserialize)]
        struct Table {
            items: Vec<(String, String, String, f64)>,
        }
        #[derive(Deserialize)]
        struct Tip {
            n: Option<u16>,
            d: Option<String>,
        }
        let src = renderer.join("src/web/woke/loot-filter");
        let tips = renderer.join("public/data/tips");
        let share = |n: &str| items.name(n);
        let guesses: Table = json(&src.join("item-guesses.json"))?;
        let guesses = first_prices(guesses.items.iter().map(|r| (r.1.as_str(), r.2.as_str(), r.3)), &share);
        let day1: Table = json(&src.join("day1-prices.json"))?;
        let day1 = first_prices(day1.items.iter().filter(|r| r.0.starts_with("Unique")).map(|r| (r.1.as_str(), r.2.as_str(), r.3)), &share);
        let cards: HashMap<String, Tip> = json(&tips.join("items.json"))?;
        let file: File = json(&src.join("item-lists.json"))?;
        let rows = file
            .items
            .into_iter()
            .map(|(name, c, art)| {
                let cls = match &c {
                    serde_json::Value::String(s) => Str::from(s.as_str()),
                    c => c.as_u64().and_then(|i| file.classes.get(i as usize)).cloned().unwrap_or_default(),
                };
                let guess = guesses.get(&name).copied();
                let card = cards.get(name.as_str()).and_then(|c| Some((c.n.filter(|n| *n > 0)?, card_category(c.d.as_deref().filter(|d| !d.is_empty())?))));
                let retired = cls != "Divination Cards" && guess.is_none() && retired(&name) && !["Facetor's Lens", "Scrying Orb", "Albino Rhoa Feather"].contains(&name.as_str());
                ListRow { kind: own_type(&name, &cls, &art), name: share(&name), cls, guess, retired, card }
            })
            .collect();
        let mut uniques = Bases::new(items);
        base_guesses(&mut uniques, &guesses, &day1, 5.0, t::VARIABLE_UNIQUE_NAMES, t::HIGH_ROLL_UNIQUES);
        let mut drops = Drops::default();
        for (name, d) in json::<HashMap<String, serde_json::Value>>(&tips.join("drops.json"))? {
            let n = share(&name);
            drops.listed.insert(n.clone());
            drops.at.insert(n, Drop { special: truthy(&d["d"]) || truthy(&d["r"]), boss: truthy(&d["b"]), ..Drop::default() });
        }
        for (name, tier) in json::<HashMap<String, u8>>(&tips.join("unique-drop-tiers.json"))? {
            drops.at.entry(share(&name)).or_default().tier = Some(tier);
        }
        Ok(Lists { rows, uniques, drops })
    }

    fn poe2(renderer: &Path, items: &Items) -> Result<Lists> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Day1 {
            divine_chaos: Option<f64>,
            items: Vec<Vec<serde_json::Value>>,
        }
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Unique {
            #[serde(default)]
            restricted: serde_json::Value,
            #[serde(default)]
            no_drop: serde_json::Value,
            #[serde(default)]
            removed: serde_json::Value,
        }
        #[derive(Deserialize)]
        struct Uniques {
            uniques: HashMap<String, Unique>,
        }
        let data = renderer.join("public/data/poe2");
        let share = |n: &str| items.name(n);
        let day1: Day1 = json(&data.join("day1-prices.json"))?;
        let k = day1.divine_chaos.filter(|d| *d > 0.0).unwrap_or(20.0);
        let text = |r: &'_ Vec<serde_json::Value>, i: usize| r.get(i).and_then(|v| v.as_str()).unwrap_or("").to_owned();
        let all: Vec<(String, String, String, f64)> = day1.items.iter().map(|r| (text(r, 0), text(r, 1), text(r, 2), r.get(3).and_then(|v| v.as_f64()).unwrap_or(0.0) * k)).collect();
        let guesses = first_prices(all.iter().map(|r| (r.1.as_str(), r.2.as_str(), r.3)), &share);
        let first = first_prices(all.iter().filter(|r| r.0.starts_with("Unique")).map(|r| (r.1.as_str(), r.2.as_str(), r.3)), &share);
        let mut seen: HashSet<&Str> = HashSet::new();
        let mut kinds: HashMap<Cat, Str> = HashMap::new();
        let mut rows = Vec::new();
        for i in items.iter().filter(|i| !i.name.is_empty()) {
            let Some((cls, cat)) = place2(i) else { continue };
            if !seen.insert(&i.name) {
                continue;
            }
            let kind = kinds.entry(cat).or_insert_with(|| Str::from(format!("p2->{}", cat.as_str()))).clone();
            rows.push(ListRow { name: i.name.clone(), cls, kind, guess: guesses.get(&i.name).copied(), retired: false, card: None });
        }
        let mut uniques = Bases::new(items);
        base_guesses(&mut uniques, &guesses, &first, 0.5, t::VARIABLE_UNIQUE_NAMES_POE2, t::HIGH_ROLL_UNIQUES_POE2);
        let mut drops = Drops::default();
        for (name, u) in json::<Uniques>(&data.join("uniques.json"))?.uniques {
            let d = Drop { restricted: truthy(&u.restricted), never: truthy(&u.no_drop) || truthy(&u.removed), ..Drop::default() };
            let name = share(&name);
            if d.restricted || d.never {
                drops.at.insert(name.clone(), d);
            }
            drops.known.insert(name);
        }
        Ok(Lists { rows, uniques, drops })
    }
}

/// What a card's first line of text gives.
fn card_category(text: &str) -> Cat {
    let first = text.split('\n').next().unwrap_or("").trim();
    let first = first.strip_prefix("<size:").and_then(|r| r.split_once(">{")).filter(|r| !r.0.is_empty() && r.0.bytes().all(|b| b.is_ascii_digit())).map_or(first, |r| r.1);
    let read = || {
        let (tag, rest) = first.strip_prefix('<')?.split_once('>')?;
        if tag.is_empty() || !tag.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return None;
        }
        Some((tag, rest.trim_start().strip_prefix('{')?.split_once('}')?.0))
    };
    let Some((tag, inner)) = read() else { return Cat::Cardother };
    let map = inner.strip_suffix("Map").is_some_and(|r| !r.ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_'));
    if map || inner.ends_with("Maps") || inner.contains("Invitation") || inner.ends_with("Writ") || inner.contains("Scarab") {
        return Cat::Cardmap;
    }
    match tag {
        "currencyitem" => Cat::Cardcur,
        "uniqueitem" => Cat::Carduniq,
        "gemitem" => Cat::Cardgem,
        "whiteitem" | "magicitem" | "rareitem" | "normal" | "magic" | "rare" => Cat::Cardgear,
        _ => Cat::Cardother,
    }
}

pub fn between<'a>(s: &'a str, a: &str, b: &str) -> Option<&'a str> {
    s.strip_prefix(a)?.strip_suffix(b)
}

/// Out of the game by its name (RETIRED).
fn retired(n: &str) -> bool {
    let starts = |l: &[&str]| l.iter().any(|x| n.starts_with(x));
    let ends = |l: &[&str]| l.iter().any(|x| n.ends_with(x));
    let is = |l: &[&str]| l.contains(&n);
    let grades = ["Lesser ", "Greater ", "Grand ", "Exceptional "];
    ends(&["Sextant", " Net", "Bestiary Orb", "Cartographer's Seal", "Scouting Report", "Recombinator"])
        || starts(&["Blessing of ", "Lycia's Invocation of ", "Vial of "])
        || is(&["Prophecy", "Perandus Coin", "Silver Coin", "Eternal Orb", "Imprint", "Empty Coffin", "Filled Coffin", "Primal Wisps", "Vivid Wisps", "Wild Wisps"])
        || is(&["Power Core", "Amplifying Power Core", "Augmenting Power Core", "Transforming Power Core"])
        || ["Harbinger's ", "Engineer's ", "Infused Engineer's "].iter().any(|p| matches!(n.strip_prefix(p), Some("Orb" | "Shard")))
        || {
            let r = n.strip_prefix("Orb of ").unwrap_or(n);
            matches!(r.strip_suffix(" Shard").unwrap_or(r), "Binding" | "Horizon" | "Horizons")
        }
        || grades.iter().any(|g| between(n, g, " Artifact").is_some_and(|m| !m.is_empty()))
        || n.strip_suffix(" Delirium Orb").is_some_and(|k| {
            ["Abyssal", "Challenging", "Foreboding", "Fossilised", "Fragmented", "Imperial", "Kalguuran", "Obscured", "Portentous", "Primal", "Skittering", "Timeless"].contains(&k)
        })
        || t::RETIRED_NAMES.iter().any(|x| x == n)
}

fn own_type(name: &str, cls: &str, art: &str) -> Str {
    let none = Str::new();
    if art.contains("Scarabs/") || name.ends_with("Scarab") || name.contains("Scarab of ") {
        return none;
    }
    match cls {
        "Divination Cards" => return l!("divination"),
        "Map Fragments" | "Misc Map Items" => return l!("fragments"),
        "Stackable Currency" | "Delve Stackable Socketable Currency" => {}
        _ => return none,
    }
    if art.starts_with("Currency/Essence/") || name.contains(" Essence of ") {
        l!("currency->essence")
    } else if art.starts_with("Currency/Delve/") || name.ends_with(" Fossil") || name.ends_with(" Resonator") {
        l!("currency->fossil")
    } else if name.ends_with(" Oil") {
        l!("currency->oil")
    } else if name.ends_with("Delirium Orb") {
        l!("currency->deliriumorbs")
    } else if name.starts_with("Omen of ") {
        l!("currency->trial->omen")
    } else if name.starts_with("Tattoo of ") || name.contains(" Tattoo of ") {
        l!("currency->trial->tattoo")
    } else if name == "Dead Man's Sulphur" {
        l!("currency->deadmansulphur")
    } else if name.ends_with("'s Ducat") {
        l!("currency->ducats")
    } else if name.ends_with("Crystallised Lifeforce") {
        l!("currency->harvest")
    } else if name.starts_with("Allflame Ember of ") || name == "Royal Visage" {
        l!("mapenchantments")
    } else if name.starts_with("Runegraft of ") {
        l!("runesgrafts")
    } else if name == "Simulacrum Splinter" {
        l!("currency->splinter->simulacrum")
    } else if name.starts_with("Splinter of ") || name == "Ritual Splinter" || between(name, "Timeless ", " Splinter").is_some_and(|m| !m.is_empty()) {
        l!("currency->splinter")
    } else if name == "Rogue's Marker" {
        l!("currency->heist")
    } else if name == "Scrying Orb" || name == "Unshaping Orb" {
        l!("currency->others")
    } else {
        l!("currency")
    }
}

// ---- PoE 2 -----------------------------------------------------------------------

/// `\bRune\b`.
pub fn has_rune(name: &str) -> bool {
    name.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).any(|w| w == "Rune")
}

fn place2(i: &Item) -> Option<(Str, Cat)> {
    if i.lineage {
        return Some((l!("Support Gems"), Cat::Gemlineage2));
    }
    if i.ns != Ns::Item {
        return None;
    }
    let (n, cat) = (i.name.as_str(), i.category.as_deref()?);
    let cls = match cat {
        "UncutSkillGem" if n.contains("Support") => l!("Uncut Support Gems"),
        "UncutSkillGem" if n.contains("Spirit") => l!("Uncut Spirit Gems"),
        "UncutSkillGem" => l!("Uncut Skill Gems"),
        "MiscMapItem" if n.ends_with(" Barya") => l!("Trial Coins"),
        "MiscMapItem" if n.ends_with("Inscribed Ultimatum") => l!("Inscribed Ultimatum"),
        "Currency" => l!("Stackable Currency"),
        "Omen" => l!("Omen"),
        "SoulCore" => l!("Augment"),
        "MapFragment" => l!("Map Fragments"),
        "PinnacleKey" => l!("Pinnacle Keys"),
        "Breachstone" => l!("Breachstones"),
        "MiscMapItem" => l!("Misc Map Items"),
        "TowerAugment" => l!("Tablet"),
        "VaultKey" => l!("Vault Keys"),
        // The game has both classes; today's logbook is of the first.
        "ExpeditionLogbook" => l!("Expedition Logbook|Expedition Logbooks"),
        "BrequelFruit" => l!("Wombgifts"),
        "Incubator" => l!("Incubators"),
        "Relic" => l!("Relics"),
        _ => return None,
    };
    Some((cls, category2(cat, n)?))
}

fn category2(cat: &str, n: &str) -> Option<Cat> {
    use Cat::*;
    let starts = |l: &[&str]| l.iter().any(|x| n.starts_with(x));
    let ends = |l: &[&str]| l.iter().any(|x| n.ends_with(x));
    let has = |s: &str| n.contains(s);
    let flux = |n: &str| {
        let n = n.strip_suffix(')').and_then(|r| r.rsplit_once(" (Level ")).filter(|r| !r.1.is_empty() && r.1.bytes().all(|b| b.is_ascii_digit())).map_or(n, |r| r.0);
        n.ends_with("Flux")
    };
    Some(match cat {
        "Currency" => {
            if has("Verisium") || ends(&["Starlit Ore"]) {
                Verisium2
            } else if ends(&["Alloy", "Infuser"]) || flux(n) {
                Alloys2
            } else if starts(&["Crimson ", "Scarlet ", "Vermilion ", "Sanguine ", "Sovereign ", "Eternal ", "Auric ", "Incurable ", "Undying ", "Bloodvial "])
                || ["Sanguar Resin", "Sanguar Thread", "Sanguar Oil", "Raw Bloodstone"].contains(&n)
            {
                Forge2
            } else if ends(&["Artifact"]) || n == "Exotic Coinage" {
                Exped2
            } else if has("Essence of ") || n == "Bloodbound Essence" {
                Essences2
            } else if ends(&["Catalyst"]) {
                Catalysts2
            } else if has(" Liquid ") || starts(&["Liquid ", "Distilled "]) {
                Emotions2
            } else if ends(&["Splinter"]) {
                Splinters2
            } else if ends(&["Collarbone", "Jawbone", "Rib", "Cranium", "Vertebrae", "Finger"]) {
                Abyss2
            } else if ends(&["Orb", "Shard", "Scrap", "Whetstone", "Bauble", "Prism", "Etcher"]) || has("Orb of ") || n == "Mirror of Kalandra" || n == "Scroll of Wisdom" {
                Orbs2
            } else {
                Currother2
            }
        }
        "Incubator" => Currother2,
        "Omen" => {
            if starts(&["Omen of "]) { Omens2 } else { Keys2 }
        }
        "SoulCore" => {
            if starts(&["Legacy of "]) {
                Legacy2
            } else if has("Soul Core") {
                Cores2
            } else if has_rune(n) {
                Runes2
            } else if ends(&[" Idol"]) || starts(&["Idol of "]) {
                Idols2
            } else {
                Augments2
            }
        }
        "UncutSkillGem" => {
            if has("Support") { Gemsup2 } else if has("Spirit") { Gemspirit2 } else { Gemskill2 }
        }
        "Relic" => Relics2,
        "BrequelFruit" => Wombgifts2,
        "TowerAugment" => Tablets2,
        "MapFragment" | "PinnacleKey" | "Breachstone" | "MiscMapItem" => {
            if n == "Expedition Logbook" { Logbook2 } else { Frag2 }
        }
        "VaultKey" => Keys2,
        "ExpeditionLogbook" => Logbook2,
        _ => return None,
    })
}

/// The support gems poe.ninja calls Lineage: by the wiki's tags, else by art or name.
pub struct Lineage {
    gems: HashMap<String, (bool, bool)>,
}
impl Lineage {
    pub fn load(public: &Path) -> Result<Lineage> {
        #[derive(Deserialize)]
        struct File {
            gems: HashMap<String, Text>,
        }
        #[derive(Deserialize)]
        struct Text {
            #[serde(default)]
            tags: Vec<String>,
            tier: Option<f64>,
        }
        let f: File = json(&public.join("data/poe2/item-text.json"))?;
        Ok(Lineage { gems: f.gems.into_iter().map(|(n, t)| (n, (t.tags.iter().any(|x| x == "Lineage"), t.tier.is_none()))).collect() })
    }
    pub fn has(&self, name: &str, icon: Option<&Cow<str>>) -> bool {
        let art = || icon.is_some_and(|i| lineage_art(i));
        match self.gems.get(name) {
            Some((true, _)) => true,
            Some((_, untiered)) => *untiered && (art() || owner_name(name)),
            None => art(),
        }
    }
}
/// `Uul-Netol's Embrace`: a name of someone's.
fn owner_name(name: &str) -> bool {
    let Some((who, _)) = name.split_once(' ') else { return false };
    let Some(who) = who.strip_suffix("'s").or_else(|| who.strip_suffix('\'')) else { return false };
    let mut c = who.chars();
    c.next().is_some_and(char::is_uppercase) && c.all(|c| c.is_alphabetic() || c == '-')
}
fn lineage_art(icon: &str) -> bool {
    let Some(b64) = icon.split_once("/image/").and_then(|r| r.1.split_once('/')).map(|r| r.0) else { return false };
    let out = woke_base::text::from_base64(b64);
    out.windows(9).any(|w| w == b"/Lineage/")
}
