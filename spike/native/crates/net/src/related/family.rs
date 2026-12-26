//! The family a bulk item belongs to: fossils, catalysts, essences of one tier.

use super::{locale_cmp, re};
use std::collections::HashSet;
use std::sync::Arc;
use woke_core::GameData;
use woke_core::data::{BaseType, Namespace};

/// How a rule finds and names its members.
enum Of {
    /// Names ending in the text.
    Ends(&'static str),
    /// Names starting with it.
    Starts(&'static str),
    Rule { needle: fn(&str) -> String, key: fn(&str) -> Option<String>, label: fn(&str) -> String },
}

struct Rule {
    /// A family on top of the item's own: Tainted Exalted Orb is tainted
    /// currency and an exalt. Its members may be in others too.
    also: bool,
    /// Members the pattern misses.
    extra: &'static [&'static str],
    label: &'static str,
    of: Of,
}

const fn ends(text: &'static str, label: &'static str) -> Rule {
    Rule { also: false, extra: &[], label, of: Of::Ends(text) }
}
const fn starts(text: &'static str, label: &'static str) -> Rule {
    Rule { also: false, extra: &[], label, of: Of::Starts(text) }
}
const fn orbs(text: &'static str, label: &'static str, extra: &'static [&'static str]) -> Rule {
    Rule { also: true, extra, label, of: Of::Ends(text) }
}
const fn rule(needle: fn(&str) -> String, key: fn(&str) -> Option<String>, label: fn(&str) -> String) -> Rule {
    Rule { also: false, extra: &[], label: "", of: Of::Rule { needle, key, label } }
}

/// The end of a name in an item's data line.
fn line_end(suffix: &str) -> String {
    format!("{suffix}\",\"namespace\":\"ITEM\"")
}
fn line_start(prefix: &str) -> String {
    format!("\"refName\":\"{prefix}")
}

impl Rule {
    fn key(&self, name: &str) -> Option<String> {
        match &self.of {
            Of::Ends(t) => (name.ends_with(t) || self.extra.contains(&name)).then(|| t.to_string()),
            Of::Starts(t) => name.starts_with(t).then(|| t.to_string()),
            Of::Rule { key, .. } => key(name),
        }
    }
    /// Text every member's data line holds.
    fn needle(&self, name: &str) -> String {
        match &self.of {
            Of::Ends(t) => line_end(t),
            Of::Starts(t) => line_start(t),
            Of::Rule { needle, .. } => needle(name),
        }
    }
    fn label(&self, key: &str) -> String {
        match &self.of {
            Of::Rule { label, .. } => label(key),
            _ => self.label.into(),
        }
    }
}

fn word(name: &str) -> &str {
    name.split(' ').next().unwrap_or(name)
}

const ESSENCE_TIERS: [&str; 7] = ["Whispering", "Muttering", "Weeping", "Wailing", "Screaming", "Shrieking", "Deafening"];
const CORRUPT_ESSENCES: [&str; 4] = ["Essence of Insanity", "Essence of Horror", "Essence of Delirium", "Essence of Hysteria"];

