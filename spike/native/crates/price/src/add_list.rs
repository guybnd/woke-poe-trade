//! "Add a mod" of the tooltip look: everything this item could have, by what it's about, with what corrupting it can
//! add as a list of its own. The search and the suggestions are the usual ones (`add.rs`, `suggest.rs`).
use crate::actions::{Tiers, ranges_in, runes};
use crate::add::{Gear, Hit, Index, KINDS, label};
use crate::filters::types::{AddedMod, StatFilter, AddedModKind::{self, *}};
use crate::look::reach::Rung;
use crate::suggest::{self, From, Known, key};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;
use woke_core::parser::item::ItemRarity;
use woke_core::{GameData, ParsedItem};

/// What a list shows: one of the things a mod can be about, or a list of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Cat { /** The item's own lines, for a group. */ Own, /** Suggested; all that match once something is typed. */ First, Corruption, Life, Defences, Resistances, Attributes, Damage, Speed, Critical, Attack, Skills, Open, Other, You, Monsters, Ailments, Area }
use Cat::*;
pub const ON_GEAR: [Cat; 11] = [Life, Defences, Resistances, Attributes, Damage, Speed, Critical, Attack, Skills, Open, Other];
pub const ON_MAPS: [Cat; 5] = [You, Damage, Monsters, Ailments, Area];
impl Cat {
    pub fn label(self) -> &'static str {
        match self {
            Own => "On This Item", First => "Suggested", Corruption => "Corruption", Life => "Life, Mana", Defences => "Defences", Resistances => "Resistances", Attributes => "Attributes", Damage => "Damage", Speed => "Speed",
            Critical => "Critical", Attack => "Attack", Skills => "Skills", Open => "Open Slots", Other => "Other", You => "On You", Monsters => "Monsters", Ailments => "Ailments", Area => "Area",
        }
    }
    /// The game's own picture for it (images/tag-icons).
    pub fn art(self) -> &'static str {
        match self {
            Life | You => "life", Defences => "defence", Resistances => "resistance", Attributes => "attributes", Damage => "physical", Speed => "speed", Critical => "critical", Attack => "attack", Skills => "caster", Monsters => "minion",
            Ailments => "curse", Area => "area", Open | Other | Own | First | Corruption => "meta",
        }
    }
}
/// What a mod of gear is about, by its words.
fn about(text: &str) -> Cat {
    let t = text.to_lowercase();
    let has = |l: &[&str]| l.iter().any(|w| t.contains(w));
    if t.starts_with("# empty") { Open }
    else if has(&["to level of", "allocates", "grants", "socketed", "skill gems", "legacy of", "keystone"]) { Skills }
    else if has(&["resistance"]) && !has(&["penetrate"]) { Resistances }
    else if has(&["critical"]) { Critical }
    else if has(&["leech", "life", "mana", "recoup", "flask"]) && !has(&["energy shield", "minion"]) { Life }
    else if has(&["armour", "evasion", "energy shield", "block", "ward", "stun", "deflect", "suppress", "damage taken", "avoid"]) && !has(&["break", "penetrate"]) { Defences }
    else if has(&["attack speed", "cast speed", "movement speed", "attack and cast speed", "attacks per second", "reload", "cooldown", "warcry speed", "speed"]) { Speed }
    else if has(&["strength", "dexterity", "intelligence", "attribute"]) { Attributes }
    else if has(&["damage", "ignite", "poison", "bleed", "ailment", "shock", "freez", "chill"]) { Damage }
    else if has(&["accuracy", "projectile", "arrow", "bolt", "attack", "pierce", "strike", "melee", "weapon", "hit"]) { Attack }
    else if has(&["skill", "minion", "aura", "curse", "totem", "spell", "spirit", "area of effect", "trap", "mine", "brand"]) { Skills }
    else { Other }
}
/// The same for a map's.
fn about_map(text: &str) -> Cat {
    let t = text.to_lowercase();
    let has = |l: &[&str]| l.iter().any(|w| t.contains(w));
    if has(&["player", "recovery rate", "your "]) || t.starts_with("you") || t.starts_with("flask") { You }
    else if has(&["curse", "ailment", "poison", "bleed", "ignit", "shock", "chill", "freez", "impale", "ground", "hexproof"]) { Ailments }
    else if has(&["boss", "rare monsters have", "pack", "contains", "inhabited", "strongbox", "shrine", "increased quantity", "increased rarity"]) || t.starts_with("area") || t.starts_with("magic") { Area }
    else if has(&["damage", "critical", "attack", "chain", "projectile", "penetrat", "speed"]) && !has(&["reduc", "resist", "avoid", "less", "threshold"]) { Damage }
    else { Monsters }
}

