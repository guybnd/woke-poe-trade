//! What each item picker offers, and what its clicks do to the search
//! (TypeScript's pickers/options.ts, match.ts and ItemPicker.vue). Read the
//! first time a picker is on show, never at startup.

use super::pickers::{is_affinity, is_keystone, is_start, key_filters, stat_key, stat_id, SPLIT_REFS, PRISM_REF, between};
use super::types::{PickRange, PickerFilter, PickerKind};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;
use woke_base::text::{locale_cmp, utf16, without_accent};
use regex::Regex;
use woke_core::data::{GameData, Namespace, Stat, StatOrGroup};
use woke_core::parser::item::ParsedItem;
use woke_core::parser::modifiers::ModifierType;
use woke_core::parser::stats::parse_stat;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PickOption {
    pub key: String,
    pub label: String,
    /// A heading the option sits under (a lord, an ascendancy, a tier).
    pub group: Option<String>,
    /// The node's or mod's lines, for its hover.
    pub lines: Vec<String>,
    /// A mod from the game's tables: the number each of its lines rolls, none where it's fixed.
    pub numbers: Vec<Option<LineNumber>>,
    /// Forbidden: the class the notable is for.
    pub class: Option<&'static str>,
    /// A keystone's icon on the tree, and where a sheet of the site's has it (PoE 1).
    pub passive: Option<String>,
    pub sprite: Option<Sprite>,
    /// Pale Sovereign: the tag the Affinity counts.
    pub tag: Option<String>,
    /// A gem's name, for its icon and tooltip.
    pub gem: Option<String>,
    pub icon: Option<String>,
}

/// The number a mod's line rolls: where the trade site has it, and what it can be.
#[derive(Debug, Clone, PartialEq)]
pub struct LineNumber { pub id: String, pub low: f64, pub high: f64, pub invert: bool }

/// A part of a picture: its address, and x, y, width and height in it.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Sprite { pub url: String, pub at: [f32; 4] }

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PickList {
    pub options: Vec<PickOption>,
    /// Forbidden: whose notables to choose between, and the item's own class.
    pub classes: &'static [&'static str],
    pub class: Option<&'static str>,
    /// Lines in the game's tables the trade data has no stat for.
    pub unknown: usize,
}

/// Reads one of the app's data files ("poe2/affinities.json").
pub type ReadFile<'f> = &'f dyn Fn(&str) -> Option<String>;

// ------------------------------------------------------------ what is offered

/// A stat's options: an option stat's choices, or the stat itself.
fn stat_options<'s>(kind: PickerKind, stats: impl Iterator<Item = Stat>, test: impl Fn(&Stat) -> bool, label: impl Fn(&str) -> String + 's) -> Vec<PickOption> {
    let mut out: Vec<PickOption> = Vec::new();
    let mut at: HashMap<String, usize> = HashMap::new();
    for s in stats.filter(|s| test(s)) {
        if s.trade.option == Some(true) {
            for m in &s.matchers {
                let (Some(value), false) = (m.value, m.no_explicit == Some(true)) else { continue };
                let Some(key) = stat_key(kind, &s, Some(value)) else { continue };
                let option = PickOption { label: label(&m.string), key, ..Default::default() };
                // The last wording of a choice wins, in the first one's place.
                match at.get(&option.key) {
                    Some(&i) => out[i] = option,
                    None => { at.insert(option.key.clone(), out.len()); out.push(option) }
                }
            }
        } else if let Some(id) = stat_id(kind, &s) && !at.contains_key(id) {
            at.insert(id.to_owned(), out.len());
            out.push(PickOption { key: id.to_owned(), label: label(s.matchers.first().map_or(&s.ref_, |m| &m.string)), ..Default::default() });
        }
    }
    out
}

static RANGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\((-?[0-9.]+)-(-?[0-9.]+)\)").expect("a fixed pattern"));
/// "(28-56)% increased X" to "28% increased X": a line the parser reads.
fn low_roll(line: &str) -> String {
    RANGE.replace_all(line, "$1").into_owned()
}

/// A mod's lines as one pick and the number of each, or none when a line has no stat.
fn mod_key(kind: PickerKind, lines: &[String], data: &GameData) -> Option<(String, Vec<Option<LineNumber>>)> {
    let read = |line: &String| {
        let found = parse_stat(data, &low_roll(line), false, ModifierType::Explicit, None).ok()??;
        let key = stat_key(kind, &found.stat, found.translation.value)?;
        let mut rolls = RANGE.captures_iter(line);
        let number = match (rolls.next(), rolls.next()) {
            (Some(r), None) if !key.contains('#') => {
                let (a, b): (f64, f64) = (r[1].parse().ok()?, r[2].parse().ok()?);
                let invert = (found.stat.trade.inverted == Some(true)) != found.translation.negates();
                Some(LineNumber { id: key.clone(), low: a.min(b), high: a.max(b), invert })
            }
            _ => None,
        };
        Some((key, number))
    };
    let (mut keys, numbers): (Vec<_>, Vec<_>) = lines.iter().map(read).collect::<Option<Vec<_>>>()?.into_iter().unzip();
    keys.sort();
    Some((keys.join("+"), numbers))
}
fn from_pool(kind: PickerKind, mods: Vec<(Vec<String>, Option<String>)>, data: &GameData) -> PickList {
    let all = mods.len();
    // The tables wrap a long line as "an\n enemy"; the stats have that break without its space.
    let wrap = |lines: &[String], with: &str| lines.iter().map(|l| l.replace("\n ", with)).collect::<Vec<_>>();
    let options: Vec<PickOption> = mods.into_iter().filter_map(|(lines, group)| {
        let (key, numbers) = mod_key(kind, &wrap(&lines, "\n"), data)?;
        let lines = wrap(&lines, " ");
        Some(PickOption { key, label: lines.join("\n"), group, lines, numbers, ..Default::default() })
    }).collect();
    PickList { unknown: all - options.len(), options, ..Default::default() }
}

