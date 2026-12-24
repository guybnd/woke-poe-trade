//! What the filter's build rules read of the Path of Building build in use
//! (build-input.ts, build-model.ts): the set of gear and gems for your level or
//! act, its bases, gems, link colours and uniques. Reading a build isn't for
//! the window's thread.
use regex::Regex;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock};
use woke_core::{GameData, Namespace};
use woke_loot::Str;
use woke_loot::build_rules::BuildInput;
use woke_pob::parse::{Details, Group, ItemSet, SkillSet, Tree, details};

/// Where you are, as the campaign tracker and the builds window have it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Progress {
    pub level: Option<i64>,
    /// PoE 2's interludes count as act 4.
    pub act: Option<i64>,
    /// The sets you picked by hand, by title.
    pub skill_set: Option<String>,
    pub item_set: Option<String>,
    /// PoE 2: passive points quests gave, counted since the character's start.
    pub quest_points: Option<i64>,
}
/// Your character's real passive points, from a fresh read of it (PoE 1).
#[derive(Clone)]
pub struct Live { pub have: i64, /** Counts a tree's points as `have` was. */ pub points: Arc<dyn Fn(&[u64]) -> i64 + Send + Sync> }

/// The tree's nodes that cost no passive point (class and ascendancy starts, what
/// is in an ascendancy), from the app's passive-tree.json.
pub fn no_points(tree: &serde_json::Value) -> Option<HashSet<u64>> {
    let nodes = tree["nodes"].as_array()?;
    Some(nodes.iter().filter(|n| matches!(n[3].as_str(), Some("asc" | "ascstart" | "start"))).filter_map(|n| n[0].as_u64()).collect())
}
impl Live {
    /// Of the last read of a character from pathofexile.com, when it is of the one
    /// the game's log names, at the level it says or a later one. `free`: `no_points`.
    pub fn of(read: &serde_json::Value, name: &str, level: Option<i64>, free: &Arc<HashSet<u64>>) -> Option<Live> {
        let who = &read["character"];
        if name.is_empty() || who["name"].as_str() != Some(name) || who["level"].as_i64()? < level? { return None }
        let nodes: Vec<u64> = read["tree"]["nodes"].as_array()?.iter().filter_map(|n| n.as_u64()).collect();
        // From 65536 up they are a cluster jewel's own.
        let points = { let free = free.clone(); move |ids: &[u64]| ids.iter().filter(|id| **id < 0x10000 && !free.contains(id)).count() as i64 };
        Some(Live { have: points(&nodes), points: Arc::new(points) })
    }
}

/// A build in use: its file under PoB's builds folder, and how to read it.
#[derive(Clone)]
pub struct Using { pub rel: String, pub xml: Arc<dyn Fn() -> Result<String, String> + Send + Sync>, pub now: Progress, pub live: Option<Live> }
/// None for a file that can't be read, as with no build.
pub fn read(b: &Using, data: &GameData, poe2: bool) -> Option<BuildInput> {
    Some(input(&(b.xml)().ok()?, &b.rel, &b.now, b.live.as_ref(), (!poe2).then(Gems::load), data, poe2))
}

// ---- stages: "Act 2", "Level 12-28", "lvl 40", "Endgame" ----

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind { Act, Level, End }
#[derive(Debug, Clone, Copy, PartialEq)]
struct Stage { kind: Kind, at: i64 }

/// About the level each act starts at.
const STARTS: [i64; 11] = [0, 1, 13, 23, 33, 40, 45, 50, 55, 61, 64];
const STARTS2: [i64; 7] = [0, 1, 16, 33, 53, 54, 61];
/// Passive points from quests done before each act, less the Bandits'.
const QUESTS: [i64; 12] = [0, 0, 2, 3, 5, 6, 8, 11, 14, 17, 19, 22];
const QUESTS2: [i64; 7] = [0, 0, 4, 8, 12, 12, 12];

