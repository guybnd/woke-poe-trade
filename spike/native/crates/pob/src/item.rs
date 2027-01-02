//! PoB's text of an item, as in a build file or copied out of PoB. Ported from
//! ipc/pob-item.ts.
use crate::text::{entities, json_some, number, show, trim};
use regex::{Captures, Regex};
use serde::Serialize;
use std::sync::LazyLock;

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub rarity: String,
    /// Unique or rare name; the full name for magic and normal items.
    pub name: String,
    pub base: String,
    pub sockets: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radius: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cluster_skill: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "json_some")]
    pub cluster_node_count: Option<f64>,
    pub implicits: Vec<String>,
    pub mods: Vec<String>,
    /// As long as `mods`, when any is crafted or fractured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mod_kinds: Option<Vec<&'static str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub implicit_kinds: Option<Vec<&'static str>>,
    #[serde(flatten)]
    pub numbers: Numbers,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub corrupted: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub twice_corrupted: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub sanctified: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub mirrored: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub influences: Vec<String>,
}

/// Quality, armour and the like, in the order of `NUMBERS`.
#[derive(Debug, Clone, Default)]
pub struct Numbers(pub [Option<f64>; 9]);
impl Serialize for Numbers {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_map(self.0.iter().zip(NUMBERS).filter_map(|(n, (_, key))| n.map(|n| (key, n as u64))))
    }
}
const NUMBERS: [(&[&str], &str); 9] = [
    (&["Quality:"], "quality"), (&["CatalystQuality:"], "catalystQuality"), (&["Armour:"], "armour"), (&["Evasion:"], "evasion"),
    (&["Energy Shield:"], "energyShield"), (&["Ward:", "Runic Ward:"], "ward"), (&["Spirit:"], "spirit"), (&["Item Level:"], "itemLevel"), (&["LevelReq:"], "levelReq"),
];
fn digits(s: &str) -> Option<f64> {
    let s = trim_start(s);
    let n = s.bytes().take_while(u8::is_ascii_digit).count();
    s[..n].parse().ok()
}
fn trim_start(s: &str) -> &str { s.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}') }
/// Which number a line says, and it.
fn number_of(line: &str) -> Option<(usize, f64)> {
    let (at, rest) = NUMBERS.iter().enumerate().find_map(|(i, (heads, _))| Some((i, heads.iter().find_map(|h| line.strip_prefix(h))?)))?;
    let rest = if at == 0 { trim_start(rest).strip_prefix('+').unwrap_or(rest) } else { rest };
    // "Quality: + 5" isn't one.
    if at == 0 && trim_start(line.strip_prefix("Quality:")?).starts_with('+') && !rest.starts_with(|c: char| c.is_ascii_digit()) { return None }
    digits(rest).filter(|n| *n > 0.).map(|n| (at, n))
}

macro_rules! re { ($name:ident, $re:expr) => { static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($re).unwrap()); } }
// A line that says something about the item, so no base: a base can start with a flag's word.
re!(META, r"^(?:(?:Unique ID|Item Level|Quality(?: \([^)]*\))?|Sockets|LevelReq|Selected Variant|Selected Alt Variant|Variant|Has Alt Variant|League|Source|Upgrade|Radius|Limited to|Crafted|Prefix|Suffix|Catalyst|CatalystQuality|Cluster Jewel Skill|Cluster Jewel Node Count|Armour|Evasion(?: Rating)?|Energy Shield|(?:Runic )?Ward|Spirit|Talisman Tier|Item Class|Note)\s*:|(?:Shaper|Elder|Crusader|Hunter|Redeemer|Warlord|Searing Exarch|Eater of Worlds|Synthesised|Fractured) Item$|(?:Corrupted|Mirrored|Split|Unreleased|Foulborn)$|Foil Unique(?-u:\b)|Requires(?-u:\b)|Implicits:)");
re!(NOT_A_MOD, r"^(?:(?:Quality(?: \([^)]*\))?|Armour|Evasion(?: Rating)?|Energy Shield|(?:Runic )?Ward|Spirit)\s*:|Foil Unique(?-u:\b))");
re!(SELECTED, r"^Selected (?:Alt )?Variant(?: [A-Za-z0-9_]+)?:\s*([0-9]+)");
re!(RANGE, r"([+-]?)\((-?[0-9]+(?:\.[0-9]+)?)-(-?[0-9]+(?:\.[0-9]+)?)\)");
re!(MINUS, r"-([0-9]+(?:\.[0-9]+)?%) (increased|reduced|more|less)(?-u:\b)");
const INFLUENCES: [&str; 6] = ["Shaper", "Elder", "Crusader", "Hunter", "Redeemer", "Warlord"];

