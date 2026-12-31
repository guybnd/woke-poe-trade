//! The mods one kind of gear can roll (craft-mods.json for PoE 1,
//! poe2/mod-tiers.json for PoE 2: one shape).
use crate::Str;
use crate::catalysts::Types;
use crate::crafts::Cost;
use crate::harvest::Counts;
use crate::item::{CraftItem, ItemMod};
use crate::text::{RANGE, n, ranges, re, rolled, template, wording};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::ops::{Index, IndexMut};
use std::sync::Arc;
use woke_core::Game;
use woke_core::parser::item::ItemInfluence;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gen { Prefix, Suffix }
impl Gen {
    pub const BOTH: [Gen; 2] = [Gen::Prefix, Gen::Suffix];
    pub fn word(self) -> &'static str { match self { Gen::Prefix => "prefix", Gen::Suffix => "suffix" } }
    pub fn other(self) -> Gen { match self { Gen::Prefix => Gen::Suffix, Gen::Suffix => Gen::Prefix } }
    fn of(n: f64) -> Gen { if n == 1. { Gen::Prefix } else { Gen::Suffix } }
}
/// One of something for prefixes, one for suffixes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Sides<T> { pub prefix: T, pub suffix: T }
impl<T> Index<Gen> for Sides<T> { type Output = T; fn index(&self, g: Gen) -> &T { match g { Gen::Prefix => &self.prefix, Gen::Suffix => &self.suffix } } }
impl<T> IndexMut<Gen> for Sides<T> { fn index_mut(&mut self, g: Gen) -> &mut T { match g { Gen::Prefix => &mut self.prefix, Gen::Suffix => &mut self.suffix } } }
impl<T> Sides<T> {
    pub fn iter(&self) -> impl Iterator<Item = &T> { [&self.prefix, &self.suffix].into_iter() }
}

#[derive(Deserialize)]
struct Gear {
    cls: String,
    tag: String,
    // Side, family, level, text, name, weight, tier, tiers, guessed, tags (1 attack, 2 caster).
    mods: Vec<Vec<f64>>,
    // A base's own tags, and the mods those keep off it, by their place: "no_cold_spell_mods" on a Volatile Wand.
    #[serde(default)] not: Vec<(String, Vec<usize>)>,
    // Side, family, level, text, essence.
    #[serde(default)] essence: Vec<Vec<f64>>,
    // Side, family, level, text, name, tier, tiers.
    #[serde(default)] desecrated: Vec<Vec<f64>>,
    // The same: those only an Altered Collarbone brings.
    #[serde(default)] otherworldly: Vec<Vec<f64>>,
    // The same and the pool a rune unlocks ("Soul").
    #[serde(default)] pools: Vec<Vec<f64>>,
    #[serde(default)] alloy: Vec<Vec<f64>>,
    // PoE 1. Bases by name, and what a mod weighs on those, by its place: only a Bone Ring rolls the minion mods.
    #[serde(default)] bases: Vec<(Vec<String>, Vec<(usize, f64)>)>,
    // What an influence adds ("elder"): rows as `mods` has them.
    #[serde(default)] influence: HashMap<String, Vec<Vec<f64>>>,
}
/// Whose mods: of what base, with which tags. `rings`: with a ring's mods too (a Grasping Mail: "Can roll Ring Modifiers").
#[derive(Clone, Copy, Default)]
pub struct Of<'a> { pub name: &'a str, pub tags: &'a [String], pub rings: bool, pub influences: &'a [ItemInfluence] }
pub const INFLUENCES: [ItemInfluence; 6] = [ItemInfluence::Shaper, ItemInfluence::Elder, ItemInfluence::Crusader, ItemInfluence::Redeemer, ItemInfluence::Hunter, ItemInfluence::Warlord];
fn influence(i: ItemInfluence) -> &'static str { match i { ItemInfluence::Shaper => "shaper", ItemInfluence::Elder => "elder", ItemInfluence::Crusader => "crusader", ItemInfluence::Redeemer => "redeemer", ItemInfluence::Hunter => "hunter", ItemInfluence::Warlord => "warlord" } }
#[derive(Deserialize)]
struct File { #[serde(default)] source: String, #[serde(default)] built: String, texts: Vec<Str>, words: Vec<Str>, /** The mods each catalyst raises, by their texts. */ #[serde(default)] types: Vec<(String, Vec<usize>)>,
    // PoE 1, for the bench and Harvest: what crafts cost, what mods count as, the elements' twins, and by class
    // side, family, level, text, name, tier, tiers, tags, cost.
    #[serde(default)] costs: Vec<Cost>, #[serde(default)] tags: Vec<(String, Vec<usize>)>, #[serde(default)] turns: Vec<(String, String, String, Vec<usize>)>, #[serde(default)] bench: HashMap<String, Vec<Vec<f64>>>,
    // PoE 2: a mod in fire, cold, lightning and chaos: side, family, level, text, name.
    #[serde(default)] aldur: Vec<[Option<[usize; 5]>; 4]>,
    classes: crate::data::InOrder<Gear> }

