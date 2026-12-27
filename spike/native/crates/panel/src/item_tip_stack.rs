//! The tooltip of what is no gear and has no mods: currency, essences, runes, cards, fragments, beasts. The page's
//! poe2StackableTip and itemTip, with what gear-groups.ts and gear-focus.ts make of the slots a text names: a row for
//! each with its base's picture, and the ones of the item in the Craft window first and lit.
use super::text::*;
use super::{Block, Head, ItemTip, Look, MIN, data_file, keywords, named::Priced};
use crate::cards::markup_in;
use crate::files::Stackable;
use super::list::{self, List};
use crate::name_facts::Line;
use crate::tables::Table;
use gpui::{AnyView, App, Div, Rgba, Window, div, prelude::*, px};
use std::collections::HashMap;
use std::rc::Rc;
use woke_core::{GameData, Namespace};
use woke_net::prices::cards::CardText;
use woke_net::table::tip::TipItem;
use woke_ui::theme::*;
use woke_ui::widgets::item_picture;

/// As wide as the page's gets.
const MAX: f32 = 432.;

/// Whether what an essence forces is a prefix or a suffix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side { Prefix, Suffix, Either }
impl Side {
    pub fn of(word: &str) -> Option<Side> { match word { "P" => Some(Side::Prefix), "S" => Some(Side::Suffix), _ => None } }
    fn word(self) -> &'static str { match self { Side::Prefix => "Prefix", Side::Suffix => "Suffix", Side::Either => "Prefix or Suffix" } }
}
/// What it does on some kinds of gear. `lit`: one of them is the item being crafted.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Slot { pub on: Vec<String>, pub text: String, pub side: Option<Side>, pub lit: bool, /** Another colour than a mod's. */ pub ink: Option<Rgba> }
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Part { Lines(Vec<Line>), /** In the game's slanted hand. */ Help(String), Slots(Vec<Slot>), /** The next goes on from the one before: no line between them. */ On }

// ---- the slots a text names ----

/// Each kind of gear PoE 2's texts name, and a starter base for its picture.
const ART2: [(&str, &str); 47] = [
    ("One Handed Melee Weapon", "Cutlass"), ("Two Handed Melee Weapon", "Jagged Greataxe"), ("Martial Weapon", "Wooden Club"), ("Melee Weapon", "Cutlass"),
    ("Caster Weapon", "Withered Wand"), ("One Hand Mace", "Wooden Club"), ("Two Hand Mace", "Felled Greatclub"), ("One Hand Sword", "Cutlass"),
    ("All Equipment", "Rusted Cuirass"), ("Weapon", "Cutlass"), ("Bow", "Crude Bow"), ("Crossbow", "Makeshift Crossbow"), ("Focus", "Twig Focus"),
    ("Wand", "Withered Wand"), ("Sceptre", "Rattling Sceptre"), ("Staff", "Ashen Staff"), ("Quarterstaff", "Wrapped Quarterstaff"), ("Mace", "Wooden Club"),
    ("Spear", "Hardwood Spear"), ("Talisman", "Alpha Talisman"), ("Quiver", "Broadhead Quiver"), ("Dagger", "Arcane Dirk"), ("Flail", "Guarded Flail"),
    ("Sword", "Cutlass"), ("Axe", "Bandit Hatchet"), ("Trap", "Clay Trap"), ("Armour", "Rusted Cuirass"), ("Body Armour", "Rusted Cuirass"),
    ("Equipment", "Rusted Cuirass"), ("Belt", "Rawhide Belt"), ("Jewellery", "Iron Ring"), ("Gloves", "Stocky Mitts"), ("Boots", "Rough Greaves"),
    ("Helmet", "Rusted Greathelm"), ("Shield", "Splintered Tower Shield"), ("Buckler", "Wooden Buckler"), ("Targe", "Polished Targe"),
    ("Tower", "Splintered Tower Shield"), ("Crest Shield", "Blazon Crest Shield"), ("Amulet", "Crimson Amulet"), ("Ring", "Iron Ring"), ("Tower Shield", "Splintered Tower Shield"),
    ("Ruby", "Ruby"), ("Sapphire", "Sapphire"), ("Emerald", "Emerald"), ("Diamond", "Diamond"), ("Any Jewel", "Ruby"),
];
/// The same for PoE 1's, as `name_facts` words them.
const ART1: [(&str, &str); 27] = [
    ("Weapons", "Rusted Sword"), ("One-hand weapons", "Rusted Sword"), ("Two-hand weapons", "Corroded Blade"), ("Armour", "Plate Vest"), ("Jewellery", "Iron Ring"),
    ("Claw", "Nailed Fist"), ("Dagger", "Glass Shank"), ("One-handed Axe", "Rusted Hatchet"), ("One-handed Mace", "Driftwood Club"), ("One-handed Sword", "Rusted Sword"),
    ("Rapier", "Rusted Spike"), ("Sceptre", "Driftwood Sceptre"), ("Wand", "Driftwood Wand"), ("Bow", "Short Bow"), ("Staff", "Gnarled Branch"),
    ("Two-handed Axe", "Stone Axe"), ("Two-handed Mace", "Driftwood Maul"), ("Two-handed Sword", "Corroded Blade"), ("Body Armour", "Plate Vest"), ("Boots", "Iron Greaves"),
    ("Gloves", "Iron Gauntlets"), ("Helmet", "Iron Hat"), ("Shield", "Splintered Tower Shield"), ("Amulet", "Coral Amulet"), ("Ring", "Iron Ring"),
    ("Belt", "Leather Belt"), ("Quiver", "Serrated Arrow Quiver"),
];
const PLURALS: [(&str, &str); 3] = [("Staves", "Staff"), ("Quarterstaves", "Quarterstaff"), ("Foci", "Focus")];

