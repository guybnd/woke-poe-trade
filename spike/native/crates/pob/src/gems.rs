//! The gems of a build: where the campaign hands each out in PoE 1 (gems.ts), and
//! which uncut gem makes it in PoE 2 (uncut.ts).
use crate::parse::{Gem, Group};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;
use std::sync::LazyLock;
use woke_base::text::locale_cmp;

/// The campaign's gems (gem-sources.json): their level, colour and where to get them.
#[derive(Deserialize)]
struct GemRow { l: i64, #[serde(default)] a: Option<String>, #[serde(default)] s: Vec<From> }
/// Act, quest, who gives or sells it, "q" a reward or "v" sold, and for which classes ("0100000").
#[derive(Deserialize, Debug)]
pub struct From(pub i64, pub String, pub String, pub String, pub String);
pub struct Gems(HashMap<String, GemRow>);
/// `name`: the item's own ("Combustion Support" where PoB says "Combustion"). `colour`: r, g, b or w.
pub struct Known<'a> { pub name: String, pub level: i64, pub colour: &'a str, /** The table says it; white otherwise. */ pub coloured: bool, pub from: &'a [From], /** It has another gem's place in the list: a transfigured one. */ pub other: bool }
impl Gems {
    /// Packed with the app, as the page's own table is.
    pub fn load() -> &'static Gems {
        static ALL: LazyLock<Gems> = LazyLock::new(|| Gems(serde_json::from_str(include_str!("../../../../../renderer/src/web/woke/pob-builds/gem-sources.json")).unwrap()));
        &ALL
    }
    pub fn find(&self, name: &str) -> Option<Known<'_>> {
        let known = |name: String| { let g = self.0.get(&name)?; Some(Known { name, level: g.l, colour: g.a.as_deref().unwrap_or("w"), coloured: g.a.is_some(), from: &g.s, other: false }) };
        known(name.into()).or_else(|| known(format!("{name} Support"))).or_else(|| {
            // A transfigured gem has its base gem's colour and level, and nobody hands it out.
            let g = self.0.get(&name[..name.rfind(" of ").filter(|i| *i > 0)?])?;
            Some(Known { name: name.into(), level: g.l, colour: g.a.as_deref().unwrap_or("w"), coloured: g.a.is_some(), from: &[], other: true })
        })
    }
    /// Every gem of the campaign, by its own name.
    pub fn names(&self) -> impl Iterator<Item = &str> { self.0.keys().map(String::as_str) }
}
pub fn live_gems(g: &Group) -> impl Iterator<Item = &Gem> { g.gems.iter().filter(|x| x.enabled && !x.name.is_empty()) }
/// PoB's main group, else the biggest with a skill in it.
pub fn main_group(groups: &[Group]) -> Option<&Group> {
    let live: Vec<&Group> = groups.iter().filter(|g| g.enabled && live_gems(g).next().is_some()).collect();
    if let Some(g) = live.iter().find(|g| g.is_main) { return Some(g) }
    let mut best: Option<&Group> = None;
    for g in live.iter().filter(|g| live_gems(g).any(|x| !x.support)) {
        if best.is_none_or(|b| live_gems(g).count() > live_gems(b).count()) { best = Some(g) }
    }
    best.or(live.first().copied())
}

