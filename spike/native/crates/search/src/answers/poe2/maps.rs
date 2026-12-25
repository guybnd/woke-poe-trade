//! A map by its name or its boss's, what the unique maps do, and how far the
//! Atlas is: both with the maps the player ran, which Sessions logs.
use super::*;
use crate::text::{letters_of, plain, rank};
use std::collections::{BTreeMap, BTreeSet};
use woke_net::prices::units::ago_phrase;
use woke_search_rows::{Ran, Table, TableRow};

#[derive(Default, Deserialize)]
#[serde(default)]
struct Map { id: String, name: String, bosses: Vec<String>, rules: Vec<String>, rumour: String, flavour: String, unique: bool, tower: bool, /** The same map's other areas. */ alt: Vec<String> }
#[derive(Default, Deserialize)]
struct Maps { maps: Vec<Map> }
const SESSIONS: &str = "woke-session-analytics";
fn tier(area_level: i64) -> Option<i64> { Some(area_level - 64).filter(|t| (1..=16).contains(t)) }
/// This league's; logbooks are no maps.
fn mine<'a>(ran: &'a [Ran], cx: &'a Cx) -> impl Iterator<Item = &'a Ran> { ran.iter().filter(|r| (cx.league.is_empty() || r.league.as_deref() == Some(cx.league)) && !is_logbook(&r.area)) }
fn is_logbook(area: &str) -> bool {
    let a = area.to_lowercase();
    if a.starts_with("expeditionsubarea_") { return a.ends_with("boss") }
    a.starts_with("expedition") && !a.contains("hub") && !a.contains("town") && !a.ends_with("leagueboss")
}

pub fn look_up(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let q = typed.trim().to_lowercase();
    let n = letters_of(&q);
    if n < 3 { return vec![] }
    let (all, cx) = (w.kept(|w| w.json::<Maps>("poe2/maps.json")), &ask.cx);
    // Off: the cards say nothing of them.
    let ran = cx.ran.filter(|_| (cx.on)(SESSIONS));
    let runs = |m: &Map| ran.map(|r| mine(r, cx).filter(|r| r.area == m.id || m.alt.contains(&r.area)).collect::<Vec<_>>());
    let site = |url: String| Action::url("poe2db", url);
    if matches!(&*q, "unique maps" | "unique map" | "special maps") {
        let list: Vec<&Map> = all.maps.iter().filter(|m| m.unique).collect();
        let lines = |m: &Map| m.rules.iter().cloned().chain(runs(m).filter(|r| !r.is_empty()).map(|r| format!("Run {}× this league", r.len()))).collect();
        return vec![Card::new("poe2:maps:unique", "Maps", "Unique maps", format!("{} unique maps", list.len()), "fas fa-map-marked-alt").sections(list.iter().map(|m| Section::text(lines(m)).label(&m.name))).action(site("https://poe2db.tw/us/Waystones".into()))];
    }
    // Under five letters only a word's start: "ring" isn't Spring. A boss by the
    // start of its whole name, after the maps' own.
    let of = |m: &Map| rank(&m.name, &q).filter(|r| *r < 2 || n >= 5).or_else(|| (n >= 4 && m.bosses.iter().any(|b| rank(b, &q) == Some(0))).then_some(3));
    let mut hits: Vec<(u8, &Map)> = all.maps.iter().filter_map(|m| Some((of(m)?, m))).collect();
    hits.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| locale_cmp(&a.1.name, &b.1.name)));
    hits.into_iter().take(4).map(|(_, m)| {
        let mine = runs(m);
        let (kind, icon) = if m.unique { ("Unique map", "fas fa-map-marked-alt") } else if m.tower { ("Map, Precursor Tower", "fas fa-gopuram") } else { ("Map", "fas fa-map") };
        let about = if m.bosses.is_empty() { m.rules.first().cloned() } else { Some(m.bosses.join(", ")) };
        let count = mine.as_ref().map(|r| r.len()).filter(|n| *n > 0).map(|n| format!("run {n}×"));
        let mut c = Card::new(format!("poe2:map:{}", m.id), "Maps", &m.name, [Some(kind.to_string()), about, count].into_iter().flatten().collect::<Vec<_>>().join(" · "), icon).action(site(format!("https://poe2db.tw/us/{}", woke_net::js::encode_uri_component(&m.name.replace(' ', "_")))));
        let facts: Vec<Row> = m.bosses.iter().map(|b| Row::new("Boss").value(b)).chain(m.tower.then(|| Row::new("Precursor Tower").value("Yes"))).collect();
        if !facts.is_empty() { c = c.section(Section::rows(facts)) }
        if !m.rules.is_empty() { c = c.section(Section::text(m.rules.clone()).label("Rules")) }
        if !m.rumour.is_empty() { c = c.section(Section::line(&m.rumour).label("Island rumour")) }
        if let Some(r) = mine {
            let mut rows = vec![if r.is_empty() { Row::new("Runs").value("Not run yet").dim() } else { Row::new("Runs").value(r.len().to_string()) }];
            if let Some(t) = r.iter().filter_map(|r| tier(r.level)).max() { rows.push(Row::new("Highest tier").value(t.to_string())) }
            if let Some(at) = r.iter().map(|r| r.at).reduce(f64::max) { rows.push(Row::new("Last run").value(ago_phrase(Some(at), cx.now))) }
            c = c.section(Section::rows(rows).label("This league"));
        }
        if m.flavour.is_empty() { c } else { c.section(Section::line(&m.flavour)) }
    }).collect()
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Area { name: String, kind: String, tower: bool }
#[derive(Default, Deserialize)]
struct Areas { areas: HashMap<String, Area> }

