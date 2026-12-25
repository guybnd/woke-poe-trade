//! PoE 1's uniques by their mods: "item rarity" lists every unique with a line
//! that has it, Foulborn mods and Vestigial implicits too.
use crate::found::{Entry, Section, What};
use crate::groups::MODS;
use crate::items::{Corrupted, LIMIT, Stock, price_row};
use crate::text::{all_start, mod_words, norm, plain_mod_words, words};
use crate::world::World;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use woke_core::data::Namespace;
use woke_net::related::locale_cmp;
use woke_net::related::tips::UniqueTip;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind { Implicit, Explicit, Foulborn, Vestigial }

/// The line a unique was found by, in pieces, the typed words lit. `pool`: it can roll it.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark { pub line: String, pub parts: Vec<(String, bool)>, pub kind: Kind, pub pool: bool }

/// `text`: the line as `norm` gives it. `slot`: the unique's item class.
struct Line { unique: Arc<str>, line: Box<str>, text: Box<str>, kind: Kind, pool: bool, slot: Option<&'static str> }
pub struct Index(Vec<Line>);

/// "[Keyword|Shown]" and "[Keyword]" are links in the data, plain words in the game.
pub fn plain_line(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(at) = rest.find('[') {
        let Some(end) = rest[at..].find(']').map(|e| at + e) else { break };
        out.push_str(&rest[..at]);
        let inside = &rest[at + 1..end];
        out.push_str(inside.split_once('|').map_or(inside, |s| s.1));
        rest = &rest[end + 1..];
    }
    out + rest
}

const WEAPONS: [&str; 14] = ["Claw", "Bow", "Sceptre", "Wand", "Staff", "Warstaff", "Dagger", "Rune Dagger", "One-Handed Axe", "Two-Handed Axe", "One-Handed Mace", "Two-Handed Mace", "One-Handed Sword", "Two-Handed Sword"];
/// Words that name a kind of item, the classes they keep, and how the heading says it.
const SLOTS: [(&[&str], &[&str], &str); 21] = [
    (&["helm", "helms", "helmet", "helmets", "hat"], &["Helmet"], "Helmets"), (&["glove", "gloves"], &["Gloves"], "Gloves"), (&["boot", "boots"], &["Boots"], "Boots"),
    (&["body", "chest", "chests"], &["Body Armour"], "Body armours"), (&["belt", "belts"], &["Belt"], "Belts"), (&["ring", "rings"], &["Ring"], "Rings"),
    (&["amulet", "amulets", "ammy", "amu"], &["Amulet"], "Amulets"), (&["shield", "shields"], &["Shield"], "Shields"), (&["quiver", "quivers"], &["Quiver"], "Quivers"),
    (&["jewel", "jewels"], &["Jewel", "Abyss Jewel", "Cluster Jewel"], "Jewels"), (&["flask", "flasks"], &["Flask"], "Flasks"),
    (&["sword", "swords"], &["One-Handed Sword", "Two-Handed Sword"], "Swords"), (&["axe", "axes"], &["One-Handed Axe", "Two-Handed Axe"], "Axes"),
    (&["mace", "maces"], &["One-Handed Mace", "Two-Handed Mace"], "Maces"), (&["bow", "bows"], &["Bow"], "Bows"), (&["wand", "wands"], &["Wand"], "Wands"),
    (&["staff", "staves", "staffs"], &["Staff", "Warstaff"], "Staves"), (&["claw", "claws"], &["Claw"], "Claws"), (&["dagger", "daggers"], &["Dagger", "Rune Dagger"], "Daggers"),
    (&["sceptre", "sceptres", "scepter"], &["Sceptre"], "Sceptres"), (&["weapon", "weapons"], &WEAPONS, "Weapons"),
];
const KINDS: [(&str, Kind, &str); 4] = [("vestigial", Kind::Vestigial, "Vestigial"), ("foulborn", Kind::Foulborn, "Foulborn"), ("implicit", Kind::Implicit, "Implicit"), ("explicit", Kind::Explicit, "Explicit")];
/// Short names players type, as the words they stand for.
const SHORT: [(&str, &[&str], &str); 12] = [
    ("iir", &["item", "rarity"], "Item Rarity"), ("iiq", &["item", "quantity"], "Item Quantity"), ("ms", &["movement", "speed"], "Movement Speed"),
    ("es", &["energy", "shield"], "Energy Shield"), ("aoe", &["area"], "Area of Effect"), ("cdr", &["cooldown", "recovery"], "Cooldown Recovery"),
    ("dot", &["damage", "over", "time"], "Damage over Time"), ("ias", &["attack", "speed"], "Attack Speed"), ("ci", &["chaos", "inoculation"], "Chaos Inoculation"),
    ("eb", &["eldritch", "battery"], "Eldritch Battery"), ("mom", &["mind", "over", "matter"], "Mind Over Matter"), ("rt", &["resolute", "technique"], "Resolute Technique"),
];
fn short(w: &str) -> Option<&'static (&'static str, &'static [&'static str], &'static str)> { SHORT.iter().find(|s| s.0 == w) }
fn class(name: &str) -> Option<&'static str> { SLOTS.iter().flat_map(|s| s.1).copied().find(|c| *c == name) }

