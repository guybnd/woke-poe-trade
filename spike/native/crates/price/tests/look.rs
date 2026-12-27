//! Every row's look and every list's layout against today's app, from the
//! goldens' own rows.
use woke_price as price;
mod saved;
mod as_today;

use price::*;
use price::look::kind::{self, Section};
use price::look::order::{self, AffixSide, Line, Shown};
use price::look::text::{self, Part};
use price::look::tiles;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;
use woke_core::{Game, GameData};

fn side(s: AffixSide) -> &'static str {
    match s { AffixSide::Prefix => "prefix", AffixSide::Suffix => "suffix", AffixSide::Both => "both" }
}
fn lower(v: impl std::fmt::Debug) -> String { format!("{v:?}").to_lowercase() }
/// Whole numbers read the same whether saved as 3 or 3.0.
fn n(v: f64) -> Value { if v.fract() == 0. { json!(v as i64) } else { json!(v) } }

/// Leaves out what the goldens do: false, null and empty lists.
fn put(out: &mut Value, key: &str, v: Value) {
    if !(v.is_null() || v == json!(false) || v == json!([])) { out[key] = v }
}

fn parts_seen(v: &Value) -> Vec<Value> {
    let mut out = vec![];
    for p in v.as_array().map_or(&[][..], |a| a) {
        if p[1] != "text" { out.push(json!([p[0], p[1]])); continue }
        for w in p[2].as_array().map_or(&[][..], |a| a) {
            if w.is_array() { out.push(w.clone()) } else if w != "" && !w.is_null() { out.push(json!([w, "text"])) }
        }
    }
    // Today's app paints the verb of "Skills Fire an additional Projectile" like the damage.
    if let Some(i) = out.windows(3).position(|w| w[1] == json!(["Fire", "fire"]) && w[2][1] == "text" && text::fires(w[2][0].as_str().unwrap_or_default())) {
        let whole: String = out.drain(i..i + 3).filter_map(|p| p[0].as_str().map(String::from)).collect();
        out.insert(i, json!([whole, "text"]));
    }
    out
}
fn parts_mine(parts: &[(String, Part)]) -> Vec<Value> {
    parts.iter().filter(|p| !p.0.is_empty()).map(|(t, p)| json!([t, match p {
        Part::Plain => "text".into(),
        Part::Roll => "roll".into(),
        Part::Range => "range".into(),
        Part::Word(text::Word::EnergyShield) => "es".into(),
        Part::Word(w) => lower(w),
    }])).collect()
}

struct Tally { rows: usize, lists: usize, kept: usize, skipped: usize, wrong: BTreeMap<String, (usize, Vec<String>)> }
impl Tally {
    fn check(&mut self, what: &str, at: &str, mine: Value, today: Value) {
        if mine == today { return }
        let w = self.wrong.entry(what.into()).or_default();
        w.0 += 1;
        if w.1.len() < 4 { w.1.push(format!("{at}\n      mine  {mine}\n      today {today}")) }
    }
}

fn row(t: &mut Tally, at: &str, f: &StatFilter, item: &woke_core::ParsedItem, poe2: bool, g: &Value) {
    t.rows += 1;
    let l = kind::look(f);
    let mut look = json!({ "kind": lower(l.kind), "label": l.label });
    put(&mut look, "icon", json!(l.icon.map(|i| format!("/images/{i}"))));
    put(&mut look, "corrupted", json!(l.corrupted));
    t.check("look", at, look, g["look"].clone());
    t.check("section", at, json!(lower(kind::section(f))), g["section"].clone());
    let tier = kind::tier(f);
    t.check("tier", at, json!(tier), g["tier"].clone());
    t.check("top tier", at, json!(kind::is_top_tier(&tier)), json!(g["top"] == true));
    let mark = kind::eldritch_mark(f).map_or(Value::Null, |m| json!({ "source": lower(m.source), "rank": m.rank, "label": m.label }));
    t.check("eldritch", at, mark, g["eldritch"].clone());
    t.check("side", at, json!(order::side_of(f).map(side)), g["side"].clone());
    t.check("label", at, json!(text::row_text(f)), g["label"].clone());
    let ranges = text::line_ranges(f, item);
    let top = ranges.as_ref().map_or(Value::Null, |r| json!([if r.top { json!(true) } else { Value::Null }, n(text::unique_roll_pct(f, item).unwrap_or(-1.))]));
    t.check("unique roll", at, top, g["lineTop"].clone());
    let line = text::line(&f.text, f.roll.as_ref().map(|r| r.value), text::roll_pair(f), ranges.as_ref(), poe2);
    t.check("text", at, json!(parts_mine(&line)), json!(parts_seen(&g["parts"])));
}

