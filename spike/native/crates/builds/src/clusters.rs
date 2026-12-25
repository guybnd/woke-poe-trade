//! Cluster jewels grow small trees off the outer sockets. The game's tree has no nodes
//! for them: they're laid out as Path of Building does it (PassiveSpec:BuildSubgraph,
//! MIT), with the ids it saves in a build (cluster-graph.ts).
use crate::passives::{Kind, Node, Nodes};
use indexmap::IndexMap;
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use woke_base::num::round;
use woke_pob::item::Item;

#[derive(Clone, Debug, Deserialize)]
struct Socket { size: u64, index: u64, proxy: u64, parent: Option<u64> }
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Template { size: String, size_index: u64, min_nodes: i64, max_nodes: i64, small: Vec<u64>, notable: Vec<u64>, socket: Vec<u64>, total: u64, skills: IndexMap<String, Skill> }
#[derive(Clone, Debug, Deserialize)]
struct Skill { name: String, icon: String, stats: Vec<String>, enchant: Vec<String> }
#[derive(Clone, Debug, Deserialize)]
struct Named { stats: Vec<String>, icon: String }
/// How they lie, from the tree's own file.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Clusters {
    sockets: BTreeMap<u64, Socket>,
    /// The middle of each one's ring.
    proxies: HashMap<u64, (f64, f64, f64, f64)>,
    named: HashMap<String, Named>,
    jewels: HashMap<String, Template>,
    sort_order: HashMap<String, f64>,
    keystones: Vec<String>,
    orbit_offsets: HashMap<u64, HashMap<u64, u64>>,
    orbit_radii: Vec<f64>,
    skills_per_orbit: Vec<u64>,
}
/// What a jewel's text says it adds.
struct Read<'a> { of: &'a Template, skill: Option<&'a Skill>, nodes: Option<i64>, sockets: i64, nothing: i64, notables: Vec<&'a str>, keystone: Option<&'a str>, also: Vec<String> }

/// What a small passive that grants nothing looks like, as in PoB.
pub const NOTHING: &str = "Art/2DArt/SkillIcons/passives/MasteryBlank.png";
#[derive(Debug, Default)]
pub struct Grown { pub nodes: Vec<Arc<Node>>, /** The rings' middles, to go after the art's own groups. */ pub groups: Vec<(f64, f64, String, i64)> }