/// Quests that give or unlock gems, as the campaign comes to them. One missing here is last in its act.
const QUESTS: [&str; 14] = [
    "Enemy at the Gate", "Mercy Mission", "Breaking Some Eggs", "The Caged Brute", "The Siren's Cadence", "Intruders in Black", "Sharp and Cruel",
    "The Root of the Problem", "Lost in Love", "Sever the Right Hand", "A Fixture of Fate", "Breaking the Seal", "The Eternal Nightmare", "Fallen from Grace",
];
/// The gems' table has a letter for each of these.
pub const CLASSES: [&str; 7] = ["Duelist", "Marauder", "Ranger", "Scion", "Shadow", "Templar", "Witch"];
/// The class of a name in the log or a build, which may be an ascendancy's: its place in `CLASSES`.
pub fn class(name: &str) -> Option<usize> {
    Some(match name {
        "Duelist" | "Slayer" | "Gladiator" | "Champion" => 0,
        "Marauder" | "Juggernaut" | "Berserker" | "Chieftain" => 1,
        // The tree still calls the Warden "Raider".
        "Ranger" | "Raider" | "Warden" | "Deadeye" | "Pathfinder" => 2,
        "Scion" | "Ascendant" | "Reliquarian" => 3,
        "Shadow" | "Assassin" | "Saboteur" | "Trickster" => 4,
        "Templar" | "Inquisitor" | "Hierophant" | "Guardian" => 5,
        "Witch" | "Necromancer" | "Occultist" | "Elementalist" => 6,
        _ => return None,
    })
}
impl From {
    pub fn is_reward(&self) -> bool { self.3 == "q" }
    fn place(&self) -> i64 { self.0 * 100 + QUESTS.iter().position(|q| *q == self.1).unwrap_or(99) as i64 }
    fn told(&self) -> String { if self.is_reward() { format!("Reward: {} (Act {})", self.1, self.0) } else { format!("Buy from {}: {} (Act {})", self.2, self.1, self.0) } }
}
/// The ways for that class; for everybody while it isn't known.
pub fn ways(from: &[From], class: Option<usize>) -> impl Iterator<Item = &From> { from.iter().filter(move |f| class.is_none_or(|c| f.4.as_bytes().get(c) == Some(&b'1'))) }
/// The earliest quest, its reward before what it unlocks.
fn first_way(from: &[From], class: Option<usize>) -> Option<&From> { ways(from, class).min_by_key(|f| f.place() * 2 + i64::from(!f.is_reward())) }
/// The first way, in words: "Reward: Mercy Mission (Act 1)".
pub fn first_told(from: &[From], class: Option<usize>) -> Option<String> { first_way(from, class).map(From::told) }
/// Every way that class gets it, a line each, for a gem's tooltip.
pub fn ways_to(name: &str, who: &str) -> Vec<String> {
    let Some(gem) = Gems::load().find(name) else { return vec![] };
    if gem.other { return vec!["Not in the campaign: buy or drop".into()] }
    let first = |reward: bool| ways(gem.from, class(who)).filter(|f| f.is_reward() == reward).min_by_key(|f| f.place()).map(From::told);
    let all: Vec<String> = [first(true), first(false)].into_iter().flatten().collect();
    if all.is_empty() { vec!["Not sold to this class in the campaign: buy or drop".into()] } else { all }
}

/// One quest's gems, for a list in the order the campaign hands them out.
#[derive(Clone, PartialEq, Debug)]
pub struct Quest { /** None: the campaign never gives them. */ pub at: Option<(i64, String)>, pub gems: Vec<Given> }
#[derive(Clone, PartialEq, Debug)]
pub struct Given { pub name: String, pub level: i64, /** Who sells it; none for a reward. */ pub npc: Option<String>, /** Who hands out the reward. */ pub giver: Option<String> }
/// A build's gems by the quest that gives or unlocks each, then those nobody hands out. `who`: a class or an ascendancy.
pub fn by_quest(names: &[String], who: &str) -> Vec<Quest> {
    let mut seen: Vec<&str> = vec![];
    let mut all: Vec<(Option<&From>, i64, &str)> = vec![];
    for n in names {
        if n.is_empty() || seen.contains(&n.as_str()) { continue }
        seen.push(n);
        if let Some(k) = Gems::load().find(n) { all.push((first_way(k.from, class(who)), k.level, n)) }
    }
    all.sort_by(|a, b| { let at = |f: Option<&From>| f.map_or(i64::MAX, From::place); at(a.0).cmp(&at(b.0)).then(a.1.cmp(&b.1)).then_with(|| locale_cmp(a.2, b.2)) });
    let mut out: Vec<Quest> = vec![];
    for (f, level, name) in all {
        let at = f.map(|f| (f.0, f.1.clone()));
        if out.last().is_none_or(|q| q.at != at) { out.push(Quest { at, gems: vec![] }) }
        let who = |reward: bool| f.filter(|f| f.is_reward() == reward && !f.2.is_empty()).map(|f| f.2.clone());
        out.last_mut().unwrap().gems.push(Given { name: name.into(), level, npc: who(false), giver: who(true) });
    }
    out
}

// ---- PoE 2: the uncut gem that makes each ----