/// The gold lines as the panel draws them: above a row, or above the headings over it.
fn lines_seen(v: &Value) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for r in v.as_array().map_or(&[][..], |a| a) {
        if let Some(head) = r["head"].as_str() { out.push(format!("[{head}]")); continue }
        if r["sep"] == true {
            let heads = out.iter().rev().take_while(|l| l.starts_with('[')).count();
            out.insert(out.len() - heads, "---".into());
        }
        out.push(r["i"].as_u64().unwrap_or(0).to_string());
    }
    out
}

fn colour(c: &tiles::Cell) -> String {
    use tiles::Paint::*;
    let one = |p: tiles::Paint| match p {
        Plain => "", Phys | Armour => "#c9c4ba", Fire => "#e0613f", Cold => "#5f9fe0", Lightning => "#e8c94c",
        Ele => "linear-gradient(90deg, #e0613f, #e8c94c)", Chaos => "#c06ad8", Evasion => "#6fbf73", EnergyShield => "#7fb0e8", Ward => "#d9a35f",
    };
    match &c.paint[..] {
        [p] => one(*p).into(),
        many => format!("linear-gradient(90deg, {})", many.iter().map(|p| one(*p)).collect::<Vec<_>>().join(", ")),
    }
}

fn cell(c: &tiles::Cell) -> Value {
    let mut v = json!({ "key": c.key, "label": c.label, "name": c.name, "text": c.text, "color": colour(c) });
    // To 12 places: the last bits differ with the order of the sums.
    put(&mut v, "fill", json!(c.fill.map(|f| format!("{f:.12}"))));
    put(&mut v, "filter", json!(c.row.map(|r| r.to_string())));
    put(&mut v, "fixed", json!(c.fixed));
    if let Some(r) = &c.range {
        v["min"] = json!(r.min);
        v["max"] = json!(r.max);
        v["maxNote"] = json!(r.note);
        put(&mut v, "atMax", json!(r.at_max));
    }
    v
}

