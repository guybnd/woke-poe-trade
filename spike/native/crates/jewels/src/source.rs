//! Whose build the tabs are for: a PoB build, your character as last read, or tags alone; and
//! what each says about it. The strip under the tabs shows it.
use crate::feature::{Got, Shown};
use crate::forbidden::{ascendancy, class_of};
use crate::megalo;
use serde_json::Value;
use std::collections::HashSet;
use std::sync::Arc;
use woke_builds::character::Read;
use woke_builds::feature as builds;
use woke_builds::open::Open;
use woke_pob::gems::main_group;
use woke_pob::item::Item;
use woke_pob::parse::{Details, Tree};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From { Pob, Character, None, Class }
impl From {
    pub fn id(self) -> &'static str { ["pob", "character", "none", "class"][self as usize] }
    pub fn label(self) -> &'static str { ["PoB build", "Character", "Tags only", "Pick a class"][self as usize] }
    pub fn sign(self) -> char { ['\u{f15c}', '\u{f007}', '\u{f02c}', '\u{f0c0}'][self as usize] }
    /// As an entry of the settings has it. PoE 2 can read neither.
    pub fn of(entry: &Value, poe2: bool) -> From {
        if poe2 { return From::None }
        [From::Character, From::None, From::Class].into_iter().find(|f| entry["source"] == f.id()).unwrap_or(From::Pob)
    }
}

/// A PoB build: read, or why not.
#[derive(Clone)]
pub enum Build { /** None is picked. */ None, Reading(String), Unread(String), /** Another than the one in use, or the one in use without the PoB builds window: PoB's own active sets. */ Other(String, Arc<Details>), InUse(Arc<Open>) }
pub fn short(rel: &str) -> &str { if rel.len() >= 4 && rel.is_char_boundary(rel.len() - 4) && rel[rel.len() - 4..].eq_ignore_ascii_case(".xml") { &rel[..rel.len() - 4] } else { rel } }
/// The build picked in the entry when it's not the one in use.
pub fn other_path(entry: &Value, s: &Shown, b: Option<&builds::Shown>) -> Option<String> {
    let active = active(s, b);
    entry["pobPath"].as_str().filter(|p| !s.poe2 && !p.is_empty() && From::of(entry, false) == From::Pob && Some(*p) != active).map(Into::into)
}
fn active<'a>(s: &'a Shown, b: Option<&'a builds::Shown>) -> Option<&'a str> { b.map_or(s.active.as_deref(), |b| b.active()) }
impl Build {
    pub fn of(entry: &Value, s: &Shown, b: Option<&builds::Shown>) -> Build {
        let elsewhere = |rel: &str| match s.build(rel) { Some(Got::Is(d)) => Build::Other(rel.into(), d.clone()), Some(Got::Failed(_)) => Build::Unread(rel.into()), _ => Build::Reading(rel.into()) };
        if let Some(rel) = other_path(entry, s, b) { return elsewhere(&rel) }
        let Some(rel) = active(s, b) else { return Build::None };
        match b { Some(b) => match &b.in_use { Some(o) if o.rel == rel => Build::InUse(o.clone()), _ => Build::Reading(rel.into()) }, None => elsewhere(rel) }
    }
    pub fn read(&self) -> Option<(&str, &Arc<Details>)> { match self { Build::Other(r, d) => Some((r, d)), Build::InUse(o) => Some((&o.rel, &o.d)), _ => None } }
    /// The tree in use: of the build in use what every window shows, of another PoB's own.
    pub fn tree(&self) -> Option<&Tree> {
        match self {
            Build::InUse(o) => o.loadout().tree,
            Build::Other(_, d) => d.trees.iter().find(|t| t.is_active && !t.divider).or_else(|| d.trees.iter().find(|t| !t.divider)),
            _ => None,
        }
    }
}
pub fn character(b: Option<&builds::Shown>) -> Option<&Arc<Read>> { b?.character.read.as_ref() }

/// What the strip says.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Strip { pub name: Option<String>, pub sub: Option<String>, pub problem: Option<String> }
impl Strip {
    fn wrong(text: impl Into<String>) -> Strip { Strip { problem: Some(text.into()), ..Strip::default() } }
}
fn unread(rel: &str) -> String { format!("Couldn't read {}. It may have moved.", short(rel)) }

