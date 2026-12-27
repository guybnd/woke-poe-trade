//! The atlas tree out of GGG's export (atlas-tree.ts, tree.ts): in the builds window's own
//! shape, so its painter draws it, and what an atlas has over a passive tree: the types a
//! notable asks for, each wheel's mechanic, and ways through it.
use crate::tree::re;
use indexmap::IndexMap;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::path::Path;
use std::sync::{Arc, LazyLock, OnceLock};
use regex::Regex;
use woke_base::num::half_up;
use woke_base::text::locale_cmp;
use woke_builds::paint::spare_of;
use woke_builds::passives::{Art, Kind, Node, Nodes, Passives, Sheet};

/// Of a repository of GGG's, kept up with each league.
pub const DATA_URL: &str = "https://raw.githubusercontent.com/grindinggear/atlastree-export/master/data.json";

#[derive(Clone, Debug, PartialEq)]
pub struct Variant { pub effect: u64, pub text: String }
pub struct Model {
    pub p: Arc<Passives>,
    /// Notables where you pick a type.
    pub variants: HashMap<u64, Vec<Variant>>,
    /// The mastery of the wheel each sits in ("Breach"); those on the paths between have none.
    pub mechanic: HashMap<u64, Arc<str>>,
    /// Every one, by name.
    pub mechanics: Vec<Arc<str>>,
    /// Each one's mastery: its icon in the sheet "masteryInactive".
    pub icons: HashMap<Arc<str>, String>,
    /// Every path starts from it. Always taken, never a point.
    pub start: u64,
    pub points: usize,
    /// Those a point can go on to, both ways.
    pub links: HashMap<u64, Vec<u64>>,
    whole: OnceLock<Arc<woke_on_tree::plan::Tree>>,
}

const DEGREES_16: [f64; 16] = [0., 30., 45., 60., 90., 120., 135., 150., 180., 210., 225., 240., 270., 300., 315., 330.];
const DEGREES_40: [f64; 40] = [0., 10., 20., 30., 40., 45., 50., 60., 70., 80., 90., 100., 110., 120., 130., 135., 140., 150., 160., 170., 180., 190., 200., 210., 220., 225., 230., 240., 250., 260., 270., 280., 290., 300., 310., 315., 320., 330., 340., 350.];
/// The painter's own cut; the export has every sheet at it.
const ZOOM: &str = "0.3835";
/// The export's sheets under the names the painter has for them.
const SHEETS: [(&str, &str); 12] = [("normalActive", "normalActive"), ("notableActive", "notableActive"), ("keystoneActive", "keystoneActive"), ("wormholeActive", "wormholeActive"), ("normalInactive", "normalInactive"), ("notableInactive", "notableInactive"),
    ("keystoneInactive", "keystoneInactive"), ("wormholeInactive", "wormholeInactive"), ("mastery", "masteryInactive"), ("frame", "frame"), ("groupBackground", "groupBackground"), ("background", "background")];

/// Keywords are linked: "[Thread|Threads]", "[Ignite]".
pub fn plain(text: &str) -> String {
    re!(NAMED, r"\[([^\]|]+)\|([^\]]+)\]");
    re!(BARE, r"\[([^\]|]+)\]");
    if !text.contains('[') { return text.into() }
    BARE.replace_all(&NAMED.replace_all(text, "$2"), "$1").into_owned()
}
/// Beside data.json: there before the league's art is on the game's own site, and of the same version.
fn sheet_url(file: &str, data: &str) -> String {
    let bare = data.split('?').next().unwrap_or("");
    let name = file.split('?').next().and_then(|f| f.rsplit('/').next()).filter(|n| !n.is_empty());
    match (name, bare.len().checked_sub("data.json".len())) {
        (Some(name), Some(at)) if bare.to_lowercase().ends_with("/data.json") => format!("{}assets/{name}", &bare[..at]),
        _ => file.into(),
    }
}

