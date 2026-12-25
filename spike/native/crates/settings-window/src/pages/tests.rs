//! Every row against what today's page did with its control: goldens/options has each
//! control of each page, and what it changed in the settings.
use super::*;
use flate2::read::GzDecoder;
use serde_json::{Map, Value, json};
use std::io::{BufRead, BufReader};
use std::sync::Arc;
use woke_options::{Around, At, Control, Do, Doc, Docs, List, Place, Row, See, Which, change};

pub struct Golden { pub base: Value, pub keys: Value, pub parts: Vec<Value> }
pub fn golden(poe2: bool) -> Golden {
    let file = format!("{}/../../goldens/options/controls-{}.ndjson.gz", env!("CARGO_MANIFEST_DIR"), if poe2 { "poe2" } else { "poe1" });
    let mut lines = BufReader::new(GzDecoder::new(std::fs::File::open(file).unwrap())).lines().map(|l| serde_json::from_str::<Value>(&l.unwrap()).unwrap());
    let mut first = lines.next().unwrap();
    Golden { base: first["base"].take(), keys: first["keys"].take(), parts: lines.collect() }
}
/// As the golden writes a difference: the place, what was there and what is.
pub fn diff(a: &Value, b: &Value, at: &str, out: &mut Map<String, Value>) {
    let steps: Vec<(String, &Value, &Value)> = match (a, b) {
        _ if a == b || matches!((a.as_f64(), b.as_f64()), (Some(a), Some(b)) if (a - b).abs() < 1e-9) => return,
        (Value::Object(x), Value::Object(y)) => {
            let mut all: Vec<&String> = x.keys().collect();
            all.extend(y.keys().filter(|k| !x.contains_key(*k)));
            all.into_iter().map(|k| (k.clone(), &a[k], &b[k])).collect()
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => (0..x.len()).map(|i| (i.to_string(), &a[i], &b[i])).collect(),
        _ => { out.insert(at.into(), json!([a, b])); return }
    };
    for (k, x, y) in steps { diff(x, y, &if at.is_empty() { k } else { format!("{at}.{k}") }, out) }
}
/// Numbers alike, and what isn't there is null.
fn alike(a: &Value, b: &Value) -> bool { let mut d = Map::new(); diff(a, b, "x", &mut d); d.is_empty() }

struct Try<'a> { settings: &'a Value, tool: Option<i64>, poe2: bool }
impl Try<'_> {
    fn docs(&self) -> Docs { Docs { settings: Arc::new(self.settings.clone()), ..Docs::default() } }
    fn done(&self, doc: Doc, f: &dyn Fn(&mut Value, &Around)) -> Map<String, Value> {
        let mut now = self.settings.clone();
        if doc == Doc::All || doc == Doc::Tool { change(doc, self.tool, &mut now, |v| f(v, &Around { poe2: self.poe2, facts: &Value::Null })) }
        let mut d = Map::new();
        diff(self.settings, &now, "", &mut d);
        d
    }
    fn set(&self, at: &Place, v: Value) -> Map<String, Value> { self.done(at.doc, &|root, a| at.write(root, v.clone(), a)) }
    /// Everything a click or a typed `typed` can do on a row, by what it changes.
    fn all(&self, row: &Row, typed: &Value) -> Vec<Map<String, Value>> {
        let docs = self.docs();
        let see = See { docs: &docs, tool: self.tool, poe2: self.poe2 };
        if !row.here(&see) { return vec![] }
        let now = |at: &Place| see.get(at);
        let text = || typed.as_str().map_or(Value::Null, Value::from);
        match &row.control {
            Control::Switch(at) => vec![self.set(at, (now(at) != true).into())],
            Control::Pick { at, picks, .. } => picks(&see).into_iter().map(|p| self.set(at, p.0)).collect(),
            Control::Many { at, picks } => picks(&see).into_iter().map(|p| {
                let mut on = now(at).as_array().cloned().unwrap_or_default();
                if on.contains(&p.0) { on.retain(|v| *v != p.0) } else { on.push(p.0) }
                self.set(at, on.into())
            }).collect(),
            Control::Slider { at, .. } | Control::Number { at, .. } => typed.as_str().and_then(|t| t.parse::<f64>().ok()).map(|n| self.set(at, woke_options::num(n))).into_iter().collect(),
            // Leaving a box can tidy what is in it.
            Control::Text { at, .. } | Control::Path { at, .. } | Control::Colour(at) => vec![self.set(at, text())],
            Control::Lines { at, .. } => vec![self.set(at, text()), self.set(at, now(at))],
            Control::Buttons(all) => all.iter().filter(|b| b.when.as_ref().is_none_or(|w| w(&see))).filter_map(|b| match &b.act { Do::Change(doc, f) => Some(self.done(*doc, &**f)), _ => None }).collect(),
            Control::List(l) => self.list(l, typed, &see),
            Control::Key { .. } | Control::Note | Control::Own(_) => vec![],
        }
    }
    fn list(&self, l: &List, typed: &Value, see: &See) -> Vec<Map<String, Value>> {
        let all = see.get(&l.at).as_array().cloned().unwrap_or_default();
        let mut out: Vec<_> = l.new.iter().map(|new| {
            let e = new(&all, see);
            self.done(l.at.doc, &|root, a| { let mut now = all.clone(); now.push(e.clone()); l.at.write(root, now.into(), a); if let Some(came) = &l.came { came(root, &e) } })
        }).collect();
        for (i, e) in all.iter().enumerate() {
            out.push(self.done(l.at.doc, &|root, a| { let mut now = all.clone(); let e = now.remove(i); l.at.write(root, now.into(), a); if let Some(gone) = &l.gone { gone(root, &e) } }));
            for row in (l.rows)(&At::new(&l.at, Which::of(e, i))) { out.extend(self.all(&row, typed)) }
        }
        out
    }
}