/// Smallest to largest, as the game names them; "Medium-Large" sits between.
fn ring_order(label: &str) -> f64 {
    const RINGS: [&str; 6] = ["Very Small", "Small", "Medium", "Large", "Very Large", "Massive"];
    let name = chip_label(label);
    let parts: Option<Vec<usize>> = name.split('-').map(|p| RINGS.iter().position(|r| *r == p)).collect();
    parts.map_or(99., |p| p.iter().sum::<usize>() as f64 / p.len() as f64)
}

#[derive(Deserialize)]
struct CaneMod { from: String, lines: Vec<String> }
#[derive(Deserialize)]
struct ClusterPool { notables: Vec<String> }
#[derive(Deserialize)]
struct Pools1 { cluster: HashMap<String, ClusterPool>, cane: Vec<CaneMod> }
#[derive(Deserialize)]
struct GripMod { lord: String, lines: Vec<String> }
#[derive(Deserialize)]
struct LichMod { lines: Vec<String> }
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pools2 { grip: Vec<GripMod>, lich: Vec<LichMod>, lich_skills: Vec<String> }
fn pools<T: for<'de> Deserialize<'de>>(read: ReadFile, file: &str) -> Result<T, String> {
    serde_json::from_str(&read(file).ok_or_else(|| format!("{file}: not there"))?).map_err(|e| format!("{file}: {e}"))
}

/// The cluster type a jewel's enchant names ("Minion Damage").
fn cluster_type(item: &ParsedItem) -> Option<&'static str> {
    const HEAD: &str = "Added Small Passive Skills grant: ";
    let lines: HashSet<&str> = item.new_mods.iter().flat_map(|m| &m.stats).filter_map(|s| s.translation.string.strip_prefix(HEAD)).collect();
    super::cluster_types::TYPES.iter().find(|(_, enchants)| enchants.iter().any(|e| lines.contains(e))).map(|(name, _)| *name)
}

