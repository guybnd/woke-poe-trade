//! What a Timeless jewel does to the passives in its ring, as PoB works it out.
//! Ported from main/src/woke/pob-timeless.ts. The seed tables (about 235 MB)
//! are read from the PoB on this PC; without one the answer is "not found".
use crate::disk;
use crate::share::inflate;
use crate::text::{show, trim};
use regex::Regex;
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use woke_base::sync::Anyway;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Kind { Vaal, Karui, Maraketh, Templar, Eternal, Kalguur }
use Kind::*;
impl Kind {
    fn name(self) -> &'static str { ["vaal", "karui", "maraketh", "templar", "eternal", "kalguur"][self as usize] }
    /// PoB's number for it, its table, and its seeds: least, most, step.
    fn table(self) -> (u64, &'static str, usize, usize, u64) {
        match self {
            Vaal => (1, "GloriousVanity", 100, 8000, 1),
            Karui => (2, "LethalPride", 10000, 18000, 1),
            Maraketh => (3, "BrutalRestraint", 500, 8000, 1),
            Templar => (4, "MilitantFaith", 2000, 10000, 1),
            Eternal => (5, "ElegantHubris", 100, 8000, 20),
            Kalguur => (6, "HeroicTragedy", 100, 8000, 1),
        }
    }
}
#[derive(Debug, PartialEq)]
struct Conquest { seed: u64, kind: Kind, id: &'static str }

const LINES: [(&str, &str); 6] = [
    ("bathed in the blood of ", " sacrificed in the name of "), ("carved to glorify ", " new faithful converted by high templar "), ("commanded leadership over ", " warriors under "),
    ("commissioned ", " coins to commemorate "), ("denoted service of ", " dekhara in the akhara of "), ("remembrancing ", " songworthy deeds by the line of "),
];
fn conqueror(who: &str) -> Option<(&'static str, Kind)> {
    Some(match who {
        "xibaqua" => ("1", Vaal), "zerphi" => ("2", Vaal), "doryani" => ("3", Vaal), "ahuana" => ("2_v2", Vaal),
        "deshret" => ("1", Maraketh), "asenath" => ("2", Maraketh), "nasima" => ("3", Maraketh), "balbala" => ("1_v2", Maraketh),
        "cadiro" => ("1", Eternal), "victario" => ("2", Eternal), "chitus" => ("3", Eternal), "caspiro" => ("3_v2", Eternal),
        "kaom" => ("1", Karui), "rakiata" => ("2", Karui), "kiloava" => ("3", Karui), "akoya" => ("3_v2", Karui),
        "venarius" => ("1", Templar), "dominus" => ("2", Templar), "avarius" => ("3", Templar), "maxarius" => ("1_v2", Templar),
        "vorana" => ("1", Kalguur), "uhtred" => ("2", Kalguur), "medved" => ("3", Kalguur),
        _ => return None,
    })
}
fn conquest<'a>(mods: impl Iterator<Item = &'a str>) -> Option<Conquest> {
    mods.map(|l| trim(l).to_lowercase()).find_map(|line| LINES.iter().find_map(|(head, middle)| {
        let rest = line.strip_prefix(head)?;
        let (seed, who) = rest.split_at(rest.bytes().take_while(u8::is_ascii_digit).count());
        let (id, kind) = conqueror(trim(who.strip_prefix(middle)?))?;
        Some(Conquest { seed: seed.parse().ok()?, kind, id })
    }))
}

