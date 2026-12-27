//! Watcher's Eye (PoE 1): the aura mods it can roll, from the tooltips' data, the ones you picked, and
//! what the price check and the trade site are asked for them (watchers-eye/mods.ts, trade.ts).
use crate::megalo::num;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::LazyLock;
use woke_base::text::locale_cmp;
use woke_core::GameData;
use woke_core::data::StatOrGroup;
use woke_net::related::tips::UniqueTip;

pub const NAME: &str = "Watcher's Eye";
const BASE: &str = "Prismatic Jewel";
/// Those it has mods for, in the order they are listed.
pub const AURAS: [&str; 17] = [
    "Anger", "Hatred", "Wrath", "Determination", "Grace", "Discipline", "Haste", "Zealotry", "Pride", "Precision", "Malevolence", "Vitality", "Clarity",
    "Purity of Elements", "Purity of Fire", "Purity of Ice", "Purity of Lightning",
];
/// Aura mods that one jewel can have.
pub const MOST: usize = 3;
/// The aura a gem runs. A Vaal aura is a buff of its own.
pub fn aura_of(gem: &str) -> Option<&'static str> { AURAS.into_iter().find(|a| *a == gem.trim()) }

#[derive(Clone, Debug, PartialEq)]
pub struct Mod {
    /// Its line with "#" for the numbers: what a pick is kept under.
    pub id: String,
    pub aura: &'static str,
    /// As the game shows it, "(10-15)% increased ..", on one line.
    pub line: String,
    /// As the game copies it, broken where the game breaks it.
    copy: String,
    pub ranges: Vec<(f64, f64)>,
    /// A lowest roll can be set: one range, and it rolls upward.
    pub tunable: bool,
    /// The trade site's id.
    pub stat: Option<String>,
}