impl Model {
    /// `url`: where the data is from. `root`: the app's data folder, with its own copies of the art.
    pub fn read(data: &Value, url: &str, root: &Path) -> Result<Model, String> {
        let (Some(raw), Some(groups_in)) = (data["nodes"].as_object(), data["groups"].as_object()) else { return Err("Unexpected atlas data format".into()) };
        let floats = |v: &Value, or: &[f64]| v.as_array().map_or_else(|| or.to_vec(), |a| a.iter().map(|n| n.as_f64().unwrap_or(0.)).collect());
        let radii = floats(&data["constants"]["orbitRadii"], &[0., 82., 162., 335., 493., 662., 846.]);
        let slots = floats(&data["constants"]["skillsPerOrbit"], &[1., 6., 16., 16., 40., 72., 72.]);
        let text = |v: &Value| plain(v.as_str().unwrap_or(""));
        let texts = |v: &Value| v.as_array().into_iter().flatten().filter_map(Value::as_str).map(plain).collect::<Vec<_>>();
        let number = |v: &Value| v.as_u64().or_else(|| v.as_str()?.parse().ok());
        let start = number(&raw.get("root").unwrap_or(&Value::Null)["out"][0]).unwrap_or(0);
        // By number, as a page meets them.
        let all: BTreeMap<u64, &Value> = raw.iter().filter_map(|(k, n)| Some((k.parse().ok()?, n))).filter(|(_, n)| n.is_object()).collect();

        let (mut wheel, mut icons): (HashMap<String, Arc<str>>, HashMap<Arc<str>, String>) = Default::default();
        for n in all.values().filter(|n| n["isMastery"] == true && !n["group"].is_null()) {
            let name: Arc<str> = text(&n["name"]).into();
            if name.is_empty() { continue }
            wheel.insert(n["group"].to_string(), name.clone());
            if let Some(i) = n["icon"].as_str().filter(|i| !i.is_empty()) { icons.entry(name).or_insert_with(|| i.into()); }
        }
        let (mut groups, mut of): (Vec<(f64, f64, String, i64)>, HashMap<String, usize>) = Default::default();
        let (mut nodes, mut variants, mut mechanic, mut used) = (Nodes::new(), HashMap::new(), HashMap::new(), HashSet::new());
        for (key, n) in all {
            if n["group"].is_null() { continue }
            let (g, id) = (n["group"].to_string(), n["skill"].as_u64().unwrap_or(key));
            let Some(at) = groups_in.get(&g) else { continue };
            let (x, y) = (at["x"].as_f64().unwrap_or(0.), at["y"].as_f64().unwrap_or(0.));
            let is = |k: &str| n[k] == true;
            let kind = if id == start { Kind::Start } else if is("isKeystone") { Kind::Key } else if is("isNotable") { Kind::Notable } else if is("isMastery") { Kind::Mastery } else if is("isWormhole") { Kind::Wormhole } else { Kind::Small };
            let group = *of.entry(g.clone()).or_insert_with(|| {
                groups.push((half_up(x), half_up(y), at["background"]["image"].as_str().unwrap_or("").into(), (at["background"]["isHalfImage"] == true).into()));
                groups.len() - 1
            });
            let (orbit, index) = (n["orbit"].as_u64().unwrap_or(0) as usize, n["orbitIndex"].as_u64().unwrap_or(0) as usize);
            let degrees = match slots.get(orbit) { Some(16.) => DEGREES_16.get(index).copied(), Some(40.) => DEGREES_40.get(index).copied(), Some(s) => Some(index as f64 * 360. / s), None => None }.unwrap_or(0.);
            let (a, r, icon) = (degrees * std::f64::consts::PI / 180., radii.get(orbit).copied().unwrap_or(0.), n["icon"].as_str().unwrap_or(""));
            if !icon.is_empty() { used.insert(icon.to_string()); }
            nodes.insert(id, Arc::new(Node {
                id, kind, x: half_up(x + r * a.sin()), y: half_up(y - r * a.cos()), name: text(&n["name"]), stats: texts(&n["stats"]), out: n["out"].as_array().into_iter().flatten().filter_map(number).collect(), icon: icon.into(), group, radius: r, angle: half_up(a * 1000.) / 1000.,
                asc: None, placed: false, option: false, reads: vec![], raw: None,
            }));
            let picks: Vec<Variant> = n["variantEffects"].as_array().into_iter().flatten().filter_map(|e| Some(Variant { effect: e["effect"].as_u64()?, text: texts(&e["stats"]).join(" / ") })).collect();
            if !picks.is_empty() { variants.insert(id, picks); }
            if let Some(m) = wheel.get(&g).filter(|_| !matches!(kind, Kind::Mastery | Kind::Start)) { mechanic.insert(id, m.clone()); }
        }
        if nodes.is_empty() { return Err("Unexpected atlas data format".into()) }

        // Masteries are names here: no point goes there.
        let mut links: HashMap<u64, Vec<u64>> = HashMap::new();
        let mut link = |a, b| { let l = links.entry(a).or_default(); if !l.contains(&b) { l.push(b) } };
        for n in nodes.values().filter(|n| n.kind != Kind::Mastery) {
            for o in n.out.iter().filter(|o| nodes.get(*o).is_some_and(|m: &Arc<Node>| m.kind != Kind::Mastery)) { link(n.id, *o); link(*o, n.id) }
        }

        let mut sprites = HashMap::new();
        for (kind, name) in SHEETS {
            let zooms = &data["sprites"][kind];
            let sheet = Some(&zooms[ZOOM]).filter(|s| s.is_object()).or_else(|| zooms.as_object()?.values().last());
            let Some((file, coords)) = sheet.and_then(|s| Some((s["filename"].as_str()?, s["coords"].as_object()?))) else { continue };
            let whole = matches!(kind, "frame" | "groupBackground" | "background");
            let coords = coords.iter().filter(|(k, _)| whole || used.contains(*k)).map(|(k, c)| (k.clone(), ["x", "y", "w", "h"].map(|i| c[i].as_f64().unwrap_or(0.)))).collect();
            // By its own name, which says its version: `sheet_url` drops it.
            sprites.insert(name.to_string(), Sheet { url: sheet_url(file, url), spare: spare_of(file), coords });
        }
        icons.retain(|_, i| sprites.get("masteryInactive").is_some_and(|s: &Sheet| s.coords.contains_key(i)));

        let mut mechanics: Vec<Arc<str>> = mechanic.values().cloned().collect::<HashSet<_>>().into_iter().collect();
        mechanics.sort_by(|a, b| locale_cmp(a, b));
        let points = data["points"]["totalPoints"].as_u64().filter(|n| *n > 0).unwrap_or(150) as usize;
        Ok(Model { p: Arc::new(Passives::drawn_as(root.into(), nodes, Art { groups, sprites })), variants, mechanic, mechanics, icons, start, points, links, whole: OnceLock::new() })
    }
    /// As it's looked for on the screen.
    pub fn on_screen(&self) -> &Arc<woke_on_tree::plan::Tree> { self.whole.get_or_init(|| Arc::new(woke_builds::drawn::whole(&self.p))) }
    pub fn node(&self, id: u64) -> Option<&Arc<Node>> { self.p.nodes.get(&id) }
    /// A point can go in it.
    pub fn takes(&self, id: u64) -> bool { id != self.start && self.node(id).is_some_and(|n| n.kind != Kind::Mastery) }
    fn next(&self, id: u64) -> &[u64] { self.links.get(&id).map_or(&[], |l| l) }
    pub(crate) fn next_by_number(&self, id: u64) -> Vec<u64> { let mut l = self.next(id).to_vec(); l.sort_unstable(); l }

