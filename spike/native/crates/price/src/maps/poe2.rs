//! PoE 2's strips: a waystone's or tablet's verdict, and what a Logbook or a
//! Saga does (TypeScript's map-mods/poe2). Reads the copied text only.
use super::check::Verdict;
use super::settings::{MapMods, Poe2, Rating, Ratings};
use super::count;
use regex::Regex;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::LazyLock;

macro_rules! re {
    ($($name:ident = $text:expr;)*) => { $(static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($text).unwrap());)* };
}
re! {
    CLASS = r"(?m)^Item Class: (.+)$";
    TABLET = r"^(Tablet|Tablets|Precursor Tablets?|Tower Augmentations?)$";
    UNSCALABLE = r"\s+\x{2014}\s+Unscalable Value$";
    TAGGED = r"\s*\((?:augmented|desecrated|fractured|implicit|enchant|crafted)\)$";
    RANGE = r"(\d)\((-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)\)";
    NUMBER = r"\+?\((-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)\)|[+-]?\d+(?:\.\d+)?";
    PROPERTY = r"^[A-Z][A-Za-z ]+: [+-]?\d";
    IMPLICIT = r"\((?:implicit|enchant|rune)\)$";
    USES = r"(?m)^(\d+) uses? remaining";
    USES_ONLY = r"^\d+ uses? remaining$";
    UNIDENTIFIED = r"(?m)^Unidentified$";
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Family { pub lines: Vec<String>, pub kind: String }
#[derive(Deserialize)]
struct WaystoneFile { waystone: Vec<Family>, tablet: Vec<Family> }
/// One item kind's mods, by their lines.
pub struct Families { mods: Vec<Family>, by_line: HashMap<String, usize> }
impl Families {
    fn new(mods: Vec<Family>) -> Families {
        let mut by_line = HashMap::new();
        for (i, m) in mods.iter().enumerate() {
            for l in &m.lines { by_line.entry(l.clone()).or_insert(i); }
        }
        Families { mods, by_line }
    }
}
/// `poe2/waystone-mods.json`.
pub struct WaystoneMods { waystone: Families, tablet: Families }
impl WaystoneMods {
    pub fn read(json: &[u8]) -> Result<WaystoneMods, serde_json::Error> {
        let f: WaystoneFile = serde_json::from_slice(json)?;
        Ok(WaystoneMods { waystone: Families::new(f.waystone), tablet: Families::new(f.tablet) })
    }
    /// Every waystone mod with this line, as the data writes it: a line can be in a
    /// mod of its own and in one of several lines.
    pub fn with_line<'a, 'b>(&'a self, line: &'b str) -> impl Iterator<Item = &'a Family> + use<'a, 'b> { self.waystone.mods.iter().filter(move |f| f.lines.iter().any(|l| l == line)) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab { Waystone, Tablet, Expedition }
impl Tab {
    /// By the copy's item class.
    pub fn of(text: &str) -> Option<Tab> {
        let class = CLASS.captures(text)?.get(1)?.as_str().trim().to_owned();
        if class == "Waystones" { Some(Tab::Waystone) } else { TABLET.is_match(&class).then_some(Tab::Tablet) }
    }
    pub fn ratings_mut(self, set: &mut Poe2) -> &mut Ratings {
        match self { Tab::Waystone => &mut set.waystone.ratings, Tab::Tablet => &mut set.tablet.ratings, Tab::Expedition => &mut set.expedition.ratings }
    }
}

/// A copied line as the data writes it: every number "#".
pub fn template(line: &str) -> String {
    let t = UNSCALABLE.replace(line, "");
    let t = TAGGED.replace(&t, "");
    let t = RANGE.replace_all(&t, "$1");
    NUMBER.replace_all(&t, "#").trim().to_owned()
}
fn sections(text: &str) -> impl Iterator<Item = &str> { text.split("\n--------\n") }
/// The modifier lines, without headers, implicits and flavour text.
fn mod_lines(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    for section in sections(text) {
        let lines: Vec<&str> = section.split('\n').map(str::trim).filter(|l| !l.is_empty()).collect();
        let Some(first) = lines.first() else { continue };
        if first.starts_with("Item Class:") || first.starts_with("Rarity:")
            || lines.iter().any(|l| PROPERTY.is_match(l) || l.starts_with("Can be used in"))
            || (lines.len() == 1 && ["Corrupted", "Unidentified", "Mirrored"].contains(first)) { continue }
        let mut implicit = false;
        for l in lines {
            if l.starts_with('{') { implicit = l.starts_with("{ Implicit Modifier"); continue }
            if implicit || IMPLICIT.is_match(l) || USES_ONLY.is_match(l) || l.starts_with("Note:") { continue }
            out.push(l);
        }
    }
    out
}
/// Each line with its family; a mod over several lines is one entry.
fn match_mods<'a>(lines: &[&str], all: &'a Families) -> Vec<(String, Option<&'a Family>)> {
    let texts: Vec<String> = lines.iter().map(|l| template(l)).collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let multi = all.mods.iter().find(|m| m.lines.len() > 1 && texts[i..].starts_with(&m.lines));
        let n = multi.map_or(1, |m| m.lines.len());
        out.push((lines[i..i + n].join("\n"), multi.or_else(|| all.by_line.get(&texts[i]).map(|&at| &all.mods[at]))));
        i += n;
    }
    out
}