#[derive(Debug)]
struct Stat { g: bool, index: usize, min: f64, max: f64 }
#[derive(Debug)]
struct Legion { id: String, name: String, lines: Vec<String>, sorted: Vec<String>, stats: Vec<(String, Stat)> }
impl Legion {
    fn stat(&self, line: usize) -> Option<&(String, Stat)> { let key = self.sorted.get(line)?; self.stats.iter().find(|(k, _)| k == key) }
    fn whole(&self) -> Rewrite { Rewrite { replace: true, name: Some(self.name.clone()), stats: self.lines.clone() } }
    /// Its lines with the values `roll` gives by a stat's place.
    fn rolled(&self, roll: impl Fn(&Stat) -> Option<f64>) -> Rewrite {
        let stats = self.lines.iter().enumerate().map(|(i, l)| match self.stat(i) { Some((k, s)) => fill(l, k, s, roll(s)), None => l.clone() }).collect();
        Rewrite { stats, ..self.whole() }
    }
}
/// A passive's new look: in place of its own name and stats, or added to them.
#[derive(Debug, Clone, Serialize)]
pub struct Rewrite {
    replace: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    stats: Vec<String>,
}
fn fill(line: &str, key: &str, s: &Stat, value: Option<f64>) -> String {
    let Some(mut v) = value else { return line.into() };
    if s.g {
        if key.contains("per_minute") { v = (v / 60. * 10. + 0.5).floor() / 10. }
        else if key.contains("permyriad") { v /= 100. }
        else if key.contains("_ms") { v /= 1000. }
    }
    if s.min != s.max { return line.replace(&format!("({}-{})", show(s.min), show(s.max)), &show(v)) }
    if s.min != v { line.replace(&show(s.min), &show(v)) } else { line.into() }
}

#[derive(Default)]
struct Rows {
    /// By passive: its row, its size, and where its results start in Glorious Vanity's table.
    at: HashMap<i64, (usize, usize)>,
    size: usize,
    notables: usize,
    global: HashMap<(u64, u64), u64>,
}
struct Data { rows: Rows, nodes: Vec<Legion>, additions: Vec<Legion>, added: u64, dir: PathBuf, version: u64 }

fn rows(src: &str) -> Rows {
    let (mut out, mut sizes) = (Rows::default(), vec![]);
    let digits = |s: &str| s.bytes().take_while(u8::is_ascii_digit).count();
    // "[12][34] = 56": the numbers between fixed words.
    let read = |mut s: &str, words: &[&str]| -> Option<Vec<u64>> {
        words.iter().map(|w| { s = s.strip_prefix(w)?; let n = digits(s); let v = s[..n].parse().ok()?; s = &s[n..]; Some(v) }).collect()
    };
    for line in src.split('\n').filter_map(|l| l.strip_prefix("nodeIDList[")) {
        if let Some(v) = read(line, &["\"localIdToGlobalId\"][", "][", "] = "]) { out.global.insert((v[0], v[1]), v[2]); }
        else if let Some(v) = read(line, &["\"size\"] = "]) { out.size = v[0] as usize }
        else if let Some(v) = read(line, &["\"sizeNotable\"] = "]) { out.notables = v[0] as usize }
        else if let Some(v) = read(line, &["", "] = { index = ", ", size = "]) { sizes.push((v[0] as i64, v[1] as usize, v[2] as usize)) }
    }
    sizes.sort_by_key(|s| s.1);
    let mut start = 0;
    for (id, row, size) in sizes { out.at.insert(id, (row, start)); start += size }
    out
}