/// One mod that can be added.
#[derive(Debug, Clone)]
pub struct Row {
    pub hit: Hit,
    pub text: String,
    /// "10-15", where it's known.
    pub range: Option<(f64, f64)>,
    pub tiers: Vec<Rung>,
    /// 'P' or 'S'.
    pub side: Option<char>,
    pub cat: Cat,
    /// Corrupting the item can add it.
    pub vaal: bool,
    /// The runes that give it.
    pub by: Vec<String>,
}
#[derive(Debug, Clone)]
pub struct Section { pub head: String, pub rows: Vec<Arc<Row>> }
/// All there is to show for what is asked.
#[derive(Debug, Clone, Default)]
pub struct Look { pub sections: Vec<Section>, /** How many each category has. */ pub cats: Vec<(Cat, usize)>, /** By their places in `KINDS`. */ pub kinds: [usize; KINDS.len()], /** Prefixes and suffixes. */ pub sides: [usize; 2] }

/// Ids of `Stat::named_ids`: Headhunter's "When stealing Hasted, instead ...", which only a corrupted one has.
pub fn is_named(ids: &[String]) -> bool { ids.first().is_some_and(|id| id.starts_with("{is_")) }

/// One of the item's own lines as a mod of a group, with its numbers.
pub fn own_mod(f: &StatFilter, group: u32) -> Option<AddedMod> {
    let id = f.trade_id.first()?;
    // Searched by a name: it says the name, as one added by hand does.
    let named = is_named(&f.trade_id);
    let id = if named { id.split_once('}')?.1 } else { id };
    let kind = match id.split_once('.')?.0 { "explicit" | "desecrated" => Explicit, "pseudo" => Pseudo, "implicit" => Implicit, "crafted" => Crafted, "fractured" => Fractured, "enchant" => Enchant, "rune" | "augment" => Rune, _ => return None };
    // The trade site can count it the other way.
    let (min, max) = f.roll.as_ref().map_or((None, None), |r| if r.trade_invert { (r.max.map(|v| -v), r.min.map(|v| -v)) } else { (r.min, r.max) });
    Some(AddedMod { stat_ref: if named { f.text.clone() } else { f.stat_ref.clone() }, group, weight: None, kind, trade_id: f.trade_id.clone(), options: vec![], min, max, disabled: false, before_not: None, reversed: false })
}

/// What is looked for.
#[derive(Debug, Clone, PartialEq)]
pub struct Ask { pub words: String, pub kind: Option<AddedModKind>, pub cat: Cat, /** Prefixes or suffixes only: 'P' or 'S'. */ pub side: Option<char> }

#[derive(Default)]
pub struct List {
    rows: Vec<Arc<Row>>,
    known: Known,
    gear: Gear,
    /// Every line it can roll, to tell what isn't usually on it.
    rolls: HashSet<String>,
    unique: bool,
    map: bool,
    poe2: bool,
    /// No mods are known to sell on it: all it can roll, prefixes and suffixes apart.
    sided: bool,
    /// "gloves".
    pub on: String,
}

