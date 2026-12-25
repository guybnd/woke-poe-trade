//! What the build in use says to get while you level (PoE 1): gems to buy in this
//! town or the next one, quest rewards, and your links. From gems.ts, build-model.ts
//! and CampaignBuild.vue; which of its sets are in use is `woke_pob::in_use`.
use std::cmp::Ordering;
use woke_pob::in_use::{From, Gems, Live, Progress, Reader, live_gems, main_group, real};
use woke_pob::parse::{Group, SkillSet, details};

#[derive(Clone, PartialEq, Debug)]
pub struct Buy { /** As PoB has it. */ pub name: String, pub level: i64, pub npc: String, /** Unlocks it. */ pub quest: String, pub act: i64 }
/// One gem of these.
#[derive(Clone, PartialEq, Debug)]
pub struct Reward { pub quest: String, pub npc: String, pub gems: Vec<String> }
#[derive(Clone, PartialEq, Debug)]
pub struct Next { pub name: String, pub level: i64, /** "Reward: Mercy Mission (Act 1)". */ pub from: Option<String> }
#[derive(Clone, PartialEq, Debug)]
pub struct Links { /** r, g, b or w. */ pub colours: Vec<char>, pub gems: Vec<String> }
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Plan {
    /// Its name, and its page where the file has one.
    pub tree: Option<(String, Option<String>)>,
    pub buys: Vec<Buy>,
    /// With nothing to buy here.
    pub next: Option<Next>,
    pub rewards: Vec<Reward>,
    /// The set the links are of, where it has several.
    pub set: Option<String>,
    pub links: Vec<Links>,
}
impl Plan { pub fn is_empty(&self) -> bool { self.tree.is_none() && self.buys.is_empty() && self.next.is_none() && self.rewards.is_empty() && self.links.is_empty() } }

/// Gems so far ahead of your level are listed, and those so far behind taken for bought.
const AHEAD: i64 = 3;
const BOUGHT: i64 = 10;
/// Quests that give or unlock gems, as the campaign comes to them. One missing here is last in its act.
const QUESTS: [&str; 14] = [
    "Enemy at the Gate", "Mercy Mission", "Breaking Some Eggs", "The Caged Brute", "The Siren's Cadence", "Intruders in Black", "Sharp and Cruel",
    "The Root of the Problem", "Lost in Love", "Sever the Right Hand", "A Fixture of Fate", "Breaking the Seal", "The Eternal Nightmare", "Fallen from Grace",
];