macro_rules! re { ($name:ident, $text:literal) => { static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($text).unwrap()); } }
re!(NOTE, r"\{[^}]*\}");
re!(ACT, r"(?i)(?-u:\b)(?:act\s*|a)([0-9]{1,2})(?-u:\b)");
re!(LEVEL, r"(?i)(?-u:\b)(?:level|lvl|lv)\.?\s*([0-9]{1,3})");
re!(END, r"(?i)(?-u:\b)end\s*game|(?-u:\b)final(?:[^a-z]|$)|(?-u:\b)late(?:game|maps?)?(?:[^a-z]|$)");
re!(MAPS, r"(?i)(?-u:\b)maps?(?:[^a-z]|$)|(?-u:\b)mapping");
re!(BARE, r"(?i)^[\s(\[]*([0-9]{1,3})\s*(?:$|[)\]]|\+|to\s+[0-9]|([-\u{2013}]\s*link)|[-\u{2013}])");
re!(COLOUR, r"\^x[0-9a-fA-F]{6}|\^[0-9]");

fn stage_of(title: &str) -> Option<Stage> {
    // "{3}" is the guide's item variant note, not a level.
    let title = &*NOTE.replace_all(title, " ");
    let num = |re: &Regex, most: i64| { let c = re.captures(title)?; Some((c.get(0)?.start(), c[1].parse::<i64>().ok().filter(|n| (1..=most).contains(n))?)) };
    let (act, named) = (num(&ACT, 10), num(&LEVEL, 100));
    // With both, the one named first is the stage: "level 49 - nodes mid act 7".
    if let Some((at, n)) = act && named.is_none_or(|l| at < l.0) { return Some(Stage { kind: Kind::Act, at: n }) }
    if let Some((_, n)) = named { return Some(Stage { kind: Kind::Level, at: n }) }
    if END.is_match(title) { return Some(Stage { kind: Kind::End, at: 70 }) }
    if MAPS.is_match(title) { return Some(Stage { kind: Kind::Level, at: 70 }) }
    // A title that is a level or starts a range. Not "5-link".
    let c = BARE.captures(title).filter(|c| c.get(2).is_none())?;
    c[1].parse().ok().filter(|n| (1..=100).contains(n)).map(|at| Stage { kind: Kind::Level, at })
}

trait Set { fn title(&self) -> &str; fn active(&self) -> bool; fn divider(&self) -> bool; }
macro_rules! set { ($($t:ty),*) => { $(impl Set for $t { fn title(&self) -> &str { &self.title } fn active(&self) -> bool { self.is_active } fn divider(&self) -> bool { self.divider } })* } }
set!(SkillSet, ItemSet, Tree);
fn uncoloured(s: &str) -> String { COLOUR.replace_all(s, "").trim().to_string() }
/// Sets that are only headings aren't sets you can use, unless there's nothing else.
fn real<T: Set>(all: &[T]) -> Vec<&T> {
    let real: Vec<&T> = all.iter().filter(|s| !s.divider()).collect();
    if real.is_empty() { all.iter().collect() } else { real }
}

