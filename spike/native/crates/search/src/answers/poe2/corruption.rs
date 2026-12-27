//! "vaal boots", "corrupt ring", "vaal max res": what a Vaal Orb can add.
use super::*;
use super::essences::{mod_word, typed_words};
use crate::text::count;
use woke_search_rows::Tip;

/// `on`: the item classes, each with the bases' tags it needs, or none when every base can have it.
#[derive(Deserialize)]
struct Enchant { text: String, on: HashMap<String, Option<String>> }
#[derive(Default, Deserialize)]
struct Enchants { enchants: Vec<Enchant> }
impl Enchant { fn has(&self, words: &[String]) -> bool { let t = self.text.to_lowercase(); words.iter().all(|w| t.contains(w)) } }

struct Slot { id: &'static str, label: &'static str, words: &'static [&'static str], classes: &'static [&'static str] }
impl Slot { fn takes(&self, e: &Enchant) -> bool { self.classes.iter().any(|c| e.on.contains_key(*c)) } }
const fn s(id: &'static str, label: &'static str, words: &'static [&'static str], classes: &'static [&'static str]) -> Slot { Slot { id, label, words, classes } }
const SLOTS: [Slot; 27] = [
    s("helmet", "Helmet", &["helmet", "helm"], &["Helmet"]), s("body_armour", "Body Armour", &["body armour", "body", "chest"], &["Body Armour"]), s("gloves", "Gloves", &["gloves", "glove"], &["Gloves"]), s("boots", "Boots", &["boots", "boot"], &["Boots"]),
    s("shield", "Shield", &["shield", "tower shield", "crest shield", "targe"], &["Shield"]), s("buckler", "Buckler", &["buckler"], &["Buckler"]), s("focus", "Focus", &["focus"], &["Focus"]), s("amulet", "Amulet", &["amulet", "ammy", "amu"], &["Amulet"]),
    s("ring", "Ring", &["ring", "rings"], &["Ring"]), s("belt", "Belt", &["belt"], &["Belt"]), s("quiver", "Quiver", &["quiver"], &["Quiver"]), s("wand", "Wand", &["wand"], &["Wand"]), s("sceptre", "Sceptre", &["sceptre"], &["Sceptre"]), s("staff", "Staff", &["staff"], &["Staff"]),
    s("warstaff", "Quarterstaff", &["quarterstaff", "warstaff", "qstaff"], &["Warstaff"]), s("bow", "Bow", &["bow"], &["Bow"]), s("crossbow", "Crossbow", &["crossbow", "xbow"], &["Crossbow"]), s("mace", "Mace", &["mace"], &["One Hand Mace", "Two Hand Mace"]),
    s("sword", "Sword", &["sword"], &["One Hand Sword", "Two Hand Sword"]), s("axe", "Axe", &["axe"], &["One Hand Axe", "Two Hand Axe"]), s("flail", "Flail", &["flail"], &["Flail"]), s("dagger", "Dagger", &["dagger"], &["Dagger"]), s("spear", "Spear", &["spear"], &["Spear"]),
    s("claw", "Claw", &["claw"], &["Claw"]), s("talisman", "Talisman", &["talisman"], &["Talisman"]), s("trap", "Trap", &["trap"], &["TrapTool"]), s("jewel", "Jewel", &["jewel", "jewels"], &["Jewel"]),
];
/// "dex_armour" is "Evasion bases".
fn bases(tags: &str) -> String {
    tags.split(',').map(|t| match t {
        "str_armour" => "Armour bases".into(), "dex_armour" => "Evasion bases".into(), "int_armour" => "Energy Shield bases".into(), "str_dex_armour" => "Armour and Evasion bases".into(),
        "str_int_armour" => "Armour and Energy Shield bases".into(), "dex_int_armour" => "Evasion and Energy Shield bases".into(), t => t.replace('_', " "),
    }).collect::<Vec<_>>().join(" or ")
}