/// A Lua table as PoB writes its data: tables, texts, numbers and booleans.
/// Lists come back keyed "1" and on.
fn lua(src: &str) -> Option<Value> { Lua { s: src, at: src.find('{')? }.table() }
struct Lua<'a> { s: &'a str, at: usize }
impl Lua<'_> {
    fn peek(&self) -> u8 { *self.s.as_bytes().get(self.at).unwrap_or(&0) }
    fn skip(&mut self) {
        loop {
            while self.peek().is_ascii_whitespace() { self.at += 1 }
            if !self.s[self.at..].starts_with("--") { return }
            self.at += self.s[self.at..].find('\n').unwrap_or(self.s.len() - self.at);
        }
    }
    fn take(&mut self, b: u8) -> Option<()> { (self.peek() == b).then(|| self.at += 1) }
    fn text(&mut self) -> Option<String> {
        let q = self.peek();
        self.at += 1;
        let mut out = vec![];
        loop {
            match *self.s.as_bytes().get(self.at)? {
                b if b == q => { self.at += 1; return String::from_utf8(out).ok() }
                b'\\' => { out.push(match self.s.as_bytes().get(self.at + 1)? { b'n' => b'\n', b't' => b'\t', c => *c }); self.at += 2 }
                b => { out.push(b); self.at += 1 }
            }
        }
    }
    fn value(&mut self) -> Option<Value> {
        self.skip();
        match self.peek() {
            b'{' => return self.table(),
            b'"' | b'\'' => return self.text().map(Value::from),
            _ => {}
        }
        let rest = &self.s[self.at..];
        for (word, v) in [("true", json!(true)), ("false", json!(false)), ("nil", Value::Null)] { if rest.starts_with(word) { self.at += word.len(); return Some(v) } }
        let n = rest.bytes().take_while(|b| b.is_ascii_digit() || matches!(b, b'-' | b'+' | b'.' | b'e' | b'E')).count();
        self.at += n;
        rest[..n].parse::<f64>().ok().map(Value::from)
    }
    fn table(&mut self) -> Option<Value> {
        self.at += 1;
        let (mut out, mut n) = (Map::new(), 0);
        loop {
            self.skip();
            if self.take(b'}').is_some() { return Some(out.into()) }
            let word = self.s[self.at..].bytes().take_while(|b| b.is_ascii_alphanumeric() || *b == b'_').count();
            let after = self.s[self.at + word..].trim_start();
            let key = if self.take(b'[').is_some() {
                let k = self.value()?;
                self.skip();
                self.take(b']')?;
                self.skip();
                self.take(b'=')?;
                match k { Value::String(s) => s, v => show(v.as_f64()?) }
            } else if word > 0 && !self.peek().is_ascii_digit() && after.starts_with('=') && !after.starts_with("==") {
                let k = self.s[self.at..self.at + word].to_string();
                self.at = self.s.len() - after.len() + 1;
                k
            } else {
                n += 1;
                n.to_string()
            };
            let v = self.value()?;
            out.insert(key, v);
            self.skip();
            if matches!(self.peek(), b',' | b';') { self.at += 1 }
        }
    }
}
fn listed(v: &Value) -> impl Iterator<Item = &Value> { (1..).map_while(|i: u32| v.get(i.to_string())) }
fn legion(v: &Value) -> Legion {
    let word = |k: &str| v[k].as_str().unwrap_or("").to_string();
    let words = |k: &str| listed(&v[k]).map(|s| s.as_str().unwrap_or("").to_string()).collect();
    let num = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
    let stats = v["stats"].as_object().into_iter().flatten().map(|(k, s)| (k.clone(), Stat { g: s["fmt"] == "g", index: num(&s["index"]) as usize, min: num(&s["min"]), max: num(&s["max"]) })).collect();
    Legion { id: word("id"), name: word("dn"), lines: words("sd"), sorted: words("sortedStats"), stats }
}

fn load(pob: &Path, version: u64) -> Option<Data> {
    let dir = pob.join("Data").join("TimelessJewelData");
    let rows = rows(&disk::text(&dir.join("NodeIndexMapping.lua")).ok()?);
    let raw = lua(&disk::text(&dir.join("LegionPassives.lua")).ok()?)?;
    let all = |k: &str| -> Vec<Legion> { listed(&raw[k]).map(legion).collect() };
    let (nodes, additions) = (all("nodes"), all("additions"));
    let said = disk::text(&pob.join("Modules").join("Data.lua")).ok().and_then(|s| Regex::new(r"data\.timelessJewelAdditions\s*=\s*([0-9]+)").unwrap().captures(&s)?[1].parse().ok());
    if rows.size == 0 || nodes.is_empty() || additions.is_empty() { return None }
    Some(Data { added: said.unwrap_or(additions.len() as u64), rows, nodes, additions, dir, version })
}

/// One .zip (really a zlib stream), or its parts.
fn table(dir: &Path, name: &str) -> Option<Vec<u8>> {
    let packed = std::fs::read(dir.join(format!("{name}.zip"))).unwrap_or_else(|_| (0..).map_while(|p| std::fs::read(dir.join(format!("{name}.zip.part{p}"))).ok()).flatten().collect());
    inflate(&packed, 512 << 20)
}