/// `by_stage`: the title or your pick says where it fits.
struct Picked<'a, T> { item: &'a T, by_stage: bool }
struct Reader<'a> { poe2: bool, now: &'a Progress, live: Option<&'a Live> }
impl Reader<'_> {
    fn start_of(&self, act: i64) -> i64 { let t: &[i64] = if self.poe2 { &STARTS2 } else { &STARTS }; t[(act.max(0) as usize).min(t.len() - 1)] }
    fn level_of(&self, s: Stage) -> i64 { if s.kind == Kind::Act { self.start_of(s.at) } else { s.at } }
    fn reached(&self, s: Stage) -> bool {
        let (level, act) = (self.now.level, self.now.act);
        if s.kind == Kind::Act { return match (act, level) { (Some(a), _) => s.at <= a, (_, Some(l)) => self.level_of(s) <= l, _ => s.at == 1 } }
        match (level, act) { (Some(l), _) => s.at <= l, (_, Some(a)) => s.at <= self.start_of(a), _ => s.at <= 1 }
    }
    /// The furthest stage you've reached; before the first one, the first; with
    /// no stage titles, PoB's active set. One picked by hand comes before all that.
    fn pick<'a, T: Set>(&self, all: &'a [T], chosen: Option<&str>) -> Option<Picked<'a, T>> {
        let items = real(all);
        let first = *items.first()?;
        let titled: Vec<(&T, Stage)> = items.iter().filter_map(|i| Some((*i, stage_of(i.title())?))).collect();
        // Endgame comes after the last levelling set, and from 70 when those stop before.
        let last = titled.iter().filter(|x| x.1.kind != Kind::End).map(|x| self.level_of(x.1)).max().unwrap_or(0).max(0);
        let mut staged: Vec<(&T, Stage)> = titled.into_iter().map(|(i, s)| (i, if s.kind == Kind::End { Stage { at: 70.max(last + 1), ..s } } else { s })).collect();
        staged.sort_by_key(|x| self.level_of(x.1));
        if let Some(hand) = chosen.map(uncoloured).and_then(|w| items.iter().find(|i| i.title() == w)) { return Some(Picked { item: hand, by_stage: true }) }
        if staged.is_empty() || self.now.level.is_none() && self.now.act.is_none() {
            return Some(Picked { item: items.iter().find(|i| i.active()).copied().unwrap_or(first), by_stage: false });
        }
        if let Some(hit) = staged.iter().rfind(|x| self.reached(x.1)) { return Some(Picked { item: hit.0, by_stage: true }) }
        // Not at any yet: an untitled first set is where the build starts.
        if !staged.iter().any(|x| std::ptr::eq(x.0, first)) { return Some(Picked { item: first, by_stage: false }) }
        Some(Picked { item: staged[0].0, by_stage: true })
    }
    /// The set of gems, the one of gear and the tree in use.
    fn loadout<'a>(&self, d: &'a Details) -> (Option<&'a SkillSet>, Option<&'a ItemSet>, Option<&'a Tree>) {
        let skill = self.now.skill_set.as_deref();
        let staged = self.pick(&d.trees, skill);
        let by_hand = skill.is_some_and(|s| staged.as_ref().is_some_and(|t| t.item.title == uncoloured(s)));
        // The stage goes by passive points, not just titles: gems and gear move
        // with the tree to their sets of its name.
        let tree = staged.as_ref().map(|t| if t.by_stage && !by_hand { self.ahead(&d.trees, t.item) } else { t.item });
        let ahead = tree.filter(|t| staged.as_ref().is_some_and(|s| !std::ptr::eq(*t, s.item))).map(|t| t.title.as_str());
        let gear = self.now.item_set.as_deref().or(skill).or(ahead);
        (self.pick(&d.skill_sets, skill.or(ahead)).map(|p| p.item), self.pick(&d.item_sets, gear).map(|p| p.item), tree)
    }
    /// About as many passive points as you have, on the low side.
    fn points(&self) -> Option<i64> {
        let act = |t: &[i64]| t[(self.now.act.unwrap_or(1).max(0) as usize).min(t.len() - 1)];
        let quests = if self.poe2 { self.now.quest_points.unwrap_or_else(|| act(&QUESTS2)) } else { act(&QUESTS) };
        Some((self.now.level? - 1).max(0) + quests)
    }
    /// The tree you're working toward: past each one your points already cover.
    fn ahead<'a>(&self, trees: &'a [Tree], mut tree: &'a Tree) -> &'a Tree {
        let guess = self.points();
        let covered = |t: &Tree| {
            // PoE 2's weapon set passives are paid with points of their own.
            let ids: Vec<u64> = t.ids().filter(|id| !t.weapon_sets.contains_key(id)).collect();
            match self.live { Some(l) => (l.points)(&ids) <= l.have.max(guess.unwrap_or(0)), None => guess.is_some_and(|have| ids.len() as i64 - 1 <= have) }
        };
        let mut passed: Vec<&Tree> = vec![];
        while tree.ids().next().is_some() && covered(tree) {
            let Some(next) = self.after(trees, tree, &passed) else { break };
            passed.push(tree);
            tree = next;
        }
        tree
    }
    fn after<'a>(&self, trees: &'a [Tree], now: &'a Tree, passed: &[&'a Tree]) -> Option<&'a Tree> {
        let have: HashSet<u64> = now.ids().collect();
        let place = |t: &Tree| stage_of(&t.title).map_or(-1, |s| if s.kind == Kind::End { i64::MAX } else { self.level_of(s) });
        let mut seen: Vec<&Tree> = passed.to_vec();
        seen.push(now);
        let mut t = self.next(trees, now)?;
        while !seen.iter().any(|s| std::ptr::eq(*s, t)) {
            if place(t) >= place(now) && t.ids().any(|id| !have.contains(&id)) { return Some(t) }
            seen.push(t);
            t = self.next(trees, t)?;
        }
        None
    }
    /// The next stage; without one in the title, the next in the file.
    fn next<'a>(&self, trees: &'a [Tree], now: &Tree) -> Option<&'a Tree> {
        let all = real(trees);
        let i = all.iter().position(|t| std::ptr::eq(*t, now))?;
        let place = |s: Stage| if s.kind == Kind::End { i64::MAX } else { self.level_of(s) };
        if let Some(here) = stage_of(&now.title).filter(|s| s.kind != Kind::End) {
            let later = all.iter().filter_map(|t| Some((*t, place(stage_of(&t.title)?)))).filter(|x| x.1 > place(here)).min_by_key(|x| x.1);
            if let Some((t, _)) = later { return Some(t) }
        }
        all.get(i + 1).copied()
    }
}