/// For the tabs that score by a build's tags. `key`: what your changes are kept under; empty while
/// there is no build to read yet: the list shows, and changes aren't kept.
#[derive(Clone, Debug, Default)]
pub struct Source { pub key: String, pub strip: Strip, pub build: Option<megalo::Source> }
impl Source {
    pub fn of(s: &Shown, b: Option<&builds::Shown>) -> Source {
        if s.poe2 { return Source { key: "poe2:none".into(), ..Source::default() } }
        match From::of(&s.tool, false) {
            From::Pob => {
                let build = Build::of(&s.tool, s, b);
                let Some((rel, d)) = build.read() else {
                    let strip = match &build { Build::Reading(r) => Strip { name: Some(short(r).into()), sub: Some("reading…".into()), problem: None }, Build::Unread(r) => Strip::wrong(unread(r)), _ => Strip::wrong("No PoB build in use") };
                    return Source { strip, ..Source::default() }
                };
                let on = |g: &woke_pob::parse::Group| g.gems.iter().filter(|x| x.enabled).map(|x| x.name.clone()).collect::<Vec<_>>();
                Source {
                    key: format!("pob:{rel}"),
                    strip: Strip { name: Some(short(rel).into()), sub: Some(d.summary.main_skill.clone()).filter(|m| !m.is_empty()), problem: None },
                    build: Some(megalo::Source { main: main_group(&d.skills).map(on).unwrap_or_default(), gems: d.skills.iter().filter(|g| g.enabled).flat_map(on).collect(), stats: d.summary.stats.0.iter().map(|(k, v)| (k.to_string(), *v)).collect() }),
                }
            }
            From::Character => {
                let Some(c) = character(b) else { return Source { strip: Strip::wrong("No character read yet"), ..Source::default() } };
                let names = |g: &woke_builds::character::WornGems| g.gems.iter().map(|x| x.name.clone()).collect::<Vec<_>>();
                // The most links; of as many the first.
                let main = c.gems.iter().rev().max_by_key(|g| g.gems.len()).map(names).unwrap_or_default();
                let sub = format!("level {} {}", c.level.map_or("?".into(), |l| l.to_string()), c.class);
                Source { key: format!("character:{}", c.name), strip: Strip { name: Some(c.name.clone()), sub: Some(sub), problem: None }, build: Some(megalo::Source { main, gems: c.gems.iter().flat_map(names).collect(), stats: Default::default() }) }
            }
            _ => Source { key: "none".into(), ..Source::default() },
        }
    }
    pub fn waits(&self) -> bool { self.key.is_empty() }
}

/// For Forbidden Flame and Flesh: whose class it is, and what that tree has already.
#[derive(Clone, Debug, Default)]
pub struct Who { pub strip: Strip, pub class: Option<&'static str>, pub ascendancy: Option<String>, pub nodes: HashSet<u64>, pub reading: bool }
impl Who {
    /// `shown`: a class looked at for one of its notables; your own choice stays.
    pub fn of(s: &Shown, b: Option<&builds::Shown>, shown: Option<&'static str>) -> Who {
        if shown.is_some() { return Who { class: shown, ..Who::default() } }
        let wrong = |t: String| Who { strip: Strip::wrong(t), ..Who::default() };
        let whose = |name: &str, sub: &str, class, asc: &str, nodes| Who { strip: Strip { name: Some(name.into()), sub: Some(sub.into()), problem: None }, class: Some(class), ascendancy: ascendancy(asc).map(Into::into), nodes, reading: false };
        match From::of(&s.forbidden, false) {
            From::Class => Who { class: class_of(s.forbidden["pickClass"].as_str().unwrap_or("Witch")).or(Some("Witch")), ..Who::default() },
            From::Character => {
                let Some(c) = character(b) else { return wrong("No character read yet. Read it in PoB builds › Character, or pick a class.".into()) };
                let Some(class) = class_of(&c.class) else { return wrong(format!("Can't tell the class of {}. Pick a class instead.", c.name)) };
                whose(&c.name, &c.class, class, &c.class, c.nodes.iter().copied().collect())
            }
            _ => {
                let build = Build::of(&s.forbidden, s, b);
                let Some((rel, d)) = build.read() else {
                    return match &build {
                        Build::Reading(r) => Who { strip: Strip { sub: Some(format!("Reading {}…", short(r))), ..Strip::default() }, reading: true, ..Who::default() },
                        Build::Unread(r) => wrong(unread(r)),
                        _ => wrong("No PoB build in use. Pick one in PoB builds, or pick a class.".into()),
                    }
                };
                let asc = Some(&*d.summary.ascend_class_name).filter(|a| *a != "None").unwrap_or("");
                let Some(class) = class_of(asc).or_else(|| class_of(&d.summary.class_name)) else { return wrong(format!("Can't tell the class of {}. Pick a class instead.", short(rel))) };
                whose(short(rel), if asc.is_empty() { &d.summary.class_name } else { asc }, class, asc, build.tree().map(|t| t.ids().collect()).unwrap_or_default())
            }
        }
    }
}

/// For the seed finder: the passives, the jewel in each socket, and the class by its number in the game.
#[derive(Clone, Debug, Default)]
pub struct Taken { pub nodes: Vec<u64>, pub jewels: Vec<(u64, Arc<Item>)>, pub class: Option<i64> }
impl PartialEq for Taken { fn eq(&self, o: &Taken) -> bool { (&self.nodes, self.class) == (&o.nodes, o.class) && self.jewels.len() == o.jewels.len() && self.jewels.iter().zip(&o.jewels).all(|(a, b)| a.0 == b.0 && Arc::ptr_eq(&a.1, &b.1)) } }
impl Taken {
    /// `slots`: the tree's sockets in the game's order, which is how the site numbers them.
    pub fn of(s: &Shown, b: Option<&builds::Shown>, slots: &[u64]) -> Taken {
        match From::of(&s.tool, s.poe2) {
            From::Pob => { let build = Build::of(&s.tool, s, b); build.tree().map(|t| Taken { nodes: t.ids().collect(), jewels: t.sockets.iter().map(|x| (x.node as u64, x.item.clone())).collect(), class: None }).unwrap_or_default() }
            From::Character => character(b).map(|c| Taken { nodes: c.nodes.clone(), jewels: c.jewels.iter().filter_map(|(x, i)| Some((*slots.get(*x)?, i.clone()))).collect(), class: c.class_id }).unwrap_or_default(),
            _ => Taken::default(),
        }
    }
}