/// "(10-15)", "(1.2-1.8)", "-(10-5)": a range, its sign kept outside.
static RANGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\((-?[0-9]+(?:\.[0-9]+)?)-(-?[0-9]+(?:\.[0-9]+)?)\)").expect("a pattern"));
static SIGNED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[+-]?\((-?[0-9.]+)--?[0-9.]+\)").expect("a pattern"));
static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[+-]?[0-9]+(?:\.[0-9]+)?").expect("a pattern"));
/// One that isn't part of a word or right after a "#".
static ALONE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(^|[^A-Za-z0-9_#])[0-9]+(?:\.[0-9]+)?").expect("a pattern"));

fn flat(line: &str) -> String { line.split_whitespace().collect::<Vec<_>>().join(" ") }
fn aura_of_line(line: &str) -> Option<&'static str> {
    // "affected by Purity of Fire" isn't "Purity"'s, "using Pride" is Pride's.
    AURAS.into_iter().find(|a| ["affected by ", "using "].iter().any(|s| line.match_indices(&format!("{s}{a}")).any(|(i, m)| !line[i + m.len()..].starts_with(|c: char| c.is_ascii_lowercase()))))
}
/// The jewel's lines as mods; the three that each one has name no aura.
pub fn mods(lines: impl IntoIterator<Item = String>, data: &GameData) -> Vec<Mod> {
    let mut out: Vec<Mod> = vec![];
    for raw in lines {
        let line = flat(&raw);
        let Some(aura) = aura_of_line(&line) else { continue };
        let id = NUMBER.replace_all(&RANGE.replace_all(&line, "#"), "#").into_owned();
        if out.iter().any(|m| m.id == id) { continue }
        let ranges: Vec<(f64, f64)> = RANGE.captures_iter(&line).filter_map(|c| Some((c[1].parse().ok()?, c[2].parse().ok()?))).collect();
        let tunable = matches!(ranges[..], [(lo, hi)] if hi > lo) && !line.contains("-(");
        let copy = raw.trim().replace('\r', "");
        out.push(Mod { id, aura, stat: stat(&copy, data), line, copy, ranges, tunable });
    }
    out.sort_by_key(|m| AURAS.iter().position(|a| *a == m.aura));
    out
}
pub fn read(bytes: &[u8], data: &GameData) -> Option<Vec<Mod>> {
    let mut all: HashMap<String, UniqueTip> = serde_json::from_slice(bytes).ok()?;
    Some(mods(all.remove(NAME)?.v.into_iter().flat_map(|v| v.e), data)).filter(|l| !l.is_empty())
}
/// The ways the trade site's data can write a line: a range's sign kept or not, fixed numbers ("4 seconds") kept or not.
fn stat(copy: &str, data: &GameData) -> Option<String> {
    let ways = [SIGNED.replace_all(copy, "#"), RANGE.replace_all(copy, "#")].into_iter().flat_map(|r| {
        let r = r.into_owned();
        let hashed = ALONE.replace_all(&r, "$1#").into_owned();
        [hashed.replace("+#", "#"), r.replace("-#", "+#")].into_iter().fold(vec![r, hashed], |mut all, x| { all.push(x); all })
    });
    ways.flat_map(|w| { let one = w.replace('\n', " "); [w, one] }).find_map(|w| {
        let found = data.stat_by_ref(&w)?;
        let ids = match &found { StatOrGroup::Stat(s) => s.trade.ids.get("explicit"), StatOrGroup::Group(g) => g.stats.iter().filter(|s| s.ref_ == w).find_map(|s| s.trade.ids.get("explicit").filter(|i| !i.is_empty())) };
        ids?.first().cloned()
    })
}
impl Mod {
    /// The line with its roll as "#", and the roll for the column beside it, low to high. One that has two keeps its numbers.
    pub fn parts(&self) -> (String, String) {
        let [(lo, hi)] = self.ranges[..] else { return (self.line.clone(), String::new()) };
        (RANGE.replace_all(&self.line, "#").into_owned(), format!("{}–{}", lo.min(hi), lo.max(hi)))
    }
    /// Within its range; None for any roll.
    pub fn least(&self, min: Option<f64>) -> Option<f64> {
        let (lo, hi) = *self.ranges.first().filter(|_| self.tunable)?;
        min.filter(|m| m.is_finite() && *m > lo).map(|m| m.min(hi))
    }
    /// As an advanced copy writes it, rolled at `min` or the bottom: the price check reads the roll and its range.
    fn rolled(&self, min: Option<f64>) -> String {
        let mut first = min;
        RANGE.replace_all(&self.copy, |c: &regex::Captures| format!("{}({}-{})", first.take().map_or_else(|| c[1].to_string(), |m| m.to_string()), &c[1], &c[2])).into_owned()
    }
}
/// What is said about a mod when it's pointed at.
pub fn notes(m: &Mod) -> Vec<String> {
    let rolls: Vec<String> = m.ranges.iter().map(|(lo, hi)| format!("{lo} to {hi}")).collect();
    [Some(if rolls.is_empty() { "A fixed roll.".into() } else { format!("Rolls {}.", rolls.join(", ")) }), Some(format!("Only while you have {} up.", m.aura)), m.stat.is_none().then(|| "Not found on the trade site: left out of the trade search.".into())].into_iter().flatten().collect()
}

pub type Pick<'a> = (&'a Mod, Option<f64>);
/// A jewel with them, as if copied in the game.
pub fn text(picks: &[Pick]) -> String {
    let mut out = ["Item Class: Jewels", "Rarity: Unique", NAME, BASE, "--------", "Limited to: 1", "--------", "Item Level: 86", "--------"].map(String::from).to_vec();
    let own = ["Energy Shield", "Life", "Mana"].map(|x| format!("(4-6)% increased maximum {x}"));
    for l in own.into_iter().chain(picks.iter().map(|(m, min)| m.rolled(*min))) { out.extend(["{ Unique Modifier }".into(), l]) }
    out.join("\n")
}
/// `need`: that many of them; None: all.
pub fn query(picks: &[Pick], need: Option<usize>) -> Value {
    let filters: Vec<Value> = picks.iter().filter_map(|(m, min)| {
        let mut f = json!({ "id": m.stat.as_ref()? });
        if let Some(v) = min { f["value"] = json!({ "min": num(*v) }) }
        Some(f)
    }).collect();
    let stats = match need {
        _ if filters.is_empty() => json!([]),
        Some(n) if n < filters.len() => json!([{ "type": "count", "value": { "min": n }, "filters": filters }]),
        _ => json!([{ "type": "and", "filters": filters }]),
    };
    json!({ "name": NAME, "type": BASE, "stats": stats })
}

