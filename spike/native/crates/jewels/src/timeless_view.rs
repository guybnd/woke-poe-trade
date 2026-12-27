//! What the seed finder's tab shows: the jewel, conqueror and socket picked or your build's own, which passives
//! count, the seeds in order, and the words for a passive, a stat and a price (TimelessTab.vue without its drawing).
use crate::megalo::num;
use crate::picks::max_div;
use crate::source::Taken;
use crate::timeless::engine::{JEWELS, Jewel, Kind, Made, Timeless, Walk, Way};
use crate::timeless::find::{Hit, Ranked, Scan, Seed, Stat, Want, options, rank, rolled_lines, seeded};
use crate::timeless::query::{Listed, Price, per_search, read_seed};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock};
use woke_builds::passives::{Kind as Point, Node, Passives};
use woke_net::js::locale;
use woke_net::related::tables::{ABYSS, Conqueror, TIMELESS};

/// One for each stat wanted, so there's a limit to how many can be told apart.
pub const COLOURS: [u32; 8] = [0xffe2a0, 0xe0605a, 0x7fb8ff, 0x8fd18a, 0xc79bff, 0xff9b52, 0x5fd0c5, 0xf08fc0];
/// Seeds listed at first, and with each press for more.
pub const ROWS: usize = 30;
/// How far a jewel with a ring reaches, in tree units.
pub const RING: f64 = 1800.;

/// One of the tree's own sockets. `by`: whose picture stands for it, a place in the file's art.
pub struct Socket { pub id: u32, pub name: String, pub by: Option<usize>, /** The passives in its ring. */ pub ring: Vec<u32> }
/// What of the tree stays the same whatever is picked.
pub struct Places { pub sockets: Vec<Socket>, starts: Vec<(u32, HashSet<u32>)> }
impl Places {
    pub fn new(p: &Passives, t: &Timeless) -> Places {
        let art: HashMap<&str, usize> = t.art.iter().enumerate().rev().map(|(i, a)| (&**a, i)).collect();
        // A cluster jewel's sockets have no name, and its passives can't be changed.
        let sockets = p.jewel_slots.iter().filter_map(|id| p.nodes.get(id)).filter(|n| n.kind == Point::Jewel && !n.name.is_empty()).map(|at| {
            let far = |n: &Node| (n.x - at.x).powi(2) + (n.y - at.y).powi(2);
            let ring: Vec<&Arc<Node>> = p.nodes.values().filter(|n| matches!(n.kind, Point::Small | Point::Notable | Point::Key) && n.id < 0x10000 && far(n) <= RING * RING).collect();
            // Every one is called "Basic Jewel Socket": its keystones tell them apart, or the nearest notable.
            let keys: Vec<&Arc<Node>> = ring.iter().copied().filter(|n| n.kind == Point::Key).collect();
            let near = ring.iter().copied().filter(|n| n.kind == Point::Notable).min_by(|a, b| far(a).total_cmp(&far(b)));
            let name = if keys.is_empty() { near.map_or("Jewel socket".into(), |n| format!("Near {}", n.name)) } else { keys.iter().map(|n| &*n.name).collect::<Vec<_>>().join(", ") };
            let picture = |n: &Arc<Node>| { let file = n.icon.rsplit('/').next()?; art.get(&*file.rsplit_once('.').map_or(file, |f| f.0).to_lowercase()).copied() };
            Socket { id: at.id as u32, by: keys.first().copied().or(near).and_then(picture), name, ring: ring.iter().map(|n| n.id as u32).collect() }
        }).collect();
        let mut starts: Vec<(u32, HashSet<u32>)> = p.nodes.values().filter(|n| n.kind == Point::Start).map(|n| (n.id as u32, n.out.iter().map(|o| *o as u32).collect())).collect();
        for n in p.nodes.values() { for to in &n.out { if let Some(s) = starts.iter_mut().find(|s| u64::from(s.0) == *to) { s.1.insert(n.id as u32); } } }
        Places { sockets, starts }
    }
    pub fn socket(&self, id: u32) -> Option<&Socket> { self.sockets.iter().find(|s| s.id == id) }
}
/// The jewel's conquerors: three, or an Abyss jewel's one.
pub fn lords(jewel: Jewel) -> Vec<&'static Conqueror> {
    let (item, old, abyss): (_, &'static [(&str, [Conqueror; 3])], &'static [(&str, Conqueror)]) = (jewel.rule().item, &TIMELESS, &ABYSS);
    old.iter().find(|t| t.0 == item).map_or_else(|| abyss.iter().filter(|a| a.0 == item).map(|a| &a.1).collect(), |t| t.1.iter().collect())
}
/// An ascendancy of each class, by the class's number in the game.
const CLASSES: [&str; 7] = ["Ascendant", "Juggernaut", "Deadeye", "Elementalist", "Slayer", "Hierophant", "Assassin"];

