//! Saved things of the tools without a crate of their own yet, for "Your saved
//! items": the Regex library's, Atlas strategies' and Path of Building's builds.
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use woke_base::sync::Anyway;
use woke_base::text::trim;
use woke_pob::Pob;
use woke_search_rows::saved::{Keeps, Saved};
use woke_search_rows::{Action, Card, Cx, Row, Section};

const REGEXES: &str = "woke-regex-library";
const ATLAS: &str = "woke-atlas-strategies";
const BUILDS: &str = "woke-pob-builds";

struct Tool { kind: &'static str, id: &'static str, name: &'static str, thing: &'static str, icon: &'static str }
impl Tool {
    /// `find`: its folder as it's searched.
    fn saved(&self, id: &str, name: &str, folder: &str, find: &str, tags: Vec<String>, more: Vec<Row>, texts: &[&str]) -> Saved {
        let first = Row::new(self.name).value(if folder.is_empty() { "Top level" } else { folder });
        let card = Card::new(format!("saved:{}:{id}", self.id), "", name, if folder.is_empty() { self.thing.into() } else { format!("{} · {folder}", self.thing) }, self.icon)
            .section(Section::rows(std::iter::once(first).chain(more).collect())).sections(texts.iter().filter(|t| !trim(t).is_empty()).map(|t| Section::line(*t))).action(Action::open(format!("Open in {}", self.name), self.kind, id));
        Saved { card, folder: find.into(), tags }
    }
}
fn list(v: &Value) -> impl Iterator<Item = &Value> { v.as_array().into_iter().flatten() }
fn text<'a>(v: &'a Value, key: &str) -> &'a str { v[key].as_str().unwrap_or("") }
fn tags(v: &Value) -> Vec<String> { list(&v["tags"]).filter_map(|t| t.as_str()).map(String::from).collect() }

pub struct Regexes;
impl Keeps for Regexes {
    fn kept(&self, cx: &Cx) -> Vec<Saved> {
        const TOOL: Tool = Tool { kind: REGEXES, id: "regex", name: "Regex library", thing: "Regex", icon: "fas fa-search" };
        let Some(w) = (cx.tool)(REGEXES) else { return vec![] };
        list(if cx.poe2 { &w["poe2"]["entries"] } else { &w["entries"] }).map(|e| {
            let (folder, typed) = (text(e, "category"), typed(e));
            // The other tools' regexes are under a folder of the tool's: "atlas" needn't list them all.
            let find = ["Atlas strategies", "PoB builds"].iter().find_map(|r| folder.strip_prefix(r).and_then(|f| if f.is_empty() { Some(f) } else { f.strip_prefix('/') })).unwrap_or(folder);
            let name = Some(text(e, "name")).filter(|n| !n.is_empty()).unwrap_or(&typed);
            let mut s = TOOL.saved(&e["id"].to_string(), name, folder, find, tags(e), vec![], &[&typed, trim(text(e, "notes"))]);
            s.card.actions.push(Action::copy("Copy", &typed));
            s
        }).collect()
    }
}
/// What goes in the game's box: one term can be turned into "without it".
fn typed(e: &Value) -> String {
    let own = text(e, "text");
    let t = trim(own);
    let inside = t.strip_prefix('"').and_then(|t| t.strip_suffix('"')).filter(|t| !t.contains('"'));
    let one = inside.is_some() || !(t.is_empty() || t.contains(|c: char| c == '"' || woke_base::text::is_space(c)));
    if e["negate"] != true || !one { return own.into() }
    let inside = inside.unwrap_or(t);
    if inside.starts_with('!') { format!("\"{inside}\"") } else { format!("\"!{inside}\"") }
}

pub struct Strategies;
impl Keeps for Strategies {
    fn kept(&self, cx: &Cx) -> Vec<Saved> {
        const TOOL: Tool = Tool { kind: ATLAS, id: "atlas", name: "Atlas strategies", thing: "Atlas strategy", icon: "fas fa-globe" };
        let Some(w) = (cx.tool)(ATLAS) else { return vec![] };
        list(&w["strategies"]).map(|s| {
            let (folder, tags, league) = (text(s, "folder"), tags(s), text(s, "league"));
            let more = (!league.is_empty()).then(|| Row::new("League").value(league)).into_iter().chain((!tags.is_empty()).then(|| Row::new("Tags").value(tags.join(", ")))).collect();
            TOOL.saved(&s["id"].to_string(), Some(text(s, "name")).filter(|n| !n.is_empty()).unwrap_or("Unnamed strategy"), folder, folder, tags.clone(), more, &[trim(text(s, "notes"))])
        }).collect()
    }
}

/// Builds are files: listed when the search opens, no more than every 5 minutes.
pub struct Builds { pob: Arc<Pob>, last: Mutex<Option<(f64, String, Value)>> }
impl Builds { pub fn new(pob: Arc<Pob>) -> Builds { Builds { pob, last: Mutex::default() } } }
impl Keeps for Builds {
    fn open(&self, cx: &Cx) {
        const FRESH: f64 = 300_000.;
        let Some(w) = (cx.tool)(BUILDS) else { return };
        // Each game's own folder: the other's lies apart.
        let here = if cx.poe2 { "poe2" } else { "poe1" };
        let dir = text(if w["fieldsGame"].as_str().unwrap_or("poe1") == here { &w } else { &w["byGame"][here] }, "buildsDir").to_string();
        if self.last.lock().anyway().as_ref().is_some_and(|(at, d, _)| *d == dir && (0.0..FRESH).contains(&(cx.now - at))) { return }
        if let Some(Ok(mut v)) = self.pob.answer("pob-list", &json!({ "dir": dir })) { *self.last.lock().anyway() = Some((cx.now, dir, v["builds"].take())) }
    }
    fn kept(&self, cx: &Cx) -> Vec<Saved> {
        if !(cx.on)(BUILDS) { return vec![] }
        self.last.lock().anyway().as_ref().map_or(vec![], |l| list(&l.2).map(build).collect())
    }
}
/// One of `pob-list`'s.
pub fn build(b: &Value) -> Saved {
    const TOOL: Tool = Tool { kind: BUILDS, id: "build", name: "PoB builds", thing: "PoB build", icon: "fas fa-diagram-project" };
    let (own, base, skill, folder) = (text(b, "ascendClassName"), text(b, "className"), text(b, "mainSkill"), text(b, "folder"));
    let class = if own.is_empty() || own == "None" { base } else { own };
    let mut more = vec![];
    if !class.is_empty() { more.push(Row::new("Class").value(b["level"].as_i64().map_or(class.into(), |l| format!("{class}, level {l}")))) }
    if !skill.is_empty() { more.push(Row::new("Main skill").value(skill)) }
    TOOL.saved(text(b, "relPath"), text(b, "name"), folder, folder, [skill, class].iter().filter(|t| !t.is_empty()).map(|t| t.to_string()).collect(), more, &[])
}