/// What each picker of an item offers.
pub fn pick_list(kind: PickerKind, item: &ParsedItem, data: &GameData, read: ReadFile) -> Result<PickList, String> {
    let of = |includes: &'static str, test: &dyn Fn(&Stat) -> bool, label: &dyn Fn(&str) -> String| stat_options(kind, data.stats(includes, &[]), test, label);
    let same = |t: &str| t.to_owned();
    let mut options = match kind {
        PickerKind::Ring => {
            let mut all = of("Only affects Passives in", &|s| s.ref_.starts_with("Only affects Passives in "), &same);
            all.sort_by(|a, b| ring_order(&a.label).total_cmp(&ring_order(&b.label)));
            all
        }
        PickerKind::Radius => of("Upgrades Radius to", &|s| s.ref_ == "Upgrades Radius to #", &same),
        PickerKind::Keystone => {
            let name = |t: &str| t.split_once("Radius of ").and_then(|(_, r)| r.split_once(" can be")).map_or(t, |(n, _)| n).to_owned();
            let mut all = by_label(of("can be Allocated", &|s| is_keystone(&s.ref_), &name));
            // Each keystone's icon and lines from the tree: the option is its node.
            if let Some(tree) = Tree::read(data, read) {
                for o in &mut all {
                    let node = o.key.rsplit(['#', '|']).next().and_then(|id| tree.nodes.get(&id.parse().ok()?));
                    if let Some(n) = node { o.lines = split(&n.stats); o.sprite = tree.sprite(&n.icon); o.passive = Some(n.icon.clone()) }
                }
            }
            all
        }
        PickerKind::Prism => {
            let name = |t: &str| t.split_once("all ").and_then(|(_, r)| r.strip_suffix(" Skills")).filter(|n| !n.is_empty()).unwrap_or(t).to_owned();
            gems(data, of("to Level of all", &|s| s.ref_ == PRISM_REF, &name), "")
        }
        PickerKind::Auls => gems(data, of("has no Reservation", &|s| s.ref_.ends_with(" has no Reservation") && s.trade.ids.has("explicit"),
            &|t| t.strip_suffix(" has no Reservation").unwrap_or(t).to_owned()), ""),
        PickerKind::Imbued => gems(data, of("Supported by Level 1", &|s| s.ref_.starts_with("Supported by Level 1 ") && s.trade.ids.has("imbued"),
            &|t| t.strip_prefix("Supported by Level 1 ").unwrap_or(t).to_owned()), " Support"),
        PickerKind::Split if data.is_poe2() => of("starting point", &|s| is_start(&s.ref_),
            &|t| t.split_once("the ").and_then(|(_, r)| r.split_once("'s starting")).map_or(t, |(n, _)| n).to_owned()),
        PickerKind::Split => {
            // Some refs are a group (local and global Armour...): the one with that ref.
            let stats = SPLIT_REFS.iter().filter_map(|r| match data.stat_by_ref(r)? {
                StatOrGroup::Stat(s) => Some(*s),
                StatOrGroup::Group(g) => g.stats.into_iter().find(|s| s.ref_ == *r),
            });
            stat_options(kind, stats, |s| s.trade.ids.has("explicit"), |t| t.strip_prefix("+# to ").unwrap_or(t).to_owned())
        }
        PickerKind::Pale => affinities(of("Affinity", &|s| is_affinity(&s.ref_), &same), read),
        PickerKind::Megalo => {
            let all = if data.is_poe2() {
                of("Allocates #", &|s| s.ref_ == "Allocates #", &|t| t.strip_prefix("Allocates ").unwrap_or(t).to_owned())
            } else {
                of("1 Added Passive Skill is", &|s| s.ref_.starts_with("1 Added Passive Skill is ") && s.trade.ids.has("explicit"),
                    &|t| t.strip_prefix("1 Added Passive Skill is ").unwrap_or(t).to_owned())
            };
            let tree = Tree::read(data, read);
            by_label(all.into_iter().map(|o| PickOption { lines: tree.as_ref().map(|t| t.notable(&o.label)).unwrap_or_default(), ..o }).collect())
        }
        PickerKind::Cluster => return cluster(item, data, read),
        PickerKind::Cane => {
            let group = |from: &str| match from { "Catarina" => "Catarina's", "Chosen" => "Chosen", _ => "of the Order" }.to_owned();
            let pools: Pools1 = pools(read, "bespoke-pools.json")?;
            return Ok(from_pool(kind, pools.cane.into_iter().map(|m| (m.lines, Some(group(&m.from)))).collect(), data));
        }
        PickerKind::Grip => {
            let pools: Pools2 = pools(read, "poe2/bespoke-pools.json")?;
            return Ok(from_pool(kind, pools.grip.into_iter().map(|m| (m.lines, Some(m.lord))).collect(), data));
        }
        PickerKind::Lich => {
            const HEAD: &str = "Grants Skill: Level # ";
            let pools: Pools2 = pools(read, "poe2/bespoke-pools.json")?;
            let mut list = from_pool(kind, pools.lich.into_iter().map(|m| (m.lines, None)).collect(), data);
            let skills = of("Grants Skill: Level #", &|s| s.ref_.strip_prefix(HEAD).is_some_and(|n| pools.lich_skills.iter().any(|l| l == n)),
                &|t| t.strip_prefix(HEAD).unwrap_or(t).to_owned());
            list.options.extend(skills.into_iter().map(|o| PickOption { group: Some("Granted Skill".into()), ..o }));
            return Ok(list);
        }
        PickerKind::Forbidden => return forbidden(item, data, read),
    };
    options.shrink_to_fit();
    Ok(PickList { options, ..Default::default() })
}

fn by_label(mut all: Vec<PickOption>) -> Vec<PickOption> {
    all.sort_by(|a, b| locale_cmp(&a.label, &b.label));
    all
}
fn gems(data: &GameData, all: Vec<PickOption>, end: &str) -> Vec<PickOption> {
    let icon = |name: &str| data.items_by_ref(Namespace::Gem, name).and_then(|l| l.first().map(|b| b.icon.clone())).filter(|i| !i.is_empty());
    by_label(all).into_iter().map(|o| {
        let gem = format!("{}{end}", o.label);
        PickOption { icon: icon(&gem).or_else(|| icon(&o.label)), gem: Some(gem), ..o }
    }).collect()
}

const TIERS: [&str; 3] = ["Lesser", "Moderate", "Greater"];
/// Each Affinity under its tier, with its tag and lines from the game's tables.
fn affinities(all: Vec<PickOption>, read: ReadFile) -> Vec<PickOption> {
    #[derive(Deserialize)]
    struct Affinity { tier: String, name: String, tag: String, lines: Vec<String> }
    #[derive(Deserialize)]
    struct File { list: Vec<Affinity> }
    let file = pools::<File>(read, "poe2/affinities.json").map(|f| f.list).unwrap_or_default();
    let mut by: HashMap<(String, String), (String, Vec<String>)> = file.into_iter().map(|a| ((a.tier, a.name), (a.tag, a.lines))).collect();
    let mut out: Vec<PickOption> = all.into_iter().map(|o| {
        let (tier, name) = o.label.strip_prefix("Grants ").and_then(|r| r.split_once(' ')).unwrap_or(("", &o.label));
        let (tier, name) = (tier.to_owned(), name.strip_suffix(" Affinity").unwrap_or(name).to_owned());
        let (tag, lines) = by.remove(&(tier.clone(), name.clone())).map_or((None, vec![]), |(t, l)| (Some(t), l));
        PickOption { label: name, group: Some(tier), tag, lines, ..o }
    }).collect();
    let rank = |o: &PickOption| TIERS.iter().position(|t| Some(*t) == o.group.as_deref());
    out.sort_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| locale_cmp(&a.label, &b.label)));
    out
}