/// What is picked, or your build's, and what follows from it.
pub struct Setup {
    pub jewel: Jewel,
    pub lords: Vec<&'static Conqueror>,
    /// None: any.
    pub conqueror: Option<&'static Conqueror>,
    pub socket: u32,
    /// Those you took first: its id, whether you took it, and whether this jewel is in it.
    pub sockets: Vec<(u32, bool, bool)>,
    pub taken: HashSet<u32>,
    /// The seed of yours, when it's this jewel in this socket.
    pub worn: Option<u32>,
    pub way: Option<Way>,
    /// Drawn as taken: the way the seeds count, or your whole build.
    pub lit: Vec<u64>,
    /// Yours, one notable of which a Zorath seed changes too.
    pub ascendancy: Option<String>,
    /// Only seeds that leave its notables alone.
    pub keep: bool,
    pub whole: bool,
    /// The passives that count.
    pub scope: Vec<u32>,
    pub options: Arc<Vec<Stat>>,
    pub wants: Vec<Want>,
    pub max_div: Option<f64>,
}
impl Setup {
    /// `own`: `timeless` of the window's settings. `had`: the last jewel's stats.
    pub fn new(p: &Passives, t: &Timeless, places: &Places, own: &Value, mine: &Taken, had: Option<(Jewel, Arc<Vec<Stat>>)>) -> Setup {
        let nodes: Vec<u32> = mine.nodes.iter().map(|n| *n as u32).collect();
        let taken: HashSet<u32> = nodes.iter().copied().collect();
        // The first Timeless jewel your tree has socketed.
        let yours = mine.jewels.iter().filter(|j| taken.contains(&(j.0 as u32))).find_map(|j| Some((j.0 as u32, Jewel::of_item(&j.1.name)?, &j.1.mods)));
        let jewel = own["jewel"].as_str().and_then(Jewel::of_id).or(yours.map(|y| y.1)).unwrap_or(Jewel::Karui);
        let rule = jewel.rule();
        let lords = lords(jewel);
        let conqueror = match own["conqueror"].as_str() {
            Some("any") => None,
            Some(id) if lords.iter().any(|l| l.id == id) => lords.iter().find(|l| l.id == id).copied(),
            _ => { let mods = yours.filter(|y| y.1 == jewel).map_or(String::new(), |y| y.2.join(" ")); lords.iter().find(|l| mods.contains(l.name)).copied() }
        };
        let inside = |id: u32| mine.jewels.iter().rev().find(|j| j.0 == u64::from(id)).map(|j| &j.1);
        let is_it = |id: u32| inside(id).is_some_and(|i| i.name == rule.item);
        let mut sockets: Vec<(u32, bool, bool)> = places.sockets.iter().map(|s| (s.id, taken.contains(&s.id), is_it(s.id))).collect();
        sockets.sort_by_cached_key(|s| (!s.1, places.socket(s.0).map(|s| s.name.to_lowercase())));
        let real = |id: &u32| places.socket(*id).is_some();
        let socket = own["socket"].as_u64().map(|s| s as u32).filter(real).or(yours.map(|y| y.0).filter(real)).or(sockets.first().map(|s| s.0)).unwrap_or(0);
        let worn = inside(socket).filter(|_| taken.contains(&socket) && is_it(socket)).and_then(|i| read_seed(&i.mods, jewel));
        let ascendancy = if rule.walks { t.ascendancy(nodes.iter().copied()).map(String::from) } else { None };
        let class_start = mine.class.and_then(|c| CLASSES.get(usize::try_from(c).ok()?)).and_then(|c| t.class_start(c));
        let way = if rule.walks { t.path(socket, &taken, ascendancy.as_deref(), &places.starts, class_start) } else { None };
        let ascendancy = ascendancy.filter(|a| t.has_picks(a));
        let lit = match &way { Some(w) => std::iter::once(socket).chain(w.nodes.iter().copied()).map(u64::from).collect(), None => mine.nodes.iter().copied().filter(|n| p.nodes.get(n).is_some_and(|n| n.asc.is_none())).collect() };
        let whole = own["whole"] == true || taken.is_empty();
        let kinds = seeded(t, jewel);
        let counts = |id: u32| t.kind_for(jewel, id).filter(|k| kinds.contains(k));
        let scope = if rule.walks {
            let mut had = HashSet::new();
            // Of your ascendancy only the notables you take count.
            way.as_ref().map_or(vec![], |w| w.nodes.iter().chain(&nodes).copied().filter(|id| had.insert(*id) && counts(*id).is_some_and(|k| k == Kind::Ascendancy || w.nodes.contains(id))).collect())
        } else {
            let all: Vec<u32> = if rule.spreads { t.changeable().collect() } else { places.socket(socket).map_or(vec![], |s| s.ring.clone()) };
            all.into_iter().filter(|id| counts(*id).is_some() && (whole || taken.contains(id))).collect()
        };
        let options = had.filter(|h| h.0 == jewel).map_or_else(|| Arc::new(options(t, jewel)), |h| h.1);
        let wants = wants_of(&own["wants"][rule.id], &options);
        Setup { jewel, lords, conqueror, socket, sockets, taken, worn, way, lit, ascendancy, keep: own["keepAsc"] == true, whole, scope, options, wants, max_div: max_div(own) }
    }
    pub fn item(&self) -> &'static str { self.jewel.rule().item }
    pub fn walks(&self) -> bool { self.jewel.rule().walks }
    pub fn stat(&self, key: &str) -> Option<&Stat> { self.options.iter().find(|o| o.key == key) }
    pub fn plain(&self, key: &str) -> String { self.stat(key).map_or(String::new(), |o| o.lines.join(", ")) }
    /// "5% chance to deal Double Damage" as a column's head: "Double Damage".
    pub fn short(&self, key: &str) -> String { self.stat(key).map_or(String::new(), |o| if o.name.is_empty() { shortened(o.lines.first().map_or("", |l| l)) } else { o.name.clone() }) }
    /// Those that have the words, without the ones that are wanted already.
    pub fn matches(&self, typed: &str) -> Vec<&Stat> {
        let typed = typed.to_lowercase();
        self.options.iter().filter(|o| !self.wants.iter().any(|w| w.key == o.key) && { let all = format!("{} {}", o.lines.join(" "), o.name).to_lowercase(); typed.split_whitespace().all(|w| all.contains(w)) }).collect()
    }
    pub fn stat_card(&self, key: &str) -> Option<Card> {
        let o = self.stat(key)?;
        let all: Vec<&str> = o.kinds.iter().map(|k| match k { Kind::Attribute => "small attribute passives", Kind::Small => "small passives", Kind::Notable => "notables", Kind::Keystone => "keystones", Kind::Ascendancy => "one ascendancy notable" }).collect();
        Some(Card { head: if o.name.is_empty() { self.item().into() } else { o.name.clone() }, text: o.lines.clone(), notes: vec![format!("{} puts it on {}", self.item(), all.join(", "))] })
    }
    pub fn lord_card(&self) -> Card {
        let notes = vec!["The conqueror sets the keystone. It doesn't change which seeds are good.".into()];
        match self.conqueror.and_then(|c| c.keystone) {
            Some((name, stats)) => Card { head: name.into(), text: stats.iter().map(|s| (*s).into()).collect(), notes },
            None => Card { head: "Any conqueror".into(), text: vec![self.lords.iter().map(|l| l.name).collect::<Vec<_>>().join(", ")], notes },
        }
    }
    /// The ascendancy notable a seed changes.
    pub fn pick_of(&self, t: &Timeless, seed: u32) -> Option<u32> { t.ascendancy_pick(self.ascendancy.as_deref()?, seed) }
    pub fn rank(&self, t: &Timeless, found: &Scan) -> Ranked {
        let keep = self.walks() && self.keep && self.ascendancy.is_some();
        rank(self.jewel, found, &self.wants, self.worn, |s| !keep || !self.pick_of(t, s).is_some_and(|n| self.taken.contains(&n)))
    }
    /// The passives a seed can change from here.
    pub fn reached(&self, t: &Timeless, places: &Places, seed: Option<u32>) -> HashSet<u32> {
        let rule = self.jewel.rule();
        if rule.walks { return self.way.iter().flat_map(|w| w.nodes.iter().copied()).chain(seed.and_then(|s| self.pick_of(t, s))).collect() }
        let mut walk = Walk::default();
        match seed { Some(s) if rule.spreads => { t.spread(self.socket, s, &mut walk); walk.reached.into_iter().collect() } _ => places.socket(self.socket).map_or(HashSet::new(), |s| s.ring.iter().copied().collect()) }
    }
    /// A passive, and what a seed makes of it when it reaches it.
    pub fn change_card(&self, t: &Timeless, places: &Places, n: &Node, seed: Option<u32>) -> Card {
        let id = n.id as u32;
        let mut made = Made::default();
        let hit = seed.filter(|s| t.make(self.jewel, id, *s, &mut made));
        let mut notes: Vec<String> = if self.taken.contains(&id) { vec!["Your build takes it".into()] } else { vec![] };
        // The conqueror sets the keystones in a ring, whatever the seed.
        if n.kind == Point::Key && self.jewel.ringed() && places.socket(self.socket).is_some_and(|s| s.ring.contains(&id)) {
            return match self.conqueror.and_then(|c| c.keystone) {
                Some((name, stats)) => Card { head: format!("{} becomes {name}", n.name), text: stats.iter().map(|s| (*s).into()).collect(), notes },
                None => { notes.insert(0, "Becomes the conqueror's keystone".into()); Card { head: n.name.clone(), text: n.stats.clone(), notes } }
            }
        }
        let Some(seed) = hit else { return Card { head: n.name.clone(), text: if n.stats.is_empty() { vec![n.name.clone()] } else { n.stats.clone() }, notes } };
        let adds: Vec<String> = made.adds.iter().flat_map(|c| rolled_lines(t, &made, c)).collect();
        match &made.skill {
            Some(c) => { notes.insert(0, format!("With seed {seed}")); Card { head: format!("{} becomes {}", n.name, t.rows[c.row].name.as_deref().unwrap_or("another passive")), text: rolled_lines(t, &made, c).into_iter().chain(adds).collect(), notes } }
            None => { notes.insert(0, format!("Seed {seed} adds {}", adds.join(", "))); Card { head: n.name.clone(), text: n.stats.iter().cloned().chain(adds).collect(), notes } }
        }
    }
    /// "Your 15191 is 12th of 3,420 seeds".
    pub fn standing(&self, r: &Ranked) -> String {
        let total = format!("{} seeds", locale(r.seeds.len() as f64));
        match (self.worn, r.mine.and_then(|m| m.0)) { (None, _) => format!("{total} give at least one"), (Some(w), Some(at)) => format!("Your {w} is {} of {total}", nth(at)), (Some(w), None) => format!("Your {w} isn't one of these {total}") }
    }
    /// Why there are no seeds to go through. The flag: counting every passive would help.
    pub fn nothing(&self) -> Option<(String, bool)> {
        if self.walks() && self.way.is_none() {
            let why = if self.taken.is_empty() { "Pick a build above to see them." } else if self.taken.contains(&self.socket) { "The passives you take don't join this socket to it." } else { "Your build doesn't reach this socket: pick one marked taken." };
            return Some((format!("{} changes the passives between its socket and your class's start. {why}", self.item()), false))
        }
        self.scope.is_empty().then(|| ("Your build takes no passives this jewel changes here.".into(), !self.walks()))
    }
    pub fn whole_label(&self) -> &'static str { if self.jewel.rule().spreads { "Every passive" } else { "Whole ring" } }
    /// What the ring's picture shows, and how far from its middle: the ring, or all that the seeds listed reach.
    pub fn view<'a>(&self, p: &Passives, listed: impl Iterator<Item = &'a [Hit]>) -> (f64, f64, f64) {
        let Some(at) = p.nodes.get(&u64::from(self.socket)) else { return (0., 0., RING) };
        if self.jewel.ringed() { return (at.x, at.y, RING) }
        let mut b = [at.x, at.y, at.x, at.y];
        let mut add = |id: u32| if let Some(n) = p.nodes.get(&u64::from(id)) { b = [b[0].min(n.x), b[1].min(n.y), b[2].max(n.x), b[3].max(n.y)] };
        if self.walks() { for id in self.way.iter().flat_map(|w| &w.nodes) { add(*id) } } else { for h in listed.flatten() { add(h.node) } }
        ((b[0] + b[2]) / 2., (b[1] + b[3]) / 2., RING.max((b[2] - b[0]) / 2.).max((b[3] - b[1]) / 2.))
    }
    pub fn conquerors(&self) -> Vec<String> { self.conqueror.map_or_else(|| self.lords.iter().map(|l| l.id.into()).collect(), |c| vec![c.id.into()]) }
    pub fn per_search(&self) -> usize { per_search(self.conqueror.map_or(self.lords.len(), |_| 1)) }
    pub fn title(&self) -> String { format!("{}: {}", self.item(), self.wants.iter().map(|w| self.short(&w.key)).collect::<Vec<_>>().join(", ")) }
    /// The wants kept under the jewel, changed.
    pub fn put(&self, change: impl FnOnce(&mut Vec<Want>) + Send + 'static) -> crate::picks::Change {
        let (id, options) = (self.jewel.rule().id, self.options.clone());
        Box::new(move |v| {
            let mut all = wants_of(&v["timeless"]["wants"][id], &options);
            change(&mut all);
            v["timeless"]["wants"][id] = all.iter().map(|w| if w.must { json!({ "key": w.key, "weight": num(w.weight), "must": true }) } else { json!({ "key": w.key, "weight": num(w.weight) }) }).collect()
        })
    }
    /// The same for one of them, if it's still there.
    pub fn put_one(&self, key: &str, change: impl FnOnce(&mut Vec<Want>, usize) + Send + 'static) -> crate::picks::Change {
        let key = key.to_string();
        self.put(move |all| if let Some(i) = all.iter().position(|w| w.key == key) { change(all, i) })
    }
}
/// A stat saved before the game changed it is skipped.
fn wants_of(kept: &Value, options: &[Stat]) -> Vec<Want> {
    kept.as_array().into_iter().flatten()
        .filter_map(|w| Some(Want { key: w["key"].as_str().filter(|k| options.iter().any(|o| o.key == *k))?.into(), weight: w["weight"].as_f64().unwrap_or(100.), must: w["must"] == true })).take(COLOURS.len()).collect()
}
/// What a hover says.
#[derive(Clone, Debug, PartialEq)]
pub struct Card { pub head: String, pub text: Vec<String>, pub notes: Vec<String> }