fn base_of(slot: &str, poe2: bool) -> Option<&'static str> {
    let find = |w: &str| if poe2 { &ART2[..] } else { &ART1[..] }.iter().find(|a| a.0 == w).map(|a| a.1);
    if !poe2 { return find(slot) }
    let one = PLURALS.iter().find(|p| p.0 == slot).map_or(slot, |p| p.1);
    find(one).or_else(|| find(one.strip_suffix('s')?))
}
/// How much of the start of `text` names a kind of gear, its plural too: the longest that does.
fn kind_at(text: &str) -> Option<usize> {
    let n = ART2.iter().map(|a| a.0).chain(PLURALS.iter().map(|p| p.0)).filter(|w| text.starts_with(w)).map(str::len).max()?;
    Some(n + usize::from(text[n..].starts_with('s')))
}
/// "Belt, Boots or Helmet: " at the start of `text`: the kinds, and how long it is.
fn run(text: &str) -> Option<(Vec<String>, usize)> {
    let (mut on, mut at) = (vec![], 0);
    loop {
        let n = kind_at(&text[at..])?;
        let word = &text[at..at + n];
        // "Tower and Crest Shields" are two kinds of shield.
        on.push(if word == "Tower" { "Tower Shields".into() } else { word.to_string() });
        at += n;
        if text[at..].starts_with(": ") { return Some((on, at + 2)) }
        at += [", ", " or ", " and "].iter().find(|s| text[at..].starts_with(**s))?.len();
    }
}
/// A text with its slots run together: what comes before them, and each one's own.
pub(crate) fn slots(text: &str) -> (String, Vec<Slot>) {
    let mut found = vec![];
    let mut at = 0;
    while at < text.len() {
        // Never the end of a word: "increased Armour Boots:" names only the boots.
        let starts = !text[..at].ends_with(|c: char| c.is_alphanumeric() || "_'-".contains(c));
        match run(&text[at..]).filter(|_| starts) {
            Some((on, n)) => { found.push((at, at + n, on)); at += n }
            None => at += text[at..].chars().next().map_or(1, char::len_utf8),
        }
    }
    let lead = text[..found.first().map_or(text.len(), |f| f.0)].trim().to_string();
    let ends: Vec<usize> = found.iter().skip(1).map(|f| f.0).chain([text.len()]).collect();
    (lead, found.into_iter().zip(ends).map(|((_, from, on), to)| Slot { on, text: text[from..to].trim().into(), side: None, lit: false, ink: None }).collect())
}

// ---- the item in the Craft window ----

const ONE_MELEE: [&str; 8] = ["One Hand Mace", "One Hand Sword", "One Hand Axe", "Thrusting One Hand Sword", "Spear", "Flail", "Dagger", "Claw"];
const TWO_MELEE: [&str; 5] = ["Two Hand Mace", "Two Hand Sword", "Two Hand Axe", "Quarterstaff", "Talisman"];
const CASTER: [&str; 2] = ["Wand", "Staff"];
const RANGED: [&str; 2] = ["Bow", "Crossbow"];
const SHIELDS: [&str; 4] = ["Shield", "Tower Shield", "Targe", "Crest Shield"];