/// A cluster jewel's other notables, from its enchant's pool.
fn cluster(item: &ParsedItem, data: &GameData, read: ReadFile) -> Result<PickList, String> {
    const HEAD: &str = "1 Added Passive Skill is ";
    let pools: Pools1 = pools(read, "bespoke-pools.json")?;
    // The jewel's own notables are rows already.
    let own: HashSet<&str> = item.new_mods.iter().flat_map(|m| &m.stats).filter_map(|s| s.stat.ref_.strip_prefix(HEAD)).collect();
    let tree = Tree::read(data, read);
    let mut list = PickList::default();
    let pool = cluster_type(item).and_then(|t| pools.cluster.get(t));
    // The game's order is the order they sit on the jewel.
    for name in pool.iter().flat_map(|p| &p.notables).filter(|n| !own.contains(n.as_str())) {
        let id = match data.stat_by_ref(&format!("{HEAD}{name}")) {
            Some(StatOrGroup::Stat(s)) => s.trade.ids.get("explicit").and_then(|i| i.first().cloned()),
            _ => None,
        };
        match id {
            Some(key) => list.options.push(PickOption { key, label: name.clone(), lines: tree.as_ref().map(|t| t.notable(name)).unwrap_or_default(), ..Default::default() }),
            None => list.unknown += 1,
        }
    }
    Ok(list)
}

// ------------------------------------------------------------ the passive tree

struct Node { kind: Kind, name: String, stats: Vec<String>, icon: String, ascendancy: Option<String> }
#[derive(PartialEq)]
enum Kind { Notable, Other }
struct Tree { nodes: HashMap<u32, Node>, notables: HashMap<String, Vec<String>>, sheets: HashMap<String, Sheet> }
#[derive(Deserialize)]
struct Sheet { url: String, coords: HashMap<String, [f32; 4]> }

impl Tree {
    fn read(data: &GameData, read: ReadFile) -> Option<Tree> {
        if data.is_poe2() { Tree::poe2(&read("poe2/passive-tree.json")?) } else { Tree::poe1(&read("tree/passive-tree.json")?) }
    }
    fn poe1(text: &str) -> Option<Tree> {
        #[derive(Deserialize)]
        struct File { nodes: Vec<Vec<serde_json::Value>>, #[serde(default)] clusters: Option<Clusters>, #[serde(default)] sprites: HashMap<String, Sheet> }
        #[derive(Deserialize)]
        struct Clusters { #[serde(default)] named: serde_json::Map<String, serde_json::Value> }
        let file: File = serde_json::from_str(text).ok()?;
        let words = |v: Option<&serde_json::Value>| v.and_then(|v| v.as_array()).into_iter().flatten().filter_map(|s| s.as_str().map(str::to_owned)).collect::<Vec<_>>();
        let word = |v: Option<&serde_json::Value>| v.and_then(|v| v.as_str()).unwrap_or_default().to_owned();
        let row = |r: Vec<serde_json::Value>| Some((r.first()?.as_u64()? as u32, Node {
            kind: if r.get(3)?.as_str() == Some("notable") { Kind::Notable } else { Kind::Other },
            name: word(r.get(4)), stats: words(r.get(5)), icon: word(r.get(7)), ascendancy: Some(word(r.get(11))).filter(|a| !a.is_empty()),
        }));
        let mut tree = Tree::of(file.nodes.into_iter().filter_map(row));
        tree.sheets = file.sprites;
        for (name, n) in file.clusters.map(|c| c.named).unwrap_or_default() {
            tree.notables.entry(name).or_insert_with(|| words(n.get("stats")));
        }
        Some(tree)
    }
    fn poe2(text: &str) -> Option<Tree> {
        #[derive(Deserialize)]
        struct Row { id: u32, kind: String, #[serde(default)] name: String, #[serde(default)] stats: Vec<String>, #[serde(default)] icon: String, asc: Option<String> }
        #[derive(Deserialize)]
        struct File { nodes: Vec<Row> }
        let file: File = serde_json::from_str(text).ok()?;
        // An ascendancy's own notables aren't ones a jewel can give.
        Some(Tree::of(file.nodes.into_iter().map(|n| (n.id, Node {
            kind: if n.kind == "notable" && n.asc.is_none() { Kind::Notable } else { Kind::Other }, name: n.name, stats: n.stats, icon: n.icon, ascendancy: n.asc,
        }))))
    }
    fn of(rows: impl Iterator<Item = (u32, Node)>) -> Tree {
        let mut tree = Tree { nodes: HashMap::new(), notables: HashMap::new(), sheets: HashMap::new() };
        for (id, n) in rows {
            if n.kind == Kind::Notable { tree.notables.entry(n.name.clone()).or_insert_with(|| n.stats.clone()); }
            tree.nodes.insert(id, n);
        }
        tree
    }
    /// A keystone's own art, else the same picture as a smaller node has it.
    fn sprite(&self, icon: &str) -> Option<Sprite> {
        ["keystoneActive", "notableActive", "normalActive"].iter().find_map(|k| {
            let sheet = self.sheets.get(*k)?;
            Some(Sprite { url: sheet.url.clone(), at: *sheet.coords.get(icon)? })
        })
    }
    fn notable(&self, name: &str) -> Vec<String> {
        self.notables.get(name).map(|s| split(s)).unwrap_or_default()
    }
}
fn split(stats: &[String]) -> Vec<String> {
    stats.iter().flat_map(|s| s.split('\n')).map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned).collect()
}

/// A passive's lines, where the game broke a long sentence (shared/stat-lines.ts).
pub fn stat_lines(stat: &str) -> Vec<String> {
    static CARRIES_ON: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?-u:\b)(?:an?|the|per|from|past|than|against|and|or|of|to|for|on|in|with|by|if|equal|grants|Cast|[0-9]+% (?:more|less|increased|reduced))$").expect("a fixed pattern"));
    static RECENTLY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^Recently(?-u:\b)").expect("a fixed pattern"));
    let mut out: Vec<String> = Vec::new();
    for line in stat.split('\n').map(str::trim).filter(|l| !l.is_empty()) {
        let joins = |last: &String| !line.starts_with('•') && (line.starts_with(|c: char| c.is_ascii_lowercase()) || RECENTLY.is_match(line) || CARRIES_ON.is_match(last));
        match out.last_mut().filter(|l| joins(l)) {
            Some(last) => { last.push(' '); last.push_str(line) }
            None => out.push(line.to_owned()),
        }
    }
    out
}

// ------------------------------------------------------------ Forbidden jewels

pub const FLAME: &str = "Forbidden Flame";
pub const FLESH: &str = "Forbidden Flesh";
pub use woke_core::classes::CLASSES;
/// The group of the notables no ascendancy has.
pub const ONLY_HERE: &str = "Only on Forbidden Jewels";

pub fn class_of(ascendancy: &str) -> Option<&'static str> { woke_core::classes::of_ascendancy(ascendancy).map(|c| CLASSES[c]) }
/// The one notable per class that only these jewels give.
pub fn only_here(name: &str) -> Option<&'static str> {
    Some(match name {
        "Nine Lives" => "Witch",
        "Searing Purity" => "Templar",
        "Indomitable Resolve" => "Marauder",
        "Fatal Flourish" => "Duelist",
        "Fury of Nature" => "Ranger",
        "Unleashed Potential" => "Scion",
        "Harness the Void" => "Shadow",
        _ => return None,
    })
}