/// A game's mods of every kind of gear. About 1 MB of JSON: read it off the window's thread.
pub struct ModFile { file: File, pub game: Game, /** What each mod counts as, for catalysts. */ pub types: Arc<Types>, /** And for Harvest and PoE 2's Homogenising omens. */ counts: Arc<Counts> }
impl ModFile {
    pub fn load(data: &std::path::Path, game: Game) -> Result<ModFile, String> {
        let file: File = crate::data::read(data, if game == Game::Poe2 { "poe2/mod-tiers.json" } else { "craft-mods.json" })?;
        let counts = Arc::new(Counts::new(&file.texts, &file.tags, &file.turns));
        let made = |m: &[usize; 5]| CraftMod::new(file.words[m[4]].clone(), Gen::of(m[0] as f64), file.words[m[1]].clone(), m[2] as i32, file.texts[m[3]].clone());
        let elements = file.aldur.iter().map(|r| std::array::from_fn(|k| r[k].as_ref().map(made))).collect();
        Ok(ModFile { types: Types::new(game, &file.texts, &file.types, counts.clone(), elements).into(), counts, file, game })
    }
    /// Where it's from, and of when.
    pub fn source(&self) -> String { format!("{}, {}", self.file.source, self.file.built) }
    pub fn has(&self, kind: &str) -> bool { self.gear(kind).is_some() }
    pub fn kinds(&self) -> impl Iterator<Item = &str> { self.file.classes.0.iter().map(|c| c.0.as_str()) }
    fn gear(&self, kind: &str) -> Option<&Gear> { self.file.classes.0.iter().find(|c| c.0 == kind).map(|c| &c.1) }
    /// PoE 2: a base's kind by its class and tags. A jewel has its own by its name.
    pub(crate) fn kind_of(&self, name: &str, category: &str, tags: &[String]) -> Option<&str> {
        let classes = &self.file.classes.0;
        if category == "Jewel" { let key = name.replace(' ', "_"); return classes.iter().find(|c| c.0 == key).map(|c| c.0.as_str()) }
        let cls = match category { "Charm" => "UtilityFlask", "Flask" if re!(r"\bMana Flask$").is_match(name) => "ManaFlask", "Flask" => "LifeFlask", c => c };
        let mine = || classes.iter().filter(|c| c.1.cls == cls);
        mine().find(|c| !c.1.tag.is_empty() && c.1.tag.split(',').all(|t| tags.iter().any(|x| x == t))).or_else(|| mine().find(|c| c.1.tag.is_empty())).map(|c| c.0.as_str())
    }
}

