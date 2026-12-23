//! Everything a player can do to the rows, against today's app: the menus, what
//! each line does and undoes, the presets, and many clicks in a row.
#![recursion_limit = "256"]
#[allow(dead_code)]
mod print;
#[allow(dead_code)]
mod saved;

use print::{Tally, differ, plain};
use serde_json::{Value, json};
use std::path::Path;
use woke_core::parser::item::ParsedItem;
use woke_core::{Game, GameData};
use woke_price::actions::rolls::{self, RollPreset};
use woke_price::actions::*;
use woke_price::filters::stat_filters::Env;

use woke_price::look::order::{AffixSide, Line, layout};
use woke_price::look::tiles;
use woke_price::tables::Tables;
use woke_price::trade::search_body;
use woke_price::*;

struct World { data: GameData, tables: Tables, tiers: Tiers }

/// One preset with its clicks so far.
struct Open<'g> { g: &'g World, item: &'g ParsedItem, preset: FilterPreset, edits: Edits }
impl<'g> Open<'g> {
    fn new(g: &'g World, item: &'g ParsedItem, all: &Presets, at: usize) -> Open<'g> {
        Open { g, item, preset: all.presets[at].clone(), edits: Edits::new(all) }
    }
    fn panel(&mut self) -> Panel<'_> {
        Panel::open(&self.g.data, &self.g.tables, Some(&self.g.tiers), self.item, &mut self.preset, &mut self.edits)
    }
    fn id(&self, at: usize) -> RowId { self.preset.stats[at].head().id }
    fn place(&self, id: RowId) -> Option<usize> { self.preset.stats.iter().position(|s| s.head().id == id) }
}

fn preset_name(p: Option<RollPreset>) -> &'static str {
    match p { None => "", Some(RollPreset::Any) => "low", Some(RollPreset::Near) => "current", Some(RollPreset::Top) => "high" }
}
fn preset_of(name: &Value) -> RollPreset {
    match name.as_str() { Some("low") => RollPreset::Any, Some("current") => RollPreset::Near, _ => RollPreset::Top }
}
fn word(s: &str) -> Value { if s.is_empty() { Value::Null } else { json!(s) } }

fn entries(menu: Vec<MenuItem>) -> Vec<Entry> {
    menu.into_iter().filter_map(|m| match m { MenuItem::Entry(e) => Some(e), _ => None }).collect()
}

/// What a row offers, before anything is clicked.
fn look(o: &mut Open, at: usize) -> Value {
    let (item, id) = (o.item, o.id(at));
    let env = Env::new(&o.g.data, &o.g.tables, item, 0);
    let p = o.panel();
    let f = p.row(id).expect("row");
    let mercenary = !f.families.is_empty();
    let ladder = p.ladder(f).map(|l| {
        let step = |s: &tiers::Step| json!({ "tier": s.tier, "min": s.min, "max": s.max, "level": s.level, "text": s.text });
        json!({ "steps": l.steps.iter().map(step).collect::<Vec<_>>(), "mine": l.mine, "source": l.source })
    });
    let menu: Vec<Value> = entries(p.menu(id)).iter()
        .map(|e| json!([e.label, word(&e.value), word(&e.note), e.checked]))
        .collect();
    plain(json!({
        "canSplit": p.can_split(f), "canExclude": can_exclude(f), "fracturedIds": fractured_copy(f),
        "topTier": scope::is_top_tier(&env, f), "tierBound": tier_bound(f), "ladder": ladder, "wheelTop": p.wheel_top(f),
        "pick": rolls::can_pick(f), "picked": preset_name(rolls::picked(f)), "raisedBy": scope::raised_by(f),
        // Today's menu is not opened on a mercenary's gem rows.
        "menu": if mercenary { vec![] } else { menu },
    }))
}
const LOOKS: [&str; 11] =
    ["canSplit", "canExclude", "fracturedIds", "topTier", "tierBound", "ladder", "wheelTop", "pick", "picked", "raisedBy", "menu"];

fn scope_of(o: &Open) -> Value {
    let (item, filters, stats) = (o.item, &o.preset.filters, &o.preset.stats[..]);
    let env = Env::new(&o.g.data, &o.g.tables, item, 0);
    let high = scope::high_roll(stats, item).map(|h| json!([h.pct, h.lines.iter().map(|id| o.place(*id)).collect::<Vec<_>>()]));
    plain(json!({
        "blankRare": scope::is_blank_rare(item, filters, stats), "ninjaFits": scope::ninja_fits(item, filters, stats),
        "skipsTop": scope::skips_top_mods(&env, stats), "highRoll": high,
        "magicClash": scope::magic_clash(stats), "normalClash": scope::normal_clash(stats),
        "rollPreset": preset_name(rolls::active(stats)), "canHigh": rolls::can_use_top(stats), "canRoll": rolls::can_use_presets(stats),
    }))
}