/// An uncut gem of a level cuts every gem of that tier or a lower one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Uncut { Skill(i64), Spirit(i64), Support(i64), /** Drops from bosses. */ Lineage, /** An item, an ascendancy or a passive grants it. */ Granted }
impl Uncut {
    /// One line for a gem's tooltip.
    pub fn line(self) -> String {
        let of = |kind: &str, level: i64| format!("Cut from an Uncut {kind} Gem of level {level} or higher");
        match self {
            Uncut::Skill(l) => of("Skill", l), Uncut::Spirit(l) => of("Spirit", l), Uncut::Support(l) => of("Support", l),
            Uncut::Lineage => "Lineage support: no uncut gem makes it. It drops from bosses, or trade for it".into(),
            Uncut::Granted => "No uncut gem makes it in 1.0: an item, your ascendancy or a passive grants it, or it left the gem list".into(),
        }
    }
}
/// PoE 2's gems by name (item-text.json): r, g, b or w, and what cuts each.
#[derive(Default)]
pub struct Gems2(HashMap<String, (char, Uncut)>);
impl Gems2 {
    pub fn read(data_root: &Path) -> Result<Gems2, String> {
        #[derive(Deserialize)]
        struct File { gems: HashMap<String, Row> }
        #[derive(Deserialize)]
        struct Row { attr: Option<String>, class: Option<String>, tier: Option<i64>, #[serde(default)] tags: Vec<String> }
        let file = data_root.join("data/poe2/item-text.json");
        let all: File = std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display())).and_then(|b| serde_json::from_slice(&b).map_err(|e| format!("{}: {e}", file.display())))?;
        Ok(Gems2(all.gems.into_iter().map(|(name, g)| {
            let has = |t: &str| g.tags.iter().any(|x| x == t);
            let uncut = match g.tier {
                _ if has("Lineage") => Uncut::Lineage,
                None => Uncut::Granted,
                Some(l) if g.class.as_deref() == Some("support") => Uncut::Support(l),
                // Auras, heralds and the like; persistent minions are cut from Skill gems.
                Some(l) if has("Persistent") && has("Buff") => Uncut::Spirit(l),
                Some(l) => Uncut::Skill(l),
            };
            (name, (match g.attr.as_deref() { Some("strength") => 'r', Some("dexterity") => 'g', Some("intelligence") => 'b', _ => 'w' }, uncut))
        }).collect()))
    }
    pub fn colour(&self, name: &str) -> char { self.0.get(name).map_or('w', |g| g.0) }
    pub fn uncut(&self, name: &str) -> Option<Uncut> { self.0.get(name).map(|g| g.1) }
}
/// A PoE 2 build's gems under one kind of uncut gem, lowest level first: each one's
/// name, the lowest level that cuts it, and where it comes from otherwise.
#[derive(Clone, PartialEq, Debug)]
pub struct Cut { pub title: &'static str, pub gems: Vec<(String, Option<i64>, Option<&'static str>)> }
/// Those the data doesn't know are left out.
pub fn by_uncut(names: &[String], all: &Gems2) -> Vec<Cut> {
    let mut out = ["Uncut Skill Gem", "Uncut Spirit Gem", "Uncut Support Gem", "No uncut gem makes these"].map(|title| Cut { title, gems: vec![] });
    let mut seen: Vec<&str> = vec![];
    for n in names {
        if seen.contains(&n.as_str()) { continue }
        seen.push(n);
        let (i, level, note) = match all.uncut(n) { None => continue, Some(Uncut::Skill(l)) => (0, Some(l), None), Some(Uncut::Spirit(l)) => (1, Some(l), None), Some(Uncut::Support(l)) => (2, Some(l), None),
            Some(Uncut::Lineage) => (3, None, Some("Lineage: bosses, trade")), Some(Uncut::Granted) => (3, None, Some("Not on the uncut gem list")) };
        out[i].gems.push((n.clone(), level, note));
    }
    for c in &mut out { c.gems.sort_by(|a, b| a.1.unwrap_or(0).cmp(&b.1.unwrap_or(0)).then_with(|| locale_cmp(&a.0, &b.0))) }
    out.into_iter().filter(|c| !c.gems.is_empty()).collect()
}