// ---- gems and gear ----

/// The campaign's gems (gem-sources.json): their colours.
#[derive(Deserialize)]
struct GemRow { #[serde(default)] a: Option<Str> }
pub struct Gems(HashMap<String, GemRow>);
impl Gems {
    /// Packed with the app, as the page's own table is.
    pub fn load() -> &'static Gems {
        static ALL: LazyLock<Gems> = LazyLock::new(|| Gems(serde_json::from_str(include_str!("../../../../../renderer/src/web/woke/pob-builds/gem-sources.json")).unwrap()));
        &ALL
    }
    /// The gem's own name, and its colour.
    fn find(&self, name: &str) -> Option<(String, Str)> {
        let colour = |g: &GemRow| g.a.clone().unwrap_or_else(|| "w".into());
        if let Some(g) = self.0.get(name) { return Some((name.into(), colour(g))) }
        let support = format!("{name} Support");
        if let Some(g) = self.0.get(&support) { return Some((support, colour(g))) }
        // A transfigured gem has its base gem's colour.
        let g = self.0.get(&name[..name.rfind(" of ").filter(|i| *i > 0)?])?;
        Some((name.into(), colour(g)))
    }
}
fn live_gems(g: &Group) -> impl Iterator<Item = &woke_pob::parse::Gem> { g.gems.iter().filter(|x| x.enabled && !x.name.is_empty()) }
/// PoB's main group, else the biggest with a skill in it.
fn main_group(groups: &[Group]) -> Option<&Group> {
    let live: Vec<&Group> = groups.iter().filter(|g| g.enabled && live_gems(g).next().is_some()).collect();
    if let Some(g) = live.iter().find(|g| g.is_main) { return Some(g) }
    let mut best: Option<&Group> = None;
    for g in live.iter().filter(|g| live_gems(g).any(|x| !x.support)) {
        if best.is_none_or(|b| live_gems(g).count() > live_gems(b).count()) { best = Some(g) }
    }
    best.or(live.first().copied())
}
/// No weapon you swap to, no abyssal sockets.
fn gear(slot: &str) -> bool {
    re!(SKIP, r"(?i)Swap|Set [0-9]|Abyssal|Socket|Graft");
    !SKIP.is_match(slot)
}
fn unique(rarity: &str) -> bool { rarity == "UNIQUE" || rarity == "RELIC" }
/// Guides write a note after some bases: "Two-Stone Ring (Fire/Cold)".
fn base_of(item: &woke_pob::item::Item) -> String {
    re!(AFTER, r"\s+\([^()]*\)\s*$");
    let base = if !item.base.is_empty() { &item.base } else if item.rarity == "NORMAL" { &item.name } else { "" };
    AFTER.replace(base, "").into_owned()
}
fn classes(category: &str, poe2: bool) -> &'static [&'static str] {
    match (poe2, category) {
        (_, "Bow") => &["Bows"],
        (_, "Sceptre") => &["Sceptres"],
        (_, "Wand") => &["Wands"],
        (_, "Dagger") => &["Daggers"],
        (false, "Claw") => &["Claws"],
        (false, "Rune Dagger") => &["Rune Daggers"],
        (false, "One-Handed Axe") => &["One Hand Axes"],
        (false, "One-Handed Mace") => &["One Hand Maces"],
        (false, "One-Handed Sword") => &["One Hand Swords", "Thrusting One Hand Swords"],
        (false, "Staff" | "Warstaff") => &["Staves", "Warstaves"],
        (false, "Two-Handed Axe") => &["Two Hand Axes"],
        (false, "Two-Handed Mace") => &["Two Hand Maces"],
        (false, "Two-Handed Sword") => &["Two Hand Swords"],
        (true, "Crossbow") => &["Crossbows"],
        (true, "Flail") => &["Flails"],
        (true, "One Hand Mace") => &["One Hand Maces"],
        (true, "Warstaff") => &["Quarterstaves"],
        (true, "Spear") => &["Spears"],
        (true, "Staff") => &["Staves"],
        (true, "Talisman") => &["Talismans"],
        (true, "Two Hand Mace") => &["Two Hand Maces"],
        (true, "One Hand Axe") => &["One Hand Axes"],
        (true, "Two Hand Axe") => &["Two Hand Axes"],
        (true, "One Hand Sword") => &["One Hand Swords"],
        (true, "Two Hand Sword") => &["Two Hand Swords"],
        (true, "TrapTool") => &["Traps"],
        _ => &[],
    }
}
fn add(list: &mut Vec<Str>, s: &str) { if !list.iter().any(|x| x == s) { list.push(s.into()) } }