pub fn look_up(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let raw = typed_words(typed);
    let asks = |w: &String| matches!(&**w, "vaal" | "vaals" | "corrupt" | "corrupted" | "corruption" | "corruptions");
    if !raw.iter().any(asks) { return vec![] }
    let rest: Vec<&String> = raw.iter().filter(|w| !asks(w)).collect();
    let (mut slot, mut words, mut i) = (None::<&Slot>, vec![], 0);
    while i < rest.len() {
        let of = |w: &str| SLOTS.iter().find(|s| s.words.contains(&w));
        let two = rest.get(i + 1).and_then(|n| of(&format!("{} {n}", rest[i])));
        let word = &**rest[i];
        i += 1;
        if slot.is_none() {
            if two.is_some() { slot = two; i += 1; continue }
            slot = of(word);
            if slot.is_some() { continue }
        }
        match word { "orb" | "on" | "the" | "a" | "for" | "to" => {} "max" => words.push("maximum".into()), w => words.push(mod_word(w).to_string()) }
    }
    let (all, cx) = (w.kept(|w| w.json::<Enchants>("poe2/corruption.json")), &ask.cx);
    let all = &all.enchants;
    if all.is_empty() { return vec![] }
    if let Some(s) = slot { return vec![on_slot(s, all, &words, cx)] }
    if words.iter().map(|w| w.len()).sum::<usize>() >= 3 { return by_words(all, &words, cx).into_iter().collect() }
    let slots = SLOTS.iter().map(|s| Row::new(s.label).value(all.iter().filter(|e| s.takes(e)).count().to_string()).action(Action::search("Show", format!("vaal {}", s.words[0])))).collect();
    vec![card("poe2:corrupt:all".into(), "Vaal Orb outcomes".into(), format!("{} enchantments by slot", all.len()))
        .section(Section::line("Type a slot (\"vaal boots\", \"corrupt ring\") for its enchantments, or a mod (\"vaal max res\") for the slots that roll it."))
        .section(Section::rows(slots).label("Enchantments by slot")).section(Section::line(NOTE)).section(Section::rows(vec![bulk("Vaal Orb", cx)]))]
}
const NOTE: &str = "A Vaal Orb can add one of these as an enchantment; it can also do something else or nothing. Omen of Corruption makes sure it changes the item.";
fn card(id: String, name: String, sub: String) -> Card { Card::new(id, "Vaal Orb outcomes", name, sub, "fas fa-skull").tip(Tip::of("Vaal Orb")).action(Action::url("poe2db", "https://poe2db.tw/us/Corrupted")) }
fn on_slot(s: &Slot, all: &[Enchant], words: &[String], cx: &Cx) -> Card {
    let own: Vec<&Enchant> = all.iter().filter(|e| s.takes(e) && e.has(words)).collect();
    let (every, some): (Vec<&Enchant>, Vec<&Enchant>) = own.iter().partition(|e| s.classes.iter().all(|c| e.on.get(*c).is_some_and(|t| t.is_none())));
    let note = |e: &Enchant| s.classes.iter().filter_map(|c| Some((c, e.on.get(*c)?))).map(|(c, only)| {
        let name = (s.classes.len() > 1).then(|| c.to_string());
        name.into_iter().chain(only.as_deref().filter(|o| !o.is_empty()).map(bases)).collect::<Vec<_>>().join(": ")
    }).collect::<Vec<_>>().join(", ");
    let first = every.first().map_or(String::new(), |e| format!(" · {}", e.text));
    let mut c = card(format!("poe2:corrupt:{}:{}", s.id, words.join(" ")), format!("Vaal Orb on {}", s.label), format!("{}{first}", count(own.len(), "enchantment")));
    if !every.is_empty() { c = c.section(Section::rows(every.iter().map(|e| Row::new(&e.text)).collect())) }
    if !some.is_empty() { c = c.section(Section::rows(some.iter().map(|e| Row::new(&e.text).note(note(e))).collect()).label("On some bases")) }
    c.section(Section::line(NOTE)).section(Section::rows(vec![bulk("Vaal Orb", cx), bulk("Omen of Corruption", cx)]))
}
fn by_words(all: &[Enchant], words: &[String], cx: &Cx) -> Option<Card> {
    let hits: Vec<&Enchant> = all.iter().filter(|e| e.has(words)).collect();
    let slots = |e: &Enchant| SLOTS.iter().filter(|s| s.takes(e)).map(|s| s.label).collect::<Vec<_>>().join(", ");
    let words = words.join(" ");
    Some(card(format!("poe2:corrupt:words:{words}"), format!("Vaal Orb enchantments: {words}"), format!("{} · {}", count(hits.len(), "enchantment"), hits.first()?.text))
        .section(Section::rows(hits.iter().map(|e| Row::new(&e.text).note(slots(e))).collect())).section(Section::line(NOTE)).section(Section::rows(vec![bulk("Vaal Orb", cx)])))
}