/// A rated line of a strip.
#[derive(Debug, Clone, PartialEq)]
pub struct Row { pub text: String, pub key: String, pub rating: Rating, pub head: &'static str, pub tip: String }
#[derive(Debug, Clone, PartialEq)]
pub enum Side { Numbers([f64; 4]), Uses(f64), None }
#[derive(Debug, Clone, PartialEq)]
pub struct Facts {
    pub tab: Tab,
    pub badge: &'static str,
    /// `None` on a Logbook or Saga: nothing to judge.
    pub verdict: Option<Verdict>,
    pub headline: String,
    /// Rarity, pack size, waystones and revives; or a tablet's uses.
    pub side: Side,
    pub rows: Vec<Row>,
    /// The line over the rows, or instead of them.
    pub note: Option<&'static str>,
}

pub fn waystone(text: &str, data: &WaystoneMods, set: &MapMods) -> Option<Facts> {
    let tab = Tab::of(text).filter(|_| set.strip_on_price_check)?;
    let text = text.replace('\r', "");
    let (families, ratings, head) = match tab {
        Tab::Waystone => (&data.waystone, &set.poe2.waystone.ratings, "Waystone mod"),
        _ => (&data.tablet, &set.poe2.tablet.ratings, "Tablet mod"),
    };
    let mods: Vec<(String, Option<&Family>, Rating)> = match_mods(&mod_lines(&text), families).into_iter()
        .map(|(line, m)| { let r = m.and_then(|m| ratings.get(&m.lines[0])).unwrap_or_default(); (line, m, r) }).collect();
    let unidentified = UNIDENTIFIED.is_match(&text);
    let n = |r: Rating| mods.iter().filter(|m| m.2 == r).count();
    let unread = mods.iter().filter(|m| m.1.is_none()).count();
    let headline = if unidentified { "Not identified, so its mods aren't shown yet".to_owned() }
        else if n(Rating::Deadly) > 0 { count(n(Rating::Deadly), "mod your build can't run", "mods your build can't run") }
        else if n(Rating::Warn) > 0 { format!("{} to be careful with", count(n(Rating::Warn), "mod", "mods")) }
        else if unread > 0 { format!("{}, so check before you run it", count(unread, "mod I couldn't read", "mods I couldn't read")) }
        else if tab == Tab::Tablet { "Nothing you marked Bad".to_owned() } else { "Nothing your build can't run".to_owned() };
    // No mods to read yet: never a green Safe.
    let verdict = if unidentified { Verdict::Careful } else { Verdict::of(mods.iter().map(|m| m.2)) };
    let number = |label: &str| text.lines().find_map(|l| {
        let l = l.strip_prefix(label)?.strip_prefix(": ")?;
        let l = l.strip_prefix('+').unwrap_or(l);
        let end = l.char_indices().find(|(i, c)| !(c.is_ascii_digit() || (*i == 0 && *c == '-'))).map_or(l.len(), |(i, _)| i);
        l[..end].parse::<f64>().ok()
    }).unwrap_or(0.);
    let side = if tab == Tab::Waystone { Side::Numbers(["Item Rarity", "Pack Size", "Waystone Drop Chance", "Revives Available"].map(number)) }
        else { USES.captures(&text).and_then(|c| c[1].parse().ok()).map_or(Side::None, Side::Uses) };
    let rows = mods.into_iter().filter(|m| m.2 != Rating::Ok).filter_map(|(line, m, rating)| {
        Some(Row { key: m?.lines[0].clone(), tip: line.clone(), text: line.replace('\n', " "), rating, head })
    }).collect();
    Some(Facts { tab, badge: verdict.label(), verdict: Some(verdict), headline, side, rows, note: None })
}

/// `poe2/expedition-mods.json`: the remnant mods.
#[derive(Debug, Deserialize)]
pub struct Remnants { remnant: Vec<Family> }
impl Remnants {
    pub fn read(json: &[u8]) -> Result<Remnants, serde_json::Error> { serde_json::from_slice(json) }
}
pub fn is_expedition(ref_name: &str) -> bool { ref_name == "Expedition Logbook" || saga(ref_name).is_some() }
fn saga(ref_name: &str) -> Option<String> {
    let boss = ref_name.strip_suffix("'s Saga")?;
    match boss {
        "Aldur" => Some("Adds special mods to the Grand Expeditions your next Logbook reveals".into()),
        "Medved" | "Vorana" | "Uhtred" | "Olroth" => Some(format!("Your next Logbook's biome has {boss} in it")),
        _ => None,
    }
}
pub fn expedition(ref_name: &str, data: &Remnants, set: &MapMods) -> Option<Facts> {
    if !set.strip_on_price_check || !is_expedition(ref_name) { return None }
    let saga = saga(ref_name);
    let ratings = &set.poe2.expedition.ratings;
    // Bad and Care only: a Want is a reason to go, not a warning.
    let mut rows: Vec<Row> = data.remnant.iter().filter_map(|m| {
        let key = m.lines.join("\n");
        let rating = ratings.get(&key).filter(|r| *r < Rating::Good)?;
        Some(Row { text: m.lines.join(", "), tip: key.clone(), key, rating, head: if m.kind == "S" { "Remnant upside" } else { "Remnant downside" } })
    }).collect();
    rows.sort_by_key(|r| r.rating);
    Some(Facts {
        tab: Tab::Expedition, badge: if saga.is_some() { "Saga" } else { "Logbook" }, verdict: None,
        headline: saga.unwrap_or_else(|| "Reveals an Ocean Biome with at least one Grand Expedition".into()),
        side: Side::None,
        note: Some(if rows.is_empty() { "Mark the remnant mods your build can't take in Map mods, Expedition tab, and they show here." } else { "Remnants to watch for:" }),
        rows,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: &str = r##"{"waystone":[{"lines":["Monsters have #% increased Critical Hit Chance","#% to Monster Critical Damage Bonus"],"kind":"P"},
        {"lines":["#% maximum Player Resistances"],"kind":"S"}],"tablet":[{"lines":["Map contains an additional Shrine"],"kind":"S"}]}"##;
    const ITEM: &str = "Item Class: Waystones\nRarity: Rare\nGrim Route\nWaystone (Tier 15)\n--------\nRevives Available: 2 (augmented)\nItem Rarity: +56% (augmented)\nWaystone Drop Chance: +95% (augmented)\n--------\nItem Level: 80\n--------\n{ Prefix Modifier \"x\" (Tier: 1) }\nMonsters have 300(260-300)% increased Critical Hit Chance\n+28(26-30)% to Monster Critical Damage Bonus\n{ Suffix Modifier \"y\" }\n-5(-6--4)% maximum Player Resistances\nSomething new\n--------\nCan be used in a Map Device.\n--------\nCorrupted";

    #[test]
    fn a_waystone_reads_its_mods_and_numbers() {
        let data = WaystoneMods::read(DATA.as_bytes()).unwrap();
        let f = waystone(ITEM, &data, &MapMods::default()).unwrap();
        assert_eq!((f.badge, f.headline.as_str()), ("Risky", "1 mod to be careful with"));
        assert_eq!(f.side, Side::Numbers([56., 0., 95., 2.]));
        assert_eq!(f.rows.len(), 1);
        assert_eq!(f.rows[0].key, "#% maximum Player Resistances");
        let mut set = MapMods::default();
        set.poe2.waystone.ratings = Ratings::default();
        assert_eq!(waystone(ITEM, &data, &set).unwrap().headline, "1 mod I couldn't read, so check before you run it");
    }

    #[test]
    fn an_unidentified_one_is_never_safe() {
        let data = WaystoneMods::read(DATA.as_bytes()).unwrap();
        let f = waystone("Item Class: Waystones\nRarity: Rare\nWaystone (Tier 15)\n--------\nUnidentified", &data, &MapMods::default()).unwrap();
        assert_eq!((f.badge, f.headline.as_str()), ("Risky", "Not identified, so its mods aren't shown yet"));
        assert!(waystone("Item Class: Rings\nRarity: Rare", &data, &MapMods::default()).is_none());
    }

    #[test]
    fn a_saga_names_its_boss_and_lists_what_you_marked() {
        let data = Remnants::read(br#"{"remnant":[{"lines":["A","B"],"kind":"P"},{"lines":["C"],"kind":"S"}]}"#).unwrap();
        let mut set = MapMods::default();
        let f = expedition("Olroth's Saga", &data, &set).unwrap();
        assert_eq!((f.badge, f.headline.as_str(), f.rows.len()), ("Saga", "Your next Logbook's biome has Olroth in it", 0));
        set.poe2.expedition.ratings = Ratings::of([("C", Rating::Good), ("A\nB", Rating::Deadly)]);
        let f = expedition("Expedition Logbook", &data, &set).unwrap();
        assert_eq!(f.rows.iter().map(|r| r.text.as_str()).collect::<Vec<_>>(), ["A, B"]);
    }
}