/// An item's class as the game writes it ("Body Armours", "Staves") as one kind.
fn one_kind(class: &str) -> &str {
    match class {
        "Staves" | "Warstaves" => "Staff",
        "Quarterstaves" => "Quarterstaff",
        "TrapTool" => "Trap",
        "Foci" => "Focus",
        "Rune Daggers" => "Dagger",
        "Thrusting One Hand Swords" => "Thrusting One Hand Sword",
        "Boots" | "Gloves" | "Focus" => class,
        _ => class.strip_suffix('s').unwrap_or(class),
    }
}
/// Whether "Martial Weapon", "Jewellery" or "One-handed Axe" takes in a kind of item.
fn fits(slot: &str, kind: &str, poe2: bool) -> bool {
    let kind = kind.strip_prefix("Time-Lost ").unwrap_or(kind);
    let slot = slot.replacen("One-handed ", "One Hand ", 1).replacen("Two-handed ", "Two Hand ", 1);
    let among = |sets: &[&[&str]]| sets.iter().any(|s| s.contains(&kind));
    let weapon = || among(&[&ONE_MELEE, &TWO_MELEE, &CASTER, &RANGED, &["Sceptre", "Trap"]]);
    let armour = || among(&[&["Body Armour", "Helmet", "Gloves", "Boots", "Buckler", "Focus"], &SHIELDS]);
    match slot.as_str() {
        "Any Jewel" => ["Ruby", "Sapphire", "Emerald", "Diamond"].contains(&kind),
        "Rapier" => kind == "Thrusting One Hand Sword",
        "Tower" => kind == "Tower Shield",
        "Weapon" | "Weapons" => weapon(),
        "Martial Weapon" | "Martial Weapons" => among(&[&ONE_MELEE, &TWO_MELEE, &RANGED]),
        "Melee Weapon" | "Melee Weapons" => among(&[&ONE_MELEE, &TWO_MELEE]),
        "One Handed Melee Weapon" | "One Handed Melee Weapons" => among(&[&ONE_MELEE]),
        "Two Handed Melee Weapon" | "Two Handed Melee Weapons" => among(&[&TWO_MELEE]),
        "Caster Weapon" | "Caster Weapons" => among(&[&CASTER]),
        "One-hand weapons" => ["Claw", "Dagger", "One Hand Axe", "One Hand Mace", "One Hand Sword", "Sceptre", "Thrusting One Hand Sword", "Wand"].contains(&kind),
        "Two-hand weapons" => ["Bow", "Staff", "Two Hand Axe", "Two Hand Mace", "Two Hand Sword"].contains(&kind),
        "Mace" | "Maces" => kind.ends_with("Hand Mace"),
        "Sword" | "Swords" => kind.ends_with("Hand Sword"),
        "Axe" | "Axes" => kind.ends_with("Hand Axe"),
        "Shield" | "Shields" => SHIELDS.contains(&kind),
        "Armour" => armour(),
        "Equipment" | "All Equipment" => weapon() || armour() || ["Quiver", "Amulet", "Ring", "Belt"].contains(&kind),
        // PoE 1's essences count belts in it; PoE 2's texts name the belt beside it.
        "Jewellery" => ["Amulet", "Ring"].contains(&kind) || (!poe2 && kind == "Belt"),
        s => one_kind(s) == kind,
    }
}
/// The rows for the item being crafted first and lit, in every list; a line says so where nothing is for it.
fn focus(parts: &mut Vec<Part>, class: &str, poe2: bool) {
    // The data has one word for PoE 1's warstaves and PoE 2's quarterstaves.
    let kind = match class { "Warstaff" => if poe2 { "Quarterstaff" } else { "Staff" }, c => one_kind(c) };
    let (mut any, mut last) = (false, None);
    for (i, p) in parts.iter_mut().enumerate() {
        let Part::Slots(rows) = p else { continue };
        last = Some(i);
        for r in rows.iter_mut() { r.lit = r.on.iter().any(|s| fits(s, kind, poe2)); any |= r.lit }
        rows.sort_by_key(|r| !r.lit);
    }
    if let (false, Some(mut i)) = (any, last) {
        while parts.get(i + 1) == Some(&Part::On) { i += 2 }
        parts.insert(i + 1, Part::Lines(vec![vec![(format!("Nothing here for {kind}"), FAINT)]]))
    }
}

// ---- prefix or suffix ----