type Seeds = Arc<[u64]>;
impl Data {
    /// What the seed table says for one passive.
    fn seed(&self, table: &[u8], c: &Conquest, node: i64) -> Vec<u64> {
        let (number, _, min, max, step) = c.kind.table();
        let Some(&(row, start)) = self.rows.at.get(&node) else { return vec![] };
        let (seeds, offset) = (max - min + 1, (c.seed / step) as usize - min);
        let global = |id: u8| *self.rows.global.get(&(number, id as u64)).unwrap_or(&(id as u64));
        let first = row * seeds;
        if c.kind != Vaal {
            if row > self.rows.notables { return vec![] }
            return table.get(first + offset).map(|b| global(*b)).into_iter().collect();
        }
        // How long each result is, by passive and seed, then all the results.
        let Some(sizes) = table.get(first..=first + offset) else { return vec![] };
        let from = self.rows.size * seeds + start + sizes[..offset].iter().map(|b| *b as usize).sum::<usize>();
        let len = sizes[offset] as usize;
        let Some(found) = table.get(from..from + len) else { return vec![] };
        let ids = match len { 2 | 3 => 1, 6 | 8 => len / 2, _ => 0 };
        found.iter().enumerate().map(|(i, b)| if i < ids { global(*b) } else { *b as u64 }).collect()
    }
    fn by_id(&self, id: &str) -> Option<Rewrite> { self.nodes.iter().find(|n| n.id == id).map(Legion::whole) }
    fn local(&self, n: u64) -> Option<&Legion> { self.nodes.get(n.checked_sub(self.added)? as usize) }

    fn rewrite(&self, c: &Conquest, kind: &str, name: &str, d: &[u64]) -> Option<Rewrite> {
        let add = |line: String| Some(Rewrite { replace: false, name: None, stats: vec![line] });
        match kind {
            "key" => return self.by_id(&format!("{}_keystone_{}", c.kind.name(), c.id)),
            "notable" if c.kind == Vaal => return match d.len() {
                2 | 3 => Some(self.local(d[0])?.rolled(|s| d.get(s.index).map(|v| *v as f64))),
                n @ (6 | 8) => {
                    let (ids, rolls) = d.split_at(n / 2);
                    let good = ids.iter().filter(|i| **i <= 21).count();
                    // Might of the Vaal, or its Legacy.
                    let mut out = self.nodes.get(if good * 2 >= ids.len() { 76 } else { 77 })?.whole();
                    let mut sums: Vec<(u64, u64)> = vec![];
                    for (id, roll) in ids.iter().zip(rolls) {
                        match sums.iter_mut().find(|s| s.0 == *id) { Some(s) => s.1 += roll, None => sums.push((*id, *roll)) }
                    }
                    for (id, roll) in sums {
                        let Some(a) = self.additions.get(id as usize) else { continue };
                        out.stats.extend(a.lines.iter().map(|l| a.stats.iter().fold(l.clone(), |l, (k, s)| fill(&l, k, s, Some(roll as f64)))));
                    }
                    Some(out)
                }
                _ => None,
            },
            "notable" => return match *d.first()? {
                v if v >= self.added => self.local(v).map(Legion::whole),
                v => self.additions.get(v as usize).map(|a| Rewrite { replace: false, name: None, stats: a.lines.clone() }),
            },
            _ => {}
        }
        let attribute = matches!(name, "Strength" | "Dexterity" | "Intelligence");
        match c.kind {
            Vaal => Some(self.local(*d.first()?)?.rolled(|_| d.get(1).map(|v| *v as f64))),
            Karui => add(format!("+{} to Strength", if attribute { 2 } else { 4 })),
            Maraketh => add(format!("+{} to Dexterity", if attribute { 2 } else { 4 })),
            Kalguur => add(format!("{}% increased Ward", if attribute { 1 } else { 2 })),
            Templar if attribute => self.by_id("templar_devotion_node"),
            Templar => add("+5 to Devotion".into()),
            Eternal => self.by_id("eternal_small_blank"),
        }
    }
}

type Key = (PathBuf, u64, Kind, u64, i64);
/// What was read of PoB's tables. They unpack to tens of MB, so only the
/// results that were asked for are kept.
#[derive(Default)]
pub struct Timeless { data: Mutex<HashMap<PathBuf, (u64, Option<Arc<Data>>)>>, seeds: Mutex<(HashMap<Key, Seeds>, VecDeque<Key>)> }
const MOST_SEEDS: usize = 4000;