/// "+(41-55) to Life" half way is "+48 to Life", as PoB shows it. 1 is the top of the roll.
fn rolled(line: &str, range: f64) -> String {
    if !line.contains('(') && !line.contains('-') { return line.to_string() }
    let out = RANGE.replace_all(line, |c: &Captures| {
        let (min, max): (f64, f64) = (c[2].parse().unwrap(), c[3].parse().unwrap());
        let roll = min + range * (max - min);
        let size = if c[2].contains('.') || c[3].contains('.') { 100. } else { 1. };
        // Away from zero both ways, as PoB rounds.
        let value = if &c[1] == "-" { -1. } else { 1. } * if roll < 0. { -1. } else { 1. } * (roll.abs() * size + 0.5).floor() / size;
        if &c[1] == "+" && value > 0. { format!("+{}", show(value)) } else { show(value) }
    });
    MINUS.replace(&out, |c: &Captures| {
        let word = match &c[2] { "increased" => "reduced", "reduced" => "increased", "more" => "less", _ => "more" };
        format!("{} {word}", &c[1])
    }).into_owned()
}

fn field<'a>(line: &'a str, head: &str) -> Option<&'a str> { line.strip_prefix(head).map(trim) }

/// What `{tags}` a mod line has, and the line without them.
fn tagged(line: &str) -> (Vec<&str>, String) {
    let (mut tags, mut out, mut rest) = (vec![], String::new(), line);
    while let Some(open) = rest.find('{') {
        let Some(len) = rest[open..].find('}') else { break };
        out.push_str(&rest[..open]);
        tags.push(&rest[open + 1..open + len]);
        rest = &rest[open + len + 1..];
    }
    (tags, out + rest)
}

