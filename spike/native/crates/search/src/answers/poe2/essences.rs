//! "life boots", "fire essence": the essences that add a mod, each tier's roll and price.
use super::*;
use crate::text::{count, letters_of};
use woke_search_rows::Tip;

const TIERS: [&str; 4] = ["Lesser", "Normal", "Greater", "Perfect"];
/// `on_rare`: it goes on a rare, and swaps a mod.
struct Essence { name: String, tier: &'static str, on_rare: bool, lines: Vec<(Vec<String>, String)> }
/// By family, "Essence of the Body", in the file's order.
struct Families(Vec<(String, Vec<Essence>)>);
impl Families {
    fn read(w: &World) -> Families {
        let mut out: Vec<(String, Vec<Essence>)> = vec![];
        for (name, s) in Texts::of(w).stackables.iter() {
            let Some((family, e)) = essence(name, s.text()) else { continue };
            match out.iter_mut().find(|f| f.0 == family) { Some(f) => f.1.push(e), None => out.push((family.into(), vec![e])) }
        }
        Families(out)
    }
}
/// "... guaranteed modifier Belt or Helmet: +(85-99) to maximum Life Amulet: ...".
fn essence<'a>(name: &'a str, text: &str) -> Option<(&'a str, Essence)> {
    const SLOTS: &str = "(?:One Handed Melee Weapon|Two Handed Melee Weapon|Melee Weapon|Martial Weapon|Body Armour|Crossbow|Equipment|Jewellery|Sceptre|Helmet|Shield|Amulet|Gloves|Quiver|Armour|Boots|Focus|Staff|Wand|Belt|Ring|Trap|Bow)";
    static HEAD: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(&format!("({SLOTS}(?:, {SLOTS})*(?: or {SLOTS})?): ")).expect("a fixed pattern"));
    let m = re!(r"^(Lesser |Greater |Perfect )?(Essence of .+|\S+ Essence)$").captures(name)?;
    let body = text[re!("guaranteed (?:Fractured Crafted )?modifier").find(text)?.end()..].trim();
    let heads: Vec<(usize, usize, &str)> = HEAD.captures_iter(body).filter_map(|c| { let (all, slots) = (c.get(0)?, c.get(1)?); Some((all.start(), all.end(), slots.as_str())) }).collect();
    let ends = heads.iter().skip(1).map(|h| h.0).chain([body.len()]);
    let lines: Vec<_> = heads.iter().zip(ends).map(|(h, end)| (re!(", | or ").split(h.2).map(String::from).collect(), body[h.1..end].trim().to_string())).filter(|l: &(Vec<String>, String)| !l.1.is_empty()).collect();
    if lines.is_empty() { return None }
    let tier = m.get(1).map_or("Normal", |t| t.as_str().trim());
    Some((m.get(2)?.as_str(), Essence { name: name.into(), tier: TIERS.iter().find(|t| **t == tier)?, on_rare: text.starts_with("Removes"), lines }))
}
/// Whether an essence's word for gear means the one asked for.
fn covers(slot: &str, asked: &str) -> bool {
    let all: &[&str] = match slot {
        "One Handed Melee Weapon" => &["one hand", "weapon"],
        "Two Handed Melee Weapon" => &["two hand", "weapon"],
        "Melee Weapon" => &["one hand", "two hand", "weapon"],
        "Martial Weapon" => &["one hand", "two hand", "bow", "crossbow", "trap", "weapon"],
        "Armour" => &["body armour", "helmet", "gloves", "boots", "shield"],
        "Jewellery" => &["ring", "amulet"],
        "Equipment" => &["body armour", "helmet", "gloves", "boots", "shield", "ring", "amulet", "belt", "one hand", "two hand", "bow", "crossbow", "trap", "weapon", "quiver", "focus", "wand", "staff", "sceptre"],
        s => return s.to_lowercase() == asked,
    };
    all.contains(&asked)
}
/// "armour" alone is a mod's word, not a slot.
fn slot(word: &str) -> Option<&'static str> {
    Some(match word {
        "boots" | "boot" => "boots", "gloves" | "glove" => "gloves", "helmet" | "helm" => "helmet", "body" | "chest" => "body armour", "shield" => "shield", "belt" => "belt",
        "ring" | "rings" => "ring", "amulet" | "ammy" | "amu" => "amulet", "quiver" => "quiver", "focus" => "focus", "wand" => "wand", "staff" => "staff", "sceptre" => "sceptre",
        "bow" => "bow", "crossbow" => "crossbow", "trap" | "traps" => "trap", "weapon" => "weapon",
        _ => return None,
    })
}
/// Short words players use for a mod.
pub fn mod_word(word: &str) -> &str {
    match word {
        "res" | "resist" | "resists" => "resist", "ms" => "movement speed", "as" => "attack speed", "cs" => "cast speed", "crit" => "critical", "phys" => "physical", "ele" => "elemental",
        "str" => "strength", "dex" => "dexterity", "int" => "intelligence", "es" => "energy shield", "hp" => "life", w => w,
    }
}
pub fn typed_words(typed: &str) -> Vec<String> { re!("[^a-z0-9% ]+").replace_all(&typed.to_lowercase(), " ").split_whitespace().map(String::from).collect() }