/// A class's names in the game's files: by the copy, and by what it's searched as.
fn game_classes(item: &ParsedItem) -> Vec<String> {
    let copy = item.raw_text.lines().find_map(|l| l.trim().strip_prefix("Item Class: "));
    let by_copy = copy.map(|c| match c { "Quarterstaves" | "Warstaves" => "Warstaff", "Staves" => "Staff", "Foci" => "Focus", "Boots" => "Boots", "Gloves" => "Gloves", "Traps" => "TrapTool", "Abyss Jewels" => "AbyssJewel", c => c.strip_suffix('s').unwrap_or(c) }.to_owned());
    by_copy.into_iter().chain(runes::class_of(item).map(|c| match c.as_str() { "Abyss Jewel" => "AbyssJewel".into(), "Trap" => "TrapTool".into(), _ => c })).collect()
}
/// "Rings" is "rings", "Thrusting One Hand Swords" is "swords".
fn plural(item: &ParsedItem) -> String {
    let Some(copy) = item.raw_text.lines().find_map(|l| l.trim().strip_prefix("Item Class: ")) else { return "this".into() };
    ["Thrusting One Hand ", "One Hand ", "Two Hand "].iter().find_map(|p| copy.strip_prefix(p)).unwrap_or(copy).to_lowercase()
}
/// What corrupting this base can add, as the game writes it.
pub fn corruption(folder: &Path, data: &GameData, item: &ParsedItem) -> Vec<String> {
    let classes = game_classes(item);
    if data.is_poe2() {
        #[derive(Deserialize)]
        struct Enchant { text: String, on: HashMap<String, Option<String>> }
        #[derive(Deserialize)]
        struct File { enchants: Vec<Enchant> }
        let Ok(file) = crate::tables::read::<File>(folder, "poe2/corruption.json") else { return vec![] };
        let tags = runes::base_tags(data, item);
        // Some go only on bases of one kind of defence.
        return file.enchants.into_iter().filter(|e| classes.iter().find_map(|c| e.on.get(c)).is_some_and(|only| only.as_ref().is_none_or(|only| tags.as_ref().is_none_or(|t| only.split(',').any(|o| t.iter().any(|t| t == o)))))).map(|e| e.text).collect()
    }
    #[derive(Deserialize)]
    struct File { texts: Vec<String>, classes: HashMap<String, Vec<(usize, i32, f64)>> }
    let Ok(mut file) = crate::tables::read::<File>(folder, "corrupted-implicits.json") else { return vec![] };
    let mut seen = HashSet::new();
    classes.iter().find_map(|c| file.classes.remove(c)).into_iter().flatten().filter_map(|(t, ..)| file.texts.get(t).cloned()).filter(|t| seen.insert(t.clone())).collect()
}
/// What the numbers of a line can be, for a stat with this many: "Adds # to #" goes by its average.
fn range_of(line: &str, numbers: usize) -> Option<(f64, f64)> {
    let all = ranges_in(line);
    let of = all.get(..numbers).filter(|r| !r.is_empty())?;
    let mid = |v: f64| (v / numbers as f64 * 100.).round() / 100.;
    Some((mid(of.iter().map(|r| r.0).sum()), mid(of.iter().map(|r| r.1).sum())))
}
/// "vaal" and "corrupt" stand for the list, also half typed.
fn is_vaal(word: &str) -> bool { word.len() > 2 && ["vaal", "corruption", "corrupted"].iter().any(|w| w.starts_with(word)) }
fn words(q: &str) -> Vec<String> { q.to_lowercase().split(|c: char| c.is_whitespace() || "#%+".contains(c)).filter(|w| !w.is_empty()).map(str::to_owned).collect() }

/// The kind a corruption's mod is of: PoE 1's implicits, PoE 2's enchantments.
pub fn vaal_kind(poe2: bool) -> AddedModKind { if poe2 { Enchant } else { Implicit } }

/// The side a list keeps to: both when nothing that fits is on the one picked.
pub fn live_side(want: Option<char>, sides: [usize; 2]) -> Option<char> { want.filter(|s| sides[(*s == 'S') as usize] > 0) }