#[derive(Clone, Debug)]
pub struct CraftMod {
    pub name: Str,
    pub side: Gen,
    /// Its families joined by "+": one that is on the item can't roll again.
    pub family: Str,
    parts: Box<[Str]>,
    pub level: i32,
    /// "+(30-39) to maximum Life"; lines are joined by "\n".
    pub text: Str,
    /// `text` without its numbers.
    pub words: Str,
    /// Where `text` comes among the pool's when sorted.
    place: u32,
    /// How often it spawns on this kind of gear; 0 when not known.
    pub weight: f64,
    /// Borrowed from the nearest tier (PoE 2's data).
    pub guessed: bool,
    /// 1 is the best.
    pub tier: i32,
    pub tiers: i32,
    /// Only with a rune that unlocks its pool ("Soul").
    pub pool: Option<Str>,
    pub attack: bool,
    pub caster: bool,
    /// Only an influenced item rolls it.
    pub influence: bool,
    /// What the bench takes for it.
    pub cost: Cost,
}
impl CraftMod {
    pub fn new(name: Str, side: Gen, family: Str, level: i32, text: Str) -> CraftMod {
        CraftMod { parts: parts(&family), words: template(&text).into(), name, side, family, level, text, place: 0, weight: 0., guessed: false, tier: 1, tiers: 1, pool: None, attack: false, caster: false, influence: false, cost: vec![] }
    }
    pub fn families(&self) -> &[Str] { &self.parts }
    /// Two mods that share a family can't both be on an item.
    pub fn clashes(&self, families: &[Str]) -> bool { self.parts.iter().any(|p| families.contains(p)) }
    pub(crate) fn order(&self, other: &CraftMod) -> std::cmp::Ordering { self.place.cmp(&other.place) }
}
/// "A+B" is A and B.
pub fn parts(family: &str) -> Box<[Str]> { if family.is_empty() { [].into() } else { family.split('+').map(Str::from).collect() } }

/// A Liquid Emotion's mod (PoE 2): added crafted once a random mod goes.
#[derive(Clone, Debug, PartialEq)]
pub struct Emotion { pub name: Str, /** It stays (Potent Liquid Contempt). */ pub fractured: bool, /** The other mods it may add instead. */ pub alts: Vec<Essence> }

#[derive(Clone, Debug, PartialEq)]
pub struct Essence {
    pub essence: Str,
    pub side: Gen,
    pub family: Str,
    pub level: i32,
    pub text: Str,
    /// `text` without its numbers.
    pub words: Str,
    pub emotion: Option<Emotion>,
    /// A PoE 2 alloy: it swaps a random modifier of a Rare item for its own.
    pub alloy: bool,
    /// Every side it can add its mod to. PoE 2's Essence of the Abyss adds "Mark of the
    /// Abyssal Lord" as a prefix or a suffix (the game's EssenceMods row has both, 50/50).
    pub sides: Vec<Gen>,
}
impl Essence {
    pub fn new(essence: Str, side: Gen, family: Str, level: i32, text: Str) -> Essence { Essence { words: template(&text).into(), essence, side, family, level, text, emotion: None, alloy: false, sides: vec![side] } }
    /// Its guaranteed mod as the data's are: no weight, one tier.
    pub fn as_mod(&self, side: Gen) -> CraftMod { CraftMod::new(self.essence.clone(), side, self.family.clone(), self.level, self.text.clone()) }
    pub fn alts(&self) -> &[Essence] { self.emotion.as_ref().map_or(&[], |e| &e.alts) }
}

/// Rows of one essence and text on two sides, as one essence with both.
fn merge_sides(list: impl Iterator<Item = Essence>) -> Vec<Essence> {
    let mut out: Vec<Essence> = vec![];
    let mut by: HashMap<(Str, Str, bool), usize> = HashMap::new();
    for e in list {
        let k = (e.essence.clone(), e.text.clone(), e.alloy);
        match by.get(&k) {
            Some(&i) if !out[i].sides.contains(&e.side) => out[i].sides.push(e.side),
            Some(_) => out.push(e),
            None => { by.insert(k, out.len()); out.push(e) }
        }
    }
    out
}