fn counts(o: &mut Open) -> Value {
    let l = layout(&o.g.data, o.item, &o.preset.stats, &o.edits.shown(false));
    let all = match o.panel().all_state() { AllState::None => "none", AllState::Mixed => "mixed", AllState::All => "all" };
    json!([l.ticked, l.counted, all])
}

/// The list as laid out: headings, rows, and the gold lines over them.
fn list_of(o: &mut Open) -> Value {
    let side = |s: AffixSide| match s { AffixSide::Prefix => "[prefix]", AffixSide::Suffix => "[suffix]", AffixSide::Both => "[both]" };
    let l = layout(&o.g.data, o.item, &o.preset.stats, &o.edits.shown(false));
    let rows: Vec<String> = l.lines.iter().map(|x| match x {
        Line::Separator => "---".into(),
        Line::Heading { side: s, .. } => side(*s).into(),
        Line::Row { at, .. } => at.to_string(),
    }).collect();
    let mut slots = json!({});
    for x in &l.lines {
        if let Line::Heading { side: s, slots: Some(n), .. } = x { slots[side(*s)] = json!([n.used, n.max, n.open]) }
    }
    let chips: Vec<Value> = l.chips.iter().map(|&i| {
        let f = o.preset.stats[i].head();
        let runes = if f.fold == Some(Fold::Rune) { runes::giving(&o.g.data, o.item, &f.stat_ref) } else { vec![] };
        json!([i, tiles::chip(f).kind, runes])
    }).collect();
    json!({ "counts": counts(o), "hidden": l.hidden, "rows": rows, "slots": slots, "chips": chips })
}
fn list_today(g: &Value) -> Value {
    let mut rows: Vec<String> = Vec::new();
    for r in g["rows"].as_array().into_iter().flatten() {
        if let Some(head) = r["head"].as_str() { rows.push(format!("[{head}]")); continue }
        if r["sep"] == true {
            let heads = rows.iter().rev().take_while(|l| l.starts_with('[')).count();
            rows.insert(rows.len() - heads, "---".into());
        }
        rows.push(r["i"].to_string());
    }
    let mut slots = json!({});
    for (side, s) in g["slots"].as_object().into_iter().flatten() { slots[format!("[{side}]")] = json!([s["used"], s["max"], s["open"]]) }
    let chips: Vec<Value> = g["chips"].as_array().into_iter().flatten().map(|c| {
        let at: u64 = c["filter"].as_str().and_then(|s| s.parse().ok()).unwrap_or(999);
        json!([at, c["kind"], if c["runes"].is_null() { json!([]) } else { c["runes"].clone() }])
    }).collect();
    json!({ "counts": g["counts"], "hidden": g["hidden"], "rows": rows, "slots": slots, "chips": chips })
}

/// Does one saved step; what it says besides the rows.
fn act(o: &mut Open, step: &[Value], again: bool) -> Result<Value, String> {
    let at = || step[1].as_u64().map_or(0, |n| n as usize);
    match step[0].as_str().unwrap_or("?") {
        "menu" => {
            let id = o.id(at());
            let lines = entries(o.panel().menu(id));
            let labels = || lines.iter().map(|e| e.label.as_str()).collect::<Vec<_>>().join(" | ");
            let line = lines.iter().find(|e| step[2] == e.label.as_str()).ok_or_else(|| format!("no such line in {}", labels()))?;
            o.panel().run(id, &line.action).map_err(|e| e.to_string())?;
        }
        "tick" => { let id = o.id(at()); o.panel().tick(id) }
        "tiers" => {
            let id = o.id(at());
            let tiers = o.panel().tiers_menu(id);
            let last = tiers.last().ok_or("no tiers")?;
            o.panel().run(id, &last.action).map_err(|e| e.to_string())?;
            return Ok(json!({ "tiers": tiers.iter().map(|t| json!([t.label, t.checked.then_some(true)])).collect::<Vec<_>>() }));
        }
        "roll" => {
            let id = o.id(at());
            if let Some(f) = o.panel().row_mut(id) { rolls::apply_one(f, preset_of(&step[2])) }
        }
        "all" => o.panel().toggle_all(),
        "rolls" => {
            for s in &mut o.preset.stats { if let FilterOrGroup::Row(f) = s && f.hidden.is_none() { f.disabled = false } }
            rolls::apply_all(&mut o.preset.stats, preset_of(&step[1]));
            return Ok(json!({ "active": preset_name(rolls::active(&o.preset.stats)) }));
        }
        "base" => {
            o.panel().toggle_base();
            if !again { return Ok(json!({ "on": o.panel().is_base_on() })) }
        }
        "value" => {
            let found = worth::estimate(&o.preset.stats, &worth::WorthInput { seed: &worth::DEFAULT_SEED, ..Default::default() });
            worth::apply(&mut o.preset.stats, &found);
            return Ok(plain(json!({ "worth": found.iter().map(|w| json!([w.stat_ref, w.share])).collect::<Vec<_>>() })));
        }
        "tile" => {
            let tiles = tiles::build(&o.g.data, o.item, &o.preset.stats).ok_or("no tiles")?;
            let row = tiles.cells().find(|c| step[1] == c.key).and_then(|c| c.row).ok_or("no such tile")?;
            let id = o.id(row);
            o.panel().click_tile(id);
        }
        "chip" => {
            let l = layout(&o.g.data, o.item, &o.preset.stats, &o.edits.shown(false));
            let id = o.id(*l.chips.get(at()).ok_or("no such chip")?);
            o.panel().click_chip(id, Keys { ctrl: step[2] == "ctrl", alt: step[2] == "alt" });
        }
        "end" => {}
        other => return Err(format!("unknown step {other}")),
    }
    Ok(json!({}))
}