impl Index {
    pub fn read(w: &World) -> Index {
        // Past these the data lists a pool to roll from, not one item's mods.
        const IMPLICITS: usize = 4;
        const EXPLICITS: usize = 12;
        let uniques: HashMap<String, UniqueTip> = w.json("tips/uniques.json");
        let vestigial: HashMap<String, Vec<Vec<String>>> = w.json("tips/vestigial.json");
        let mut slots: HashMap<String, Option<&'static str>> = HashMap::new();
        let mut slot = |unique: &str| {
            let base = uniques.get(unique).map(|u| &u.b).filter(|b| !b.is_empty()).or_else(|| Some(&uniques.get(unique.strip_prefix("Foulborn ")?)?.b)).filter(|b| !b.is_empty())?;
            if let Some(s) = slots.get(base) { return *s }
            let of = w.data.items_by_ref(Namespace::Item, base).and_then(|l| class(l.first()?.craftable.as_ref()?.category.as_str()));
            slots.insert(base.clone(), of);
            of
        };
        let mut out = vec![];
        let mut add = |unique: &str, lines: &mut dyn Iterator<Item = (&String, Kind, bool)>, slot: Option<&'static str>| {
            let (mut seen, name): (HashSet<Box<str>>, Arc<str>) = (HashSet::new(), unique.into());
            for (raw, kind, pool) in lines {
                let line: Box<str> = plain_line(raw).into();
                if seen.insert(line.clone()) { out.push(Line { unique: name.clone(), text: norm(&line).into(), line, kind, pool, slot }) }
            }
        };
        for (name, tip) in &uniques {
            // A Foulborn copy repeats its unique's lines: only its own mods are new.
            let foul = name.starts_with("Foulborn ");
            let mut lines = tip.v.iter().flat_map(|v| {
                let pool = v.i.len() > IMPLICITS || v.e.len() > EXPLICITS;
                let own = [(&v.i, Kind::Implicit), (&v.e, Kind::Explicit)].into_iter().filter(move |_| !foul).chain([(&v.m, Kind::Foulborn)]);
                own.flat_map(move |(l, k)| l.iter().map(move |l| (l, k, pool)))
            });
            add(name, &mut lines, slot(name));
        }
        for (name, mods) in &vestigial { add(name, &mut mods.iter().flatten().map(|l| (l, Kind::Vestigial, false)), slot(name)) }
        Index(out)
    }

    /// What each unique has, not what it can roll: its name and a line.
    pub fn own_lines(&self) -> impl Iterator<Item = (&str, &str)> { self.0.iter().filter(|l| !l.pool).map(|l| (&*l.unique, &*l.line)) }

    /// Whether some mod has the two words side by side: in "energy shield" the
    /// second is no kind of item. A "<...>" line is a note, not a mod.
    fn pair(&self, a: &str, b: &str) -> bool {
        self.0.iter().filter(|l| l.text.contains(b) && !l.line.starts_with('<')).any(|l| words(&l.text).zip(words(&l.text).skip(1)).any(|p| p == (a, b)))
    }

    /// The words with those taken out that say which lines to keep; none without any.
    fn filtered(&self, raw: &[String]) -> Option<Reading> {
        let mut out = Reading::default();
        for (i, w) in raw.iter().enumerate() {
            if let Some(s) = short(w) {
                out.words.extend(s.1.iter().map(|w| w.to_string()));
                out.notes.push(s.2);
                continue;
            }
            let next = raw.get(i + 1);
            let kind = (w.len() >= 6).then(|| KINDS.iter().find(|k| k.0.starts_with(w.as_str()))).flatten();
            let can = |w: &str| matches!(w, "roll" | "rolls" | "pool");
            let slot = SLOTS.iter().find(|s| s.0.contains(&w.as_str()));
            let filters = kind.is_some() || slot.is_some() || can(w) || (w == "can" && next.is_some_and(|n| can(n)));
            if !filters || (i > 0 && self.pair(&raw[i - 1], w)) || next.is_some_and(|n| self.pair(w, n)) { out.words.push(w.clone()) }
            else if let Some(k) = kind { out.kinds.push(k.1); out.notes.push(k.2) }
            else if can(w) { out.pool = true; out.notes.push("Can roll") }
            else if let Some(s) = slot { out.slots.extend(s.1); out.slot_words.push(w.clone()); out.notes.push(s.2) }
        }
        (!out.notes.is_empty()).then_some(out)
    }

    /// A line a unique: its own mods before its Vestigial one, a pool's last, the
    /// words in the order typed before words anywhere.
    fn run(&self, r: &Reading, least: Option<f64>) -> HashMap<&str, Hit<'_>> {
        let filters = !r.kinds.is_empty() || r.pool;
        let mut best: HashMap<&str, Hit> = HashMap::new();
        if r.words.is_empty() && !filters && r.slots.is_empty() { return best }
        let phrase = r.words.join(" ");
        for l in &self.0 {
            if filters && !(r.kinds.contains(&l.kind) || (r.pool && l.pool)) { continue }
            let of = || words(&l.text).collect::<Vec<_>>();
            if !r.slots.is_empty() && !l.slot.is_some_and(|s| r.slots.contains(&s)) && !all_start(&of(), &r.slot_words) { continue }
            if !r.words.iter().all(|w| l.text.contains(w.as_str())) || !all_start(&of(), &r.words) { continue }
            if least.is_some_and(|n| most(&l.line).is_none_or(|m| m < n)) { continue }
            let hit = Hit { line: l, rank: if !r.words.is_empty() && l.text.contains(&phrase) { 0 } else { 1 } };
            if best.get(&*l.unique).is_none_or(|had| hit.order() < had.order()) { best.insert(&l.unique, hit); }
        }
        best
    }

    /// Words that filter and short names first; when that finds nothing, every
    /// word as mod text. A number is a least roll.
    fn find(&self, typed: &str) -> (HashMap<&str, Hit<'_>>, Reading) {
        let mut raw = mod_words(typed);
        if raw.is_empty() {
            // "iir", "es": too short, but short names.
            raw = plain_mod_words(typed);
            if !raw.iter().all(|w| short(w).is_some()) { raw.clear() }
        }
        if raw.is_empty() { return Default::default() }
        let least = least(typed);
        if let Some(r) = self.filtered(&raw) {
            let hits = self.run(&r, least);
            if !hits.is_empty() { return (hits, r) }
        }
        let r = Reading { words: raw, ..Reading::default() };
        (self.run(&r, least), r)
    }
}
/// `slot_words`: as typed. A line with the word itself counts too, so "bow
/// damage" keeps "Damage with Bow Attacks" on a quiver.
#[derive(Default)]
struct Reading { words: Vec<String>, kinds: Vec<Kind>, pool: bool, slots: Vec<&'static str>, slot_words: Vec<String>, notes: Vec<&'static str> }
struct Hit<'a> { line: &'a Line, rank: u8 }
impl Hit<'_> {
    fn order(&self) -> u8 { self.line.pool as u8 * 4 + (self.line.kind == Kind::Vestigial) as u8 * 2 + self.rank }
    fn mark(&self, words: &[String]) -> Mark { Mark { line: self.line.line.to_string(), parts: lit(&self.line.line, words), kind: self.line.kind, pool: self.line.pool } }
}