/// "explicit.stat_2460506030|38999": the stat and the node.
fn split_id(id: &str) -> Option<(&str, u32)> {
    let (stat, node) = id.split_once('|')?;
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    (stat.strip_prefix("explicit.stat_").is_some_and(digits) && digits(node)).then_some((stat, node.parse().ok()?))
}

/// A notable both Forbidden jewels can name.
pub struct Pair { pub node: u32, pub name: String, /** Its ascendancy as shown, or `ONLY_HERE`. */ pub group: String, pub class: &'static str, pub lines: Vec<String>, flame: String, flesh: String }

/// Every notable a pair can give, by ascendancy. One the tree no longer has is left out.
pub fn pairs(data: &GameData, read: ReadFile) -> Result<Vec<Pair>, String> {
    let tree = Tree::read(data, read).ok_or("the passive tree isn't there")?;
    // Each notable's stat on both jewels: a pair is only that with both.
    struct Half { name: String, flame: Option<String>, flesh: Option<String> }
    let mut halves: Vec<(u32, Half)> = Vec::new();
    for s in data.stats("matching modifier on Forbidden", &[]) {
        let name = |jewel: &str| between(&s.ref_, "Allocates ", &format!(" if you have the matching modifier on Forbidden {jewel}")).map(str::to_owned);
        // The mod naming the other jewel: "...on Forbidden Flesh" sits on Forbidden Flame.
        let (name, on_flame) = match (name("Flesh"), name("Flame")) { (Some(n), _) => (n, true), (_, Some(n)) => (n, false), _ => continue };
        let Some((stat, node)) = s.trade.ids.get("explicit").and_then(|i| split_id(i.first()?)) else { continue };
        let at = halves.iter().position(|(n, _)| *n == node).unwrap_or_else(|| { halves.push((node, Half { name, flame: None, flesh: None })); halves.len() - 1 });
        *(if on_flame { &mut halves[at].1.flame } else { &mut halves[at].1.flesh }) = Some(stat.to_owned());
    }
    let mut out: Vec<Pair> = halves.into_iter().filter_map(|(node, h)| {
        let (flame, flesh) = (h.flame?, h.flesh?);
        let n = tree.nodes.get(&node)?;
        let class = match &n.ascendancy { Some(a) => class_of(a)?, None => only_here(&h.name)? };
        let group = match n.ascendancy.as_deref() { Some("Raider") => "Warden", Some(a) => a, None => ONLY_HERE }.to_owned();
        Some(Pair { node, group, class, lines: n.stats.iter().flat_map(|s| stat_lines(s)).collect(), name: h.name, flame, flesh })
    }).collect();
    out.sort_by(|a, b| locale_cmp(&a.group, &b.group).then_with(|| locale_cmp(&a.name, &b.name)));
    Ok(out)
}

fn forbidden(item: &ParsedItem, data: &GameData, read: ReadFile) -> Result<PickList, String> {
    let flame = item.info.ref_name == FLAME;
    let options: Vec<PickOption> = pairs(data, read)?.into_iter().map(|p| PickOption {
        key: format!("{}|{}", if flame { p.flame } else { p.flesh }, p.node),
        group: Some(p.group), lines: p.lines, class: Some(p.class), label: p.name, ..Default::default()
    }).collect();
    let own = item.new_mods.iter().flat_map(|m| &m.stats).find_map(|s| stat_id(PickerKind::Forbidden, &s.stat));
    let class = options.iter().find(|o| Some(o.key.as_str()) == own).and_then(|o| o.class);
    Ok(PickList { options, classes: &CLASSES, class, unknown: 0 })
}

/// The pair's other jewel with the same notable, as if copied in the game.
pub fn other_jewel(item: &ParsedItem, notable: &str) -> (&'static str, String) {
    let (name, base, other) = if item.info.ref_name == FLAME { (FLESH, "Cobalt Jewel", FLAME) } else { (FLAME, "Crimson Jewel", FLESH) };
    // The advanced copy's mod header: the price check reads mods only under one.
    let text = format!("Item Class: Jewels\nRarity: Unique\n{name}\n{base}\n--------\nLimited to: 1\n--------\nItem Level: 86\n--------\n{{ Unique Modifier }}\nAllocates {notable} if you have the matching modifier on {other}\n--------\nCorrupted");
    (name, text)
}

// ------------------------------------------------------------ the box's words

impl PickerKind {
    /// The box's head line.
    pub fn title(self) -> &'static str {
        match self {
            PickerKind::Ring => "Ring",
            PickerKind::Radius => "Radius",
            PickerKind::Keystone => "Keystone",
            PickerKind::Forbidden => "Notable",
            PickerKind::Megalo => "Notables",
            PickerKind::Cluster => "Other Notables It Can Have",
            PickerKind::Pale => "Affinities",
            PickerKind::Grip | PickerKind::Lich => "Mods",
            PickerKind::Cane => "Unveiled Mods",
            PickerKind::Prism => "Skill",
            PickerKind::Auls => "No Reservation",
            PickerKind::Split => "Bonuses",
            PickerKind::Imbued => "Imbued Support",
        }
    }
    /// The line that asks for a copy with three of them.
    pub fn three_words(self) -> &'static str {
        if self == PickerKind::Pale { "3 Affinities" } else { "3 Notables" }
    }
    /// A short list, all on show; else the picks with a box to add more by typing.
    pub fn is_short(self) -> bool {
        matches!(self, PickerKind::Ring | PickerKind::Radius | PickerKind::Cluster | PickerKind::Split)
    }
    /// What the empty Add box says.
    pub fn add_words(self) -> &'static str {
        match self {
            PickerKind::Keystone => "Add a keystone: type to search",
            PickerKind::Megalo => "Add a notable: type to search",
            PickerKind::Forbidden => "Pick the notable: type to search",
            PickerKind::Pale => "Add an Affinity: type to search",
            PickerKind::Grip => "Add a mod: type to search (Amanamu, Kurgal, Ulaman)",
            PickerKind::Lich => "Add a mod or its skill: type to search",
            PickerKind::Cane => "Add an unveiled mod: type to search",
            PickerKind::Prism => "Pick the skill: type to search",
            PickerKind::Auls => "Pick the aura: type to search",
            PickerKind::Imbued => "Pick the support: type to search",
            _ => "Add: type to search",
        }
    }
}