/// The class of a name in the log or a build, which may be an ascendancy's: its place in the gems' table.
fn class(name: &str) -> Option<usize> {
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
/// The ways for that class; for everybody while it isn't known.
fn ways(from: &[From], class: Option<usize>) -> impl Iterator<Item = &From> { from.iter().filter(move |f| class.is_none_or(|c| f.4.as_bytes().get(c) == Some(&b'1'))) }
fn is_reward(f: &From) -> bool { f.3 == "q" }
fn place(f: &From) -> i64 { f.0 * 100 + QUESTS.iter().position(|q| *q == f.1).unwrap_or(99) as i64 }
/// The earliest quest, its reward before what it unlocks.
fn first_way(from: &[From], class: Option<usize>) -> Option<&From> { ways(from, class).min_by_key(|f| place(f) * 2 + i64::from(!is_reward(f))) }
fn told(f: &From) -> String { if is_reward(f) { format!("Reward: {} (Act {})", f.1, f.0) } else { format!("Buy from {}: {} (Act {})", f.2, f.1, f.0) } }
/// Where that act sells it: its own town first, then the Library, then Lilly Roth, who is in every town from act 6 on.
fn sold(f: &From, act: i64) -> Option<u8> {
    if f.3 != "v" { return None }
    match f.2.as_str() { "Lilly Roth" => (act >= 6).then_some(2), "Siosa" => (act == 3).then_some(1), _ => (f.0 == act).then_some(0) }
}
/// Every way that class gets it, a line each, for a gem's tooltip.
pub fn ways_to(name: &str, who: &str) -> Vec<String> {
    let Some(gem) = Gems::load().find(name) else { return vec![] };
    if gem.other { return vec!["Not in the campaign: buy or drop".into()] }
    let first = |reward: bool| ways(gem.from, class(who)).filter(|f| is_reward(f) == reward).min_by_key(|f| place(f)).map(told);
    let all: Vec<String> = [first(true), first(false)].into_iter().flatten().collect();
    if all.is_empty() { vec!["Not sold to this class in the campaign: buy or drop".into()] } else { all }
}

fn names(sets: &[&SkillSet]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for g in sets.iter().flat_map(|s| s.groups.iter()).filter(|g| g.enabled).flat_map(live_gems) { if !out.contains(&g.name) { out.push(g.name.clone()) } }
    out
}
fn sort(a: (i64, &str), b: (i64, &str)) -> Ordering { a.0.cmp(&b.0).then_with(|| woke_base::text::locale_cmp(a.1, b.1)) }
fn links(groups: &[Group], gems: &Gems) -> Vec<Links> {
    let main = main_group(groups);
    let mut rest: Vec<&Group> = groups.iter().filter(|g| g.enabled && live_gems(g).count() >= 2 && !main.is_some_and(|m| std::ptr::eq(m, *g))).collect();
    rest.sort_by_key(|g| std::cmp::Reverse(live_gems(g).count()));
    main.into_iter().chain(rest).take(2).map(|g| {
        let all = live_gems(g).filter(|x| !x.support).chain(live_gems(g).filter(|x| x.support));
        let (colours, gems) = all.map(|x| gems.find(&x.name).map_or_else(|| ('w', x.name.clone()), |k| (k.colour.chars().next().unwrap_or('w'), k.name))).unzip();
        Links { colours, gems }
    }).collect()
}

/// `who`: the character's class as the log says it. `got`: ticked off. `town`: you stand in one.
pub fn plan(xml: &str, now: &Progress, live: Option<&Live>, who: &str, got: &[String], town: bool) -> Plan {
    let (d, gems) = (details(xml), Gems::load());
    let (set, _, tree) = Reader { poe2: false, now, live }.loadout(&d);
    let who = class([who, &d.summary.ascend_class_name, &d.summary.class_name].into_iter().find(|n| !n.is_empty()).unwrap_or(""));
    let sets = real(&d.skill_sets);
    let level = now.level.unwrap_or(1);
    // Of the set in use and those after it: what only earlier ones had is done with.
    let wanted = match &set { Some(s) if s.by_stage => names(&std::iter::once(s.item).chain(s.later.iter().copied()).collect::<Vec<_>>()), _ => names(&sets) };
    let wanted: Vec<_> = wanted.into_iter().filter(|n| !got.contains(n)).filter_map(|n| { let k = gems.find(&n)?; Some((n, k)) }).collect();
    let mut p = Plan {
        tree: tree.map(|t| (t.title.clone(), Some(t.url.clone()).filter(|u| ["http://", "https://"].iter().any(|s| u.get(..s.len()).is_some_and(|h| h.eq_ignore_ascii_case(s)))))),
        set: set.as_ref().filter(|s| s.by_stage || sets.len() > 1).map(|s| s.item.title.clone()).filter(|t| !t.is_empty()),
        links: set.as_ref().map(|s| links(&s.item.groups, gems)).unwrap_or_default(),
        ..Plan::default()
    };
    let Some(act) = now.act.filter(|a| *a <= 10) else { return p };
    if town {
        p.buys = wanted.iter().filter(|(_, k)| k.level <= level + AHEAD && k.level > level - BOUGHT).filter_map(|(n, k)| {
            let f = ways(k.from, who).filter(|f| sold(f, act).is_some()).min_by_key(|f| sold(f, act))?;
            Some(Buy { name: n.clone(), level: k.level, npc: if f.2 == "Siosa" { "Siosa (Library)".into() } else { f.2.clone() }, quest: f.1.clone(), act: f.0 })
        }).collect();
        p.buys.sort_by(|a, b| sort((a.level, &a.name), (b.level, &b.name)));
        p.buys.truncate(6);
    }
    if p.buys.is_empty() {
        p.next = wanted.iter().filter(|(_, k)| k.level > level).min_by(|a, b| sort((a.1.level, &a.0), (b.1.level, &b.0))).map(|(n, k)| Next { name: n.clone(), level: k.level, from: first_way(k.from, who).map(told) });
    }
    for (n, k) in &wanted {
        let Some(f) = ways(k.from, who).find(|f| is_reward(f) && f.0 == act) else { continue };
        match p.rewards.iter_mut().find(|r| r.quest == f.1) { Some(r) => r.gems.push(n.clone()), None => p.rewards.push(Reward { quest: f.1.clone(), npc: f.2.clone(), gems: vec![n.clone()] }) }
    }
    p.rewards.truncate(3);
    p
}