fn undoes(before: &Value, now: &Value) -> bool {
    let undo = match before[2].as_str().unwrap_or("") {
        l @ ("Exclude it" | "Fractured only") => l,
        "Change to pseudo" => "Back to the fractured mod",
        "Remove from item" => "Put back on the item",
        l if l.starts_with("Split") || l.starts_with("Show") => "Fold back into the total",
        _ => return false,
    };
    now[2] == undo
}

fn compare(game: Game, name: &str) {
    let native = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("goldens").is_dir()).expect("spike folder").to_path_buf();
    let public = native.join("../../renderer/public");
    let g = World {
        data: GameData::load(&public, game).expect("game data"),
        tables: Tables::load(&public.join("data"), game).expect("tables"),
        tiers: Tiers::load(&public.join("data"), game).expect("tiers"),
    };
    let only = std::env::var("WOKE_ONLY").ok();
    let (mut looks, mut lists, mut scopes, mut steps, mut bodies) =
        (Tally::default(), Tally::default(), Tally::default(), Tally::default(), Tally::default());
    for golden in saved::lines(&native.join(format!("goldens/price/{name}.ndjson.gz"))) {
        let id = golden["id"].as_str().unwrap_or("?");
        if only.as_ref().is_some_and(|o| !id.contains(o.as_str())) { continue }
        let Some(panels) = golden["panels"].as_object() else { continue };
        let item = saved::read(&g.data, &golden).expect("today's app reads this item");
        let all = create_presets(&g.data, &g.tables, &item, &Options::new("Standard")).expect("presets");
        let ids: Vec<RowId> = all.presets.iter().flat_map(|p| rows(&p.stats)).map(|f| f.id).collect();
        assert_eq!(ids.iter().collect::<std::collections::HashSet<_>>().len(), ids.len(), "{id}: two rows with one id");
        for (preset, panel) in panels {
            let at = all.presets.iter().position(|p| p.id == preset).expect("preset");
            let start = &golden["leagues"][0]["presets"].as_array().and_then(|p| p.iter().find(|p| p["id"] == *preset)).expect("golden preset");
            let name = format!("{id} {preset}");
            let mut o = Open::new(&g, &item, &all, at);
            for (i, today) in panel["looks"].as_array().into_iter().flatten().enumerate().filter(|(_, l)| !l.is_null()) {
                let (mine, mut found) = (look(&mut o, i), Vec::new());
                for key in LOOKS { differ(key, &mine[key], &today[key], &mut found) }
                looks.check(&format!("{name} #{i} {}", start["stats"][i]["text"]), found);
            }
            let mut found = Vec::new();
            differ("list", &list_of(&mut o), &list_today(&panel["list"]), &mut found);
            lists.check(&name, found);
            let mut found = Vec::new();
            differ("scope", &scope_of(&o), &panel["scope"], &mut found);
            scopes.check(&name, found);

            let actions = panel["actions"].as_array().map_or(&[][..], |a| a);
            // The many clicks in a row are after everything on a fresh panel.
            let fresh = |a: &Value| !matches!(a["do"][0].as_str(), Some("menu" | "tick" | "end" | "roll" | "tiers"));
            let sequence = actions.iter().rposition(fresh).map_or(0, |i| i + 1);
            let mut again = false;
            for (k, a) in actions.iter().enumerate() {
                let step = &a["do"];
                let same = k > 0 && match step[0].as_str() {
                    _ if k >= sequence => k > sequence,
                    Some("menu") => !again && actions[k - 1]["do"][0] == "menu" && actions[k - 1]["do"][1] == step[1] && undoes(&actions[k - 1]["do"], step),
                    Some("all" | "base") => actions[k - 1]["do"] == *step,
                    Some("chip") => !again && actions[k - 1]["do"] == *step,
                    _ => false,
                };
                if !same { o = Open::new(&g, &item, &all, at) }
                again = same;
                let mut found = Vec::new();
                match act(&mut o, step.as_array().expect("step"), again) {
                    Err(e) => found.push((format!("{} fails", step[0]), e)),
                    Ok(said) => for (key, mine) in said.as_object().into_iter().flatten() { differ(key, mine, &a[key.as_str()], &mut found) },
                }
                let rows: Vec<Value> = a["rows"].as_array().into_iter().flatten()
                    .map(|r| r.as_u64().map_or_else(|| r.clone(), |n| start["stats"][n as usize].clone()))
                    .collect();
                differ("rows", &print::rows(&o.preset.stats), &json!(rows), &mut found);
                let filters = if a["filters"].is_null() { &start["filters"] } else { &a["filters"] };
                differ("filters", &print::filters(&o.preset.filters), filters, &mut found);
                differ("counts", &counts(&mut o), &a["n"], &mut found);
                if !a["list"].is_null() { differ("list", &list_of(&mut o), &list_today(&a["list"]), &mut found) }
                if !a["scope"].is_null() { differ("scope", &scope_of(&o), &a["scope"], &mut found) }
                let label = format!("{name} step {k} {step}");
                let found = found.into_iter().map(|(p, t)| (format!("{} {p}", step[0].as_str().unwrap_or("?")), t)).collect();
                steps.check(&label, found);
                if !a["body"].is_null() {
                    let mut found = Vec::new();
                    match search_body(&g.data, &o.preset.filters, &o.preset.stats) {
                        Ok(mine) => differ("body", &mine, &a["body"], &mut found),
                        Err(_) if a["body"]["throws"] == true => {}
                        Err(e) => found.push(("throws".into(), e.to_string())),
                    }
                    bodies.check(&label, found);
                }
            }
        }
    }
    looks.show(&format!("{name} rows' menus, tiers and marks"));
    lists.show(&format!("{name} lists"));
    scopes.show(&format!("{name} search scopes"));
    steps.show(&format!("{name} actions"));
    bodies.show(&format!("{name} search bodies after actions"));
    assert!([&looks, &lists, &scopes, &steps, &bodies].iter().all(|t| t.not == 0), "{name} differs from today's app");
    assert!(only.is_some() || steps.equal > 10_000, "too few actions compared");
}