/// The number typed: "rarity 50".
fn least(typed: &str) -> Option<f64> { re!(r"(?:^|[\s,;])\+?(\d+(?:\.\d+)?)%?(?:[\s.,;]|$)").captures(typed)?[1].parse().ok() }
/// The most a line can roll: the top of its largest range, else its first number.
fn most(line: &str) -> Option<f64> {
    let n = |s: &str| s.parse::<f64>().ok();
    let tops = re!(r"\((-?[\d.]+)-(-?[\d.]+)\)").captures_iter(line).filter_map(|c| Some(n(&c[1])?.max(n(&c[2])?))).reduce(f64::max);
    tops.or_else(|| n(re!(r"-?\d+(?:\.\d+)?").find(line)?.as_str()))
}

/// The line in pieces, the start of each word that was typed lit.
pub fn lit(line: &str, typed: &[String]) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = vec![];
    let mut add = |text: &str, on: bool| match out.last_mut() {
        _ if text.is_empty() => {}
        Some(l) if l.1 == on => l.0.push_str(text),
        _ => out.push((text.into(), on)),
    };
    let in_word = |c: char| c.is_alphanumeric() || matches!(c, '\'' | '’');
    let mut rest = line;
    while !rest.is_empty() {
        let gap = rest.find(in_word).unwrap_or(rest.len());
        add(&rest[..gap], false);
        rest = &rest[gap..];
        let word = &rest[..rest.find(|c| !in_word(c)).unwrap_or(rest.len())];
        rest = &rest[word.len()..];
        let plain = norm(word);
        let Some(hit) = typed.iter().find(|t| !word.is_empty() && plain.starts_with(t.as_str())) else { add(word, false); continue };
        // Without its accents or apostrophes a word is shorter: then all of it.
        let cut = word.char_indices().nth(hit.chars().count()).map_or(word.len(), |c| c.0);
        let cut = if norm(&word[..cut]) == *hit { cut } else { word.len() };
        add(&word[..cut], true);
        add(&word[cut..], false);
    }
    out
}