/// What a mod can be, as PoB marks it or the site's read says it.
const KINDS: [&str; 8] = ["cultivated", "desecrated", "crafted", "fractured", "rune", "enchant", "vestigial", ""];
impl Item {
    /// Back from its JSON: worn gear as the reader of your character says it.
    pub fn of(v: &serde_json::Value) -> Item {
        let text = |k: &str| v[k].as_str().unwrap_or("").to_string();
        let texts = |k: &str| v[k].as_array().into_iter().flatten().filter_map(|l| l.as_str().map(Into::into)).collect::<Vec<String>>();
        let kinds = |k: &str| v[k].as_array().map(|a| a.iter().map(|x| KINDS.into_iter().find(|k| Some(*k) == x.as_str()).unwrap_or("")).collect::<Vec<_>>());
        let is = |k: &str| v[k] == true;
        Item {
            rarity: text("rarity"), name: text("name"), base: text("base"), sockets: text("sockets"),
            radius: v["radius"].as_str().map(Into::into), cluster_skill: v["clusterSkill"].as_str().map(Into::into), cluster_node_count: v["clusterNodeCount"].as_f64(),
            implicits: texts("implicits"), mods: texts("mods"), mod_kinds: kinds("modKinds"), implicit_kinds: kinds("implicitKinds"),
            numbers: Numbers(NUMBERS.map(|(_, key)| v[key].as_f64())), influences: texts("influences"),
            corrupted: is("corrupted"), twice_corrupted: is("twiceCorrupted"), sanctified: is("sanctified"), mirrored: is("mirrored"),
        }
    }
    /// As the game's own advanced copy, for the price check to read (item-text.ts).
    pub fn game_text(&self) -> String {
        re!(COLOUR, r"\^x[0-9a-fA-F]{6}|\^[0-9]");
        re!(NOTE, r"\s*\([^)]*\)$");
        let rarity = match self.rarity.as_str() { "MAGIC" => "Magic", "RARE" => "Rare", "UNIQUE" | "RELIC" => "Unique", _ => "Normal" };
        // The parser only needs the label; the category comes from the base.
        let mut head = vec!["Item Class: Build item".to_string(), format!("Rarity: {rarity}"), COLOUR.replace_all(&self.name, "").into_owned()];
        if !self.base.is_empty() { head.push(NOTE.replace(&self.base, "").into_owned()) }
        let [quality, _, armour, evasion, shield, ward, spirit, level, _] = self.numbers.0;
        let told = |name: &str, n: Option<f64>, end: &str| n.filter(|n| *n != 0.).map(|n| format!("{name}{n}{end}"));
        let props = [told("Quality: +", quality, "% (augmented)"), told("Armour: ", armour, ""), told("Evasion Rating: ", evasion, ""),
            told("Energy Shield: ", shield, ""), told("Ward: ", ward, ""), told("Spirit: ", spirit, "")].into_iter().flatten().collect();
        // PoB lists all of these with the implicits, and may not mark an anoint.
        let (mut runes, mut enchants, mut skills, mut implicits) = (vec![], vec![], vec![], vec![]);
        for (i, line) in self.implicits.iter().enumerate() {
            match self.implicit_kinds.as_ref().and_then(|k| k.get(i)).copied() {
                Some("rune") => runes.push(format!("{line} (rune)")),
                Some("crafted" | "enchant") => enchants.push(format!("{line} (enchant)")),
                _ if line.starts_with("Allocates ") => enchants.push(format!("{line} (enchant)")),
                _ if line.starts_with("Grants Skill: ") => skills.push(line.clone()),
                _ => implicits.push(line.clone()),
            }
        }
        if !implicits.is_empty() { implicits.insert(0, "{ Implicit Modifier }".into()) }
        // A heading on every line: lines under one are read as one mod. PoB doesn't say which side one is on.
        let mods = self.mods.iter().enumerate().flat_map(|(i, line)| {
            let heading = match self.mod_kinds.as_ref().and_then(|k| k.get(i)).copied() {
                Some("crafted") => "{ Master Crafted Modifier }",
                Some("fractured") => "{ Fractured Modifier }",
                Some("cultivated") => "{ Vaal Unique Modifier }",
                _ => "{ Unique Modifier }",
            };
            [heading.into(), line.clone()]
        }).collect();
        let on = |is: bool, word: &str| if is { vec![word.to_string()] } else { vec![] };
        let sections = [head, props, if self.sockets.is_empty() { vec![] } else { vec![format!("Sockets: {} ", self.sockets)] }, told("Item Level: ", level, "").into_iter().collect(),
            runes, enchants, skills, implicits, mods, self.influences.iter().map(|n| format!("{n} Item")).collect(),
            on(self.sanctified, "Sanctified"), on(self.corrupted, if self.twice_corrupted { "Twice Corrupted" } else { "Corrupted" }), on(self.mirrored, "Mirrored")];
        let all: Vec<String> = sections.into_iter().filter(|s| !s.is_empty()).map(|s| s.join("\n")).collect();
        all.join("\n--------\n") + "\n"
    }
}