fn list(t: &mut Tally, at: &str, data: &GameData, item: &woke_core::ParsedItem, stats: &[FilterOrGroup], g: &Value) {
    t.lists += 1;
    let (folded, kept) = as_today::fold_ticked(data, item, stats, &Shown::default());
    t.kept += kept;
    let stats = &folded[..];
    let l = order::layout(data, item, stats, &Shown::default());
    t.check("hidden count", at, json!(l.hidden), if g["hidden"].is_null() { json!(0) } else { g["hidden"].clone() });
    let mine: Vec<String> = l.lines.iter().map(|x| match x {
        Line::Separator => "---".into(),
        Line::Heading { side: s, .. } => format!("[{}]", side(*s)),
        Line::Row { at, .. } => at.to_string(),
    }).collect();
    t.check("rows", at, json!(mine), json!(lines_seen(&g["rows"])));
    let mut slots = Value::Null;
    for x in &l.lines {
        if let Line::Heading { side: s, slots: Some(n), .. } = x { slots[side(*s)] = json!({ "used": n.used, "max": n.max, "open": n.open }) }
    }
    t.check("slots", at, slots, g["slots"].clone());
    let chips: Vec<Value> = l.chips.iter().map(|&i| {
        let c = tiles::chip(stats[i].head());
        let mut v = json!({ "kind": c.kind, "num": c.num, "full": c.full, "filter": i.to_string() });
        put(&mut v, "itemTip", json!(c.item_tip));
        v
    }).collect();
    let mut seen = g["chips"].as_array().cloned().unwrap_or_default();
    for c in &mut seen { if let Some(o) = c.as_object_mut() { o.remove("key"); o.remove("runes"); } }
    t.check("chips", at, json!(chips), json!(seen));

    let h = &g["header"];
    let mut today: BTreeMap<String, Value> = BTreeMap::new();
    for c in ["bigs", "chips", "legend"].iter().flat_map(|k| h[*k].as_array().into_iter().flatten()) {
        let mut c = c.clone();
        if let Some(f) = c["fill"].as_f64() { c["fill"] = json!(format!("{f:.12}")) }
        today.insert(c["key"].as_str().unwrap_or_default().into(), c);
    }
    let groups: Vec<Vec<&str>> = l.tiles.iter().flat_map(|t| &t.groups).map(|g| g.iter().map(|c| c.key).collect()).collect();
    t.check("tile order", at, json!(groups), if h["tiles"].is_null() { json!([]) } else { h["tiles"].clone() });
    for c in l.tiles.iter().flat_map(|t| t.cells()) {
        t.check("tile", at, cell(c), today.remove(c.key).unwrap_or(Value::Null));
    }
    t.check("tiles missing", at, json!(today.keys().collect::<Vec<_>>()), json!([]));
}

fn compare(game: Game, name: &str) {
    let native = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("goldens").is_dir()).expect("spike folder").to_path_buf();
    let data = GameData::load(&native.join("../../renderer/public"), game).expect("game data");
    let mut t = Tally { rows: 0, lists: 0, kept: 0, skipped: 0, wrong: BTreeMap::new() };
    for g in saved::lines(&native.join(format!("goldens/price/{name}.ndjson.gz"))) {
        let Some(panels) = g["panels"].as_object() else { continue };
        let item = saved::read(&data, &g);
        for (id, panel) in panels {
            let at = format!("{} {id}", g["id"].as_str().unwrap_or("?"));
            let preset = g["leagues"][0]["presets"].as_array().and_then(|p| p.iter().find(|p| p["id"] == *id));
            let Some((item, stats)) = item.as_ref().zip(preset).and_then(|(i, p)| Some((i, saved::rows(&data, i, &p["stats"])?))) else {
                t.skipped += 1;
                if std::env::var_os("SKIPPED").is_some() { println!("skipped {at}") }
                continue;
            };
            for (i, s) in stats.iter().enumerate() {
                if let FilterOrGroup::Row(f) = s {
                    row(&mut t, &format!("{at} #{i} {:?}", f.text), f, item, data.is_poe2(), &panel["looks"][i]);
                }
            }
            list(&mut t, &at, &data, item, &stats, &panel["list"]);
        }
    }
    println!("{name}: {} rows, {} lists, {} lists skipped", t.rows, t.lists, t.skipped);
    for (what, (count, some)) in &t.wrong {
        println!("  {what}: {count} differ");
        for s in some { println!("    {s}") }
    }
    assert!(t.wrong.is_empty(), "{name} differs from today's app");
    assert!(t.lists > 100 && t.skipped == 0, "too few lists compared");
    println!("{name}: {} ticked lines today's app folds away", t.kept);
}

#[test]
fn poe1_rows_look_as_today() { compare(Game::Poe1, "price-poe1") }
#[test]
fn poe2_rows_look_as_today() { compare(Game::Poe2, "price-poe2") }
#[test]
fn sections_are_in_tooltip_order() { assert!(Section::Property < Section::Enchant && Section::Implicit < Section::Explicit) }