/// Said otherwise here, and why.
fn else_where(act: &Value) -> bool {
    let words = act["words"].as_str().unwrap_or("");
    // A tag of a list is a list here too; the box that shows text to copy is the clipboard now.
    act["tag"] == "button" && ["Export", "Import"].contains(&words)
}
/// Today's page makes PoE 2's own part as it opens; ours is made with the first change of it.
fn has_poe2(before: &mut Value, want: &Map<String, Value>) {
    for (k, v) in want {
        let Some((tool, field)) = k.split_once(".poe2.") else { continue };
        let tool = before.pointer_mut(&format!("/{}", tool.replace('.', "/"))).unwrap();
        if !tool["poe2"].is_null() { continue }
        let mut at = &mut tool["poe2"];
        for f in field.split('.') { at = &mut at[f] }
        *at = v[0].clone();
    }
}
/// What today's page did, that none of ours does; and rows of ours that no control of today's is.
fn compare(poe2: bool) -> (Vec<String>, usize, Vec<String>) {
    let g = golden(poe2);
    let (mut missing, mut seen, mut alone) = (vec![], 0, vec![]);
    for part in g.parts.iter().filter(|p| !p["kind"].is_null()) {
        let kind = part["kind"].as_str().unwrap();
        let page = of_tool(kind, poe2).unwrap_or_else(|| panic!("{kind} has settings today"));
        let mut met: std::collections::HashSet<String> = Default::default();
        for act in part["acts"].as_array().unwrap() {
            let want = act["changed"].as_object().cloned().unwrap_or_default();
            // A dropdown with nothing else in it.
            if want.is_empty() || else_where(act) || (act["tag"] == "select" && act["typed"] == "37") { continue }
            let mut before = g.base.clone();
            if let Some(opens) = &page.opens { opens(&mut before, part["id"].as_i64().unwrap(), poe2) }
            has_poe2(&mut before, &want);
            let typed = if act["typed"].is_null() { "37".into() } else { act["typed"].clone() };
            let t = Try { settings: &before, tool: part["id"].as_i64(), poe2 };
            let all: Vec<_> = page.rows().flat_map(|r| t.all(r, &typed).into_iter().map(move |d| (r, d))).collect();
            seen += 1;
            let same: Vec<_> = all.iter().filter(|(_, got)| got.len() == want.len() && want.iter().all(|(k, v)| got.get(k).is_some_and(|g| alike(&g[1], &v[1])))).collect();
            met.extend(same.iter().map(|s| s.0.id.to_string()));
            if same.is_empty() {
                let near: Vec<_> = all.iter().map(|a| &a.1).filter(|got| got.keys().any(|k| want.keys().any(|w| k.starts_with(w.as_str()) || w.starts_with(k.as_str())))).take(2).map(|g| json!(g).to_string().chars().take(300).collect::<String>()).collect();
                missing.push(format!("{kind}: {} {} -> {}\n      near: {near:?}", act["label"], act["words"], json!(want).to_string().chars().take(300).collect::<String>()));
            }
        }
        alone.extend(page.rows().filter(|r| !met.contains(r.id.as_ref()) && !matches!(r.control, Control::Note | Control::Key { .. })).map(|r| format!("{kind} {}", r.id)));
    }
    (missing, seen, alone)
}
/// `alone`: rows of ours that today's page didn't show for a new player, or that changed nothing yet.
fn all_here(poe2: bool, alone: &[&str]) {
    let (missing, n, ours) = compare(poe2);
    assert!(missing.is_empty(), "{} of {n}:\n{}", missing.len(), missing.join("\n"));
    let more: Vec<_> = ours.into_iter().filter(|o| !alone.iter().any(|a| o.starts_with(a))).collect();
    assert!(more.is_empty(), "{more:?}");
}
/// Only for one who signed in; only with runs saved; one mechanic is open at a time.
const NOT_YET: [&str; 6] = ["woke-pob-builds marks", "woke-pob-builds read", "woke-pob-builds live", "woke-campaign again", "woke-run-timer clear", "woke-mechanics "];
#[test]
fn every_control_of_todays_tools_is_here_in_poe1() { all_here(false, &[&NOT_YET[..], &["woke-scarab-flip ", "woke-map-mods profile", "woke-map-mods profiles", "woke-stacked-decks weights"]].concat()) }
#[test]
fn every_control_of_todays_tools_is_here_in_poe2() { all_here(true, &[&NOT_YET[..], &["woke-runeshape-scan glyphs"]].concat()) }