/// Each PoE 2 essence's mods with their side, from poe2/mod-tiers.json, whose rows are
/// [1 prefix or 2 suffix, family, level, text, essence].
#[derive(Default)]
struct Sides(HashMap<String, Vec<(String, Option<Side>)>>);
static SIDES: Table<Sides> = Table::new();
/// Reads which side each essence's mods are on: off the window's thread.
pub(crate) fn read_sides() {
    SIDES.get_or_read(|root| {
        #[derive(serde::Deserialize)]
        struct Class { #[serde(default)] essence: Vec<serde_json::Value> }
        #[derive(serde::Deserialize)]
        struct File { texts: Vec<String>, words: Vec<String>, classes: HashMap<String, Class> }
        let f: File = serde_json::from_str(&data_file(root, "poe2/mod-tiers.json")?).ok()?;
        let mut out = Sides::default();
        for e in f.classes.values().flat_map(|c| &c.essence) {
            let at = |i: usize| e[i].as_u64().map(|n| n as usize);
            let (Some(text), Some(name)) = (at(3).and_then(|i| f.texts.get(i)), at(4).and_then(|i| f.words.get(i))) else { continue };
            let side = match at(0) { Some(1) => Some(Side::Prefix), Some(2) => Some(Side::Suffix), _ => None };
            out.0.entry(name.clone()).or_default().push((text.split_whitespace().collect::<Vec<_>>().join(" "), side));
        }
        Some(out)
    });
}
/// A text with its numbers and ranges as #.
fn shape(text: &str) -> String {
    let mut out = String::new();
    let mut number = false;
    for ch in text.chars() {
        let part = ch.is_ascii_digit() || (number && ".-()".contains(ch)) || "(+-".contains(ch);
        if !part { out.push(ch) } else if !number { out.push('#') }
        number = part;
    }
    out
}
fn side_of(all: &[(String, Option<Side>)], text: &str) -> Option<Side> {
    // One that gives the same text on both sides adds either.
    let joined = |of: &mut dyn Iterator<Item = Option<Side>>| {
        let mut all: Vec<Option<Side>> = vec![];
        for s in of { if !all.contains(&s) { all.push(s) } }
        match all[..] { [] => None, [one] => Some(one), _ => Some(all.iter().all(Option::is_some).then_some(Side::Either)) }
    };
    let own = shape(text);
    joined(&mut all.iter().filter(|a| a.0 == text).map(|a| a.1))
        .or_else(|| joined(&mut all.iter().filter(|a| shape(&a.0) == own).map(|a| a.1)))
        // Worded unlike the table: still sure where all its mods are on one side.
        .unwrap_or_else(|| joined(&mut all.iter().map(|a| a.1)).flatten().filter(|s| *s != Side::Either))
}

// ---- what it says ----

/// The text's # stands for a number each copy has its own, and "Pacts: <Pacts>" for its own list.
fn varies(line: &str) -> Option<(&str, String)> {
    if let Some(lead) = line.strip_suffix("level #").or_else(|| line.strip_suffix("Level #")).filter(|l| l.ends_with("to ")) { return Some((lead, "a level that varies".into())) }
    let (label, rest) = line.split_once(": ")?;
    let lead = &line[..label.len() + 2];
    if rest.strip_prefix('<').and_then(|r| r.strip_suffix('>')) == Some(label) { return Some((lead, "varies".into())) }
    let of = rest.strip_prefix('#').filter(|_| !label.contains('#'))?;
    if of.is_empty() { return Some((lead, "varies".into())) }
    of.strip_prefix('/').filter(|n| n.parse::<u32>().is_ok()).map(|n| (lead, format!("varies, out of {n}")))
}
/// Lines of their own, each perhaps of some slots only.
fn each(lines: &[String], ink: Rgba, out: &mut Vec<Part>) {
    for l in lines { said(l, ink, out) }
}
/// One text as lines and rows; what follows more of the same joins it.
fn said(text: &str, ink: Rgba, out: &mut Vec<Part>) {
    let mut line = |l: Line| match out.last_mut() { Some(Part::Lines(all)) => all.push(l), Some(Part::Slots(_)) => out.extend([Part::On, Part::Lines(vec![l])]), _ => out.push(Part::Lines(vec![l])) };
    if let Some((lead, word)) = varies(text) { return line(vec![(lead.into(), ink), (word, DIM)]) }
    // The game's own line break, lost in the files.
    let text = text.replace(" Replaces other ", "\nReplaces other ");
    let (lead, rows) = slots(&text);
    if !lead.is_empty() { for l in lead.lines() { line(vec![(l.into(), ink)]) } }
    if rows.is_empty() { return }
    let rows = rows.into_iter().map(|r| Slot { ink: Some(ink), ..r }).collect::<Vec<_>>();
    match out.last_mut() { Some(Part::Slots(all)) => all.extend(rows), l => { if l.is_some() { out.push(Part::On) } out.push(Part::Slots(rows)) } }
}

/// What PoE 2's text of a stackable says. `name`: for an essence's sides.
pub(crate) fn parts2(name: &str, s: &Stackable) -> Vec<Part> {
    let look = Look::new(true, "NORMAL");
    let (mods, label) = (look.aug, look.label);
    let mut out = vec![];
    let mut group = |f: &dyn Fn(&mut Vec<Part>)| { let mut one = vec![]; f(&mut one); out.extend(one) };
    group(&|o| each(&s.stats, mods, o));
    if let Some(a) = &s.augment {
        group(&|o| each(&a.stats, mods, o));
        if !a.bonded.is_empty() { group(&|o| { o.push(Part::Lines(vec![vec![("Bonded:".into(), label)]])); each(&a.bonded, mods, o) }) }
    }
    if let Some(t) = s.now.as_ref().or(s.text.as_ref()) { group(&|o| said(t, look.value, o)) }
    if let Some(l) = s.augment.as_ref().and_then(|a| a.limit.as_ref()) { group(&|o| o.push(Part::Lines(vec![vec![(format!("Limited to: {l}"), label)]]))) }
    if let Some(h) = &s.help { group(&|o| o.push(Part::Help(h.clone()))) }
    if let Some(sides) = SIDES.get().as_ref().and_then(|t| t.0.get(name)) {
        for p in &mut out { if let Part::Slots(rows) = p { for r in rows { r.side = side_of(sides, &r.text) } } }
    }
    out
}
/// What PoE 1's says.
pub(crate) fn parts1(t: &CardText) -> Vec<Part> {
    let look = Look::new(false, "NORMAL");
    let mut out = vec![];
    if let Some(n) = t.n.filter(|n| *n > 0.) { out.push(Part::Lines(vec![vec![("Stack Size: ".into(), look.label), (n.to_string(), look.value)]])) }
    if let Some(d) = &t.d { out.push(Part::Lines(markup_in(d, GEM))) }
    if let Some(u) = &t.u { out.push(Part::Lines(markup_in(u, DIM))) }
    out
}

// ---- drawn ----

struct Tag { label: Rc<Rich>, icon: Option<String>, name: String }
impl Tag {
    /// Its picture, the word and the frame round both.
    fn width(&self) -> f32 { self.label.w.ceil() + 9. + if self.icon.is_some() { 19. } else { 0. } }
}
struct Row { tags: Vec<Tag>, text: Rc<Rich>, side: Option<(Rc<Rich>, &'static str)>, lit: bool }
/// Slots as a table: their names in a column, what each does beside them.
pub(super) struct Rows { rows: Vec<Row>, tags: f32, /** What is left of the widest beside them. */ room: f32, edge: u32 }
const GAP: f32 = 8.;
/// A line's height.
const LINE: f32 = LINE_FACE.size * LINE_FACE.lead;
const TAG_FACE: Face = Face { size: 12., ..LINE_FACE };

impl Row {
    /// Where its side stands: after the last word, or under it where that leaves no room.
    fn side_at(&self, room: f32) -> Option<(f32, f32)> {
        let wide = self.side.as_ref()?.0.w.ceil() + 10.;
        let end = self.text.end();
        Some(if end + 6. + wide <= room { (end + 6., self.text.h - LINE) } else { (0., self.text.h) })
    }
    fn width(&self, room: f32) -> f32 { self.side_at(room).map_or(0., |s| s.0 + self.side.as_ref().map_or(0., |s| s.0.w.ceil() + 10.)).max(self.text.w) }
}
impl Rows {
    fn read(data: &GameData, slots: &[Slot], look: &Look, window: &Window) -> Rows {
        let (room, kw, lit) = (MAX - 2. - 28., keywords(look.poe2), c(0xffe2a0));
        let tagged = |s: &Slot| s.on.iter().map(|on| {
            let icon = base_of(on, look.poe2).and_then(|b| Some(data.items_by_ref(Namespace::Item, b)?.first()?.icon.clone())).filter(|i| !i.is_empty());
            Tag { label: Rc::new(lay(&[span(on.as_str(), TAG_FACE, if s.lit { lit } else { look.label })], TAG_FACE, room, false, window)), icon, name: on.clone() }
        }).collect::<Vec<_>>();
        let all: Vec<Vec<Tag>> = slots.iter().map(tagged).collect();
        let most = all.iter().flatten().map(Tag::width).fold(room * 0.46, f32::max);
        // As wide as the names are once they wrap.
        let tags = all.iter().flat_map(|t| t.iter().scan(0., |x, t| {
            let after = if *x > 0. { *x + 3. + t.width() } else { t.width() };
            *x = if after > most { t.width() } else { after };
            Some(*x)
        })).fold(0., f32::max).ceil();
        let rows = slots.iter().zip(all).map(|(s, tags_)| {
            let side = s.side.map(|s| (Rc::new(lay(&[span(s.word(), TAG_FACE, look.label)], TAG_FACE, room, false, window)), s.word()));
            Row { tags: tags_, text: Rc::new(lay(&kw.spans(&s.text, LINE_FACE, s.ink.unwrap_or(look.aug)), LINE_FACE, room - tags - GAP, true, window)), side, lit: s.lit }
        }).collect();
        Rows { rows, tags, room: room - tags - GAP, edge: look.edge }
    }
    pub(super) fn width(&self) -> f32 { 28. + self.tags + GAP + self.rows.iter().map(|r| r.width(self.room)).fold(0., f32::max) }
    pub(super) fn draw(&self) -> Div {
        const LIT: u32 = 0xe3b75f;
        div().w_full().flex().flex_col().children(self.rows.iter().enumerate().map(|(i, r)| {
            let (line, ground) = if r.lit { (ca(LIT, 1.), ca(LIT, 0.18)) } else { (ca(self.edge, 0.3), ca(self.edge, 0.08)) };
            let edge = c(self.edge);
            div().relative().flex().items_center().gap(px(GAP)).py(px(3.))
                .when(r.lit, |d| d.mx(px(-8.)).px(px(8.)).bg(ca(LIT, 0.14)).rounded(px(2.)).children(woke_ui::places::word(|| "slot for your item")).child(div().absolute().left_0().top_0().h_full().w(px(3.)).bg(c(LIT))))
                .when(i > 0 && !r.lit, |d| d.child(gpui::canvas(|_, _, _| (), move |b, _, w, _| woke_ui::parts::item_bar::fading(w, b, 0.9, Rgba { a: 0.22, ..edge })).absolute().top_0().left_0().w_full().h(px(1.))))
                .child(div().flex().flex_none().flex_wrap().justify_center().gap_x(px(3.)).gap_y(px(2.)).w(px(self.tags)).children(r.tags.iter().map(|t| {
                    let name = t.name.clone();
                    div().relative().flex().flex_none().items_center().gap(px(3.)).pl(px(2.)).pr(px(5.)).py(px(1.)).border_1().border_color(line).bg(ground).rounded(px(2.))
                        .children(woke_ui::places::word(move || name)).children(t.icon.as_ref().map(|i| item_picture(i, 16.))).child(t.label.draw_plain())
                })))
                .child(div().relative().flex_1().when(r.side_at(self.room).is_some_and(|(_, y)| y >= r.text.h), |d| d.pb(px(LINE))).child(r.text.draw()).children(r.side.as_ref().zip(r.side_at(self.room)).map(|((word, name), (x, y))| div().absolute().left(px(x)).top(px(y + 1.)).px(px(4.)).border_1().border_color(FAINT).rounded(px(2.)).children(woke_ui::places::word(|| *name)).child(word.draw_plain()))))
        }))
    }
}

/// `frame`: whose bars and colours, "currency", "card", "gem". `under`: the second line in the name's bar. `gear`: the class of the item being crafted.
pub(crate) struct Says<'a> { pub name: &'a str, pub under: &'a str, pub frame: &'static str, pub parts: Vec<Part>, pub gear: Option<&'a str>, pub list: Option<&'a List>, pub price: Option<Rc<Priced>> }
pub(crate) fn view(data: &GameData, mut s: Says, window: &mut Window, cx: &mut App) -> AnyView {
    let poe2 = data.is_poe2();
    if let Some(class) = s.gear { focus(&mut s.parts, class, poe2) }
    let look = Look::framed(poe2, s.frame);
    let head = Head::read(&TipItem { name: s.name.into(), base: s.under.into(), ..TipItem::default() }, &look, MAX, window);
    let kw = keywords(poe2);
    let room = MAX - 2. - 28.;
    let line = |l: &Line| {
        // A base's line that gives a skill has the skill's own tooltip on its name.
        let skill = super::granted(&l.iter().map(|p| p.0.as_str()).collect::<String>(), poe2);
        let spans: Vec<Span> = l.iter().flat_map(|(t, ink)| match &skill {
            Some(s) => kw.line(t, LINE_FACE, *ink, Some(s)),
            // A name isn't read for words.
            None if (l.len() > 1 && *ink == look.value) || *ink == UNIQUE => vec![span(t.as_str(), LINE_FACE, *ink)],
            None => kw.spans(t, LINE_FACE, *ink),
        }).collect();
        Rc::new(lay(&spans, LINE_FACE, room, false, window))
    };
    let on = std::cell::Cell::new(false);
    let blocks: Vec<Block> = s.parts.iter().filter_map(|p| Some(match p {
        Part::On => { on.set(true); return None }
        Part::Lines(l) if l.is_empty() => return None,
        Part::Lines(l) => Block::Lines(l.iter().map(line).collect()),
        Part::Help(t) => Block::Lines(t.lines().map(|l| Rc::new(lay(&kw.spans(l, DESC_FACE, c(0x7f7f7f)), DESC_FACE, room, false, window))).collect()),
        Part::Slots(rows) => Block::Slots(Rows::read(data, rows, &look, window)),
    })).map(|b| if on.take() { Block::On(Box::new(b)) } else { b }).chain(s.list.map(|l| Block::List(list::Lines::read(l, &look, MAX, window)))).collect();
    let inner = blocks.iter().map(|b| b.width(window)).chain([head.width()]).fold(0., f32::max);
    let mut tip = ItemTip { w: (inner + 2.).ceil().clamp(MIN, MAX), look, head, blocks, foot: None, strip: None, max: MAX, live: false };
    tip.sell(s.price);
    cx.new(|_| tip).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::{CARDS, POE2_TEXTS};
    use crate::testing::public;
    use woke_core::Game;

    fn texts() -> std::sync::Arc<crate::files::Poe2Texts> { crate::item_tip::set_data_root(public()); POE2_TEXTS.read().unwrap() }
    fn rows(parts: &[Part]) -> Vec<String> { parts.iter().filter_map(|p| if let Part::Slots(r) = p { Some(r) } else { None }).flatten().map(|r| format!("{}{}: {}", if r.lit { "*" } else { "" }, r.on.join("/"), r.text)).collect() }
    fn lines(parts: &[Part]) -> Vec<String> { parts.iter().filter_map(|p| match p { Part::Lines(l) => Some(l.iter().map(|l| l.iter().map(|p| p.0.as_str()).collect()).collect::<Vec<String>>()), Part::Help(t) => Some(vec![t.clone()]), _ => None }).flatten().collect() }

    /// Guy's own picture: ten slots in one paragraph.
    #[test]
    fn an_essence_has_a_row_for_each_slot() {
        let t = texts();
        read_sides();
        let p = parts2("Essence of Hysteria", &t.stackables["Essence of Hysteria"]);
        let r = rows(&p);
        assert_eq!((r.len(), r[0].as_str(), r[9].as_str()), (10, "Helmet: +1 to Level of all Minion Skills", "Focus: (20-23)% increased Energy Shield Recharge Rate"), "{r:?}");
        let [Part::Lines(_), Part::On, Part::Slots(all), Part::Help(_)] = &p[..] else { panic!("{p:?}") };
        assert_eq!([all[0].side, all[1].side], [Some(Side::Suffix), Some(Side::Prefix)]);
        assert!(all.iter().all(|r| r.side.is_some()));
        let abyss = parts2("Essence of the Abyss", &t.stackables["Essence of the Abyss"]);
        let either = abyss.iter().any(|p| matches!(p, Part::Slots(r) if r.iter().any(|r| r.side == Some(Side::Either))));
        assert!(either || rows(&abyss).is_empty(), "{abyss:?}");
    }
    #[test]
    fn a_liquid_has_a_row_for_each_jewel() {
        let t = texts();
        let mut p = parts2("Liquid Paranoia", &t.stackables["Liquid Paranoia"]);
        assert_eq!(rows(&p), ["Ruby: (5\u{2014}15)% increased Attack Damage", "Sapphire: (2\u{2014}4)% increased Cast Speed", "Emerald: (2\u{2014}4)% increased Attack Speed"]);
        focus(&mut p, "Time-Lost Sapphire", true);
        assert_eq!(rows(&p)[0], "*Sapphire: (2\u{2014}4)% increased Cast Speed");
        let mut any = parts2("Potent Liquid Ferocity", &t.stackables["Potent Liquid Ferocity"]);
        focus(&mut any, "Diamond", true);
        assert!(rows(&any)[0].starts_with("*Any Jewel: "), "{any:?}");
        assert_eq!(lines(&parts2("Flesh Catalyst", &t.stackables["Flesh Catalyst"]))[1], "Replaces other quality types");
    }
    #[test]
    fn no_text_keeps_its_slots_run_together() {
        let t = texts();
        let mut seen = 0;
        for (name, s) in &t.stackables {
            for p in parts2(name, s) {
                match p {
                    Part::Slots(r) => for r in r {
                        seen += 1;
                        assert!(!r.text.is_empty() && slots(&r.text).1.is_empty(), "{name}: {r:?}");
                        for on in &r.on { assert!(base_of(on, true).is_some(), "{name}: no picture for {on}") }
                    },
                    Part::Lines(l) => for l in l { let l: String = l.into_iter().map(|p| p.0).collect(); assert!(slots(&l).1.is_empty() && !l.contains('#'), "{name}: {l}") },
                    Part::Help(_) | Part::On => {}
                }
            }
        }
        assert!(seen > 500, "{seen}");
    }
    #[test]
    fn every_slot_has_a_base_to_show() {
        for (game, all) in [(Game::Poe1, &ART1[..]), (Game::Poe2, &ART2[..])] {
            let data = GameData::load(&public(), game).unwrap();
            for (slot, base) in all { assert!(data.items_by_ref(Namespace::Item, base).is_some_and(|l| !l[0].icon.is_empty()), "{slot}: {base}") }
        }
    }
    #[test]
    fn a_rune_and_an_orb_say_what_todays_do() {
        let t = texts();
        let rune = parts2("Iron Rune", &t.stackables["Iron Rune"]);
        assert_eq!(rows(&rune)[0], "Martial Weapon: 16% increased Physical Damage");
        assert!(rows(&rune).contains(&"Wand/Staff: 40% increased Spell Damage".into()) && lines(&rune).contains(&"Bonded:".into()) && lines(&rune).contains(&"+20 to maximum Mana".into()), "{rune:?}");
        assert!(t.stackables.iter().any(|(n, s)| lines(&parts2(n, s)).iter().any(|l| l.starts_with("Limited to: "))));
        let trap = t.stackables.iter().find(|s| s.1.now.is_some()).unwrap();
        assert_ne!(trap.1.now, trap.1.text);
        CARDS.read();
        let divine = lines(&parts1(&CARDS.get().unwrap()["Divine Orb"]));
        assert_eq!(divine[..2], ["Stack Size: 20", "Randomises the values of the random modifiers on an item"]);
    }
    #[test]
    fn what_differs_by_copy_says_so() {
        assert_eq!(varies("Area Level: #"), Some(("Area Level: ", "varies".into())));
        assert_eq!(varies("Uses: #/10"), Some(("Uses: ", "varies, out of 10".into())));
        assert_eq!(varies("Pacts: <Pacts>"), Some(("Pacts: ", "varies".into())));
        assert_eq!(varies("Can be cut to level #"), Some(("Can be cut to ", "a level that varies".into())));
        assert_eq!(varies("Belt: +5 to Strength"), None);
    }

    /// The page's gear-focus.test.ts.
    #[test]
    fn the_crafted_items_row_comes_first() {
        let t = texts();
        let of = |class: &str| { let mut p = parts2("Runic Alloy", &t.stackables["Runic Alloy"]); focus(&mut p, class, true); p };
        let named = |p: &[Part]| rows(p).iter().map(|r| r.split(':').next().unwrap().to_string()).collect::<Vec<_>>();
        assert_eq!(named(&of("Belts")), ["*Belt", "Ring", "Amulet"]);
        let none = of("Body Armours");
        assert!(named(&none) == ["Ring", "Amulet", "Belt"] && lines(&none).contains(&"Nothing here for Body Armour".into()), "{none:?}");
        let mut greed = vec![Part::Slots(crate::name_facts::essence("Deafening Essence of Greed"))];
        focus(&mut greed, "Belts", false);
        assert_eq!(named(&greed), ["*Belt", "Amulet/Ring", "Body Armour", "Boots/Gloves/Helmet", "Weapons", "Quiver", "Shield"]);
        for (slot, class, poe2, yes) in [("Martial Weapon", "Spears", true, true), ("Caster Weapon", "Spears", true, false), ("Staves", "Staves", true, true), ("Armour", "Foci", true, true), ("Jewellery", "Belts", true, false),
            ("Jewellery", "Belts", false, true), ("One-handed Axe", "One Hand Axes", false, true), ("Rapier", "Thrusting One Hand Swords", false, true), ("Staff", "Warstaves", false, true), ("Weapons", "One Hand Axes", false, true),
            ("Shields", "Targes", true, true), ("Tower Shields", "Tower Shields", true, true), ("Crest Shields", "Crest Shields", true, true), ("Bucklers", "Targes", true, false), ("One Hand Maces", "One Hand Maces", true, true)] {
            assert_eq!(fits(slot, one_kind(class), poe2), yes, "{slot} for {class}");
        }
    }
}
