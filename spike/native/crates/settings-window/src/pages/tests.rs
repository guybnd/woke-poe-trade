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
    // Recorded in PoE 2 with that game's own fields at the top of these two, without saying so.
    if poe2 { for w in first["base"]["widgets"].as_array_mut().unwrap() { if ["woke-loot-filter", "woke-pob-builds"].iter().any(|k| w["wmType"] == *k) { w["fieldsGame"] = "poe2".into() } } }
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

struct Try<'a> { settings: &'a Value, looks: &'a Value, facts: &'a Value, tool: Option<i64>, poe2: bool }
impl Try<'_> {
    fn docs(&self) -> Docs { Docs { settings: Arc::new(self.settings.clone()), looks: Arc::new(self.looks.clone()), facts: Arc::new(self.facts.clone()), ..Docs::default() } }
    fn done(&self, doc: Doc, f: &dyn Fn(&mut Value, &Around)) -> Map<String, Value> {
        let mut d = Map::new();
        let around = Around { poe2: self.poe2, facts: self.facts };
        if doc == Doc::Looks {
            let mut now = self.looks.clone();
            f(&mut now, &around);
            for (k, v) in now.as_object().unwrap() { if self.looks[k] != *v { d.insert(format!("look:{k}"), json!([self.looks[k], v])); } }
            return d;
        }
        let mut now = self.settings.clone();
        if doc == Doc::All || doc == Doc::Tool { change(doc, self.tool, &mut now, |v| f(v, &around)) }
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
        let clicks = |all: &[woke_options::Button]| -> Vec<Map<String, Value>> { all.iter().filter(|b| b.when.as_ref().is_none_or(|w| w(&see))).filter_map(|b| match &b.act { Do::Change(doc, f) => Some(self.done(*doc, &**f)), _ => None }).collect() };
        let text = || typed.as_str().map_or(Value::Null, Value::from);
        let mut out = match &row.control {
            Control::Switch(at) => vec![self.set(at, (now(at) != true).into())],
            Control::Pick { at, picks, .. } | Control::Cards { at, picks, .. } | Control::Chips { at, picks, .. } => picks(&see).into_iter().map(|p| self.set(at, p.0)).collect(),
            Control::Switches(all) => all.iter().map(|(at, _)| self.set(at, (now(at) != true).into())).collect(),
            Control::Many { at, picks } => picks(&see).into_iter().map(|p| {
                let mut on = now(at).as_array().cloned().unwrap_or_default();
                if on.contains(&p.0) { on.retain(|v| *v != p.0) } else { on.push(p.0) }
                self.set(at, on.into())
            }).collect(),
            Control::Slider { at, .. } | Control::Number { at, .. } => typed.as_str().and_then(|t| t.parse::<f64>().ok()).map(|n| self.set(at, woke_options::num(n))).into_iter().collect(),
            // Leaving a box can tidy what is in it.
            Control::Text { at, .. } | Control::Path { at, .. } | Control::Colour(at) => vec![self.set(at, text())],
            Control::Lines { at, .. } => vec![self.set(at, text()), self.set(at, now(at))],
            Control::Buttons(all) => clicks(all),
            Control::List(l) => self.list(l, typed, &see),
            Control::Key { .. } | Control::Note | Control::Block(_) | Control::Own(_) => vec![],
        };
        out.extend(clicks(&row.beside));
        out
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
            let t = Try { settings: &before, looks: &Value::Null, facts: &Value::Null, tool: part["id"].as_i64(), poe2 };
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
/// Only for one who signed in; only with runs saved; one mechanic is open at a time; the summary after a map and the bar came back here only.
const NOT_YET: [&str; 8] = ["woke-session-analytics after", "woke-session-analytics bar", "woke-pob-builds marks", "woke-pob-builds read", "woke-pob-builds live", "woke-campaign again", "woke-run-timer clear", "woke-mechanics "];
#[test]
fn every_control_of_todays_tools_is_here_in_poe1() { all_here(false, &[&NOT_YET[..], &["woke-scarab-flip ", "woke-map-mods profile", "woke-map-mods profiles", "woke-map-mods gone", "woke-stacked-decks weights"]].concat()) }
#[test]
fn every_control_of_todays_tools_is_here_in_poe2() { all_here(true, &[&NOT_YET[..], &["woke-runeshape-scan glyphs"]].concat()) }

/// A size that moves this window under the mouse waits until it's let go: Panel size jumped from 160 % to 85 %.
#[test]
fn a_size_of_this_window_waits_for_the_mouse() {
    for poe2 in [false, true] {
        let page = general::look_page(poe2);
        let late: Vec<_> = page.rows().filter(|r| matches!(r.control, Control::Slider { late: true, .. })).map(|r| r.id.to_string()).collect();
        assert_eq!(late, ["size", "text", "panels", "window"], "PoE {}", 1 + u8::from(poe2));
    }
}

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
/// What a tool of the app's own starts with is what its rows call their first value, and what today's app gives it.
#[test]
fn a_tool_placed_here_starts_as_its_page_says() {
    fn of<B: woke_window::Body>() -> (&'static str, fn(bool) -> Value) { (B::KIND, B::first) }
    let all = [
        of::<woke_boss_runs::ui::BossRunsWindow>(), of::<woke_campaign::ui::timer::TimerWindow>(), of::<woke_campaign::ui::lab::LabWindow>(),
        of::<woke_map_mods::ui::MapModsWindow>(), of::<woke_market::ui::MarketWindow>(), of::<woke_market::ui::FlipsWindow>(),
        of::<woke_market::ui::DecksWindow>(), of::<woke_market::ui::DustWindow>(), of::<woke_mechanics::ui::MechanicsWindow>(),
        of::<woke_searches::ui::SearchesWindow>(), of::<woke_trades::ui::TradesWindow>(), of::<woke_regex_library::ui::RegexWindow>(), of::<woke_builds::ui::BuildsWindow>(),
        of::<woke_craft::ui::CraftWindow>(), of::<woke_craft::ui::LabGemsWindow>(), of::<woke_reads::ui::EssenceWindow>(), of::<woke_reads::ui::SolverWindow>(), of::<woke_reads::ui::SoulCoresWindow>(),
        of::<woke_reads::ui::WickermanWindow>(), of::<woke_scrying::ui::ScryingWindow>(), of::<woke_item_info::ui::ItemInfoWindow>(), of::<woke_challenges::ui::ChallengesWindow>(), ("woke-loot-filter", |_| woke_filter_ui::ties::first()),
    ];
    let mut wrong = vec![];
    for poe2 in [false, true] {
        let base = golden(poe2).base;
        for (kind, first) in all {
            let Some(theirs) = base["widgets"].as_array().unwrap().iter().find(|w| w["wmType"] == kind) else { continue };
            let Some(page) = of_tool(kind, poe2) else { continue };
            let id = theirs["wmId"].as_i64();
            let mut entry = json!({ "wmId": id, "wmType": kind, "wmTitle": "", "wmWants": "hide", "wmZorder": null, "wmFlags": ["uninitialized"] });
            woke_settings::fresh::fill(&mut entry, first(poe2).as_object().unwrap());
            let mut placed = base.clone();
            *placed["widgets"].as_array_mut().unwrap().iter_mut().find(|w| w["wmId"] == theirs["wmId"]).unwrap() = entry;
            let mut theirs = base.clone();
            if let Some(opens) = &page.opens { for all in [&mut placed, &mut theirs] { opens(all, id.unwrap(), poe2) } }
            let (docs, today) = (Docs { settings: Arc::new(placed), ..Docs::default() }, Docs { settings: Arc::new(theirs), ..Docs::default() });
            let (ours, today) = (See { docs: &docs, tool: id, poe2 }, See { docs: &today, tool: id, poe2 });
            for r in page.rows() {
                let Some(at) = r.at() else { continue };
                if !alike(&ours.get(at), &today.get(at)) { wrong.push(format!("PoE {} {kind} {}: {} here, {} today", 1 + u8::from(poe2), r.id, ours.get(at), today.get(at))) }
                if let Some(f) = r.changed(&ours) { wrong.push(format!("PoE {} {kind} {}: first {f}, starts as {}", 1 + u8::from(poe2), r.id, ours.get(at))) }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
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

/// The pages of no tool, one after another as today's page was clicked through: what a
/// control changed stays changed for the next.
fn general_here(poe2: bool) {
    let g = golden(poe2);
    let news = g.parts.iter().filter(|p| p["page"] == "look").flat_map(|p| p["acts"].as_array().unwrap()).find_map(|a| a["changed"]["woke.seenNews"][1].as_array()).unwrap().clone();
    let facts = json!({ "news": news });
    let (mut missing, mut n) = (vec![], 0);
    for part in g.parts.iter().filter(|p| p["kind"].is_null()) {
        let id = part["page"].as_str().unwrap();
        let page = of_page(id, poe2).unwrap_or_else(|| panic!("{id}"));
        let mut looks = json!({});
        let mut worn: Map<String, Value> = Map::new();
        for act in part["acts"].as_array().unwrap() {
            let want = act["changed"].as_object().cloned().unwrap_or_default();
            // Its ids came from the settings, not from the page.
            if want.is_empty() || act["tag"] == "select" && act["typed"] == "37" { continue }
            // Taken away on purpose: every search now asks for all of a seller's listings, so it had nothing left to change.
            if act["words"] == "price_check.accurate_collapsed" { continue }
            // Today's page makes the icon row's settings as it opens; ours with the first change of one.
            let mut before = g.base.clone();
            before["woke"]["dock"] = json!({ "x": 50, "y": 92, "centred": true, "vertical": false, "peeks": true, "noPeek": [], "hidden": [], "dismissed": {} });
            for (k, v) in &worn { looks[k] = v.clone() }
            // The one that is on already; what is folded, and the key held beside another, are the window's.
            // The recording started as PoE 1, so PoE 2's art went under PoE 1's name (ui-art.ts).
            if want.iter().all(|(k, v)| k.strip_prefix("look:").is_some_and(|k| looks[k] == v[1] || k == "woke.sizeFineTune") || k.ends_with(".hotkeyHold") || poe2 && k == "look:woke.uiArt") { continue }
            let typed = if act["typed"].is_null() { "37".into() } else { act["typed"].clone() };
            let t = Try { settings: &before, looks: &looks, facts: &facts, tool: None, poe2 };
            let all: Vec<_> = page.rows().flat_map(|r| t.all(r, &typed)).collect();
            n += 1;
            let same = all.iter().any(|got| got.len() == want.len() && want.iter().all(|(k, v)| got.get(k).is_some_and(|now| alike(&now[1], &v[1]))));
            if !same {
                let near: Vec<_> = all.iter().filter(|got| got.keys().any(|k| want.keys().any(|w| k.starts_with(w.as_str()) || w.starts_with(k.as_str())))).take(2).map(|g| json!(g).to_string().chars().take(300).collect::<String>()).collect();
                missing.push(format!("{id}: {} {} -> {}\n      near: {near:?}", act["label"], act["words"], json!(want).to_string().chars().take(300).collect::<String>()));
            }
            for (k, v) in &want { if let Some(k) = k.strip_prefix("look:") { worn.insert(k.into(), v[1].clone()); } }
        }
    }
    assert!(missing.is_empty(), "{} of {n}:\n{}", missing.len(), missing.join("\n"));
    println!("{n} controls");
}
#[test]
fn every_general_control_is_here_in_poe1() { general_here(false) }
#[test]
fn every_general_control_is_here_in_poe2() { general_here(true) }

#[test]
fn half_of_the_icon_rows_settings_is_never_saved() {
    let settings = golden(false).base;
    for row in of_page("look", false).unwrap().rows() {
        for got in (Try { settings: &settings, looks: &json!({}), facts: &Value::Null, tool: None, poe2: false }).all(row, &"37".into()) {
            if let Some(d) = got.get("woke.dock") { assert!(["x", "y", "centred", "hidden", "noPeek"].iter().all(|k| !d[1][k].is_null()), "{}: {d}", row.id) }
        }
    }
}

/// Let go of before it is set: the window grows under the mouse, and a click ended at another size.
#[test]
fn a_slider_that_sizes_this_window_waits_for_the_mouse() {
    let page = of_page("look", false).unwrap();
    for id in ["size", "panels", "window"] {
        let row = page.rows().find(|r| r.id == id).unwrap();
        assert!(matches!(row.control, Control::Slider { late: true, .. }), "{id}");
    }
}

/// A new player's pages show nothing as changed, and every row has a name of its own.
#[test]
fn general_pages_start_unchanged() {
    for poe2 in [false, true] {
        let docs = Docs { settings: Arc::new(golden(poe2).base), app: Arc::new(json!({ "autoUpdate": true, "crashPrompt": true })), ..Docs::default() };
        let see = See { docs: &docs, tool: None, poe2 };
        for p in &crate::data::Data::of(poe2).pages {
            let Some(page) = of_page(&p.id, poe2) else { assert!(!p.kinds.is_empty() || p.id == "search", "{} is empty", p.id); continue };
            let mut ids: Vec<_> = page.rows().map(|r| r.id.clone()).collect();
            let n = ids.len();
            ids.sort();
            ids.dedup();
            assert_eq!(ids.len(), n, "{}", p.id);
            for r in page.rows().filter(|r| r.here(&see)) { assert_eq!(r.changed(&see), None, "{} {}: {}", p.id, r.id, see.get(r.at().unwrap())) }
        }
    }
}
/// The rows' labels of each page, by the page's name.
fn labels(poe2: bool) -> Vec<(String, Vec<String>)> {
    crate::data::Data::of(poe2).pages.iter().map(|p| {
        let own = p.kinds.iter().filter_map(|k| of_tool(k, poe2));
        (p.name.clone(), of_page(&p.id, poe2).into_iter().chain(own).flat_map(|page| page.rows().map(|r| if r.label.is_empty() { r.id.to_string() } else { r.label.to_string() }).collect::<Vec<_>>()).collect())
    }).collect()
}
/// The Windows test works the window by the names of its pages and rows (tools/test/parts): each is one of ours.
#[test]
fn the_windows_test_names_pages_and_rows_there_are() {
    let quoted = |text: &str, before: &str| -> Vec<String> {
        text.split(before).skip(1).filter_map(|t| { let q = t.chars().next().filter(|q| "'\"".contains(*q))?; Some(t[1..].split_once(q)?.0.to_string()) }).collect()
    };
    let all: Vec<_> = [false, true].into_iter().flat_map(labels).collect();
    let keys = ["Price check"];
    let (mut pages, mut rows) = (0, 0);
    for (file, text) in [
        ("settings", include_str!("../../../../tools/test/parts/settings.mjs")), ("desktop", include_str!("../../../../tools/test/parts/desktop.mjs")), ("campaign", include_str!("../../../../tools/test/parts/campaign.mjs")),
        ("filter-folder", include_str!("../../../../tools/test/parts/filter-folder.mjs")), ("import", include_str!("../../../../tools/test/parts/import.mjs")),
    ] {
        for who in ["p", "q", "r", "last"] {
            for name in quoted(text, &format!("await page({who}, ")) { pages += 1; assert!(all.iter().any(|a| a.0 == name), "{file}: no page {name}") }
        }
        for by in [" of(", " setting(", "(of(", ", of("] {
            for name in quoted(text, by) { rows += 1; assert!(keys.contains(&name.as_str()) || all.iter().any(|a| a.1.contains(&name)), "{file}: no row {name}") }
        }
    }
    assert!(pages > 20 && rows > 25, "{pages} pages, {rows} rows: read as they are written");
}

/// What a player has to know before they choose stands on the screen, not behind the coin.
#[test]
fn what_matters_is_said_on_the_screen() {
    for poe2 in [false, true] {
        let shown = |row: &Row, facts: Value| {
            let docs = Docs { facts: Arc::new(facts), ..Docs::default() };
            let see = See { docs: &docs, tool: None, poe2 };
            [&row.shown, &row.tells].map(|f| f.as_ref().map_or(String::new(), |f| f(&see)))
        };
        let tools = super::setup_tools(poe2);
        let rows: Vec<&Row> = tools.parts.iter().flat_map(|p| &p.rows).filter(|r| r.id.starts_with("on-")).collect();
        assert!(rows.len() > 5);
        for r in rows { assert!(!shown(r, json!({}))[0].is_empty(), "setup says what {} does", r.label) }
        let row = super::general::sign_in();
        let asked = |v: Value| json!({ "asked": { "stash-auth-status": v } });
        let [on_screen, coin] = shown(&row, asked(json!({ "signedIn": false })));
        assert!(on_screen.contains("terms") && coin.is_empty(), "{on_screen} {coin}");
        let [on_screen, coin] = shown(&row, asked(json!({ "signedIn": true, "account": "Someone#1234" })));
        assert!(on_screen.is_empty() && !coin.contains("terms") && !coin.is_empty(), "{on_screen} {coin}");
    }
}

/// A row of kinds nobody asked for stays empty.
#[test]
fn a_page_with_the_sync_asks_what_it_can_leave_out() {
    for page in ["net-worth", "modules"] { assert!(super::of_page(page, true).unwrap().asks.iter().any(|a| a.0 == super::general::SYNC_KINDS), "{page}") }
    assert!(super::of_page("modules", false).unwrap().asks.is_empty());
}