/// How often a mod a rune unlocks comes once it is in: Craft of Exile's numbers (December 2026), on the scale of the
/// item's own. The game's files have none, and no numbers for the Genesis Tree's: those are as likely.
fn rune_weight(pool: &str, m: &CraftMod) -> f64 {
    let (level, has) = (m.level, |all: &[&str]| all.iter().any(|t| m.text.contains(t)));
    let rare = match pool {
        "Soul" => true,
        "Destruction" => return if has(&["Elemental Damage"]) { 250. } else { 500. },
        "Decay" => has(&["Curse Duration", "Curse Activation"]),
        "Marksman" => has(&["to Level of all"]) || (level >= 75 && has(&["Critical Hit Chance", "chance to Pierce", "Chain an additional time"])),
        "Chronomancy" => level >= 78 && !has(&["while Sprinting"]),
        "Berserking" => level >= 75 && has(&["Damage with Warcries", "effect of Fully Broken Armour"]),
        _ => return 1.,
    };
    if rare { 500. } else { 1000. }
}

/// One kind of gear's mods ("Helmets_str_int", "Rings"). Its mods are told apart by where they are: `same`.
pub struct ModPool {
    pub game: Game,
    pub kind: Str,
    pub mods: Vec<Arc<CraftMod>>,
    pub essences: Vec<Essence>,
    pub desecrated: Vec<Arc<CraftMod>>,
    /// The desecrated mods only an Altered Collarbone brings.
    pub otherworldly: Vec<Arc<CraftMod>>,
    /// Those runes unlock.
    pub unlocked: Vec<Arc<CraftMod>>,
    /// What the crafting bench adds (PoE 1).
    pub bench: Vec<Arc<CraftMod>>,
    /// What each counts as: for Harvest (PoE 1), for the Homogenising omens (PoE 2).
    pub counts: Arc<Counts>,
}
/// Whether an item's mod is this one of the data's.
pub fn same(m: &ItemMod, of: &Arc<CraftMod>) -> bool { m.data.as_ref().is_some_and(|d| Arc::ptr_eq(d, of)) }

