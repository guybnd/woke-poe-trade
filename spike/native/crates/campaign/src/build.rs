//! What the build in use says to get while you level (PoE 1): gems to buy in this
//! town or the next one, quest rewards, and your links. From gems.ts, build-model.ts
//! and CampaignBuild.vue; which of its sets are in use is `woke_pob::in_use`.
use std::cmp::Ordering;
use woke_pob::gems::{From, Gems, class, first_told, live_gems, main_group, ways};
use woke_pob::in_use::{Live, Progress, Reader, real};
use woke_pob::model::{ordered, wanted};
use woke_pob::parse::{Group, details};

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
/// Where that act sells it: its own town first, then the Library, then Lilly Roth, who is in every town from act 6 on.
fn sold(f: &From, act: i64) -> Option<u8> {
    if f.3 != "v" { return None }
    match f.2.as_str() { "Lilly Roth" => (act >= 6).then_some(2), "Siosa" => (act == 3).then_some(1), _ => (f.0 == act).then_some(0) }
}
fn sort(a: (i64, &str), b: (i64, &str)) -> Ordering { a.0.cmp(&b.0).then_with(|| woke_base::text::locale_cmp(a.1, b.1)) }
fn links(groups: &[Group], gems: &Gems) -> Vec<Links> {
    let main = main_group(groups);
    let mut rest: Vec<&Group> = groups.iter().filter(|g| g.enabled && live_gems(g).count() >= 2 && !main.is_some_and(|m| std::ptr::eq(m, *g))).collect();
    rest.sort_by_key(|g| std::cmp::Reverse(live_gems(g).count()));
    main.into_iter().chain(rest).take(2).map(|g| {
        let (colours, gems) = ordered(g).map(|x| gems.find(&x.name).map_or_else(|| ('w', x.name.clone()), |k| (k.colour.chars().next().unwrap_or('w'), k.name))).unzip();
        Links { colours, gems }
    }).collect()
}

/// `who`: the character's class as the log says it. `got`: ticked off. `town`: you stand in one.
pub fn plan(xml: &str, now: &Progress, live: Option<&Live>, who: &str, got: &[String], town: bool) -> Plan {
    let (d, gems) = (details(xml), Gems::load());
    let l = Reader { poe2: false, now, live }.loadout(&d);
    let all = wanted(&d, &l);
    let (set, tree) = (l.skills, l.tree);
    let who = class([who, &d.summary.ascend_class_name, &d.summary.class_name].into_iter().find(|n| !n.is_empty()).unwrap_or(""));
    let sets = real(&d.skill_sets);
    let level = now.level.unwrap_or(1);
    let wanted: Vec<_> = all.into_iter().filter(|n| !got.contains(n)).filter_map(|n| { let k = gems.find(&n)?; Some((n, k)) }).collect();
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
        p.next = wanted.iter().filter(|(_, k)| k.level > level).min_by(|a, b| sort((a.1.level, &a.0), (b.1.level, &b.0))).map(|(n, k)| Next { name: n.clone(), level: k.level, from: first_told(k.from, who) });
    }
    for (n, k) in &wanted {
        let Some(f) = ways(k.from, who).find(|f| f.is_reward() && f.0 == act) else { continue };
        match p.rewards.iter_mut().find(|r| r.quest == f.1) { Some(r) => r.gems.push(n.clone()), None => p.rewards.push(Reward { quest: f.1.clone(), npc: f.2.clone(), gems: vec![n.clone()] }) }
    }
    p.rewards.truncate(3);
    p
}