/// `ranges`: PoB's <ModRange> elements, by the mod line's place in the item.
pub fn read(text: &str, ranges: &[(f64, f64)]) -> Item {
    let text = entities(text);
    let lines: Vec<&str> = text.split('\n').map(trim).filter(|l| !l.is_empty()).collect();
    let mut item = Item::default();
    let mut i = 0;
    if let Some(rest) = lines.first().filter(|l| l.get(..7).is_some_and(|h| h.eq_ignore_ascii_case("rarity:"))) {
        let r: String = trim_start(&rest[7..]).chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
        if !r.is_empty() { item.rarity = r.to_ascii_uppercase(); i = 1 }
    }
    item.name = lines.get(i).unwrap_or(&"").to_string();
    i += 1;
    if matches!(item.rarity.as_str(), "UNIQUE" | "RARE" | "RELIC") && let Some(base) = lines.get(i).filter(|l| !META.is_match(l)) {
        item.base = base.to_string();
        i += 1;
    }
    // Jewels with several picks (Watcher's Eye) say "Selected Alt Variant" too:
    // a mod shows when any of them lists it.
    let mut variants: Vec<f64> = vec![];
    let mut implicits_left = -1.;
    let mut place = 0.;
    let (mut kinds, mut implicit_kinds) = (vec![], vec![]);
    for &line in lines.iter().skip(i) {
        if let Some(c) = line.starts_with("Selected ").then(|| SELECTED.captures(line)).flatten() { variants.push(c[1].parse().unwrap()); continue }
        if let Some(v) = field(line, "Cluster Jewel Skill:").filter(|v| !v.is_empty()) { item.cluster_skill = v.split_whitespace().next().map(Into::into); continue }
        if let Some(n) = field(line, "Cluster Jewel Node Count:").and_then(digits) { item.cluster_node_count = Some(n); continue }
        if let Some(v) = field(line, "Radius:").filter(|v| !v.is_empty()) { item.radius = Some(v.into()); continue }
        if let Some(v) = field(line, "Sockets:") { item.sockets = v.into(); continue }
        if let Some(n) = field(line, "Implicits:").and_then(digits) { implicits_left = n; continue }
        match line {
            "Corrupted" => { item.corrupted = true; continue }
            "Twice Corrupted" => { item.corrupted = true; item.twice_corrupted = true; continue }
            "Sanctified" => { item.sanctified = true; continue }
            "Mirrored" => { item.mirrored = true; continue }
            _ => {}
        }
        if let Some(who) = line.strip_suffix(" Item").filter(|w| INFLUENCES.contains(w)) { item.influences.push(who.into()); continue }
        if implicits_left < 0. {
            if let Some((at, n)) = number_of(line) { item.numbers.0[at] = Some(n) }
            continue;
        }
        if matches!(line, "Split" | "Unreleased" | "Foulborn" | "Fractured Item" | "Synthesised Item") { continue }
        if implicits_left == 0. && NOT_A_MOD.is_match(line) {
            if let Some((at, n)) = number_of(line) { item.numbers.0[at].get_or_insert(n); }
            continue;
        }
        let (mut allowed, mut kind, mut added, mut range) = (true, "", "", None);
        place += 1.;
        let (tags, bare) = tagged(line);
        for tag in tags {
            if let Some(r) = tag.strip_prefix("range:").filter(|r| !r.is_empty() && r.bytes().all(|b| b.is_ascii_digit() || b == b'.')) { range = Some(number(r).unwrap_or(f64::NAN)) }
            if let Some(v) = tag.strip_prefix("variant:").filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit() || b == b',')) {
                if !variants.is_empty() && !v.split(',').any(|n| number(n).is_some_and(|n| variants.contains(&n))) { allowed = false }
            }
            match tag {
                "crafted" => kind = "crafted",
                "fractured" => kind = "fractured",
                "desecrated" if kind.is_empty() => kind = "desecrated",
                "rune" => added = "rune",
                "enchant" if added.is_empty() => added = "enchant",
                _ => {}
            }
        }
        let range = range.or_else(|| ranges.iter().rev().find(|(at, _)| *at == place).map(|(_, r)| *r)).unwrap_or(0.5);
        let line = rolled(trim(&bare), range);
        if line.is_empty() { continue }
        if implicits_left > 0. {
            implicits_left -= 1.;
            if allowed {
                item.implicits.push(line);
                implicit_kinds.push(if kind.is_empty() { added } else { kind });
            }
        } else if allowed {
            item.mods.push(line);
            kinds.push(kind);
        }
    }
    if kinds.iter().any(|k| !k.is_empty()) { item.mod_kinds = Some(kinds) }
    if implicit_kinds.iter().any(|k| !k.is_empty()) { item.implicit_kinds = Some(implicit_kinds) }
    item
}