impl ModPool {
    pub fn new(kind: &str, file: &ModFile) -> ModPool { ModPool::of_base(kind, file, Of::default()) }
    /// Every mod an item of this kind can have come by, on whatever base and influence.
    pub fn wide(kind: &str, file: &ModFile) -> ModPool { ModPool::read(kind, file, Of { influences: &INFLUENCES, ..Of::default() }) }
    /// As this base has it: without what can't roll there.
    pub fn of_base(kind: &str, file: &ModFile, of: Of) -> ModPool {
        let mut own = ModPool::read(kind, file, of);
        if of.rings {
            let ring = ModPool::read("Rings", file, Of::default());
            let more = |own: &mut Vec<Arc<CraftMod>>, ring: Vec<Arc<CraftMod>>| for m in ring { if !own.iter().any(|x| x.side == m.side && x.name == m.name && x.family == m.family && x.text == m.text) { own.push(m) } };
            more(&mut own.mods, ring.mods);
            more(&mut own.desecrated, ring.desecrated);
            // One order for all of them.
            let mut all: Vec<Str> = own.all().map(|m| m.text.clone()).collect::<HashSet<_>>().into_iter().collect();
            all.sort_by(|a, b| woke_base::names::by_name(a, b));
            let place: HashMap<Str, u32> = all.into_iter().zip(0..).collect();
            for m in own.mods.iter_mut().chain(&mut own.desecrated).chain(&mut own.unlocked).chain(&mut own.otherworldly) { *m = Arc::new(CraftMod { place: place[&m.text], ..(**m).clone() }) }
        }
        own
    }
    fn read(kind: &str, file: &ModFile, of: Of) -> ModPool {
        let File { texts, words, .. } = &file.file;
        let gear = file.gear(kind);
        let at = |m: &[f64], i: usize| m.get(i).copied().unwrap_or(0.);
        let word = |m: &[f64], i: usize| words[at(m, i) as usize].clone();
        let made = |m: &Vec<f64>| CraftMod::new(word(m, 4), Gen::of(m[0]), word(m, 1), m[2] as i32, texts[m[3] as usize].clone());
        let tiered = |m: &Vec<f64>, i: usize| CraftMod { tier: at(m, i) as i32, tiers: at(m, i + 1) as i32, ..made(m) };
        let list = |of: fn(&Gear) -> &Vec<Vec<f64>>| gear.into_iter().flat_map(move |g| of(g));
        let off: HashSet<usize> = gear.into_iter().flat_map(|g| &g.not).filter(|n| n.0.split(',').all(|t| of.tags.iter().any(|x| x == t))).flat_map(|n| n.1.iter().copied()).collect();
        let here: HashMap<usize, f64> = gear.into_iter().flat_map(|g| &g.bases).find(|b| b.0.iter().any(|n| n == of.name)).map_or(HashMap::new(), |b| b.1.iter().copied().collect());
        let row = |m: &Vec<f64>, weight| CraftMod { weight, guessed: at(m, 8) != 0., attack: at(m, 9) as u8 & 1 != 0, caster: at(m, 9) as u8 & 2 != 0, ..tiered(m, 6) };
        let mut mods: Vec<CraftMod> = list(|g| &g.mods).enumerate().filter(|m| !off.contains(&m.0) && here.get(&m.0) != Some(&0.)).map(|(i, m)| row(m, here.get(&i).copied().unwrap_or(m[5]))).collect();
        mods.extend(gear.into_iter().flat_map(|g| of.influences.iter().filter_map(|i| g.influence.get(influence(*i)))).flatten().map(|m| CraftMod { influence: true, ..row(m, m[5]) }));
        let mut desecrated: Vec<CraftMod> = list(|g| &g.desecrated).map(|m| tiered(m, 5)).collect();
        let mut otherworldly: Vec<CraftMod> = list(|g| &g.otherworldly).map(|m| tiered(m, 5)).collect();
        let mut unlocked: Vec<CraftMod> = list(|g| &g.pools).map(|m| { let (pool, m) = (word(m, 7), tiered(m, 5)); CraftMod { weight: rune_weight(&pool, &m), pool: Some(pool), ..m } }).collect();
        let mut bench: Vec<CraftMod> = gear.and_then(|g| file.file.bench.get(&g.cls)).into_iter().flatten().map(|m| CraftMod { attack: at(m, 7) as u8 & 1 != 0, caster: at(m, 7) as u8 & 2 != 0, cost: file.file.costs[at(m, 8) as usize].clone(), ..tiered(m, 5) }).collect();
        let mut sorted: Vec<Str> = mods.iter().chain(&desecrated).chain(&unlocked).chain(&otherworldly).chain(&bench).map(|m| m.text.clone()).collect::<HashSet<_>>().into_iter().collect();
        sorted.sort_by(|a, b| woke_base::names::by_name(a, b));
        let place: HashMap<Str, u32> = sorted.into_iter().zip(0..).collect();
        for m in mods.iter_mut().chain(&mut desecrated).chain(&mut unlocked).chain(&mut otherworldly).chain(&mut bench) { m.place = place[&m.text] }
        let essence = |m: &Vec<f64>, alloy| Essence { alloy, ..Essence::new(word(m, 4), Gen::of(m[0]), word(m, 1), m[2] as i32, texts[m[3] as usize].clone()) };
        let arcs = |l: Vec<CraftMod>| l.into_iter().map(Arc::new).collect();
        // Alloys ride with the essences: held, used and listed the same way.
        let essences = merge_sides(list(|g| &g.essence).map(|m| essence(m, false)).chain(list(|g| &g.alloy).map(|m| essence(m, true))));
        ModPool { game: file.game, kind: kind.into(), mods: arcs(mods), essences, desecrated: arcs(desecrated), otherworldly: arcs(otherworldly), unlocked: arcs(unlocked), bench: arcs(bench), counts: file.counts.clone() }
    }
    /// What this item rolls: the mods its runes unlock are among the others then, one pool and one set of chances.
    pub fn opened(self: &Arc<ModPool>, item: &CraftItem) -> Arc<ModPool> {
        let open = item.opens();
        let (now, shut): (Vec<_>, Vec<_>) = self.unlocked.iter().cloned().partition(|m| m.pool.as_ref().is_some_and(|p| open.contains(p)));
        if now.is_empty() { return self.clone() }
        ModPool { game: self.game, kind: self.kind.clone(), mods: self.mods.iter().cloned().chain(now).collect(), essences: self.essences.clone(), desecrated: self.desecrated.clone(), otherworldly: self.otherworldly.clone(), unlocked: shut, bench: self.bench.clone(), counts: self.counts.clone() }.into()
    }
    /// Whether any mod has a known weight (PoE 2's flasks, jewels and charms have none).
    pub fn weighted(&self) -> bool { self.mods.iter().any(|m| m.weight > 0.) }
    /// Whether much of its weight is worked out from like kinds, not measured (a sword's, an axe's).
    pub fn estimated(&self) -> bool { let w = |g: bool| self.mods.iter().filter(|m| m.guessed || !g).map(|m| m.weight).sum::<f64>(); w(true) > 0.2 * w(false) }
    pub fn all(&self) -> impl Iterator<Item = &Arc<CraftMod>> { self.mods.iter().chain(&self.desecrated).chain(&self.unlocked).chain(&self.otherworldly) }
    /// What a bone can bring: an Altered Collarbone the otherworldly ones too.
    pub fn bones(&self, otherworldly: bool) -> impl Iterator<Item = &Arc<CraftMod>> { self.desecrated.iter().chain(self.otherworldly.iter().filter(move |_| otherworldly)) }
    pub fn is_otherworldly(&self, m: &Arc<CraftMod>) -> bool { self.otherworldly.iter().any(|o| Arc::ptr_eq(o, m)) }