/// As Craft's lists say it.
pub fn side_word(side: char) -> &'static str { if side == 'P' { "Prefixes" } else { "Suffixes" } }

impl List {
    /// Reads files: off the window's thread.
    pub fn new(folder: &Path, data: &GameData, item: &ParsedItem, tiers: Option<&Tiers>, index: &Index, gear: Gear, known: Known, map: bool) -> List {
        let (poe2, unique) = (data.is_poe2(), item.rarity == Some(ItemRarity::Unique));
        let row = |hit: Hit, text: String, cat| Row { hit, text, range: None, tiers: vec![], side: None, cat, vaal: false, by: vec![] };
        if map {
            let rows = index.having(Explicit).map(|(at, e)| Arc::new(row(Hit::of(at, Explicit), e.stat_ref.clone(), about_map(&e.stat_ref)))).collect();
            return List { rows, gear, known, map, poe2, on: "maps".into(), ..Default::default() }
        }
        let mut rows: Vec<Row> = vec![];
        let rolls = tiers.and_then(|t| suggest::class_rolls(folder, data.game, t, item)).unwrap_or_default();
        let sided = !unique && known.popular.is_empty() && !rolls.is_empty();
        let mut rolled: HashMap<String, Vec<_>> = HashMap::new();
        for l in tiers.map_or(vec![], |t| if sided { t.lines_by_side(item) } else { t.lines_on(item) }) { rolled.entry(key(&l.template)).or_default().push(l) }
        let explicit = index.explicit_by_key();
        // "15% reduced" is -15% of an increase to the trade site.
        let less: HashMap<&str, usize> = index.having(Explicit).flat_map(|(at, e)| e.less.iter().map(move |l| (&**l, at))).collect();
        let mut had = HashSet::new();
        for k in &rolls {
            // "-0.3 seconds to" is a 0.3 of "-# seconds to".
            let plain = explicit.get(k).or_else(|| explicit.get(&format!("-{k}")));
            let turned = plain.is_none();
            let Some(&at) = plain.or_else(|| less.get(&**k)).filter(|at| had.insert(**at)) else { continue };
            let e = index.entry(&Hit::of(at, Explicit));
            // The number can be on the second of its lines.
            let with_number = |k: &String| rolled.get(k).is_some_and(|l| l.iter().any(|l| !l.steps.is_empty()));
            let whole = Some(k.clone()).filter(with_number).or_else(|| e.stat_ref.split('\n').map(key).find(with_number)).unwrap_or_else(|| k.clone());
            let lines = rolled.get(&whole).map_or(vec![None], |l| l.iter().map(Some).collect());
            // A number the trade site has in the words isn't part of the roll: "for each 100 current Mana".
            let numbers = e.stat_ref.matches('#').count();
            let way = |(a, b): (f64, f64)| if turned { (-b, -a) } else { (a, b) };
            for line in if sided { &lines[..] } else { &lines[lines.len() - 1..] } {
                // A stat named for its one fixed value: "Cannot cause Immobilisation buildup" is 100% less of it.
                let named = numbers == 0 && line.is_some_and(|l| !l.steps.is_empty());
                let rolls = line.filter(|l| named || l.template.matches('#').count() == numbers);
                let tiers: Vec<Rung> = rolls.map_or(vec![], |l| l.tiers.iter().enumerate().map(|(i, s)| { let (min, max) = way(*s); Rung { tier: i + 1, min, max } }).collect());
                let own = Row {
                    range: rolls.map(|l| &l.steps).filter(|s| !s.is_empty()).map(|s| (s.iter().map(|t| t.0).fold(f64::MAX, f64::min), s.iter().map(|t| t.1).fold(0., f64::max))).map(way),
                    side: line.map(|l| if l.prefix { 'P' } else { 'S' }), tiers, ..row(Hit::of(at, Explicit), line.filter(|_| named).map_or_else(|| e.stat_ref.clone(), |l| l.template.clone()), about(&e.stat_ref))
                };
                // The same line, asked for in its own way.
                for kind in [Crafted, Fractured] { if gear.has(e, kind) { rows.push(Row { hit: Hit::of(at, kind), ..own.clone() }) } }
                rows.push(own);
            }
        }
        // Those with a number: the others are a room's or a memory's, and are found by typing.
        for (at, e) in index.having(Pseudo).filter(|(_, e)| e.stat_ref.contains('#') && gear.has(e, Pseudo) && (about(&e.stat_ref) != Other || e.stat_ref.ends_with("Modifiers"))) { rows.push(row(Hit::of(at, Pseudo), e.stat_ref.clone(), about(&e.stat_ref))) }
        // What a Vaal Orb can add to this base.
        let kind = vaal_kind(poe2);
        let mut by_key: HashMap<String, usize> = HashMap::new();
        for (at, e) in index.having(kind) { for l in std::iter::once(&*e.stat_ref).chain(e.hay.split('\n')) { by_key.entry(key(l)).or_insert(at); } by_key.entry(key(&e.stat_ref.replace('\n', " "))).or_insert(at); }
        let mut vaal: Vec<Row> = vec![];
        for text in corruption(folder, data, item) {
            // The trade site has "reduced" as less than nothing.
            let less = text.contains(" reduced ") && !by_key.contains_key(&key(&text));
            let text = if less { text.replacen(" reduced ", " increased ", 1) } else { text };
            let whole = by_key.get(&key(&text)).or_else(|| by_key.get(&key(&text.replace('\n', " ")))).copied();
            let lines: Vec<(usize, &str)> = match whole { Some(at) => vec![(at, &text)], None => text.split('\n').filter_map(|l| Some((*by_key.get(&key(l))?, l))).collect() };
            for (at, line) in lines {
                let range = range_of(line, index.entry(&Hit::of(at, kind)).stat_ref.matches('#').count()).map(|r| if less { (-r.1, -r.0) } else { r });
                match vaal.iter_mut().find(|r| r.hit.at == at) {
                    Some(r) => if let (Some(had), Some(new)) = (&mut r.range, range) { *had = (had.0.min(new.0), had.1.max(new.1)) },
                    None => { let e = index.entry(&Hit::of(at, kind)); vaal.push(Row { range, vaal: true, ..row(Hit::of(at, kind), e.stat_ref.clone(), about(&e.stat_ref)) }) }
                }
            }
        }
        rows.extend(vaal);
        for (r, at) in gear.runes.iter().filter_map(|r| Some((r, index.having(Rune).filter(|(_, e)| e.stat_ref == r.stat_ref).last()?.0))) {
            match rows.iter_mut().find(|had| had.hit.at == at && !had.by.is_empty() && had.text == r.line) {
                Some(had) => had.by.push(r.rune.clone()),
                None => rows.push(Row { by: vec![r.rune.clone()], ..row(Hit { rune: Some(r.clone()), ..Hit::of(at, Rune) }, r.line.clone(), about(&r.line)) }),
            }
        }
        List { rows: rows.into_iter().map(Arc::new).collect(), known, gear, rolls: rolls.into_iter().collect(), unique, map, poe2, sided, on: plural(item) }
    }
    /// The categories down its left. A group's list starts with the item's own lines.
    pub fn cats(&self, group: bool) -> Vec<Cat> {
        let mut out = if group { vec![Own, First] } else { vec![First] };
        if !self.map { out.push(Corruption) }
        out.extend(if self.map { &ON_MAPS[..] } else { &ON_GEAR[..] });
        out
    }
    /// The first one goes by what is typed.
    pub fn first(&self, ask: &Ask) -> String {
        if !ask.words.trim().is_empty() { return "Matches".into() }
        match ask.kind { Some(k) => label(k).into(), None if self.map || self.unique || self.sided => "All".into(), None => "Suggested".into() }
    }
    /// Only its own mods are shown, whatever is typed: by side, not by kind.
    pub fn only(&self) -> bool { self.gear.only }
    pub fn is_unique(&self) -> bool { self.unique }
    /// What the list opens on: a unique's mods are fixed, but for what corrupting it can add.
    pub fn start(&self) -> Cat { if self.unique && self.rows.iter().any(|r| r.vaal) { Corruption } else { First } }
    fn vaal_head(&self) -> String { format!("{} on {}", if self.poe2 { "Corruption Enchantments" } else { "Corrupted Implicits" }, self.on) }
    fn head(&self, r: &Row) -> &'static str { if let Some(s) = r.side.filter(|_| self.sided && r.hit.kind == Explicit) { side_word(s) } else if r.vaal { if self.poe2 { "Corruption Enchantments" } else { "Corrupted Implicits" } } else { match r.hit.kind { Rune => "Runes and Soul Cores", k => label(k) } } }