impl Timeless {
    fn find(&self, dirs: &[PathBuf]) -> Option<Arc<Data>> {
        let mut kept = self.data.lock().anyway();
        dirs.iter().find_map(|dir| {
            let version = disk::millis(std::fs::metadata(dir.join("Data").join("TimelessJewelData").join("NodeIndexMapping.lua")).ok()?.modified().ok()?).to_bits();
            match kept.get(dir) {
                Some((v, data)) if *v == version => data.clone(),
                _ => { let data = load(dir, version).map(Arc::new); kept.insert(dir.clone(), (version, data.clone())); data }
            }
        })
    }

    /// `dirs`: PoB's folders to look in, best first.
    pub fn answer(&self, dirs: &[PathBuf], args: &Value) -> Value {
        let none = vec![];
        let jewels = args["jewels"].as_array().unwrap_or(&none);
        let Some(data) = self.find(dirs) else { return json!({ "found": false, "jewels": vec![Value::Null; jewels.len()] }) };
        let one = |jewel: &Value| -> Option<BTreeMap<i64, Rewrite>> {
            let c = conquest(jewel["mods"].as_array()?.iter().filter_map(Value::as_str))?;
            let (_, file, min, max, step) = c.kind.table();
            if c.seed % step != 0 || !(min as u64..=max as u64).contains(&(c.seed / step)) { return None }
            let nodes: Vec<(i64, &str, &str)> = jewel["nodes"].as_array().unwrap_or(&none).iter().filter_map(|n| {
                let id = n["id"].as_i64().or_else(|| n["id"].as_f64().filter(|f| f.fract() == 0.).map(|f| f as i64))?;
                Some((id, n["kind"].as_str().unwrap_or(""), n["name"].as_str().unwrap_or("")))
            }).collect();
            let key = |id: i64| (data.dir.clone(), data.version, c.kind, c.seed, id);
            // The others change small passives the same whatever the seed.
            let needs = nodes.iter().filter(|n| n.1 == "notable" || n.1 == "small" && c.kind == Vaal).map(|n| n.0);
            let (mut seeds, mut missing) = (HashMap::<i64, Seeds>::new(), vec![]);
            {
                let kept = self.seeds.lock().anyway();
                for id in needs { match kept.0.get(&key(id)) { Some(s) => { seeds.insert(id, s.clone()); } None => missing.push(id) } }
            }
            if !missing.is_empty() {
                let table = table(&data.dir, file)?;
                let mut kept = self.seeds.lock().anyway();
                for id in missing {
                    let s: Seeds = data.seed(&table, &c, id).into();
                    seeds.insert(id, s.clone());
                    if kept.0.insert(key(id), s).is_none() { kept.1.push_back(key(id)) }
                    if kept.1.len() > MOST_SEEDS && let Some(old) = kept.1.pop_front() { kept.0.remove(&old); }
                }
            }
            Some(nodes.iter().filter_map(|(id, kind, name)| Some((*id, data.rewrite(&c, kind, name, seeds.get(id).map_or(&[], |s| s))?))).collect())
        };
        json!({ "found": true, "jewels": jewels.iter().map(one).collect::<Vec<_>>() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_jewels_own_line() {
        let read = |s: &str| conquest([s].into_iter());
        assert_eq!(read("Bathed in the blood of 2500 sacrificed in the name of Xibaqua"), Some(Conquest { seed: 2500, kind: Vaal, id: "1" }));
        assert_eq!(read("Commissioned 41720 coins to commemorate Caspiro"), Some(Conquest { seed: 41720, kind: Eternal, id: "3_v2" }));
        assert_eq!(read("Subjugating 300 souls in the thrall of Tecrod"), None);
    }
    #[test]
    fn a_lua_table() {
        let v = lua("return { [\"a\"] = { [1] = \"x \\\"y\\\"\", [2] = -1.5 }, b = true, -- note\n 7, }").unwrap();
        assert_eq!(v, json!({ "a": { "1": "x \"y\"", "2": -1.5 }, "b": true, "1": 7.0 }));
        assert!(lua("{ a = ").is_none() && lua("{ \"x").is_none());
    }
}