pub fn jewels() -> [Jewel; 11] { JEWELS }
fn shortened(line: &str) -> String {
    static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[+-]?\(?[0-9][0-9.\-)]*%?\s*").expect("a fixed pattern"));
    static FIRST: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(chance to (deal |gain |avoid )?|increased |reduced |to |additional )+").expect("a fixed pattern"));
    let text = NUMBER.replace_all(line, "");
    let text = FIRST.replace(&text, "");
    let mut c = text.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}
pub fn nth(n: usize) -> String {
    let end = match (n % 100, n % 10) { (11..=13, _) => "th", (_, 1) => "st", (_, 2) => "nd", (_, 3) => "rd", _ => "th" };
    format!("{}{end}", locale(n as f64))
}

// ---- prices ----

pub fn raw(l: &Listed) -> String { format!("{} {}", woke_net::client::number_text(l.amount), if l.currency == "divine" { "div" } else { &l.currency }) }
pub fn chaos(l: &Listed, divine: Option<f64>) -> Option<f64> { match &*l.currency { "chaos" => Some(l.amount), "divine" => divine.map(|d| l.amount * d), _ => None } }
/// What stands in the column when it isn't a price.
pub fn price_word(p: Option<&Price>, max: Option<f64>) -> &'static str {
    match p { None => "·", Some(Price::Busy) => "…", Some(Price::None) => if max.is_some() { "over max" } else { "none" }, Some(Price::Dear(_)) => "dearer", Some(Price::Failed(_)) => "failed", Some(Price::Listed(_)) => "" }
}
pub fn price_title(seed: u32, p: Option<&Price>, max: Option<f64>) -> String {
    let said = match p {
        Some(Price::None) => max.map_or_else(|| format!("No {seed} for sale. "), |m| format!("No {seed} for {} div or less. ", woke_net::client::number_text(m))),
        Some(Price::Dear(o)) => format!("Costs more than {}. ", o.as_ref().map_or("the listings read".into(), raw)),
        Some(Price::Failed(e)) => format!("{e}. "),
        Some(Price::Listed(l)) => format!("Cheapest: {}. ", raw(l)),
        _ => String::new(),
    };
    format!("{said}Opens {seed} on the trade site")
}
/// The price button: which seeds it asks about, and its words.
#[derive(Debug, PartialEq)]
pub struct Asking { pub seeds: Vec<u32>, pub label: String, pub busy: bool, pub failed: Option<String> }
pub fn asking<'a>(rows: &[Seed], per: usize, price: impl Fn(u32) -> Option<&'a Price>) -> Asking {
    let all: Vec<(u32, Option<&Price>)> = rows.iter().map(|s| (s.seed, price(s.seed))).collect();
    let by = |f: fn(Option<&Price>) -> bool| all.iter().filter(|s| f(s.1)).map(|s| s.0).take(per).collect::<Vec<_>>();
    // Then those the last search only found to be dearer than what it read.
    let first = by(|p| matches!(p, None | Some(Price::Failed(_))));
    let seeds = if first.is_empty() { by(|p| matches!(p, Some(Price::Dear(_)))) } else { first };
    let busy = all.iter().any(|s| s.1 == Some(&Price::Busy));
    let some = all.iter().any(|s| !matches!(s.1, None | Some(Price::Failed(_))));
    let label = if busy { "Pricing…".into() } else if seeds.is_empty() { "Priced".into() } else { format!("Price {} {}", if some { "next" } else { "top" }, seeds.len()) };
    Asking { busy, label, failed: all.iter().find_map(|s| if let Some(Price::Failed(e)) = s.1 { Some(format!("Couldn't get prices: {e}")) } else { None }), seeds }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn heads_of_columns() {
        for (line, want) in [("5% chance to deal Double Damage", "Double Damage"), ("+20 to Strength", "Strength"), ("(7-12)% increased Fire Damage", "Fire Damage"), ("+(9-12) to maximum Life", "Maximum Life"), ("Damage Penetrates (2-4)% Fire Resistance", "Damage Penetrates Fire Resistance")] { assert_eq!(shortened(line), want) }
    }
    #[test]
    fn places_in_a_row() { for (n, want) in [(1, "1st"), (2, "2nd"), (3, "3rd"), (4, "4th"), (11, "11th"), (112, "112th"), (1021, "1,021st")] { assert_eq!(nth(n), want) } }
}