fn words(v: &Value) -> Vec<&str> { v.as_array().into_iter().flatten().filter_map(Value::as_str).collect() }
fn in_order(all: impl Fn(&str) -> bool) -> Vec<&'static str> { AURAS.into_iter().filter(|a| all(a)).collect() }
/// What the window shows, of its entry in the settings and the auras your build runs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct View {
    pub build: Vec<&'static str>,
    pub auras: Vec<&'static str>,
    /// Those of the auras shown, in the order they were picked: the mod's place in the list, and its lowest roll.
    pub picks: Vec<(usize, Option<f64>)>,
    /// As it was chosen, whatever is picked.
    chosen: usize,
}
impl View {
    pub fn of(tool: &Value, build: &[&'static str], mods: &[Mod]) -> View {
        let (own, off) = (words(&tool["auras"]), words(&tool["offAuras"]));
        let auras = in_order(|a| own.contains(&a) || build.contains(&a) && !off.contains(&a));
        View { picks: picks(&tool["picks"], &auras, mods), build: build.to_vec(), auras, chosen: tool["atLeast"].as_u64().unwrap_or(2) as usize }
    }
    /// Never more than there are.
    pub fn need(&self) -> usize { self.chosen.min(MOST).min(self.picks.len()).max(1) }
    /// Fewer than all of them, which the price check can't search for.
    pub fn some(&self) -> Option<usize> { Some(self.need()).filter(|n| *n < self.picks.len()) }
    pub fn picked<'a>(&self, mods: &'a [Mod]) -> Vec<Pick<'a>> { self.picks.iter().map(|(i, min)| (&mods[*i], *min)).collect() }
    /// The others, your build's first; with something typed those with a word that starts so.
    pub fn left(&self, typed: &str) -> Vec<&'static str> {
        let q = typed.trim().to_lowercase();
        let left = in_order(|a| !self.auras.contains(&a) && (a.to_lowercase().starts_with(&q) || a.to_lowercase().split(' ').any(|w| w.starts_with(&q))));
        let (mine, rest): (Vec<_>, Vec<_>) = left.into_iter().partition(|a| self.build.contains(a));
        [mine, rest].concat()
    }
    pub fn rule(&self) -> String {
        match (self.picks.len(), self.need()) {
            (0, _) => "Pick mods to search.".into(),
            (1, _) => "A Watcher's Eye with the picked mod.".into(),
            (n, need) if need >= n => format!("A Watcher's Eye with all {n} picked mods."),
            (n, need) => format!("A Watcher's Eye with at least {need} of the {n} picked mods."),
        }
    }
    /// A name to start from; never another saved one's.
    pub fn name(&self, tool: &Value) -> String {
        let (auras, n) = (self.auras.join(", "), self.picks.len());
        let base = if n == 0 { auras } else { format!("{auras} · {n} mod{}", if n == 1 { "" } else { "s" }) };
        let had = saved(tool);
        std::iter::once(base.clone()).chain((2..).map(|i| format!("{base} ({i})"))).find(|x| !had.contains(&&**x)).expect("without end")
    }
    /// That saved one is what is shown.
    pub fn is(&self, tool: &Value, name: &str, mods: &[Mod]) -> bool {
        let Some(s) = find(tool, name) else { return false };
        let auras = in_order(|a| words(&s["auras"]).contains(&a));
        let was = View { picks: picks(&s["picks"], &auras, mods), auras, build: vec![], chosen: s["atLeast"].as_u64().unwrap_or(2) as usize };
        (&was.auras, &was.picks, was.need()) == (&self.auras, &self.picks, self.need())
    }
}
fn picks(all: &Value, auras: &[&str], mods: &[Mod]) -> Vec<(usize, Option<f64>)> {
    all.as_array().into_iter().flatten().filter_map(|p| { let i = mods.iter().position(|m| p["id"] == *m.id)?; auras.contains(&mods[i].aura).then(|| (i, mods[i].least(p["min"].as_f64()))) }).collect()
}

// ---- what a click does to the entry ----

fn list<'a>(tool: &'a mut Value, name: &str) -> &'a mut Vec<Value> { if !tool[name].is_array() { tool[name] = json!([]) } tool[name].as_array_mut().expect("just made") }
fn put(tool: &mut Value, name: &str, what: &str, is: bool) { let l = list(tool, name); l.retain(|x| x != what); if is { l.push(what.into()) } }
pub fn show(tool: &mut Value, aura: &str, on: bool, build: &[&str]) {
    let mine = build.contains(&aura);
    put(tool, "auras", aura, on && !mine);
    put(tool, "offAuras", aura, !on && mine);
}
pub fn pick(tool: &mut Value, id: &str, on: bool) { let l = list(tool, "picks"); l.retain(|p| p["id"] != id); if on { l.push(json!({ "id": id, "min": null })) } }
pub fn set_least(tool: &mut Value, id: &str, min: Option<f64>) { if let Some(p) = list(tool, "picks").iter_mut().find(|p| p["id"] == id) { p["min"] = min.map_or(Value::Null, num) } }
/// Those shown; what was picked for another aura stays.
pub fn clear(tool: &mut Value, shown: &[String]) { list(tool, "picks").retain(|p| !shown.iter().any(|s| p["id"] == **s)); tool["atLeast"] = Value::Null }

pub fn saved(tool: &Value) -> Vec<&str> { tool["saved"].as_array().into_iter().flatten().filter_map(|s| s["name"].as_str()).collect() }
fn find<'a>(tool: &'a Value, name: &str) -> Option<&'a Value> { tool["saved"].as_array()?.iter().find(|s| s["name"] == name) }
pub fn unsave(tool: &mut Value, name: &str) { list(tool, "saved").retain(|s| s["name"] != name) }
pub fn save(tool: &mut Value, name: &str, v: &View, mods: &[Mod]) {
    let picks: Vec<Value> = v.picked(mods).iter().map(|(m, min)| json!({ "id": m.id, "min": min.map_or(Value::Null, num) })).collect();
    unsave(tool, name);
    let all = list(tool, "saved");
    all.push(json!({ "name": name, "auras": v.auras, "picks": picks, "atLeast": v.need() }));
    all.sort_by(|a, b| locale_cmp(a["name"].as_str().unwrap_or(""), b["name"].as_str().unwrap_or("")));
}
pub fn load(tool: &mut Value, name: &str, build: &[&str]) {
    let Some(s) = find(tool, name).cloned() else { return };
    let want = words(&s["auras"]);
    tool["auras"] = want.iter().filter(|a| !build.contains(a)).copied().collect();
    tool["offAuras"] = build.iter().filter(|a| !want.contains(a)).copied().collect();
    (tool["picks"], tool["atLeast"]) = (s["picks"].clone(), s["atLeast"].clone());
}