    /// All that fits what is typed and the kind, in the order of the kinds; the ones it doesn't usually have at the end.
    fn found(&self, index: &Index, ask: &Ask) -> Vec<(bool, Arc<Row>)> {
        let ws = words(&ask.words);
        let fits = |r: &Row| {
            let (text, by) = (r.text.to_lowercase(), r.by.join("\n").to_lowercase());
            ws.iter().all(|w| text.contains(w.as_str()) || r.vaal && is_vaal(w) || by.contains(w.as_str()) || index.entry(&r.hit).hay.contains(w.as_str()))
        };
        let of_kind = |k: AddedModKind| match ask.kind { Some(want) => want == k, None => !ws.is_empty() || !matches!(k, Crafted | Fractured) };
        let mut out: Vec<(bool, Arc<Row>)> = self.rows.iter().filter(|r| of_kind(r.hit.kind) && fits(r)).map(|r| (false, r.clone())).collect();
        if self.map { return out }
        let corrupt = ws.iter().any(|w| is_vaal(w));
        let order = [Explicit, Pseudo, Implicit, Crafted, Fractured, Enchant, Rune];
        let sort = |out: &mut Vec<(bool, Arc<Row>)>| out.sort_by_key(|(unusual, r)| (*unusual, !(corrupt && r.vaal), order.iter().position(|k| *k == r.hit.kind), self.sided.then(|| (r.side, ON_GEAR.iter().position(|c| *c == r.cat)))));
        if ws.is_empty() || self.only() { sort(&mut out); return out }
        let had: Vec<(usize, AddedModKind)> = out.iter().map(|r| (r.1.hit.at, r.1.hit.kind)).collect();
        for h in index.search_up_to(60, &ask.words, ask.kind, &self.gear, &self.known.build).into_iter().filter(|h| h.rune.is_none() && !had.contains(&(h.at, h.kind))) {
            let e = index.entry(&h);
            let unusual = h.unusual || h.kind == Explicit && !self.rolls.is_empty() && e.option.is_none() && !e.hay.split('\n').any(|l| self.rolls.contains(&key(l))) && !e.less.iter().any(|l| self.rolls.contains(l));
            // Fractured and crafted as well only for what it can have.
            if matches!(h.kind, Crafted | Fractured) && (unusual || ask.kind.is_none()) { continue }
            out.push((unusual, Arc::new(Row { text: e.stat_ref.clone(), range: None, tiers: vec![], side: None, cat: about(&e.stat_ref), vaal: false, by: vec![], hit: h })));
        }
        sort(&mut out);
        out
    }
    /// `have`: the item's own stats, which are offered no more. `picked`: those of them ticked.
    pub fn look(&self, index: &Index, ask: &Ask, have: &[&str], picked: &[&str]) -> Look {
        let mut all = self.found(index, ask);
        if self.sided && ask.words.trim().is_empty() { all.retain(|r| r.1.hit.kind != Explicit || !have.contains(&&*index.entry(&r.1.hit).stat_ref)) }
        let sides = ['P', 'S'].map(|s| all.iter().filter(|r| r.1.side == Some(s)).count());
        if let Some(s) = live_side(ask.side, sides) { all.retain(|r| r.1.side == Some(s)) }
        let first = self.sections(&all, index, &Ask { cat: First, ..ask.clone() }, have, picked);
        let many = |s: &[Section]| s.iter().map(|s| s.rows.len()).sum::<usize>();
        let cats = [First].into_iter().chain([Corruption]).chain(ON_GEAR).chain(ON_MAPS).map(|c| (c, match c { First => many(&first), Corruption => all.iter().filter(|r| r.1.vaal).count(), c => all.iter().filter(|r| !r.0 && r.1.cat == c).count() })).collect();
        let typed = !ask.words.trim().is_empty();
        let kinds = KINDS.map(|k| if self.map || !typed { self.rows.iter().filter(|r| r.hit.kind == k.0).count() } else { self.found(index, &Ask { kind: Some(k.0), ..ask.clone() }).len() });
        Look { sections: if ask.cat == First { first } else { self.sections(&all, index, ask, have, picked) }, cats, kinds, sides }
    }
    fn sections(&self, all: &[(bool, Arc<Row>)], index: &Index, ask: &Ask, have: &[&str], picked: &[&str]) -> Vec<Section> {
        let typed = !ask.words.trim().is_empty();
        let mut out: Vec<Section> = vec![];
        let mut put = |head: String, r: Arc<Row>| match out.iter_mut().find(|s| s.head == head) { Some(s) => s.rows.push(r), None => out.push(Section { head, rows: vec![r] }) };
        if ask.cat == First && !typed && ask.kind.is_none() && !self.map {
            if self.unique {
                for (_, r) in all.iter().filter(|r| r.1.vaal) { put(self.vaal_head(), r.clone()) }
                for (_, r) in all.iter().filter(|r| !r.1.vaal) { put(self.head(r).into(), r.clone()) }
                return out;
            }
            if self.sided {
                for (_, r) in all.iter().filter(|r| r.1.hit.kind == Explicit) { put(self.head(r).into(), r.clone()) }
                return out;
            }
            for (hit, from) in suggest::suggest_up_to(24, index, &self.known, have, picked) {
                let Some(r) = self.rows.iter().find(|r| r.hit.at == hit.at && r.hit.kind == hit.kind) else { continue };
                put(match from { From::Build => "Your Build".into(), From::Like => "Like Your Picks".into(), From::Popular => format!("Popular on {}", self.on) }, r.clone());
            }
            for r in self.rows.iter().filter(|r| r.hit.kind == Pseudo && (r.cat == Open || !self.rolls.is_empty() && ["+#% total Elemental Resistance", "+# total maximum Life", "+#% total to Chaos Resistance"].contains(&&*r.text)) && !have.contains(&&*r.text)) { put(if r.cat == Open { "Open Slots" } else { "Totals" }.into(), r.clone()) }
            return out;
        }
        for (unusual, r) in all.iter().cloned() {
            match ask.cat {
                Corruption if !r.vaal => continue,
                Corruption => put(self.vaal_head(), r),
                First if unusual => put("Unusual on this item".into(), r),
                // All of a kind, by what they are about.
                First if !typed => put(r.cat.label().into(), r),
                First => put(self.head(&r).into(), r),
                cat if r.cat != cat || unusual => continue,
                cat if self.map => put(cat.label().into(), r),
                _ => put(self.head(&r).into(), r),
            }
        }
        out
    }
    pub fn gear(&self) -> &Gear { &self.gear }
    /// How far the number of an added mod goes.
    pub fn row_of(&self, stat_ref: &str, kind: AddedModKind, index: &Index) -> Option<&Arc<Row>> { self.rows.iter().find(|r| r.hit.kind == kind && index.entry(&r.hit).stat_ref == stat_ref) }
}