#[test]
fn poe1_actions_as_today() { compare(Game::Poe1, "price-poe1") }
#[test]
fn poe2_actions_as_today() { compare(Game::Poe2, "price-poe2") }

/// Another preset opened and closed again: its splits are gone, its rows as they were.
#[test]
fn leaving_folds_every_split() {
    let native = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("goldens").is_dir()).expect("spike folder").to_path_buf();
    let public = native.join("../../renderer/public");
    let g = World {
        data: GameData::load(&public, Game::Poe2).expect("game data"),
        tables: Tables::load(&public.join("data"), Game::Poe2).expect("tables"),
        tiers: Tiers::load(&public.join("data"), Game::Poe2).expect("tiers"),
    };
    let mut split = 0;
    for golden in saved::lines(&native.join("goldens/price/price-poe2.ndjson.gz")) {
        let item = saved::read(&g.data, &golden).expect("today's app reads this item");
        let all = create_presets(&g.data, &g.tables, &item, &Options::new("Standard")).expect("presets");
        for at in 0..all.presets.len() {
            let mut o = Open::new(&g, &item, &all, at);
            let before = print::rows(&o.preset.stats);
            let ids: Vec<RowId> = rows(&o.preset.stats).map(|f| f.id).collect();
            let mut p = o.panel();
            for id in ids {
                if p.row(id).is_some_and(|f| p.can_split(f)) && p.toggle_split(id).expect("split") { split += 1 }
            }
            p.leave();
            assert_eq!(print::rows(&o.preset.stats), before, "{}", golden["id"]);
        }
    }
    assert!(split > 20, "only {split} splits tried");
}