static POE1: [Rule; 26] = [
    ends(" Fossil", "Fossils"),
    ends(" Resonator", "Resonators"),
    ends(" Catalyst", "Catalysts"),
    ends(" Oil", "Oils"),
    ends(" Delirium Orb", "Delirium Orbs"),
    ends(" Astrolabe", "Astrolabes"),
    ends(" Thread", "Threads"),
    ends(" Enshrouding Crystal", "Enshrouding Crystals"),
    ends(" Crystallised Lifeforce", "Lifeforce"),
    ends("'s Ducat", "Ducats"),
    orbs(" Exalted Orb", "Exalted Orbs", &["Exalted Orb", "Awakener's Orb", "Orb of Dominance"]),
    orbs(" Chaos Orb", "Chaos Orbs", &["Chaos Orb"]),
    orbs(" Orb of Annulment", "Orbs of Annulment", &["Orb of Annulment"]),
    starts("Omen of ", "Omens"),
    starts("Runegraft of ", "Runegrafts"),
    starts("Allflame Ember of ", "Allflame Embers"),
    starts("Soul Core of ", "Soul Cores"),
    starts("Maven's Chisel of ", "Maven's Chisels"),
    starts("Tainted ", "Tainted currency"),
    // One tier of every essence: what a stack of them is sold beside.
    rule(
        |n| line_start(&format!("{} Essence of ", word(n))),
        |n| Some(word(n)).filter(|t| ESSENCE_TIERS.contains(t) && n[t.len()..].starts_with(" Essence of ")).map(String::from),
        |t| format!("{t} essences"),
    ),
    rule(|_| line_start("Essence of "), |n| CORRUPT_ESSENCES.contains(&n).then(|| "corrupt".into()), |_| "Corruption essences".into()),
    rule(
        |_| "Eldritch ".into(),
        |n| re!(r"^(Lesser|Greater|Grand|Exceptional) Eldritch (Ember|Ichor)$").is_match(n).then(|| "eldritch".into()),
        |_| "Eldritch currency".into(),
    ),
    // Scarabs by league mechanic: "Abyss Scarab", "Abyss Scarab of Crystals".
    rule(
        |n| line_start(&format!("{} Scarab", n.split(" Scarab").next().unwrap_or(n))),
        |n| re!(r"^[A-Z][\w' -]* Scarab( of .+)?$").is_match(n).then(|| n.split(" Scarab").next().unwrap_or(n).into()),
        |k| format!("{k} Scarabs"),
    ),
    rule(
        |_| line_start("Timeless "),
        |n| re!(r"^Timeless .+ (Splinter|Emblem)$").captures(n).map(|m| m[1].into()),
        |k| format!("Timeless {}s", k.to_lowercase()),
    ),
    starts("Tattoo of ", "Tattoos"),
    // "Honoured Tattoo of the Oak", "Loyalty Tattoo of Kaom": one family a kind.
    rule(
        |n| line_start(&format!("{} Tattoo of ", word(n))),
        |n| re!(r"^[A-Z]\w+ Tattoo of ").is_match(n).then(|| word(n).into()),
        |k| format!("{k} Tattoos"),
    ),
];

// ---- PoE 2 ----

const SPECIAL_ESSENCES: [&str; 8] = [
    "Essence of Delirium", "Essence of Horror", "Essence of Hysteria", "Essence of Insanity", "Essence of the Abyss", "Essence of the Breach", "Essence of the Sanguar",
    "Bloodbound Essence",
];
const FORGEMARKS: [&str; 17] = [
    "Crimson Iron", "Sanguine Iron", "Sovereign Iron", "Sanguar Resin", "Sanguar Oil", "Sanguar Thread", "Scarlet Hide", "Incurable Hide", "Undying Hide",
    "Vermilion Gold", "Auric Gold", "Eternal Gold", "Raw Bloodstone", "Bloodvial of Komaki", "Bloodvial of Eldra", "Bloodvial of Rithva", "Bloodvial of Sevira",
];

/// The craft an omen changes, by the word its name carries.
fn omen_craft(name: &str) -> Option<&'static str> {
    let rest = name.strip_prefix("Omen of ")?;
    let ends = |words: &[&str]| words.iter().any(|w| name.ends_with(w));
    Some(match rest {
        _ if ends(&["Exaltation"]) => "Exalted Orb",
        _ if ends(&["Coronation"]) => "Regal Orb",
        _ if ends(&["Alchemy"]) => "Orb of Alchemy",
        _ if ends(&["Annulment"]) || rest == "Light" => "Orb of Annulment",
        _ if ends(&["Erasure"]) || rest == "Whittling" || rest.starts_with("Chaotic ") => "Chaos Orb",
        "Sanctification" | "the Blessed" => "Divine Orb",
        "Chance" | "the Ancients" => "Orb of Chance",
        "Corruption" => "Vaal Orb",
        _ if ends(&["Crystallisation"]) => "Essences",
        "Putrefaction" | "Abyssal Echoes" | "the Liege" | "the Sovereign" | "the Blackblooded" => "Desecration",
        _ if ends(&["Necromancy"]) => "Desecration",
        _ => return None,
    })
}

/// "Lesser", "Greater", "Perfect" of a tiered essence.
fn essence_tier(name: &str) -> Option<&str> {
    ["Lesser", "Greater", "Perfect"].into_iter().find(|t| name.strip_prefix(t).is_some_and(|r| r.starts_with(" Essence of ")))
}

/// Distilled emotions: "Liquid Envy", "Ancient Potent Liquid Contempt".
fn emotion(name: &str) -> Option<&'static str> {
    let m = re!(r"^(Ancient )?(?:(?:Diluted|Concentrated|Potent) )?Liquid (\w+)$").captures(name).filter(|m| &m[2] != "Verisium")?;
    Some(if m.get(1).is_some() { "ancient" } else { "plain" })
}