/// Chips name the ring or class alone ("Large", "Templar").
pub fn chip_label(label: &str) -> &str {
    let l = label.strip_prefix("Only affects Passives in ").unwrap_or(label);
    let l = l.strip_suffix(" Ring").unwrap_or(l);
    l.strip_prefix("Upgrades Radius to ").unwrap_or(l)
}
/// A pick's own words when the list has no option for it.
pub fn key_label(key: &str) -> String {
    key_filters(key).into_iter().map(|(id, _)| id).collect::<Vec<_>>().join(" + ")
}

// ------------------------------------------------------------ clicks

impl PickerFilter {
    pub fn has(&self, key: &str) -> bool {
        self.picks.iter().any(|p| p == key)
    }
    pub fn is_full(&self) -> bool {
        self.picks.len() >= self.kind.max()
    }
    pub fn is_ticked(&self, key: &str) -> bool {
        !self.off.iter().any(|k| k == key)
    }
    /// The picks the search asks for.
    pub fn searched(&self) -> Vec<&String> {
        self.picks.iter().take(self.kind.max()).filter(|k| self.is_ticked(k)).collect()
    }
    /// Ticks a pick, or leaves it out of the search without losing it.
    pub fn tick(&mut self, key: &str) {
        if !self.is_ticked(key) {
            self.off.retain(|k| k != key);
            self.disabled = false;
        } else if self.has(key) {
            self.off.push(key.to_owned());
        }
    }
    /// A click on a pick drawn as a mod line. With all of them off the picker is off too, as
    /// "All" leaves it, and one ticked then comes back alone.
    pub fn click(&mut self, key: &str) {
        self.wake();
        self.tick(key);
        self.settle();
    }
    /// Any copy with three of them, or not.
    pub fn toggle_three(&mut self) {
        self.three = self.three.map(|on| self.disabled || !on);
        self.disabled = false;
        self.rest();
    }
    fn asks(&self) -> bool { self.three == Some(true) || !self.searched().is_empty() }
    /// With nothing in it selected the box is off too.
    pub fn rest(&mut self) { if !self.picks.is_empty() && !self.asks() { self.disabled = true } }
    /// The box's own switch. Turned on with nothing in it selected, it's as it began.
    pub fn turn(&mut self, on: bool) {
        self.disabled = !on;
        if !on || self.asks() { return }
        if self.kind == PickerKind::Pale && self.is_full() { self.three = Some(true) } else { self.off.clear() }
    }
    /// Something the search would ask for, or could.
    pub fn is_used(&self) -> bool { !self.picks.is_empty() || self.three == Some(true) }
    /// Off as a whole becomes each of them off.
    pub fn wake(&mut self) {
        if self.disabled { self.off = self.picks.clone(); self.disabled = false }
    }
    pub fn settle(&mut self) {
        if !self.picks.is_empty() && self.searched().is_empty() { self.disabled = true; self.off.clear() }
    }
    /// The range asked of one line, by its trade id.
    pub fn range(&self, key: &str, id: &str) -> Option<&PickRange> {
        self.ranges.iter().find(|r| r.key == key && r.id == id)
    }
    /// Setting a number ticks its mod, as on any row.
    pub fn set_range(&mut self, key: &str, line: &LineNumber, change: impl FnOnce(&mut PickRange)) {
        if !self.has(key) { return }
        let at = self.ranges.iter().position(|r| r.key == key && r.id == line.id).unwrap_or_else(|| {
            self.ranges.push(PickRange { key: key.to_owned(), id: line.id.clone(), min: None, max: None, invert: line.invert });
            self.ranges.len() - 1
        });
        change(&mut self.ranges[at]);
        self.off.retain(|k| k != key);
        self.disabled = false;
    }
    /// What was said of picks that are gone goes with them.
    fn tidy(&mut self) {
        let PickerFilter { picks, off, ranges, .. } = self;
        off.retain(|k| picks.contains(k));
        ranges.retain(|r| picks.contains(&r.key));
    }
    /// The most of the picks one item can have: a Megalomaniac has three notables, however many are picked.
    pub fn most(&self) -> u32 {
        let all = self.searched().len() as u32;
        if self.kind == PickerKind::Megalo { all.min(3) } else { all }
    }
    fn musts(&self) -> u32 { self.searched().iter().filter(|p| self.must.contains(p)).count() as u32 }
    /// How many of the picks to ask for, the Musts among them.
    pub fn needed(&self) -> u32 {
        self.need.unwrap_or(u32::MAX).min(self.most()).max(self.musts()).max(1)
    }
    pub fn set_need(&mut self, n: u32) {
        let n = n.clamp(1, self.most().max(1));
        // Fewer than there are Musts: any of the picks will do, so none is one.
        if n < self.musts() { self.must.clear() }
        self.need = Some(n);
    }
    /// How many of the picks is a choice.
    pub fn has_choice(&self) -> bool { self.kind.takes_count() && self.searched().len() > 1 }
    pub fn add(&mut self, key: &str, group_of: impl Fn(&str) -> Option<String>) {
        if self.has(key) { return }
        // Beside picks of which any will do, another is one more of them.
        let all_must = self.picks.iter().all(|p| self.must.contains(p));
        // All of them were asked for: so they are with one more.
        if !self.kind.counts() && self.kind != PickerKind::Megalo && self.need.is_some_and(|n| n >= self.most()) { self.need = None }
        if self.kind.max() == 1 { self.picks.clear() }
        // One Affinity per tier: a new one takes its tier's place.
        if self.kind == PickerKind::Pale {
            let tier = group_of(key);
            self.picks.retain(|p| group_of(p) != tier);
        }
        if self.kind == PickerKind::Pale || !self.is_full() { self.picks.push(key.to_owned()) }
        if self.kind == PickerKind::Megalo && all_must && self.must.len() < 3 { self.must.push(key.to_owned()) }
        if self.kind.counts() { self.need = Some(self.need.unwrap_or(u32::MAX).min(self.picks.len() as u32)) }
        self.disabled = false;
        self.tidy();
    }
    pub fn toggle(&mut self, key: &str, group_of: impl Fn(&str) -> Option<String>) {
        if !self.has(key) { return self.add(key, group_of) }
        self.picks.retain(|p| p != key);
        self.must.retain(|p| p != key);
        self.tidy();
        if self.kind.counts() { self.need = self.need.map(|n| n.min((self.picks.len() as u32).max(1))) }
    }
    pub fn toggle_must(&mut self, key: &str) {
        if self.must.iter().any(|m| m == key) { return self.must.retain(|m| m != key) }
        self.must.push(key.to_owned());
        // Three slots: the oldest Must makes room.
        if self.must.len() > 3 { self.must.remove(0); }
    }
}

