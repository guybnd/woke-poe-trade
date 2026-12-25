//! What a jewel's seed does to each passive, worked out as the game does: a small random
//! generator started from the passive's number and the seed picks what it becomes, and an
//! Abyss jewel's seed also picks which passives it reaches (timeless/engine.ts). The tables
//! are made by scripts/build-timeless-data.mjs.
use serde::Deserialize;
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Jewel { Vaal, Karui, Maraketh, Templar, Eternal, Kalguur, Tecrod, Ulaman, Kurgal, Amanamu, Zorath }
use Jewel::*;
pub const JEWELS: [Jewel; 11] = [Vaal, Karui, Maraketh, Templar, Eternal, Kalguur, Tecrod, Ulaman, Kurgal, Amanamu, Zorath];
pub struct Rule {
    /// As the settings keep it.
    pub id: &'static str,
    pub item: &'static str,
    pub base: &'static str,
    pub min: u32,
    pub max: u32,
    /// The number on the jewel goes up in steps of this.
    pub step: u32,
    /// Whether small attribute passives and small ones are replaced, or only added to.
    small: [bool; 2],
    /// The chance, in 101, that a notable is replaced.
    notable: u32,
    /// Its seed picks the passives it reaches.
    pub spreads: bool,
    /// It changes the passives between its socket and your class's start, and one notable of your ascendancy.
    pub walks: bool,
}
const fn rule(id: &'static str, item: &'static str, (min, max, step): (u32, u32, u32), small: [bool; 2], notable: u32) -> Rule { Rule { id, item, base: "Timeless Jewel", min, max, step, small, notable, spreads: false, walks: false } }
const fn abyss(id: &'static str, item: &'static str, base: &'static str, spreads: bool) -> Rule { Rule { base, spreads, walks: !spreads, ..rule(id, item, (100, 8000, 1), [true, true], 0) } }
static RULES: [Rule; 11] = [
    rule("vaal", "Glorious Vanity", (100, 8000, 1), [true, true], 100),
    rule("karui", "Lethal Pride", (10000, 18000, 1), [false, false], 0),
    rule("maraketh", "Brutal Restraint", (500, 8000, 1), [false, false], 0),
    rule("templar", "Militant Faith", (2000, 10000, 1), [true, false], 20),
    rule("eternal", "Elegant Hubris", (2000, 160000, 20), [true, true], 100),
    rule("kalguur", "Heroic Tragedy", (100, 8000, 1), [false, false], 100),
    abyss("tecrod", "Festering Vengeance", "Murderous Eye Jewel", true),
    abyss("ulaman", "Extinguishing Grasp", "Searching Eye Jewel", true),
    abyss("kurgal", "Baleful Dominion", "Hypnotic Eye Jewel", true),
    abyss("amanamu", "Destructive Aspiration", "Ghastly Eye Jewel", true),
    abyss("zorath", "Reclaimed Malevolence", "Assembled Eye Jewel", false),
];
impl Jewel {
    pub fn rule(self) -> &'static Rule { &RULES[self as usize] }
    pub fn of_id(id: &str) -> Option<Jewel> { JEWELS.into_iter().find(|j| j.rule().id == id) }
    pub fn of_item(name: &str) -> Option<Jewel> { JEWELS.into_iter().find(|j| j.rule().item == name) }
    /// Whether it changes what is in its ring.
    pub fn ringed(self) -> bool { !self.rule().spreads && !self.rule().walks }
}
impl Rule {
    pub(super) fn replaces_small(&self, k: Kind) -> bool { self.small[usize::from(k == Kind::Small)] }
    pub(super) fn replaces_notables(&self) -> bool { self.notable > 0 }
    pub(super) fn replaces_every_notable(&self) -> bool { self.notable >= 100 }
    pub fn seeds(&self) -> u32 { (self.max - self.min) / self.step + 1 }
    pub fn seed(&self, at: u32) -> u32 { self.min + at * self.step }
}

/// The kinds of passive, as the tables number them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind { Attribute, Small, Notable, Keystone, /** Only Zorath's jewel changes one. */ Ascendancy }
pub const KINDS: [Kind; 5] = [Kind::Attribute, Kind::Small, Kind::Notable, Kind::Keystone, Kind::Ascendancy];
impl Kind { fn of(n: u8) -> Option<Kind> { KINDS.get(usize::from(n).checked_sub(1)?).copied() } }

#[derive(Debug, Deserialize)]
struct RowFile { jewel: usize, types: Vec<u8>, weight: u32, name: Option<String>, stats: Vec<(usize, i32, i32)>, add: Option<(i32, i32)>, lines: Vec<String>, icon: Option<usize> }
/// What a passive can become or be given.
#[derive(Debug)]
pub struct Row {
    jewel: usize, kinds: Vec<Kind>, weight: u32,
    /// A new passive's.
    pub name: Option<String>,
    /// Each stat's number, lowest and highest roll.
    pub stats: Vec<(usize, i32, i32)>,
    /// It's a handful of the added ones instead (Might of the Vaal).
    add: Option<(i32, i32)>,
    pub lines: Vec<String>,
    /// A place in `art`.
    pub icon: Option<usize>,
}
#[derive(Deserialize)]
struct Asc(String, u32, u32, Vec<u32>, #[serde(default)] Vec<usize>);
#[derive(Deserialize)]
struct File { stats: Vec<String>, #[serde(default)] art: Vec<String>, #[serde(default)] keystones: HashMap<String, usize>, skills: Vec<RowFile>, adds: Vec<RowFile>, #[serde(default)] asc: Vec<Asc>, nodes: Vec<(u32, u8, u32, Vec<u32>)> }

// ---- the generator (TinyMT32, started from two numbers) ----

struct Dice([u32; 4]);
impl Dice {
    fn step(&mut self) {
        let [s0, s1, s2, s3] = self.0;
        let mut a = s3;
        let mut b = (s0 & 0x7FFF_FFFF) ^ s1 ^ s2;
        a ^= a << 1;
        b ^= (b >> 1) ^ a;
        let odd = 0u32.wrapping_sub(b & 1);
        self.0 = [s1, s2 ^ (odd & 0x8F70_11EE), a ^ (b << 10) ^ (odd & 0xFC78_FF1F), b];
    }
    fn warm(mut self) -> Dice { for _ in 0..8 { self.step() } self }
    fn new(a: u32, b: u32) -> Dice {
        let mut m = [0x4033_6050u32, 0xCFA3_723C, 0x3CAC_5F6F, 0x3793_FDFF];
        let mut i = 1usize;
        for r in 0..7 {
            let mut x = m[i] ^ m[(i + 1) & 3] ^ m[(i + 3) & 3];
            x = (x ^ (x >> 27)).wrapping_mul(0x0019_660D);
            m[(i + 1) & 3] = m[(i + 1) & 3].wrapping_add(x);
            x = x.wrapping_add(match r { 0 => a, 1 => b, _ => 0 }).wrapping_add(i as u32);
            m[(i + 2) & 3] = m[(i + 2) & 3].wrapping_add(x);
            m[i] = x;
            i = (i + 1) & 3;
        }
        for _ in 0..4 {
            let mut x = m[i].wrapping_add(m[(i + 1) & 3]).wrapping_add(m[(i + 3) & 3]);
            x = (x ^ (x >> 27)).wrapping_mul(0x5D58_8B65);
            m[(i + 1) & 3] ^= x;
            x = x.wrapping_sub(i as u32);
            m[(i + 2) & 3] ^= x;
            m[i] = x;
            i = (i + 1) & 3;
        }
        Dice(m).warm()
    }
    /// Started from one number, as the pick in an ascendancy is.
    fn one(seed: u32) -> Dice {
        let mut m = [seed, 0x8F70_11EE, 0xFC78_FF1F, 0x3793_FDFF];
        for i in 1..8usize { let x = m[(i - 1) & 3]; m[i & 3] ^= (i as u32).wrapping_add(0x6C07_8965u32.wrapping_mul(x ^ (x >> 30))) }
        Dice(m).warm()
    }
    fn next(&mut self) -> u32 {
        self.step();
        let b = self.0[0].wrapping_add(self.0[2] >> 8);
        self.0[3] ^ b ^ (0u32.wrapping_sub(b & 1) & 0x3793_FDFF)
    }
    /// 0 to n - 1. Draws past the last whole multiple of n are thrown away: that decides about 1 result in 50,000.
    fn below(&mut self, n: u32) -> u32 {
        // How many numbers there are past it.
        let spare = 0u32.wrapping_sub(n) % n;
        let mut v = self.next();
        while spare > 0 && v >= 0u32.wrapping_sub(spare) { v = self.next() }
        v % n
    }
    fn roll(&mut self, lo: i32, hi: i32) -> i32 { if hi > lo { lo + self.below((hi - lo + 1) as u32) as i32 } else { lo } }
}

// ---- one passive ----

/// A row by its place among all of them, and where its rolls are in `Made::rolls`.
#[derive(Clone, Copy, Debug)]
pub struct Change { pub row: usize, from: usize, n: usize }
/// What a passive becomes, or none when the jewel only adds to it, and what it is given.
#[derive(Clone, Debug, Default)]
pub struct Made { pub skill: Option<Change>, pub adds: Vec<Change>, rolls: Vec<i32> }
impl Made {
    pub fn rolls(&self, c: &Change) -> &[i32] { &self.rolls[c.from..c.from + c.n] }
    pub fn all(&self) -> impl Iterator<Item = &Change> { self.skill.iter().chain(&self.adds) }
}
#[derive(Default)]
struct Pool { rows: Vec<usize>, total: u32 }
/// How many passives a spread takes before it stops.
const SPREAD: usize = 59;
struct Ascendancy { name: String, class_start: u32, start: u32, notables: Vec<u32>, art: Vec<usize> }

pub struct Timeless {
    pub stats: Vec<String>,
    /// Pictures in images/timeless, by file name.
    pub art: Vec<String>,
    pub keystones: HashMap<String, usize>,
    pub rows: Vec<Row>,
    /// By jewel, kind, and whether it's an addition.
    pools: Vec<Pool>,
    /// The passives in the file's order. What follows is by that place, as is everything inside.
    ids: Vec<u32>,
    at: HashMap<u32, usize>,
    links: Vec<Vec<u32>>,
    /// The same by place, for the walk.
    near: Vec<Vec<usize>>,
    weight: Vec<u32>,
    kind: Vec<Option<Kind>>,
    asc: Vec<Ascendancy>,
    /// The ascendancy a passive is in.
    asc_of: HashMap<u32, usize>,
}
pub struct Way { /** From the one beside the start back to the one beside the socket. */ pub nodes: Vec<u32>, /** Another way is as short, and which one the game takes isn't known. */ pub tie: bool }

impl Timeless {
    pub fn read(bytes: &[u8]) -> Result<Timeless, String> {
        let f: File = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        let skills = f.skills.len();
        let rows: Vec<Row> = f.skills.into_iter().chain(f.adds).map(|r| Row { jewel: r.jewel, kinds: r.types.into_iter().filter_map(Kind::of).collect(), weight: r.weight, name: r.name, stats: r.stats, add: r.add, lines: r.lines, icon: r.icon }).collect();
        let mut pools: Vec<Pool> = (0..JEWELS.len() * KINDS.len() * 2).map(|_| Pool::default()).collect();
        for (i, r) in rows.iter().enumerate() {
            for k in &r.kinds { if let Some(p) = r.jewel.checked_sub(1).and_then(|j| pools.get_mut(place(j, *k, i >= skills))) { p.rows.push(i); p.total += r.weight } }
        }
        let mut t = Timeless { stats: f.stats, art: f.art, keystones: f.keystones, rows, pools, ids: vec![], at: HashMap::new(), links: vec![], near: vec![], weight: vec![], kind: vec![], asc: vec![], asc_of: HashMap::new() };
        for (i, n) in f.nodes.iter().enumerate() { t.at.insert(n.0, i); t.ids.push(n.0); t.weight.push(n.2); t.kind.push(Kind::of(n.1)) }
        for (_, _, _, to) in f.nodes { t.near.push(to.iter().filter_map(|n| t.at.get(n).copied()).collect()); t.links.push(to) }
        for (i, Asc(name, class_start, start, notables, art)) in f.asc.into_iter().enumerate() {
            let mut next = VecDeque::from([start]);
            while let Some(id) = next.pop_front() {
                // An Ascendant's "Path of the…" links back onto the tree: stop there.
                if t.asc_of.contains_key(&id) || t.kind(id).is_some() { continue }
                t.asc_of.insert(id, i);
                next.extend(t.links(id));
            }
            t.asc.push(Ascendancy { name, class_start, start, notables, art });
        }
        Ok(t)
    }
    fn links(&self, id: u32) -> &[u32] { self.at.get(&id).map_or(&[], |i| &self.links[*i]) }
    fn kind(&self, id: u32) -> Option<Kind> { self.kind[*self.at.get(&id)?] }
    /// Every passive a jewel can change.
    pub fn changeable(&self) -> impl Iterator<Item = u32> + '_ { self.ids.iter().zip(&self.kind).filter(|(_, k)| k.is_some()).map(|(id, _)| *id) }
    fn pool(&self, jewel: Jewel, kind: Kind, adds: bool) -> &Pool { &self.pools[place(jewel as usize, kind, adds)] }
    pub(super) fn pool_rows(&self, jewel: Jewel, kind: Kind, adds: bool) -> &[usize] { &self.pool(jewel, kind, adds).rows }
    pub fn kind_for(&self, jewel: Jewel, id: u32) -> Option<Kind> {
        if jewel.rule().walks && self.asc_of.get(&id).is_some_and(|a| self.asc[*a].notables.contains(&id)) { return Some(Kind::Ascendancy) }
        self.kind(id)
    }

    // ---- ascendancies ----

    /// The one these passives are in.
    pub fn ascendancy(&self, taken: impl IntoIterator<Item = u32>) -> Option<&str> { taken.into_iter().find_map(|id| self.asc_of.get(&id)).map(|a| &*self.asc[*a].name) }
    fn named(&self, name: &str) -> Option<&Ascendancy> { self.asc.iter().find(|a| a.name == name) }
    /// Whether a seed can change a notable of it. An Ascendant's all give a choice.
    pub fn has_picks(&self, name: &str) -> bool { self.named(name).is_some_and(|a| !a.notables.is_empty()) }
    pub fn class_start(&self, name: &str) -> Option<u32> { Some(self.named(name)?.class_start) }
    /// The place in `art` of an ascendancy notable's picture: the tree's own data has none.
    pub fn notable_art(&self, id: u32) -> Option<usize> { let a = &self.asc[*self.asc_of.get(&id)?]; a.art.get(a.notables.iter().position(|n| *n == id)?).copied() }
    /// The notable a seed changes: the first one a random walk from the ascendancy's start
    /// comes beside. The class's start is a step too, with nothing past it (0).
    pub fn ascendancy_pick(&self, name: &str, seed: u32) -> Option<u32> {
        let a = self.named(name).filter(|a| !a.notables.is_empty())?;
        let mut dice = Dice::one(seed);
        let mut next = vec![0, a.start];
        let mut seen = next.clone();
        while !next.is_empty() {
            let id = next.remove(if next.len() > 1 { dice.below(next.len() as u32) as usize } else { 0 });
            let mut hit = None;
            for n in self.links(id) {
                if seen.contains(n) { continue }
                seen.push(*n);
                next.push(*n);
                if hit.is_none() && a.notables.contains(n) { hit = Some(*n) }
            }
            if hit.is_some() { return hit }
        }
        None
    }
    /// The passives on the shortest way from a socket to the class's start through those
    /// taken. None when they don't join. `asc`: the ascendancy they are in. `starts`: each
    /// class's, with the passives beside it.
    /// `class_start`: for a build that names neither its ascendancy nor its start.
    pub fn path(&self, socket: u32, taken: &HashSet<u32>, asc: Option<&str>, starts: &[(u32, HashSet<u32>)], class_start: Option<u32>) -> Option<Way> {
        if !taken.contains(&socket) { return None }
        let own: Vec<u32> = starts.iter().map(|s| s.0).filter(|s| taken.contains(s)).collect();
        let ends = match asc { Some(name) => vec![self.class_start(name)?], None if !own.is_empty() => own, None => class_start.map_or_else(|| starts.iter().map(|s| s.0).collect(), |c| vec![c]) };
        let is_end = |id: u32| starts.iter().any(|s| ends.contains(&s.0) && s.1.contains(&id));
        /// From where, how far, and by how many ways as short.
        struct Seen { from: u32, far: u32, ways: u32 }
        let mut seen: HashMap<u32, Seen> = HashMap::from([(socket, Seen { from: 0, far: 0, ways: 1 })]);
        let mut order = VecDeque::from([socket]);
        while let Some(id) = order.pop_front() {
            let (far, ways) = { let s = &seen[&id]; (s.far, s.ways) };
            if is_end(id) {
                let mut nodes = vec![];
                let mut at = id;
                while at != socket { nodes.push(at); at = seen[&at].from }
                return Some(Way { nodes, tie: ways > 1 || seen.iter().any(|(n, s)| *n != id && s.far == far && is_end(*n)) });
            }
            for n in self.links(id) {
                if !taken.contains(n) || self.asc_of.contains_key(n) { continue }
                match seen.get_mut(n) { None => { seen.insert(*n, Seen { from: id, far: far + 1, ways }); order.push_back(*n) } Some(s) if s.far == far + 1 => s.ways += ways, _ => {} }
            }
        }
        None
    }

    // ---- what a seed does ----

    /// `seed`: the number on the jewel. False for a keystone, or a passive no jewel changes.
    /// `made` is written anew: a scan uses the same one for millions.
    pub fn make(&self, jewel: Jewel, id: u32, seed: u32, made: &mut Made) -> bool { self.kind_for(jewel, id).is_some_and(|k| self.make_kind(jewel, id, k, seed, made)) }
    pub(super) fn make_kind(&self, jewel: Jewel, id: u32, kind: Kind, seed: u32, made: &mut Made) -> bool {
        made.skill = None; made.adds.clear(); made.rolls.clear();
        if kind == Kind::Keystone { return false }
        let rule = jewel.rule();
        let n = seed / rule.step;
        let mut replaced = match kind { Kind::Attribute => rule.small[0], Kind::Small => rule.small[1], Kind::Notable => rule.notable >= 100, _ => true };
        if kind == Kind::Notable && rule.notable > 0 && rule.notable < 100 { replaced = Dice::new(id, n).below(101) < rule.notable }
        let mut dice = Dice::new(id, n);
        if kind == Kind::Notable { dice.below(101); }
        if !replaced { self.give(jewel, kind, &mut dice, made); return true }
        let (mut sum, mut picked) = (0, None);
        for r in self.pool_rows(jewel, kind, false) { let w = self.rows[*r].weight; sum += w; if dice.below(sum) < w { picked = Some(*r) } }
        let Some(row) = picked else { return false };
        made.skill = Some(self.rolled(row, &mut dice, made));
        let count = self.rows[row].add.map_or(0, |(lo, hi)| dice.roll(lo, hi));
        for _ in 0..count { self.give(jewel, kind, &mut dice, made) }
        true
    }
    fn rolled(&self, row: usize, dice: &mut Dice, made: &mut Made) -> Change {
        let from = made.rolls.len();
        for (_, lo, hi) in &self.rows[row].stats { let v = dice.roll(*lo, *hi); made.rolls.push(v) }
        Change { row, from, n: made.rolls.len() - from }
    }
    fn give(&self, jewel: Jewel, kind: Kind, dice: &mut Dice, made: &mut Made) {
        let pool = self.pool(jewel, kind, true);
        let mut r = dice.below(pool.total);
        for row in &pool.rows {
            let w = self.rows[*row].weight;
            if r < w { let c = self.rolled(*row, dice, made); made.adds.push(c); return }
            r -= w;
        }
    }
    /// The passives an Abyss jewel's seed changes from this socket: a walk that takes one
    /// linked passive at a time, likelier ones by their weight. It also takes sockets and
    /// ascendancy passives, which use up its steps.
    pub fn spread(&self, socket: u32, seed: u32, walk: &mut Walk) {
        let mut dice = Dice::new(socket, seed);
        walk.reached.clear(); walk.next.clear();
        walk.round += 1;
        walk.seen.resize(self.ids.len(), 0);
        let mut total = 0;
        if let Some(at) = self.at.get(&socket) { self.open(*at, walk, &mut total) }
        for _ in 0..SPREAD {
            if walk.next.is_empty() { break }
            let mut r = if total > 1 { dice.below(total) } else { 0 };
            let mut i = 0;
            while r >= self.weight[walk.next[i]] { r -= self.weight[walk.next[i]]; i += 1 }
            let at = walk.next.remove(i);
            total -= self.weight[at];
            if self.kind[at].is_some() { walk.reached.push(self.ids[at]) }
            self.open(at, walk, &mut total);
        }
    }
    fn open(&self, at: usize, walk: &mut Walk, total: &mut u32) {
        for i in self.near[at].iter().copied() {
            if walk.seen[i] == walk.round { continue }
            walk.seen[i] = walk.round;
            walk.next.push(i);
            *total += self.weight[i];
        }
    }
}
/// What a spread needs, kept from one seed to the next.
#[derive(Default)]
pub struct Walk { pub reached: Vec<u32>, next: Vec<usize>, seen: Vec<u32>, round: u32 }
fn place(jewel: usize, kind: Kind, adds: bool) -> usize { (jewel * KINDS.len() + kind as usize) * 2 + usize::from(adds) }