fn tier_key(m: Option<regex::Captures>) -> Option<String> {
    m.map(|m| m.get(1).map_or("plain", |t| t.as_str()).into())
}

/// Ahead of the rules above in PoE 2.
static POE2: [Rule; 15] = [
    // On top of the list of all omens, which stays the omen's own.
    Rule {
        also: true,
        extra: &[],
        label: "",
        of: Of::Rule { needle: |_| line_start("Omen of "), key: |n| omen_craft(n).map(String::from), label: |k| format!("Omens for {k}") },
    },
    rule(
        |_| line_end(" Rune"),
        |n| tier_key(re!(r"^(?:(Lesser|Greater|Perfect) )?[A-Z][a-z]+ Rune$").captures(n)),
        |t| if t == "plain" { "Runes".into() } else { format!("{t} runes") },
    ),
    rule(
        |_| "Rune of ".into(),
        |n| tier_key(re!(r"^(?:(Greater|Ancient) )?Rune of ").captures(n)),
        |t| if t == "plain" { "Rune of… runes".into() } else { format!("{t} Rune of… runes") },
    ),
    // "Farrul's Rune of the Hunt", "Fenumus' Rune of Agony".
    rule(|_| " Rune of ".into(), |n| re!(r"^[A-Z][^']*'s? Rune of ").is_match(n).then(|| "named".into()), |_| "Named runes".into()),
    starts("Warding Rune of ", "Warding runes"),
    rule(
        // The special ones by "Essence": Bloodbound Essence has no "of".
        |n| if SPECIAL_ESSENCES.contains(&n) { "Essence".into() } else { line_start(&essence_tier(n).map_or("Essence of ".into(), |t| format!("{t} Essence of "))) },
        |n| match essence_tier(n) {
            Some(t) => Some(t.into()),
            None if SPECIAL_ESSENCES.contains(&n) => Some("special".into()),
            None => n.starts_with("Essence of ").then(|| "plain".into()),
        },
        |t| match t {
            "plain" => "Essences".into(),
            "special" => "Special essences".into(),
            _ => format!("{t} essences"),
        },
    ),
    // The gods' ones too ("Atziri's Soul Core of Alacrity").
    rule(|_| "Soul Core of ".into(), |n| n.contains("Soul Core of ").then(|| "core".into()), |_| "Soul Cores".into()),
    rule(
        |_| "Liquid ".into(),
        |n| emotion(n).map(String::from),
        |k| if k == "ancient" { "Ancient distilled emotions" } else { "Distilled emotions" }.into(),
    ),
    rule(|_| line_end(" Idol"), |n| re!(r"^[A-Z]\w+ Idol$").is_match(n).then(|| "idol".into()), |_| "Idols".into()),
    starts("Idol of ", "Idols of…"),
    rule(
        |_| line_end(" Fragment"),
        |n| re!(r"(Crisis|Calamity) Fragment$").captures(n).and_then(|_| n.rsplit(' ').nth(1).map(String::from)),
        |k| format!("{k} fragments"),
    ),
    rule(|_| line_end("Verisium"), |n| re!(r"^(?:Exceptional |Liquid )?Verisium$").is_match(n).then(|| "verisium".into()), |_| "Verisium".into()),
    rule(|_| "Breach".into(), |n| ["Breach Splinter", "Breachstone", "Breachlord Sac"].contains(&n).then(|| "breach".into()), |_| "Breach".into()),
    Rule {
        also: false,
        extra: &FORGEMARKS,
        label: "",
        of: Of::Rule {
            needle: |_| line_start("Crimson "),
            key: |n| FORGEMARKS.contains(&n).then(|| "forgemarks".into()),
            label: |_| "Forgemarks & Bloodmarks".into(),
        },
    },
    rule(
        |_| line_end(" Catalyst"),
        |n| n.ends_with(" Catalyst").then(|| if n.starts_with("Refined ") { "refined" } else { "plain" }.into()),
        |k| if k == "refined" { "Refined catalysts" } else { "Catalysts" }.into(),
    ),
];

fn rules(poe2: bool) -> impl Iterator<Item = &'static Rule> {
    POE2.iter().filter(move |_| poe2).chain(POE1.iter())
}

/// The first rule that takes a name decides its own family, for the checked
/// item and every member alike (Tainted Catalyst is a catalyst).
fn rule_of(name: &str, poe2: bool) -> Option<(&'static Rule, String)> {
    rules(poe2).filter(|r| !r.also).find_map(|r| Some((r, r.key(name)?)))
}