// ------------------------------------------------------------ typing

/// An option a query lists, with the line of its effect that has the words.
pub type Match<'o> = (&'o PickOption, Option<&'o str>);

fn fold(text: &str) -> String { text.chars().map(without_accent).collect() }
/// `normText`: lower case, no accents or apostrophes, single spaces.
fn norm(text: &str) -> String {
    let bare: String = fold(&text.to_lowercase()).chars().filter(|c| !matches!(c, '\'' | '’')).collect();
    bare.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn words(text: &str) -> Vec<&str> {
    text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect()
}
/// The query's words that match stat text: no numbers, and enough letters.
fn effect_words(query: &str) -> Vec<String> {
    let words: Vec<String> = words(&norm(query)).into_iter().filter(|w| !w.bytes().all(|b| b.is_ascii_digit())).map(str::to_owned).collect();
    let len = |w: &String| utf16(w);
    if words.iter().map(len).sum::<usize>() >= 4 && words.iter().any(|w| len(w) >= 3) { words } else { vec![] }
}

/// What a typed query lists: names first (every word in the name or its group),
/// then options whose effect has the words, each with that line.
pub fn matches<'o>(options: impl Iterator<Item = &'o PickOption>, query: &str) -> Vec<Match<'o>> {
    let normed = norm(query);
    let mut asked: Vec<String> = words(&normed).into_iter().map(str::to_owned).collect();
    // A query of only symbols ("%") matches names as typed.
    if asked.is_empty() { asked = query.to_lowercase().split_whitespace().map(str::to_owned).collect() }
    let effect = effect_words(query);
    let (mut by_name, mut by_line) = (Vec::new(), Vec::new());
    for o in options {
        let both = |t: &str| format!("{} {}", norm(t), t.to_lowercase());
        let (name, group) = (both(&o.label), o.group.as_deref().map(both).unwrap_or_default());
        if asked.iter().all(|w| name.contains(w.as_str()) || group.contains(w.as_str())) {
            by_name.push((o, None));
        } else if !effect.is_empty() {
            let has = |l: &&String| { let l = norm(l); let of = words(&l); effect.iter().all(|e| of.iter().any(|w| w.starts_with(e.as_str()))) };
            if let Some(line) = o.lines.iter().find(has) { by_line.push((o, Some(line.as_str()))) }
        }
    }
    by_name.append(&mut by_line);
    by_name
}