struct Asked { slot: Option<&'static str>, words: Vec<String>, named: bool }
fn asked(typed: &str) -> Asked {
    let raw = typed_words(typed);
    let mut out = Asked { slot: None, words: vec![], named: raw.iter().any(|w| w == "essence" || w == "essences") };
    let mut i = 0;
    while i < raw.len() {
        let (word, next) = (&*raw[i], raw.get(i + 1).map_or("", |w| w));
        i += 1;
        if let Some(s) = match (word, next) { ("body", "armour") => Some("body armour"), ("one", "hand") => Some("one hand"), ("two", "hand") => Some("two hand"), _ => None } { out.slot = Some(s); i += 1; continue }
        if out.slot.is_none() && let Some(s) = slot(word) { out.slot = Some(s); continue }
        if matches!(word, "essence" | "essences" | "of" | "the" | "on" | "for" | "with" | "a" | "an" | "to" | "craft") { continue }
        out.words.push(if word == "ias" { "attack speed" } else { mod_word(word) }.into());
    }
    out
}

pub fn look_up(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let cx = &ask.cx;
    if letters_of(typed) < 4 { return vec![] }
    // One by its name: its family's card, every slot.
    let q = typed.trim().to_lowercase();
    let name = re!(r"^(lesser|greater|perfect)\s+").replace(&q, "");
    let by_name = re!(r"^essence of\s+\S|^\S+ essence$").is_match(&name);
    let a = asked(typed);
    // A mod, or "essence" with a slot; a slot alone is a search for items.
    let by_mod = if a.words.is_empty() { a.named && a.slot.is_some() } else { a.named || a.words.iter().map(|w| w.len()).sum::<usize>() >= 3 };
    if !by_name && !by_mod { return vec![] }
    let all = w.kept(Families::read);
    if by_name {
        let mut hits = all.0.iter().filter(|f| f.0.to_lowercase().starts_with(&*name)).peekable();
        if hits.peek().is_some() { return hits.take(4).filter_map(|f| card(w, f, None, &[], cx)).collect() }
    }
    if !by_mod { return vec![] }
    let mut cards: Vec<Card> = all.0.iter().filter_map(|f| card(w, f, a.slot, &a.words, cx)).collect();
    // By its cheapest tier.
    let least = |c: &Card| c.sections[0].rows.iter().filter_map(|r| r.chaos).fold(f64::INFINITY, f64::min);
    cards.sort_by(|a, b| least(a).total_cmp(&least(b)).then_with(|| locale_cmp(&a.name, &b.name)));
    cards.truncate(if a.words.is_empty() { 12 } else { 4 });
    cards
}
fn slot_label(slot: &str) -> String {
    match slot { "one hand" => "One Handed Weapon".into(), "two hand" => "Two Handed Weapon".into(), s => s.split(' ').map(woke_base::text::capital).collect::<Vec<_>>().join(" ") }
}
fn card(w: &World, (family, list): &(String, Vec<Essence>), slot: Option<&str>, words: &[String], cx: &Cx) -> Option<Card> {
    let has = |l: &(Vec<String>, String)| { let t = l.1.to_lowercase(); words.iter().all(|w| t.contains(w)) };
    let shown: Vec<(&Essence, &str)> = TIERS.iter().filter_map(|t| {
        let e = list.iter().find(|e| e.tier == *t)?;
        // The slot's own line; without one, the line that has the words.
        let line = match slot { Some(s) => e.lines.iter().find(|l| l.0.iter().any(|x| covers(x, s)))?, None => e.lines.iter().find(|l| has(l)).unwrap_or(&e.lines[0]) };
        has(line).then_some((e, &*line.1))
    }).collect();
    let ((first, _), (_, last)) = (shown.first()?, shown.last()?);
    let on_rare: Vec<&str> = shown.iter().filter(|s| s.0.on_rare).map(|s| &*s.0.name).collect();
    let mut text = vec![];
    if shown.len() > on_rare.len() { text.push("On a magic item: makes it rare with this mod.".into()) }
    if !on_rare.is_empty() { text.push(format!("{}: on a rare item, swaps a random mod for this one.", on_rare.join(", "))) }
    let icon = w.data.items_by_ref(Namespace::Item, &first.name).and_then(|l| Some(l.first()?.icon.clone())).unwrap_or("fas fa-flask".into());
    Some(Card::new(format!("poe2:essence:{family}:{}", slot.unwrap_or("")), "Essences", slot.map_or(family.clone(), |s| format!("{family} on {}", slot_label(s))), format!("{last} · {}", count(shown.len(), "tier")), icon)
        .tip(Tip::of(&first.name)).section(Section::rows(shown.iter().map(|(e, line)| bulk(&e.name, cx).note(*line)).collect())).section(Section::text(text)).action(Action::stash("Find essences in stash", "Essence")))
}