/// What a row calls its first value is what the tool starts with.
#[test]
fn a_new_tool_shows_no_row_as_changed() {
    for poe2 in [false, true] {
        let g = golden(poe2);
        let docs = Docs { settings: Arc::new(g.base.clone()), ..Docs::default() };
        let mut wrong = vec![];
        for w in g.base["widgets"].as_array().unwrap() {
            let Some(page) = of_tool(w["wmType"].as_str().unwrap(), poe2) else { continue };
            let see = See { docs: &docs, tool: w["wmId"].as_i64(), poe2 };
            for r in page.rows().filter(|r| r.here(&see)) { if let Some(first) = r.changed(&see) { wrong.push(format!("{} {}: {} is said, {first} stands", w["wmType"], r.id, see.get(r.at().unwrap()))) } }
        }
        assert!(wrong.is_empty(), "PoE {}:\n{}", 1 + u8::from(poe2), wrong.join("\n"));
    }
}
#[test]
fn rows_have_their_own_names() {
    for poe2 in [false, true] {
        for w in golden(poe2).base["widgets"].as_array().unwrap() {
            let Some(page) = of_tool(w["wmType"].as_str().unwrap(), poe2) else { continue };
            let mut ids: Vec<_> = page.rows().map(|r| r.id.clone()).collect();
            let n = ids.len();
            ids.sort();
            ids.dedup();
            assert_eq!(ids.len(), n, "{}", w["wmType"]);
        }
    }
}