    /// The mod an advanced copy names ({ Prefix Modifier "Hale" (Tier: 10) }). A name can
    /// sit on more than one mod: the tier and the item's lines narrow it.
    pub fn find(&self, name: &str, side: Gen, tier: Option<i32>, lines: &[String]) -> Option<Arc<CraftMod>> {
        let mut all: Vec<&Arc<CraftMod>> = self.all().filter(|m| &*m.name == name && m.side == side).collect();
        if !all.is_empty() && !lines.is_empty() {
            let want: HashSet<String> = lines.iter().map(|l| wording(l)).collect();
            let same: Vec<_> = all.iter().copied().filter(|m| m.words.split('\n').all(|l| want.contains(l))).collect();
            // The name is another mod's by now (an item from an older patch): its wording says more.
            if !same.is_empty() { all = same } else {
                if let Some(m) = self.by_wording(side, lines) { return Some(m) }
                // Nothing is worded like it: the name's only if it is the same stat reworded, never another.
                let own = stat_words(lines.iter().map(String::as_str));
                all.retain(|m| stat_words(m.text.split('\n')) == own);
                if all.is_empty() { return None }
            }
        }
        let Some(named) = tier.and_then(|t| all.iter().find(|m| m.tier == t)).or(all.first()) else { return self.by_wording(side, lines) };
        // The copy prints another range than the data has for that name, and its roll isn't in the
        // data's: a patch moved the tiers. The one holding the roll. A mod with no range to print
        // ("15% increased Movement Speed"): its tier number says so.
        let moved = other_range(named, lines) || (tier.is_some_and(|t| named.tier != t) && !lines.iter().any(|l| !printed(l).is_empty()));
        if moved && !holds(named, lines) && let Some(m) = self.by_wording(side, lines) { return Some(m) }
        Some((*named).clone())
    }

    /// A mod only an essence gives ("of the Essence"), by its wording. (An item "Bears the
    /// Mark of the Abyssal Lord"; the essence's row leaves out "Bears the".)
    pub fn essence_mod(&self, side: Gen, lines: &[String]) -> Option<CraftMod> {
        let want = lines.iter().map(|l| { let w = wording(l); match w.strip_prefix("Bears the ") { Some(m) if m.starts_with("Mark ") => m.to_owned(), _ => w } }).collect::<Vec<_>>().join("\n");
        if want.is_empty() { return None }
        let same: Vec<&Essence> = self.essences.iter().filter(|e| e.sides.contains(&side) && *e.words == *want).collect();
        // Several grades share a wording: the one whose range holds the item's numbers.
        let values: Vec<Vec<f64>> = lines.iter().map(|l| rolled(l)).collect();
        same.iter().find(|e| fits_all(&e.text, &values)).or(same.first()).map(|e| e.as_mod(side))
    }

