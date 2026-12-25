//! What the search finds, held against today's for the same words
//! (goldens/search, about 500 searches a game).
mod common;
use common::*;
use serde_json::{Value, json};
use woke_search::found::{Entry, What};
use woke_search::groups::{MODS, chips, shape};
use woke_search::text::Typed;

fn row(app: &App, e: &Entry) -> Value {
    let mut v = json!({ "id": e.id, "name": e.name, "sub": e.sub });
    if e.under { v["under"] = true.into() }
    if let Some(m) = &e.mark { v["mod"] = json!({ "line": m.line, "kind": m.kind, "pool": m.pool, "parts": m.parts.iter().map(|p| json!({ "text": p.0, "lit": p.1 })).collect::<Vec<_>>() }) }
    match &e.what {
        What::Price(p) => {
            v["type"] = (*p.kind).into();
            v["prices"] = p.prices.iter().map(|p| json!([&*p.variant, p.chaos])).collect::<Vec<_>>().into();
            v["labels"] = p.labels(app.search.world.things()).into();
        }
        What::Item(t) => { v["ns"] = t.ns.as_str().into(); v["ref"] = (*t.ref_name).into() }
        What::Card(_) => {}
        What::Do(d) => { v["icon"] = d.icon.as_str().into(); v["about"] = d.about.as_str().into(); v["verb"] = d.verb.into(); if let Some(k) = &d.keys { v["keys"] = k.as_str().into() } }
    }
    if e.line.is_some() { v["saved"] = e.saved.into() }
    v
}
/// The same of today's row.
fn today(e: &Value) -> Value {
    let mut v = e.clone();
    let o = v.as_object_mut().unwrap();
    for k in ["kind", "card", "aliases"] { o.shift_remove(k); }
    if o.get("keys").is_some_and(Value::is_null) { o.shift_remove("keys"); }
    if o.get("line").is_some() { o.shift_remove("line"); }
    if e["kind"] == "lookup" { o.shift_remove("icon"); }
    // The dock's names for them.
    let dock = [("Loot filter editor", "Loot filter"), ("Wickerman (3.30)", "Wickerman")].into_iter().find(|n| e["kind"] == "tool" && v["name"] == n.0);
    if let Some(n) = dock { v["name"] = n.1.into() }
    v
}

/// The rows that aren't answers.
fn rows_as_today(game: &str) {
    let app = App::new(game);
    let own = |l: &str| ["Prices", MODS, "Other items", "Tools", "Do it now", "Settings", "Saved", "Recent"].contains(&l) || l.starts_with("Uniques on ");
    let mut wrong = vec![];
    let mut rows = 0;
    for l in &app.searches {
        let q = l["q"].as_str().unwrap();
        let got = app.find(q);
        for s in l["found"].as_array().unwrap() {
            let label = s["label"].as_str().unwrap();
            // PoE 2's from answers.
            if !own(label) || (app.poe2 && label == MODS) { continue }
            let mine = got.iter().find(|g| g.label == label);
            // Today it's "Lab layouts" till it was opened once, and "Labyrinth" from then on.
            let lab = !s["entries"].as_array().unwrap().iter().any(|e| e["name"] == "Labyrinth");
            let got: Vec<Value> = mine.map_or(vec![], |g| g.entries.iter().filter(|e| !e.id.ends_with(":stricter") && !e.id.ends_with(":looser") && !(lab && e.name == "Labyrinth")).map(|e| row(&app, e)).collect());
            let want = s["entries"].as_array().unwrap();
            // Market's cards under Tools are its own crate's; there the search lists itself.
            if want.iter().any(|e| label == "Tools" && e["kind"] == "lookup") { continue }
            let want: Vec<Value> = want.iter().filter(|e| label != "Tools" || (e["name"] != "Search" && e["name"] != "Net worth")).map(today).collect();
            rows += want.len();
            check(&mut wrong, &format!("{q:?} {label}"), &got.into(), &want.into());
            check(&mut wrong, &format!("{q:?} {label} note"), &json!([mine.map(|m| m.capped), mine.and_then(|m| m.note.clone())]), &json!([mine.map(|_| s["capped"] == true), s["note"]]));
        }
        for g in got.iter().filter(|g| own(&g.label)) {
            let ours = |e: &Entry| e.id.ends_with(":stricter") || e.id.ends_with(":looser") || e.name == "Labyrinth";
            if !g.entries.iter().all(ours) && !l["found"].as_array().unwrap().iter().any(|s| s["label"] == *g.label) { wrong.push(format!("{q:?} {} isn't there today: {:?}", g.label, g.entries.iter().map(|e| &e.id).collect::<Vec<_>>())) }
        }
    }
    done(wrong, rows);
}
#[test]
fn poe1_rows() { rows_as_today("poe1") }
#[test]
fn poe2_rows() { rows_as_today("poe2") }

/// Today's own groups, folded and counted here.
fn folds_as_today(game: &str) {
    let app = App::new(game);
    let mut wrong = vec![];
    for l in &app.searches {
        let q = l["q"].as_str().unwrap();
        if woke_search::text::letters_of(q) < 2 { continue }
        let found: Vec<_> = l["found"].as_array().unwrap().iter().map(|s| woke_search::found::Section::new(s["label"].as_str().unwrap(), s["entries"].as_array().unwrap().iter().map(|e| {
            Entry { under: e["under"] == true, ..Entry::new(e["id"].as_str().unwrap(), e["name"].as_str().unwrap(), "", What::Card(Default::default())) }
        }).collect())).collect();
        let (shown, off) = shape(&Typed::new(q), &found, &Value::Null, &Default::default());
        assert!(off.is_empty());
        let got: Vec<Value> = shown.iter().map(|s| {
            let mut ids: Vec<String> = s.entries.iter().map(|e| e.id.clone()).collect();
            if s.hidden > 0 { ids.push(format!("more:{}", s.section.label)) }
            json!([s.section.label, ids])
        }).collect();
        let want: Vec<Value> = l["shown"].as_array().unwrap().iter().map(|s| json!([s[0], s[1]])).collect();
        check(&mut wrong, &format!("{q:?} shown"), &got.into(), &want.into());
        let got: Vec<Value> = chips(&found, &Value::Null, app.poe2).iter().map(|c| json!([format!("{:?}", c.0).to_lowercase(), c.1])).collect();
        check(&mut wrong, &format!("{q:?} chips"), &got.into(), &l["chips"]);
    }
    done(wrong, app.searches.len());
}
#[test]
fn poe1_folds() { folds_as_today("poe1") }
#[test]
fn poe2_folds() { folds_as_today("poe2") }