/// "atlas progress": how many maps, towers and unique maps, and how high.
pub fn atlas(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let (q, cx) = (plain(typed), &ask.cx);
    // "tower" alone is a Tower Shield.
    if !(letters_of(&q) >= 4 && "atlas progress".starts_with(&*q)) && !matches!(&*q, "towers" | "precursor towers" | "my towers" | "tower progress") { return vec![] }
    let on = (cx.on)(SESSIONS);
    let card = |sub: String| Card::new("poe2:atlas", "Atlas", "Atlas progress", sub, "fas fa-map").actions(on.then(|| Action::tool("Open Sessions", SESSIONS)));
    let end = Section::line("From the maps Sessions logs. Citadels and the atlas layout aren't in the game log, so they aren't shown.");
    // Not read: that is no "nothing logged".
    let Some(ran) = cx.ran.or(if on { None } else { Some(&[]) }) else { return vec![card("From the maps Sessions logs".into()).section(Section::line("Sessions lists every map you ran.")).section(end)] };
    let areas = w.kept(|w| w.json::<Areas>("poe2/areas.json"));
    let (mut maps, mut names, mut towers, mut uniques, mut tiers, mut tower_runs, mut above) = (0, BTreeSet::new(), BTreeSet::new(), BTreeSet::new(), BTreeMap::<i64, usize>::new(), 0, 0);
    for r in mine(ran, cx) {
        // By its name now: a patch may have named it anew.
        let area = areas.areas.get(&r.area);
        maps += 1;
        names.insert(area.map_or(&*r.name, |a| &a.name));
        if let Some(a) = area.filter(|a| a.tower) { towers.insert(&*a.name); tower_runs += 1 }
        if let Some(a) = area.filter(|a| a.kind == "unique-map") { uniques.insert(&*a.name); }
        // The 1.0 league's castles are maps of no tier.
        if r.area.starts_with("Conquerors_") { continue }
        match tier(r.level) { Some(t) => *tiers.entry(t).or_default() += 1, None if r.level > 80 => above += 1, None => {} }
    }
    if maps == 0 {
        let place = if cx.league.is_empty() { String::new() } else { format!(" in {}", cx.league) };
        return vec![card("Nothing logged yet".into()).section(Section::line(format!("No maps logged{place} yet. Sessions logs each map you run from Client.txt{}; this fills in as you play.", if on { "" } else { ": switch it on in All tools" }))).section(end)];
    }
    let top = tiers.last_key_value().map(|t| *t.0);
    let league = if cx.league.is_empty() { String::new() } else { format!(" · {}", cx.league) };
    let mut c = card(format!("{maps} maps · top tier {} · {} towers{league}", if above > 0 { "16+".into() } else { top.map_or("—".into(), |t| t.to_string()) }, towers.len())).section(Section::rows(vec![
        Row::new("Maps run").value(maps.to_string()), Row::new("Different maps").value(names.len().to_string()),
        Row::new("Highest waystone").value(if above > 0 { "Above tier 16".into() } else { top.map_or("—".into(), |t| format!("Tier {t}")) }), Row::new("Precursor Towers run").value(format!("{tower_runs} ({} kinds)", towers.len())),
    ]));
    let rows: Vec<TableRow> = (above > 0).then(|| ("Level 81+".to_string(), above)).into_iter().chain(tiers.iter().rev().map(|t| (t.0.to_string(), *t.1))).map(|(t, n)| TableRow::new(vec![t.into(), n.to_string().into()])).collect();
    if !rows.is_empty() { c = c.section(Section::table(Table::new(&["Tier", "Maps"], rows)).label("Maps by tier")) }
    for (label, names) in [("Towers run", towers), ("Unique maps run", uniques)] { if !names.is_empty() { c = c.section(Section::line(names.into_iter().collect::<Vec<_>>().join(", ")).label(label)) } }
    vec![c.section(end)]
}