    /// A mod by its wording alone, for a name the data doesn't know: the tier whose ranges
    /// hold the item's numbers, else the closest.
    pub fn by_wording(&self, side: Gen, lines: &[String]) -> Option<Arc<CraftMod>> { self.worded(self.all(), side, lines) }
    pub(crate) fn worded<'a>(&self, all: impl Iterator<Item = &'a Arc<CraftMod>>, side: Gen, lines: &[String]) -> Option<Arc<CraftMod>> {
        if lines.is_empty() { return None }
        let want: Vec<String> = lines.iter().map(|l| wording(l)).collect();
        let same: Vec<&Arc<CraftMod>> = all.filter(|m| m.side == side && m.words.split('\n').eq(want.iter().map(String::as_str))).collect();
        if same.len() <= 1 { return same.first().map(|m| (*m).clone()) }
        let values: Vec<Vec<f64>> = lines.iter().map(|l| rolled(l)).collect();
        same.iter().find(|m| fits_all(&m.text, &values)).copied().or_else(|| closest(&same, &values)).cloned()
    }
}

fn fits(text: &str, values: &[f64]) -> bool {
    let r = ranges(text);
    r.len() == values.len() && r.iter().zip(values).all(|((a, b), v)| v >= a && v <= b)
}
fn fits_all(text: &str, values: &[Vec<f64>]) -> bool { text.split('\n').enumerate().all(|(i, l)| values.get(i).is_some_and(|v| fits(l, v))) }
/// Whether the mod holds an item's numbers, line by line, in any order.
pub(crate) fn holds(m: &CraftMod, lines: &[String]) -> bool { m.text.split('\n').zip(m.words.split('\n')).all(|(l, words)| lines.iter().any(|x| wording(x) == words && fits(l, &rolled(x)))) }
/// The ranges a line prints.
fn printed(text: &str) -> Vec<(f64, f64)> { RANGE.captures_iter(text).map(|c| { let (a, b) = (n(&c[1]), n(&c[2])); (a.min(b), a.max(b)) }).collect() }
/// Whether a copy prints a range the data's mod doesn't have ("+44(40-45)%" on a "(42-45)%" mod).
fn other_range(m: &CraftMod, lines: &[String]) -> bool {
    m.text.split('\n').zip(m.words.split('\n')).any(|(l, words)| {
        let own = lines.iter().find(|x| wording(x) == words).map_or(vec![], |x| printed(x));
        !own.is_empty() && own != printed(l)
    })
}
/// The stat a mod is about however it's phrased: its capitalised words, and "more" or "less".
fn stat_words<'a>(lines: impl Iterator<Item = &'a str>) -> Vec<Vec<&'a str>> {
    let mut out: Vec<Vec<&str>> = lines.map(|l| { let mut w: Vec<&str> = re!(r"(?-u:\b)(?:[A-Z][a-z]+|more|less)(?-u:\b)").find_iter(l).map(|m| m.as_str()).collect(); w.sort(); w }).collect();
    out.sort();
    out
}
/// The mod whose ranges' middles are nearest these numbers, each in its own size.
fn closest<'a>(mods: &[&'a Arc<CraftMod>], values: &[Vec<f64>]) -> Option<&'a Arc<CraftMod>> {
    let off = |m: &CraftMod| m.text.split('\n').enumerate().fold(0., |sum, (i, l)| sum + ranges(l).iter().enumerate().fold(0., |k, (j, (a, b))| {
        let v = values[i].get(j).copied().unwrap_or(0.);
        k + (v - (a + b) / 2.).abs() / v.abs().max(1.)
    }));
    let mut best = *mods.first()?;
    for m in &mods[1..] { if off(m) < off(best) { best = m } }
    Some(best)
}