/// Priced uniques first, the closest match then the dearest, then those without
/// a price. Those in `listed` are above already.
pub fn section(w: &World, stock: &Stock, take: Corrupted, typed: &str, listed: &HashSet<String>) -> Section {
    if w.poe2 { return Section::default() }
    let index = w.kept(Index::read);
    let (hits, reading) = index.find(typed);
    let rank = |h: &Hit| h.rank + h.line.pool as u8 * 2;
    let priced = stock.find(take, usize::MAX, |g| if crate::items::is_unique(&g.kind) { hits.get(&*g.name).map(rank) } else { None });
    let mut entries: Vec<Entry> = priced.into_iter().filter(|g| !listed.contains(&g.key())).map(|g| {
        let mark = hits[&*g.name].mark(&reading.words);
        Entry { sub: mark.line.clone(), mark: Some(mark), ..price_row(g) }
    }).collect();
    let mut rest: Vec<_> = hits.iter().filter(|h| !stock.uniques.contains(*h.0)).collect();
    rest.sort_by(|a, b| a.1.rank.cmp(&b.1.rank).then_with(|| locale_cmp(a.0, b.0)));
    for (name, hit) in rest {
        let Some(t) = w.things().unique(name).filter(|t| !listed.contains(&format!("i:UNIQUE:{}", t.name))) else { continue };
        let mark = hit.mark(&reading.words);
        entries.push(Entry { mark: Some(mark.clone()), ..Entry::new(format!("m:UNIQUE:{}", t.name), &*t.name, mark.line, What::Item(t.clone())) });
    }
    let capped = entries.len() > LIMIT;
    entries.truncate(LIMIT);
    Section { label: MODS.into(), entries, capped, note: (!reading.notes.is_empty()).then(|| reading.notes.join(" · ")) }
}