/// The rares and magic items the build wears, as the game's text: each one's slot
/// ("Jewel" for the tree's and the abyssal sockets'). Reads the build's file.
pub fn worn(b: &Using, poe2: bool) -> Vec<(String, String)> {
    re!(ABYSS, r"(?i)Abyssal");
    let Ok(xml) = (b.xml)() else { return vec![] };
    let d = details(&xml);
    let r = Reader { poe2, now: &b.now, live: b.live.as_ref().filter(|_| !poe2) };
    let (_, set, tree) = r.loadout(&d);
    let gear = set.into_iter().flat_map(|s| &s.slots).filter(|s| gear(&s.slot) || ABYSS.is_match(&s.slot))
        .map(|s| (if ABYSS.is_match(&s.slot) { "Jewel" } else { s.slot.as_str() }, &s.item));
    let jewels = tree.into_iter().flat_map(|t| &t.jewels).map(|j| ("Jewel", j));
    gear.chain(jewels).filter(|(_, i)| matches!(i.rarity.as_str(), "RARE" | "MAGIC")).map(|(slot, i)| (slot.into(), i.game_text())).collect()
}

/// `rel`: the build's file under PoB's builds folder. `gems`: PoE 1 only; PoE 2's
/// drop uncut and its sockets have no colours.
pub fn input(xml: &str, rel: &str, now: &Progress, live: Option<&Live>, gems: Option<&Gems>, data: &GameData, poe2: bool) -> BuildInput {
    let d = details(xml);
    let r = Reader { poe2, now, live: live.filter(|_| !poe2) };
    let (skills, worn, _) = r.loadout(&d);
    let name = rel.rsplit('/').next().unwrap_or_default();
    let name = match name.len().checked_sub(4) { Some(n) if name.is_char_boundary(n) && name[n..].eq_ignore_ascii_case(".xml") => &name[..n], _ => name };
    let main_skill = d.summary.main_skill.as_str();
    let mut out = BuildInput { build_name: [name, main_skill, "build"].into_iter().find(|n| !n.is_empty()).unwrap_or_default().into(), ..BuildInput::default() };
    // Uniques from every set of gear, levelling ones and endgame ones.
    let mut uniques: Vec<&str> = vec![];
    for s in real(&d.item_sets).into_iter().flat_map(|s| &s.slots).filter(|s| gear(&s.slot) && unique(&s.item.rarity)) {
        if uniques.contains(&s.item.name.as_str()) { continue }
        uniques.push(&s.item.name);
        if !s.item.base.is_empty() { add(&mut out.unique_bases, &s.item.base) }
    }
    for s in worn.into_iter().flat_map(|s| &s.slots).filter(|s| gear(&s.slot)) {
        let base = base_of(&s.item);
        if base.is_empty() { continue }
        if matches!(s.slot.as_str(), "Weapon 1" | "Weapon 2") {
            let item = data.items_by_ref(Namespace::Item, &base).and_then(|l| l.first().cloned());
            if let Some(c) = item.as_ref().and_then(|b| b.craftable.as_ref()) { for k in classes(c.category.as_str(), poe2) { add(&mut out.weapon_classes, k) } }
        }
        if !unique(&s.item.rarity) { add(&mut out.rare_bases, &base) }
    }
    if let Some(gems) = gems.filter(|_| !poe2) {
        for g in real(&d.skill_sets).into_iter().flat_map(|s| s.groups.iter()).filter(|g| g.enabled).flat_map(live_gems) {
            if let Some((name, _)) = gems.find(&g.name) { add(&mut out.gems, &name) }
        }
        if let Some(main) = skills.and_then(|s| main_group(&s.groups)) {
            let colour = |g: &woke_pob::parse::Gem| gems.find(&g.name).map_or_else(|| "w".into(), |x| x.1);
            out.link_colours = live_gems(main).filter(|g| !g.support).chain(live_gems(main).filter(|g| g.support)).map(colour).collect();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn real_points_of_the_character_in_play() {
        let tree = json!({ "nodes": [[1, 0, 0, "start"], [2, 0, 0, "small"], [3, 0, 0, "notable"], [4, 0, 0, "asc"], [5, 0, 0, "ascstart"], [6, 0, 0, "jewel"]] });
        let free = Arc::new(no_points(&tree).unwrap());
        let read = json!({ "character": { "name": "Mine", "level": 31 }, "tree": { "nodes": [1, 2, 3, 4, 5, 6, 70000] } });
        let have = |name, level| Live::of(&read, name, level, &free).map(|l| l.have);
        assert_eq!(have("Mine", Some(31)), Some(3));
        assert_eq!(have("Mine", Some(30)), Some(3));
        // An older read, another character, or a level nobody knows: by the campaign's table.
        assert_eq!((have("Mine", Some(32)), have("Other", Some(31)), have("", Some(31)), have("Mine", None)), (None, None, None, None));
        assert_eq!((Live::of(&read, "Mine", Some(31), &free).unwrap().points)(&[1, 2, 9, 70000]), 2);
        assert_eq!(no_points(&json!({})), None);
    }
    #[test]
    fn the_apps_own_tree_says_which_are_free() {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public/data/tree/passive-tree.json");
        let free = no_points(&serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap()).unwrap();
        assert!(free.len() > 100 && !free.contains(&6), "Twin Terrors costs a point");
    }
}