fn in_family(name: &str, rule: &'static Rule, key: &str, poe2: bool) -> bool {
    if rule.also {
        return rule.key(name).as_deref() == Some(key);
    }
    rule_of(name, poe2).is_some_and(|(r, k)| std::ptr::eq(r, rule) && k == key)
}

/// On the currency exchange. PoE 2's data marks none; there a bulk trade tag says it.
fn is_bulk(item: &BaseType, poe2: bool) -> bool {
    item.exchangeable == Some(true) || (poe2 && item.trade_tag.is_some())
}

pub struct Family {
    pub label: String,
    pub members: Vec<Arc<BaseType>>,
}

/// The item's families, its own first.
pub fn families_of(data: &GameData, info: &BaseType) -> Vec<Family> {
    if info.namespace != Namespace::Item {
        return vec![];
    }
    let (poe2, name) = (data.is_poe2(), info.ref_name.as_str());
    let found = rule_of(name, poe2).into_iter().chain(rules(poe2).filter(|r| r.also).filter_map(|r| Some((r, r.key(name)?))));
    let mut out = vec![];
    for (rule, key) in found {
        let mut seen: HashSet<String> = HashSet::new();
        let mut members = vec![];
        let mut add = |item: Arc<BaseType>| {
            if item.namespace == Namespace::Item && is_bulk(&item, poe2) && in_family(&item.ref_name, rule, &key, poe2) && seen.insert(item.ref_name.clone()) {
                members.push(item);
            }
        };
        data.items(&rule.needle(name), &[]).for_each(|i| add(Arc::new(i)));
        for extra in rule.extra {
            if let Some(i) = data.items_by_ref(Namespace::Item, extra).and_then(|l| l.into_iter().next()) { add(i) }
        }
        // A family of one says nothing.
        if members.len() >= 2 && seen.contains(name) {
            out.push(Family { label: rule.label(&key), members });
        }
    }
    out
}

/// Priciest first; no price goes last, by name.
pub fn family_rows(family: &Family, price_of: impl Fn(&str) -> Option<f64>) -> Vec<(Arc<BaseType>, Option<f64>)> {
    let mut rows: Vec<_> = family.members.iter().map(|i| (i.clone(), price_of(&i.ref_name))).collect();
    rows.sort_by(|a, b| b.1.unwrap_or(-1.0).total_cmp(&a.1.unwrap_or(-1.0)).then_with(|| locale_cmp(&a.0.name, &b.0.name)));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn label(name: &str, poe2: bool) -> Option<String> {
        rule_of(name, poe2).map(|(r, k)| r.label(&k))
    }

    #[test]
    fn names_go_to_the_family_todays_app_puts_them_in() {
        let one = |n| label(n, false).unwrap_or_default();
        assert_eq!(one("Pristine Fossil"), "Fossils");
        assert_eq!(one("Tainted Catalyst"), "Catalysts");
        assert_eq!(one("Tainted Chaos Orb"), "Tainted currency");
        assert_eq!(one("Deafening Essence of Greed"), "Deafening essences");
        assert_eq!(one("Essence of Horror"), "Corruption essences");
        assert_eq!(one("Abyss Scarab of Descending"), "Abyss Scarabs");
        assert_eq!(one("Timeless Eternal Empire Splinter"), "Timeless splinters");
        assert_eq!(one("Honoured Tattoo of the Oak"), "Honoured Tattoos");
        assert_eq!(label("Mirror of Kalandra", false), None);
        let two = |n| label(n, true).unwrap_or_default();
        assert_eq!(two("Greater Iron Rune"), "Greater runes");
        assert_eq!(two("Iron Rune"), "Runes");
        assert_eq!(two("Ancient Rune of Decay"), "Ancient Rune of… runes");
        assert_eq!(two("Farrul's Rune of the Hunt"), "Named runes");
        assert_eq!(two("Essence of the Abyss"), "Special essences");
        for new in ["Essence of the Sanguar", "Bloodbound Essence"] { assert_eq!(two(new), "Special essences") }
        assert_eq!(two("Potent Liquid Ire"), "Distilled emotions");
        assert_eq!(two("Liquid Verisium"), "Verisium");
        assert_eq!(two("Omen of Light"), "Omens");
        assert_eq!(omen_craft("Omen of Light"), Some("Orb of Annulment"));
        assert_eq!(omen_craft("Omen of Refreshment"), None);
    }
}