fn number(line: &str, before: &str, after: &[&str]) -> Option<i64> {
    let rest = line.strip_prefix(before)?;
    let n = rest.bytes().take_while(u8::is_ascii_digit).count();
    after.iter().any(|a| &rest[n..] == *a).then(|| rest[..n].parse().ok()).flatten()
}
impl Clusters {
    /// The notables a cluster jewel can have, with their lines.
    pub fn notables(&self) -> impl Iterator<Item = (&str, &[String])> { self.named.iter().filter(|(n, _)| !self.keystones.contains(n)).map(|(n, of)| (&**n, &*of.stats)) }
    fn read<'a>(&'a self, item: &Item) -> Option<Read<'a>> {
        let name = if item.base.is_empty() { &item.name } else { &item.base };
        // The first of the three in its name.
        let size = ["Small", "Medium", "Large"].iter().map(|s| format!("{s} Cluster Jewel")).filter_map(|s| Some((name.find(&s)?, s))).min()?.1;
        let of = self.jewels.get(&size)?;
        // The site joins a two-line enchant into one.
        let lines: Vec<&str> = item.implicits.iter().chain(&item.mods).flat_map(|l| l.split('\n')).collect();
        let low: Vec<String> = lines.iter().map(|l| l.to_lowercase()).collect();
        // One skill's enchant can be two lines: trap and mine, axe and sword.
        let tag = item.cluster_skill.as_deref().filter(|s| !s.is_empty())
            .or_else(|| of.skills.iter().find(|(_, s)| !s.enchant.is_empty() && s.enchant.iter().all(|e| low.contains(&e.to_lowercase()))).map(|(tag, _)| tag.as_str()));
        // Small and Medium curse clusters read alike.
        let tag = tag.map(|t| match (t, of.size.as_str()) { ("affliction_curse_effect", "Small") => "affliction_curse_effect_small", ("affliction_curse_effect_small", "Medium") => "affliction_curse_effect", _ => t });
        let mut r = Read { of, skill: tag.and_then(|t| of.skills.get(t)), nodes: item.cluster_node_count.map(|n| n as i64), sockets: 0, nothing: 0, notables: vec![], keystone: None, also: vec![] };
        let mut fixed = None;
        for l in &low {
            if let Some(n) = number(l, "adds ", &[" passive skills"]) { r.nodes = r.nodes.or(Some(n)) }
            else if l == "1 added passive skill is a jewel socket" { r.sockets = 1 }
            else if let Some(n) = number(l, "", &[" added passive skills are jewel sockets"]) { r.sockets = n }
            else if let Some(n) = number(l, "adds ", &[" jewel socket passive skill", " jewel socket passive skills"]) { fixed = Some(n) }
            else if let Some(n) = number(l, "adds ", &["", "s"].map(|s| [format!(" small passive skill{s} which grant nothing"), format!(" small passive skill{s} which grants nothing")]).concat().iter().map(String::as_str).collect::<Vec<_>>()) { r.nothing = n }
            else if let Some(k) = l.strip_prefix("1 added passive skill is ").and_then(|n| self.sort_order.keys().find(|k| k.to_lowercase() == n)) { r.notables.push(k) }
            else if let Some(k) = l.strip_prefix("adds ").and_then(|n| self.keystones.iter().find(|k| k.to_lowercase() == n)) { r.keystone = Some(k) }
        }
        const ALSO: &str = "added small passive skills also grant: ";
        r.also = lines.iter().filter(|l| l.len() > ALSO.len() && l.get(..ALSO.len()).is_some_and(|h| h.eq_ignore_ascii_case(ALSO))).map(|l| l[ALSO.len()..].to_string()).collect();
        r.nodes = r.nodes.map(|n| n.max(of.min_nodes).min(of.max_nodes));
        r.sockets = fixed.unwrap_or(r.sockets);
        (r.keystone.is_some() || r.skill.is_some() || r.nothing > 0 || !r.notables.is_empty()).then_some(r)
    }
    /// Every tree the jewels in a build's sockets grow. `groups`: how many the art has.
    pub fn grow(&self, base: &Nodes, jewel: &dyn Fn(u64) -> Option<Arc<Item>>, groups: usize) -> Grown {
        let mut out = Grown::default();
        for (id, _) in self.sockets.iter().filter(|s| s.1.size == 2) {
            let (Some(_), Some(item)) = (base.get(id), jewel(*id)) else { continue };
            if let Some(r) = self.read(&item) { self.one(&r, *id, 0x10000, jewel, &mut out, groups) }
        }
        out
    }
    fn one(&self, r: &Read, parent: u64, id: u64, jewel: &dyn Fn(u64) -> Option<Arc<Item>>, out: &mut Grown, groups: usize) {
        let at = &self.sockets[&parent];
        let t = r.of;
        let id = id + match at.size { 2 => at.index << 6, 1 => at.index << 9, _ => 0 };
        let own = id + (t.size_index << 4);
        let Some(&(gx, gy, ..)) = self.proxies.get(&at.proxy) else { return };
        let group = groups + out.groups.len();
        out.groups.push((gx, gy, String::new(), 0));
        let place = |n: &mut Node, orbit: usize, i: u64| {
            let (a, r) = (orbit_angle(self.skills_per_orbit[orbit], i), self.orbit_radii[orbit]);
            (n.x, n.y, n.radius, n.angle) = (round(gx + r * a.sin()), round(gy - r * a.cos()), r, round(a * 1000.) / 1000.);
        };
        let make = |id, kind, name: &str, stats: Vec<String>, icon: &str| Node { id, x: 0., y: 0., kind, name: name.into(), stats, out: vec![], icon: icon.into(), group, radius: 0., angle: 0., asc: None, placed: false, option: false, reads: vec![], raw: None };
        if let Some(k) = r.keystone {
            let mut n = make(own, Kind::Key, k, self.named.get(k).map(|k| k.stats.clone()).unwrap_or_default(), self.named.get(k).map_or("", |k| &k.icon));
            place(&mut n, 0, 0);
            // Said from the new one: the tree's own never change.
            n.out.push(parent);
            out.nodes.push(Arc::new(n));
            return
        }
        let mut notables: Vec<(&str, f64)> = r.notables.iter().filter(|n| self.named.contains_key(**n)).filter_map(|n| Some((*n, *self.sort_order.get(*n)?))).collect();
        notables.sort_by(|a, b| a.1.total_cmp(&b.1));
        let count = r.nodes.unwrap_or(r.sockets + notables.len() as i64 + r.nothing);
        let small = (count - r.sockets - notables.len() as i64).max(0) as usize;
        let medium = t.size == "Medium";
        let mut all: IndexMap<u64, Node> = IndexMap::new();
        let mut inner = vec![];
        // Sockets: the inner ones of this, by their place.
        let mut socket = |i: u64, nth: u64| if let Some((sid, _)) = self.sockets.iter().find(|s| s.1.parent == Some(parent) && s.1.index == nth) {
            all.insert(i, make(*sid, Kind::Jewel, "Jewel Socket", vec![], ""));
            inner.push(*sid);
        };
        if t.size == "Large" && r.sockets == 1 { socket(6, 1) } else { for (i, nth) in t.socket.iter().zip([0, 2, 1]).take(r.sockets.max(0) as usize) { socket(*i, nth) } }
        let mut places = vec![];
        for i in &t.notable {
            if places.len() == notables.len() { break }
            let i = match i {
                6 if medium && r.sockets == 0 && notables.len() == 2 => 4,
                10 if medium && r.sockets == 0 && notables.len() == 2 => 8,
                i if medium && r.sockets == 0 && notables.len() == 2 => *i,
                10 if medium && count == 4 => 9,
                2 if medium && count == 4 => 3,
                i => *i,
            };
            if !all.contains_key(&i) { places.push(i) }
        }
        places.sort();
        for ((name, _), i) in notables.iter().zip(places) { let k = &self.named[*name]; all.insert(i, make(own + i, Kind::Notable, name, k.stats.clone(), &k.icon)); }
        let mut places = vec![];
        for i in &t.small {
            if places.len() == small { break }
            let i = match i { 4 if medium && (count == 5 || count == 4) => 3, 8 if medium && count == 4 => 9, i => *i };
            if !all.contains_key(&i) { places.push(i) }
        }
        for i in places {
            let stats = r.skill.iter().flat_map(|s| &s.stats).chain(&r.also).cloned().collect();
            all.insert(i, make(own + i, Kind::Small, r.skill.map_or("Nothingness", |s| &s.name), stats, r.skill.map_or(NOTHING, |s| &s.icon)));
        }
        if !all.contains_key(&0) { return }
        let orbit = t.size_index as usize + 1;
        let start = self.orbit_offsets.get(&at.proxy).and_then(|o| o.get(&t.size_index)).copied().unwrap_or(0);
        for (i, n) in &mut all { place(n, orbit, translate((i + start) % t.total, t.total, self.skills_per_orbit[orbit])) }
        // Round the ring, closed for Medium and Large, and into the socket.
        let ring: Vec<u64> = (0..t.total).filter(|i| all.contains_key(i)).collect();
        for w in ring.windows(2) { let to = all[&w[1]].id; all[&w[0]].out.push(to) }
        if ring.len() > 1 && t.size != "Small" { let to = all[&ring[0]].id; all[ring.last().unwrap()].out.push(to) }
        all[&0].out.push(parent);
        out.nodes.extend(all.into_values().map(Arc::new));
        // A smaller cluster in one of its sockets grows its own.
        for sid in inner { if let Some(r) = jewel(sid).as_ref().and_then(|i| self.read(i)) { self.one(&r, sid, id, jewel, out, groups) } }
    }
}
/// A place in a cluster's own ring, as one in the tree's.
fn translate(i: u64, from: u64, to: u64) -> u64 {
    let of = |t: &[u64]| t[i as usize];
    match (from, to) {
        _ if from == to => i,
        (12, 16) => of(&[0, 1, 3, 4, 5, 7, 8, 9, 11, 12, 13, 15]),
        (16, 12) => of(&[0, 1, 1, 2, 3, 4, 4, 5, 6, 7, 7, 8, 9, 10, 10, 11]),
        (6, 16) => of(&[0, 3, 5, 8, 11, 13]),
        (16, 6) => of(&[0, 0, 0, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 5, 5, 5]),
        _ => i * to / from,
    }
}
fn orbit_angle(per: u64, i: u64) -> f64 {
    const A16: [f64; 16] = [0., 30., 45., 60., 90., 120., 135., 150., 180., 210., 225., 240., 270., 300., 315., 330.];
    const A40: [f64; 40] = [0., 10., 20., 30., 40., 45., 50., 60., 70., 80., 90., 100., 110., 120., 130., 135., 140., 150., 160., 170., 180., 190., 200., 210., 220., 225., 230., 240., 250., 260., 270., 280., 290., 300., 310., 315., 320., 330., 340., 350.];
    (match per { 16 => A16[i as usize], 40 => A40[i as usize], _ => i as f64 * 360. / per as f64 }) * std::f64::consts::PI / 180.
}
