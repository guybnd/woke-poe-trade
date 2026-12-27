//! Mod text split for colour: numbers bright, and the words that say what a line is
//! about (damage types, resistances, life, mana, speed, crit) in their own.
use crate::text::re;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone { Number, Range, Physical, Fire, Cold, Lightning, Chaos, Elemental, Life, Mana, Shield, Defence, Speed, Crit, Attribute, Rarity }
fn tone(word: &str) -> Tone {
    match word {
        "Physical" => Tone::Physical, "Fire" => Tone::Fire, "Cold" => Tone::Cold, "Lightning" => Tone::Lightning, "Chaos" => Tone::Chaos,
        "all Elemental Resistances" | "Elemental Damage" | "Elemental" => Tone::Elemental,
        "maximum Life" | "Life" => Tone::Life, "maximum Mana" | "Mana" => Tone::Mana, "maximum Energy Shield" | "Energy Shield" => Tone::Shield,
        "Armour" | "Evasion Rating" | "Evasion" => Tone::Defence, "Attack Speed" | "Cast Speed" | "Movement Speed" => Tone::Speed,
        "Strength" | "Dexterity" | "Intelligence" | "all Attributes" => Tone::Attribute, "Rarity of Items found" => Tone::Rarity,
        _ => Tone::Crit,
    }
}

/// The text in pieces, each with its tone. "10(6-10)%" is "10%" and " (6–10)".
pub fn text_parts(text: &str) -> Vec<(String, Option<Tone>)> {
    let words = re!(r"([+-]?[0-9][0-9,]*(?:\.[0-9]+)?)\((-?[0-9.]+)-(-?[0-9.]+)\)(%?)|([+-]?\(?-?[0-9][0-9,]*(?:\.[0-9]+)?(?:--?[0-9]+(?:\.[0-9]+)?\))?%?)|(all Elemental Resistances|Elemental Damage|maximum Energy Shield|Energy Shield|maximum Life|maximum Mana|Evasion Rating|Attack Speed|Cast Speed|Movement Speed|Critical (?:Hit|Strike) (?:Chance|Multiplier)|Critical Damage Bonus|Rarity of Items found|all Attributes|Physical|Fire|Cold|Lightning|Chaos|Elemental|Life|Mana|Armour|Evasion|Strength|Dexterity|Intelligence)");
    let mut out = vec![];
    let mut at = 0;
    for c in words.captures_iter(text) {
        let m = c.get(0).expect("the whole");
        if m.start() > at { out.push((text[at..m.start()].to_owned(), None)) }
        if let Some(v) = c.get(1) {
            out.push((format!("{}{}", v.as_str(), &c[4]), Some(Tone::Number)));
            out.push((format!(" ({}–{})", &c[2], &c[3]), Some(Tone::Range)));
        } else if let Some(v) = c.get(5) { out.push((v.as_str().to_owned(), Some(Tone::Number))) } else { out.push((c[6].to_owned(), (&c[6] != "Fire" || !woke_price::look::text::fires(&text[m.end()..])).then(|| tone(&c[6])))) }
        at = m.end();
    }
    if at < text.len() || out.is_empty() { out.push((text[at..].to_owned(), None)) }
    out
}

/// PoE 2 radius jewels (Time-Lost) repeat "Notable Passive Skills in Radius also grant" on every
/// mod. The lists show a short tag instead, so the part that differs leads.
pub fn radius_split(text: &str) -> Option<(&'static str, &str)> {
    ["Notable", "Small"].into_iter().find_map(|k| Some((k, text.strip_prefix(k)?.strip_prefix(" Passive Skills in Radius also grant ").filter(|r| !r.is_empty())?)))
}
