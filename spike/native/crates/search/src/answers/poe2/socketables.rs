//! "soul cores", "runes for boots", "boots life": what goes in a socket, by kind and by slot.
use super::*;
use super::items::{ARMOUR, MARTIAL, augments};
use crate::answers::gear::is_web;
use crate::text::{letters_of, plain};

#[derive(Clone, Copy, PartialEq)]
enum Kind { Rune, Core, Idol, Legacy, Eye, Other, All }
impl Kind {
    /// By the data's tags: not every name says it. A Legacy is tagged a rune.
    fn of(name: &str, tags: &[String]) -> Kind {
        let tag = |t: &str| tags.iter().any(|x| x == t);
        if name.starts_with("Legacy of ") { Kind::Legacy } else if tags.iter().any(|t| t.starts_with("soul_core")) { Kind::Core } else if tag("rune") { Kind::Rune } else if tag("idol") { Kind::Idol } else if tag("abyssal_eye") { Kind::Eye }
        else if name.contains("Soul Core") { Kind::Core } else if re!(r"\bRune\b").is_match(name) { Kind::Rune } else if re!(r"\bIdol\b").is_match(name) { Kind::Idol } else { Kind::Other }
    }
    /// Its id, its heading and what finds it in the stash.
    fn words(self) -> (&'static str, &'static str, Option<&'static str>) {
        match self {
            Kind::Rune => ("rune", "Runes", Some("Rune")), Kind::Core => ("core", "Soul cores", Some("Soul Core")), Kind::Idol => ("idol", "Idols", Some("Idol")), Kind::Legacy => ("legacy", "Legacies", Some("Legacy of")),
            Kind::Eye => ("eye", "Abyssal eyes", Some("Rune")), Kind::Other => ("other", "Other socketables", None), Kind::All => ("all", "Socketables", None),
        }
    }
}
/// The words for each, the longer first.
const KINDS: [(Kind, &[&str]); 6] = [
    (Kind::Rune, &["runes", "rune"]), (Kind::Core, &["soul cores", "soul core", "cores", "core"]), (Kind::Idol, &["idols", "idol"]), (Kind::Legacy, &["legacies", "legacy"]),
    (Kind::Eye, &["abyssal eyes", "abyssal eye", "eyes"]), (Kind::All, &["socketables", "socketable", "augments", "sockets", "augment"]),
];
struct Slot { label: &'static str, words: &'static [&'static str], classes: &'static [&'static str] }
const fn s(label: &'static str, words: &'static [&'static str], classes: &'static [&'static str]) -> Slot { Slot { label, words, classes } }
const SLOTS: [Slot; 20] = [
    s("Helmets", &["helmet", "helmets", "helm"], &["Helmet"]), s("Body armours", &["body", "chest"], &["Body Armour"]), s("Boots", &["boots", "boot"], &["Boots"]), s("Gloves", &["gloves", "glove"], &["Gloves"]),
    s("Shields", &["shield", "shields"], &["Shield"]), s("Bucklers", &["buckler", "bucklers"], &["Buckler"]), s("Foci", &["focus", "foci"], &["Focus"]), s("Armour", &["armour", "armor"], &ARMOUR),
    s("Martial weapons", &["weapon", "weapons", "martial"], &MARTIAL), s("Bows", &["bow", "bows"], &["Bow"]), s("Crossbows", &["crossbow", "crossbows"], &["Crossbow"]), s("Spears", &["spear", "spears"], &["Spear"]),
    s("Quarterstaves", &["quarterstaff", "quarterstaves", "warstaff"], &["Warstaff"]), s("Maces", &["mace", "maces"], &["One Hand Mace", "Two Hand Mace"]), s("Swords", &["sword", "swords"], &["One Hand Sword", "Two Hand Sword"]),
    s("Axes", &["axe", "axes"], &["One Hand Axe", "Two Hand Axe"]), s("Talismans", &["talisman", "talismans"], &["Talisman"]), s("Staves", &["staff", "staves"], &["Staff"]), s("Wands", &["wand", "wands"], &["Wand"]), s("Sceptres", &["sceptre", "sceptres", "scepter"], &["Sceptre"]),
];

struct Socketable { name: String, icon: String, kind: Kind, /** What it gives, and the classes it gives it in. */ lines: Vec<(Vec<String>, String)> }
struct All(Vec<Socketable>);
impl All {
    fn read(w: &World) -> All {
        let mut out: Vec<Socketable> = vec![];
        for i in w.data.items("\"category\":\"SoulCore\"", &[]) {
            if i.craftable.as_ref().is_none_or(|c| c.category.as_str() != "SoulCore") { continue }
            let n = out.iter().position(|s| s.name == i.name).unwrap_or(out.len());
            if n == out.len() { out.push(Socketable { kind: Kind::of(&i.name, i.tags.as_deref().unwrap_or_default()), name: i.name, icon: i.icon, lines: vec![] }) }
            for (classes, line) in augments(i.augment.as_deref().unwrap_or_default()) {
                match out[n].lines.iter_mut().find(|l| l.1 == line) { Some(l) => l.0.extend(classes.iter().cloned()), None => out[n].lines.push((classes.to_vec(), line)) }
            }
        }
        All(out)
    }
}

/// The kind and the slot named, and the words left.
fn asked(typed: &str) -> (Option<Kind>, Option<&'static Slot>, Vec<String>) {
    let mut q = format!(" {} ", plain(typed));
    let mut kind = None;
    for (k, words) in KINDS {
        for w in words {
            let w = format!(" {w} ");
            if q.contains(&w) { kind = kind.or(Some(k)); q = q.replacen(&w, " ", 1) }
        }
    }
    // "energy shield" is a stat, not a shield.
    let q = re!(" body armou?rs? ").replace_all(&q, " body ").replace(" energy shield ", " energy_shield ");
    let words: Vec<&str> = q.split(' ').filter(|w| !w.is_empty()).collect();
    // "armour boots" is boots with armour on.
    let named: Vec<&Slot> = words.iter().filter_map(|w| SLOTS.iter().find(|s| s.words.contains(w))).collect();
    let slot = named.iter().find(|s| s.label != "Armour").or(named.first()).copied();
    let own = slot.and_then(|s| words.iter().position(|w| s.words.contains(w)));
    let rest = words.iter().enumerate().filter(|(i, w)| Some(*i) != own && !matches!(**w, "for" | "in" | "on" | "to" | "the" | "my" | "best" | "one" | "two" | "hand" | "handed")).map(|w| w.1.replacen('_', " ", 1)).collect();
    (kind, slot, rest)
}
pub fn look_up(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    // "unique crossbow" is the uniques'.
    if letters_of(typed) < 4 || re!(r"(?i)(^|\s)uniques?(\s|$)").is_match(typed) { return vec![] }
    match asked(typed) {
        // A slot alone is a search for items, and a stat of two letters says nothing yet.
        (kind, Some(slot), rest) if (kind.is_some() || !rest.is_empty()) && !rest.iter().any(|w| w.encode_utf16().count() < 3) => in_slot(&w.kept(All::read), slot, kind, &rest, &ask.cx).into_iter().collect(),
        (Some(kind), None, rest) if rest.is_empty() => vec![of_kind(&w.kept(All::read), kind, &ask.cx)],
        _ => vec![],
    }
}
const MOST: usize = 25;
fn picture<'a>(mut list: impl Iterator<Item = &'a Socketable>) -> &'a str { list.find(|s| is_web(&s.icon)).map_or("fas fa-circle-dot", |s| &s.icon) }
fn more(n: usize, how: &str) -> Option<Section> { (n > MOST).then(|| Section::line(format!("And {} more: {how} to narrow.", n - MOST))) }
fn of_kind(all: &All, kind: Kind, cx: &Cx) -> Card {
    let mut mine: Vec<&Socketable> = all.0.iter().filter(|s| kind == Kind::All || s.kind == kind).collect();
    mine.sort_by(|a, b| dearest(cx, &a.name, &b.name));
    let (id, label, stash) = kind.words();
    Card::new(format!("poe2:socketables:{id}"), "Socketables", label, format!("{} · priciest first", mine.len()), picture(mine.iter().copied()))
        .section(Section::line("Type a slot with it (\"boots runes\") for what each gives there, or a slot and a stat (\"boots life\")."))
        .section(Section::rows(mine.iter().take(MOST).map(|s| bulk(&s.name, cx)).collect())).sections(more(mine.len(), "type a name or a slot")).actions(stash.map(|s| Action::stash("Find in stash", s)))
}
fn in_slot(all: &All, slot: &Slot, kind: Option<Kind>, rest: &[String], cx: &Cx) -> Option<Card> {
    let gives = |s: &Socketable| s.lines.iter().filter(|(on, l)| { let l = l.to_lowercase(); on.iter().any(|c| slot.classes.contains(&&**c)) && rest.iter().all(|w| l.contains(w)) }).map(|l| l.1.clone()).collect::<Vec<_>>();
    let mut hits: Vec<(&Socketable, Vec<String>)> = all.0.iter().filter(|s| kind.is_none_or(|k| k == Kind::All || k == s.kind)).map(|s| (s, gives(s))).filter(|h| !h.1.is_empty()).collect();
    if hits.is_empty() { return None }
    hits.sort_by(|a, b| dearest(cx, &a.0.name, &b.0.name));
    let shown = &hits[..hits.len().min(MOST)];
    let (low, rest) = (slot.label.to_lowercase(), rest.join(" "));
    let name = format!("{} for {low}{}", kind.unwrap_or(Kind::All).words().1, if rest.is_empty() { String::new() } else { format!(": {rest}") });
    Some(Card::new(format!("poe2:socketables:{}:{}:{rest}", slot.label, kind.map_or("", |k| k.words().0)), "Socketables", name, format!("{} · priciest first", hits.len()), picture(shown.iter().map(|h| h.0)))
        .section(Section::rows(shown.iter().map(|h| bulk(&h.0.name, cx)).collect())).section(Section::text(shown.iter().map(|h| format!("{}: {}", h.0.name, h.1.join("; "))).collect()).label(format!("In {low}"))).sections(more(hits.len(), "add a word")))
}