    /// The cheapest way from what's taken: those to add, the last first. None when it's taken or
    /// out of reach. Of two as short, the one from what was taken earlier; the start, where it isn't among them, last.
    pub fn path_to(&self, taken: &[u64], target: u64) -> Vec<u64> {
        let mut before: HashMap<u64, Option<u64>> = taken.iter().chain([&self.start]).map(|id| (*id, None)).collect();
        if before.contains_key(&target) || self.node(target).is_none_or(|n| n.kind == Kind::Mastery) { return vec![] }
        let mut to_go: VecDeque<u64> = taken.iter().copied().chain((!taken.contains(&self.start)).then_some(self.start)).collect();
        while let Some(id) = to_go.pop_front().filter(|id| *id != target) {
            for n in self.next(id) { if !before.contains_key(n) { before.insert(*n, Some(id)); to_go.push_back(*n) } }
        }
        let mut out = vec![];
        let mut at = target;
        while let Some(Some(from)) = before.get(&at) { out.push(at); at = *from }
        out
    }
    /// The same for a plan that's worked on: from the start first.
    pub fn way(&self, order: &[u64], target: u64) -> Vec<u64> { self.path_to(&[&[self.start], order].concat(), target) }
    /// How many points from what's taken each one is.
    pub(crate) fn away(&self, taken: &[u64]) -> HashMap<u64, usize> {
        let mut out: HashMap<u64, usize> = taken.iter().chain([&self.start]).map(|id| (*id, 0)).collect();
        let mut to_go: VecDeque<u64> = out.keys().copied().collect();
        while let Some(id) = to_go.pop_front() { let far = out[&id] + 1; for n in self.next(id) { if !out.contains_key(n) { out.insert(*n, far); to_go.push_back(*n) } } }
        out
    }
    /// What a refund takes along: it, and all that only reached the start through it.
    pub fn refund(&self, taken: &[u64], id: u64) -> Vec<u64> {
        let has: HashSet<u64> = taken.iter().copied().collect();
        if !has.contains(&id) { return vec![] }
        let (mut seen, mut to_go) = (HashSet::from([self.start]), vec![self.start]);
        while let Some(at) = to_go.pop() { for n in self.next(at) { if *n != id && has.contains(n) && seen.insert(*n) { to_go.push(*n) } } }
        taken.iter().filter(|t| !seen.contains(t)).copied().collect()
    }
    pub fn variant(&self, id: u64, effect: Option<u64>) -> Option<&Variant> { self.variants.get(&id)?.iter().find(|v| Some(v.effect) == effect) }
    /// As a page's walk through the tree: the start's neighbours, theirs, and on, through those `into` says.
    pub(crate) fn joined(&self, into: impl Fn(u64) -> bool) -> Vec<u64> {
        let (mut seen, mut out) = (HashSet::from([self.start]), vec![self.start]);
        let mut i = 0;
        while i < out.len() { for n in self.next(out[i]) { if into(*n) && seen.insert(*n) { out.push(*n) } } i += 1 }
        out.remove(0);
        out
    }
}

