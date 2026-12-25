//! A build file's XML, read. Ported from main/src/woke/pob-parse.ts.
//! What's missing comes back empty.
use crate::item::{self, Item};
use crate::text::{Attrs, blocks, entities, json_num, json_some, number, plain, tags, trim};
use serde::{Serialize, Serializer};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

const STATS: [&str; 23] = ["FullDPS", "CombinedDPS", "TotalDPS", "TotalDotDPS", "MinionTotalDPS", "Life", "EnergyShield", "Mana", "TotalEHP",
    "FireResist", "ColdResist", "LightningResist", "ChaosResist", "FireResistOverCap", "ColdResistOverCap", "LightningResistOverCap", "ChaosResistOverCap",
    "Str", "Dex", "Int", "ReqStr", "ReqDex", "ReqInt"];

/// What PoB worked out when the file was saved, for the sets active then.
#[derive(Debug, Clone, Default)]
pub struct Stats(pub Vec<(&'static str, f64)>);
struct Num(f64);
impl Serialize for Num { fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> { json_num(&self.0, s) } }
impl Serialize for Stats { fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> { s.collect_map(self.0.iter().map(|(k, v)| (k, Num(*v)))) } }

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub class_name: String,
    pub ascend_class_name: String,
    #[serde(serialize_with = "json_some")]
    pub level: Option<f64>,
    pub main_skill: String,
    pub stats: Stats,
    /// The sha1 of the character's name PoB last imported, in lower case.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub import_hash: Option<String>,
}
impl Summary {
    pub(crate) fn of(v: &serde_json::Value) -> Summary {
        let text = |k: &str| v[k].as_str().unwrap_or("").to_string();
        Summary {
            class_name: text("className"), ascend_class_name: text("ascendClassName"), level: v["level"].as_f64(), main_skill: text("mainSkill"),
            stats: Stats(STATS.iter().filter_map(|k| Some((*k, v["stats"][*k].as_f64()?))).collect()), import_hash: v["importHash"].as_str().map(Into::into),
        }
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct Gem {
    pub name: String,
    #[serde(serialize_with = "json_some")]
    pub level: Option<f64>,
    #[serde(serialize_with = "json_some")]
    pub quality: Option<f64>,
    pub enabled: bool,
    pub support: bool,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub label: String,
    pub slot: String,
    pub enabled: bool,
    pub is_main: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    pub gems: Vec<Gem>,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillSet {
    pub title: String,
    pub is_active: bool,
    pub groups: Arc<Vec<Group>>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub divider: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct Socket { #[serde(serialize_with = "json_num")] pub node: f64, pub item: Arc<Item> }
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tree {
    pub title: String,
    pub url: String,
    pub is_active: bool,
    nodes: Vec<Num>,
    pub jewels: Vec<Arc<Item>>,
    pub sockets: Vec<Socket>,
    pub masteries: BTreeMap<u64, u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ascendancy: Option<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub attributes: BTreeMap<u64, &'static str>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub weapon_sets: BTreeMap<u64, u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tree_version: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub divider: bool,
}
impl Tree {
    /// One not from a build: your character's.
    pub fn made(title: &str, ids: &[u64], masteries: BTreeMap<u64, u64>) -> Tree {
        Tree { title: title.into(), url: String::new(), is_active: false, nodes: ids.iter().map(|id| Num(*id as f64)).collect(), jewels: vec![], sockets: vec![], masteries, ascendancy: None, attributes: BTreeMap::new(), weapon_sets: BTreeMap::new(), tree_version: None, divider: false }
    }
    /// The passives taken, by id.
    pub fn ids(&self) -> impl Iterator<Item = u64> + '_ { self.nodes.iter().map(|n| n.0 as u64) }
}
impl std::fmt::Debug for Num { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { self.0.fmt(f) } }
impl Clone for Num { fn clone(&self) -> Num { Num(self.0) } }
#[derive(Debug, Clone, Serialize)]
pub struct Slot { pub slot: String, pub item: Arc<Item> }
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemSet {
    pub title: String,
    pub is_active: bool,
    pub slots: Vec<Slot>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub divider: bool,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Details {
    #[serde(flatten)]
    pub summary: Summary,
    pub pantheon_major: String,
    pub pantheon_minor: String,
    /// The skill set active when PoB saved, which is what `stats` describe.
    pub stats_set: String,
    pub notes: String,
    /// With PoB's colour codes kept.
    pub notes_raw: String,
    pub skills: Arc<Vec<Group>>,
    pub skill_sets: Vec<SkillSet>,
    pub trees: Vec<Tree>,
    pub item_sets: Vec<ItemSet>,
}

fn title(a: &Attrs, or: impl Fn() -> String) -> String {
    let t = plain(a.get("title").unwrap_or(""));
    if t.is_empty() { or() } else { t }
}
fn support(id: &str) -> bool { id.contains("SupportGem") || id.starts_with("Support") || id.contains(" Support") }

fn groups(body: &str, main: Option<f64>) -> Vec<Group> {
    let mut out = vec![];
    for b in blocks(body, "<Skill", true) {
        let a = Attrs::of(b.attrs);
        let gems = tags(b.body, "<Gem").map(|g| {
            let g = Attrs::of(g);
            Gem {
                name: g.some("nameSpec").or(g.get("skillId")).unwrap_or("").into(),
                level: g.num("level"),
                quality: g.num("quality"),
                enabled: g.get("enabled") != Some("false"),
                support: support(&format!("{} {}", g.get("gemId").unwrap_or(""), g.get("skillId").unwrap_or(""))),
            }
        }).collect();
        out.push(Group {
            label: plain(a.get("label").unwrap_or("")),
            slot: a.get("slot").unwrap_or("").into(),
            enabled: a.get("enabled") != Some("false"),
            is_main: main == Some(out.len() as f64 + 1.),
            source: a.some("source").map(Into::into),
            gems,
        });
    }
    out
}

/// Skills sit in <SkillSet>s, or straight under <Skills>. The main group counts
/// in the active set.
fn skill_sets(xml: &str, main: Option<f64>) -> Vec<SkillSet> {
    let Some(all) = blocks(xml, "<Skills", false).next() else { return vec![] };
    let a = Attrs::of(all.attrs);
    let active = a.some("activeSkillSet");
    let mut sets: Vec<SkillSet> = blocks(all.body, "<SkillSet", true).enumerate().map(|(i, b)| {
        let a = Attrs::of(b.attrs);
        let is_active = active.map_or(i == 0, |id| a.get("id") == Some(id));
        let groups = groups(b.body, main.filter(|_| is_active));
        SkillSet { title: title(&a, || format!("Skill set {}", i + 1)), is_active, divider: groups.iter().all(|g| g.gems.is_empty()), groups: groups.into() }
    }).collect();
    if sets.is_empty() { sets.push(SkillSet { title: "Default".into(), is_active: true, groups: groups(all.body, main).into(), divider: false }) }
    if !sets.iter().any(|s| s.is_active) { sets[0].is_active = true }
    sets
}

fn ids(list: Option<&str>) -> impl Iterator<Item = u64> { list.unwrap_or("").split(',').filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())).filter_map(|s| s.parse().ok()) }

fn trees(xml: &str, items: &HashMap<String, Arc<Item>>) -> Vec<Tree> {
    let Some(all) = blocks(xml, "<Tree", false).next() else { return vec![] };
    let active = Attrs::of(all.attrs).num("activeSpec");
    let mut out: Vec<Tree> = blocks(all.body, "<Spec", true).enumerate().map(|(i, b)| {
        let a = Attrs::of(b.attrs);
        let url = b.body.find("<URL>").and_then(|at| { let rest = &b.body[at + 5..]; Some(entities(trim(&rest[..rest.find("</URL>")?]))) }).unwrap_or_default();
        let nodes: Vec<Num> = a.get("nodes").unwrap_or("").split(',').filter(|s| !s.is_empty()).filter_map(number).map(Num).collect();
        let (mut jewels, mut sockets) = (vec![], vec![]);
        for s in tags(b.body, "<Socket") {
            let s = Attrs::of(s);
            let Some(item) = items.get(s.get("itemId").unwrap_or("")) else { continue };
            jewels.push(item.clone());
            if let Some(node) = s.num("nodeId") { sockets.push(Socket { node, item: item.clone() }) }
        }
        // "{node,effect},{node,effect}"
        let masteries = a.get("masteryEffects").unwrap_or("").split('{').skip(1).filter_map(|p| {
            let (node, effect) = p.split_once('}')?.0.split_once(',')?;
            let whole = |s: &str| (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse().ok()).flatten();
            Some((whole(node)?, whole(effect)?))
        }).collect();
        let mut attributes = BTreeMap::new();
        if let Some(o) = tags(b.body, "<AttributeOverride").next().map(Attrs::of) {
            for (key, list) in [("str", "strNodes"), ("dex", "dexNodes"), ("int", "intNodes")] { attributes.extend(ids(o.get(list)).map(|id| (id, key))) }
        }
        let mut weapon_sets = BTreeMap::new();
        let mut rest = b.body;
        while let Some(at) = rest.find("<WeaponSet") {
            rest = &rest[at + 10..];
            // PoB writes three.
            let Some(set) = rest.bytes().next().filter(|b| (b'1'..=b'3').contains(b)) else { continue };
            if rest.as_bytes().get(1).is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_') { continue }
            let Some(end) = rest.find('>') else { break };
            weapon_sets.extend(ids(Attrs::of(&rest[1..end]).get("nodes")).map(|id| (id, set - b'0')));
            rest = &rest[end + 1..];
        }
        Tree {
            title: title(&a, || format!("Tree {}", i + 1)),
            url,
            is_active: active == Some(i as f64 + 1.),
            // A class start, or next to it, with no points spent.
            divider: nodes.len() <= 2,
            nodes, jewels, sockets, masteries, attributes, weapon_sets,
            ascendancy: a.some("ascendancyInternalId").filter(|v| *v != "nil").map(Into::into),
            tree_version: a.some("treeVersion").map(Into::into),
        }
    }).collect();
    // None, or one that's gone: PoB opens the first.
    if !out.is_empty() && !out.iter().any(|t| t.is_active) { out[0].is_active = true }
    out
}

fn items(xml: &str) -> HashMap<String, Arc<Item>> {
    let Some(all) = blocks(xml, "<Items", false).next() else { return HashMap::new() };
    blocks(all.body, "<Item", false).filter_map(|b| {
        let a = Attrs::of(b.attrs);
        let id = a.some("id")?;
        // Newer PoBs put <ModRange> and such inside: only the text is the item.
        let ranges: Vec<(f64, f64)> = tags(b.body, "<ModRange").filter_map(|r| { let r = Attrs::of(r); Some((r.num("id")?, r.num("range")?)) }).collect();
        Some((id.to_string(), Arc::new(item::read(&untagged(b.body), &ranges))))
    }).collect()
}
/// Without its `<...>`.
fn untagged(s: &str) -> String {
    let (mut out, mut rest) = (String::with_capacity(s.len()), s);
    while let Some(open) = rest.find('<') {
        out.push_str(&rest[..open]);
        rest = &rest[open..];
        match rest.find('>') {
            Some(1) => { out.push_str("<>"); rest = &rest[2..] }
            Some(end) => rest = &rest[end + 1..],
            None => break,
        }
    }
    out + rest
}

fn item_sets(xml: &str, items: &HashMap<String, Arc<Item>>) -> Vec<ItemSet> {
    let Some(all) = blocks(xml, "<Items", false).next() else { return vec![] };
    let slots = |body: &str| -> Vec<Slot> {
        tags(body, "<Slot").filter_map(|s| {
            let a = Attrs::of(s);
            let item = items.get(a.some("itemId").filter(|id| *id != "0")?)?;
            Some(Slot { slot: a.some("name")?.into(), item: item.clone() })
        }).collect()
    };
    let a = Attrs::of(all.attrs);
    let active = a.some("activeItemSet");
    let mut sets: Vec<ItemSet> = blocks(all.body, "<ItemSet", true).enumerate().map(|(i, b)| {
        let a = Attrs::of(b.attrs);
        let slots = slots(b.body);
        ItemSet { title: title(&a, || format!("Item set {}", i + 1)), is_active: active.map_or(i == 0, |id| a.get("id") == Some(id)), divider: slots.is_empty(), slots }
    }).collect();
    if sets.is_empty() {
        let (mut outside, mut from) = (String::new(), 0);
        let mut at = 0;
        // From each "<Item" to the next "</Item>", whatever lies between.
        while let Some(n) = all.body[at..].find("<Item") {
            let start = at + n;
            if all.body.as_bytes().get(start + 5).is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_') { at = start + 5; continue }
            let Some(len) = all.body[start..].find("</Item>") else { break };
            outside.push_str(&all.body[from..start]);
            from = start + len + 7;
            at = from;
        }
        outside.push_str(&all.body[from..]);
        sets.push(ItemSet { title: "Default".into(), is_active: true, slots: slots(&outside), divider: false });
    }
    if !sets.iter().any(|s| s.is_active) { sets[0].is_active = true }
    sets
}

/// The order of attributes differs between PoBs. Of a minion only the damage counts.
fn stats(xml: &str) -> Stats {
    let mut out = Stats::default();
    let mut found: Vec<(usize, &str, bool)> = vec![];
    for (tag, own) in [("<PlayerStat", true), ("<MinionStat", false)] {
        found.extend(tags(xml, tag).map(|t| (t.as_ptr() as usize, t, own)));
    }
    found.sort_by_key(|f| f.0);
    for (_, tag, own) in found {
        let a = Attrs::of(tag);
        let name = match (own, a.get("stat")) { (true, Some(s)) => s, (false, Some("TotalDPS")) => "MinionTotalDPS", _ => continue };
        let Some(key) = STATS.iter().find(|k| **k == name) else { continue };
        if out.0.iter().any(|(k, _)| k == key) { continue }
        if let Some(v) = a.num("value") { out.0.push((key, v)) }
    }
    out
}

/// The active config set's choice, or the one older files keep on <Build>.
fn choice(xml: &str, name: &str, legacy: Option<&str>) -> String {
    let set = |s: Option<&str>| s.filter(|s| !s.is_empty() && *s != "None").unwrap_or("").to_string();
    if let Some(all) = blocks(xml, "<Config", false).next() {
        let a = Attrs::of(all.attrs);
        let active = a.get("activeConfigSet");
        let body = blocks(all.body, "<ConfigSet", false).find(|b| Attrs::of(b.attrs).get("id") == active).map_or(all.body, |b| b.body);
        for i in tags(body, "<Input") {
            let i = Attrs::of(i);
            if i.get("name") == Some(name) { return set(i.get("string")) }
        }
    }
    set(legacy)
}

fn main_skill(groups: &[Group]) -> String {
    // A group without gems is a heading in PoB's list.
    let has = |g: &&Group| g.gems.iter().any(|g| !g.name.is_empty());
    let Some(main) = groups.iter().find(|g| g.is_main && has(g)).or_else(|| groups.iter().find(|g| g.enabled && has(g))) else { return String::new() };
    let gem = main.gems.iter().find(|g| g.enabled && !g.support && !g.name.to_ascii_lowercase().contains("support")).unwrap_or(&main.gems[0]);
    if gem.name.is_empty() { main.label.clone() } else { gem.name.clone() }
}

fn head(xml: &str) -> (Summary, Vec<SkillSet>, usize, Attrs) {
    let b = tag(xml, "<Build");
    let sets = skill_sets(xml, b.num("mainSocketGroup"));
    let active = sets.iter().position(|s| s.is_active).unwrap_or(0);
    let hash = tag(xml, "<Import");
    let summary = Summary {
        class_name: b.get("className").unwrap_or("").into(),
        ascend_class_name: b.some("ascendClassName").filter(|a| *a != "None").unwrap_or("").into(),
        level: b.num("level"),
        main_skill: sets.get(active).map(|s| main_skill(&s.groups)).unwrap_or_default(),
        stats: stats(xml),
        import_hash: hash.get("lastCharacterHash").filter(|h| h.len() == 40 && h.bytes().all(|b| b.is_ascii_hexdigit())).map(str::to_ascii_lowercase),
    };
    (summary, sets, active, b)
}
/// The first of a kind, however it ends.
fn tag(xml: &str, name: &str) -> Attrs { Attrs::of(tags(xml, name).next().unwrap_or("")) }

/// Only what the list shows of a build: its gear and trees aren't read.
pub fn summary(xml: &str) -> Summary { head(xml).0 }

pub fn details(xml: &str) -> Details {
    let (summary, skill_sets, active, b) = head(xml);
    let items = items(xml);
    let notes = xml.find("<Notes>").and_then(|at| { let rest = &xml[at + 7..]; Some(entities(&rest[..rest.find("</Notes>")?])) }).unwrap_or_default();
    Details {
        pantheon_major: choice(xml, "pantheonMajorGod", b.get("pantheonMajorGod")),
        pantheon_minor: choice(xml, "pantheonMinorGod", b.get("pantheonMinorGod")),
        stats_set: skill_sets.get(active).map(|s| s.title.clone()).unwrap_or_default(),
        notes: plain(&notes),
        notes_raw: trim(&notes).into(),
        skills: skill_sets.get(active).map(|s| s.groups.clone()).unwrap_or_default(),
        trees: trees(xml, &items),
        item_sets: item_sets(xml, &items),
        skill_sets,
        summary,
    }
}