/// Each group once: the pools list a lord's mods in several places. What was found
/// by what it does stays last, as found.
pub fn by_group(found: &mut [Match]) {
    let names = found.iter().take_while(|m| m.1.is_none()).count();
    let mut groups: Vec<Option<String>> = Vec::new();
    for (o, _) in &found[..names] { if !groups.contains(&o.group) { groups.push(o.group.clone()) } }
    found[..names].sort_by_key(|(o, _)| groups.iter().position(|g| *g == o.group));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filter(kind: PickerKind) -> PickerFilter {
        PickerFilter { kind, picks: vec![], must: vec![], need: kind.counts().then_some(1), three: None, num: None, class: None, off: vec![], ranges: vec![], disabled: true }
    }
    fn none(_: &str) -> Option<String> { None }

    #[test]
    fn musts_stop_at_three_and_the_oldest_makes_room() {
        let mut f = filter(PickerKind::Megalo);
        for k in ["a", "b", "c", "d"] { f.toggle(k, none) }
        assert_eq!((f.picks.len(), f.must.join("")), (4, "abc".to_owned()));
        f.toggle_must("d");
        assert_eq!(f.must.join(""), "bcd");
    }
    #[test]
    fn any_two_of_three_can_be_asked() {
        let mut f = filter(PickerKind::Megalo);
        for k in ["a", "b", "c"] { f.toggle(k, none) }
        assert_eq!((f.has_choice(), f.needed(), f.musts()), (true, 3, 3));
        f.set_need(2);
        assert_eq!((f.needed(), f.musts()), (2, 0), "any two");
        f.toggle("d", none);
        assert_eq!((f.needed(), f.musts(), f.most()), (2, 0, 3), "two of four, and never four");
        // A Must stays while the number has room for it.
        f.toggle_must("a");
        f.set_need(1);
        assert_eq!((f.needed(), f.musts()), (1, 1));
        for k in ["c", "d"] { f.tick(k) }
        f.set_need(2);
        assert_eq!((f.needed(), f.has_choice()), (2, true));
        f.tick("b");
        assert_eq!((f.needed(), f.has_choice()), (1, false));
    }
    #[test]
    fn an_unticked_pick_stays_with_its_range() {
        let line = LineNumber { id: "a".into(), low: 1., high: 9., invert: false };
        let mut f = filter(PickerKind::Grip);
        for k in ["a", "b"] { f.toggle(k, none) }
        f.set_range("a", &line, |r| r.min = Some(5.));
        f.tick("a");
        assert_eq!((f.picks.len(), f.range("a", "a").unwrap().min), (2, Some(5.)));
        assert_eq!(f.searched(), ["b"]);
        // A new number ticks it again.
        f.set_range("a", &line, |r| r.min = Some(6.));
        assert_eq!(f.searched(), ["a", "b"]);
        // Taken out, nothing of it is left for the next time.
        f.tick("a");
        f.toggle("a", none);
        f.toggle("a", none);
        assert_eq!(f.searched(), ["b", "a"]);
        assert!(f.range("a", "a").is_none());
    }
    #[test]
    fn a_number_needed_never_passes_the_picks() {
        let mut f = filter(PickerKind::Cluster);
        for k in ["a", "b", "c"] { f.toggle(k, none) }
        f.need = Some(3);
        f.toggle("a", none);
        assert_eq!(f.need, Some(2));
        f.toggle("b", none);
        f.toggle("c", none);
        assert_eq!((f.need, f.needed()), (Some(1), 1));
    }
}