// ---- what a strategy's notables are for, in words ----

const WORDS: [&str; 58] = ["Breach", "Legion", "Delirium", "Expedition", "Harvest", "Ritual", "Blight", "Essence", "Abyss", "Strongbox", "Beyond", "Shrine", "Harbinger", "Incursion", "Delve", "Sulphite", "Betrayal",
    "Metamorph", "Torment", "Bestiary", "Beast", "Ultimatum", "Heist", "Sanctum", "Eldritch", "Maven", "Searing Exarch", "Eater of Worlds", "Rogue Exile", "Kirac", "Einhar", "Alva", "Niko", "Jun", "Synthesis", "Mirage", "Wildwood", "Sentinel",
    "Mercenar", "Ore Deposit", "Anomal", "Scarab", "Thread", "Shaped Region", "Gold", "Boss", "Unique", "Map", "Divination", "Currency", "Gem", "Fragment", "Influence", "Conqueror", "Elder", "Shaper", "Tempest", "Domination"];
/// The first of these its name or stats have.
pub fn words_mechanic(n: &Node) -> &'static str {
    let text = format!("{} {}", n.name, n.stats.join(" ")).to_ascii_lowercase();
    let has = |w: &str| text.match_indices(&w.to_ascii_lowercase()).any(|(i, _)| !text[..i].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_'));
    match WORDS.into_iter().find(|w| has(w)) {
        Some("Beast" | "Einhar") => "Bestiary", Some("Niko" | "Sulphite") => "Delve", Some("Alva") => "Incursion", Some("Jun") => "Betrayal", Some("Searing Exarch" | "Eater of Worlds") => "Eldritch",
        Some("Mercenar") => "Mercenaries", Some("Ore Deposit") => "Ore Deposits", Some("Anomal") => "Atlas Anomalies", Some("Shaped Region") => "Thread", Some(w) => w, None => "General",
    }
}
#[derive(Default)]
pub struct Overview { pub total: usize, pub small: usize, /** On no tree there is. */ pub unknown: usize, pub groups: Vec<(&'static str, Vec<Arc<Node>>)> }
/// A tree's notables and keystones by what they're for, the most first.
pub fn overview(ids: &[u64], m: &Model) -> Overview {
    let mut out = Overview { total: ids.len(), ..Overview::default() };
    let mut by: IndexMap<&'static str, Vec<Arc<Node>>> = IndexMap::new();
    for id in ids {
        match m.node(*id) {
            None => out.unknown += 1,
            Some(n) if matches!(n.kind, Kind::Notable | Kind::Key) => by.entry(words_mechanic(n)).or_default().push(n.clone()),
            Some(_) => out.small += 1,
        }
    }
    for l in by.values_mut() { l.sort_by(|a, b| (a.kind != Kind::Key).cmp(&(b.kind != Kind::Key)).then_with(|| locale_cmp(&a.name, &b.name))) }
    out.groups = by.into_iter().collect();
    out.groups.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| locale_cmp(a.0, b.0)));
    out
}
