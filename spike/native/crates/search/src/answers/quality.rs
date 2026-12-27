//! "quality ring", "catalyst life": what gives quality to that gear or
//! enhances that kind of mod, priced.
use super::*;
use crate::answers::classes::{CLASSES, asked};
use crate::text::plain;
use serde::Deserialize;
use woke_search_rows::Row;

#[derive(Deserialize)]
struct Gives { name: String, /** "Life modifiers", "an armour". */ does: String, on: Vec<String> }
struct All(Vec<Gives>);

const ARMOUR: [&str; 7] = ["Helmet", "Body Armour", "Gloves", "Boots", "Shield", "Buckler", "Focus"];
/// "a ring or amulet", "an armour", as classes.
fn classes_in(text: &str) -> Vec<String> {
    let t = text.to_lowercase();
    let has = |w: &str| t.split(|c: char| !c.is_alphanumeric()).any(|x| x == w);
    let weapons = || CLASSES[CLASSES.len() - 1].classes.iter().filter(|c| !["Wand", "Sceptre", "Staff"].contains(c));
    let mut out: Vec<&str> = vec![];
    if t.contains("ring or amulet") { out.extend(["Ring", "Amulet"]) }
    if has("jewel") { out.push("Jewel") }
    if has("armour") { out.extend(ARMOUR) }
    if t.contains("martial weapon") { out.extend(weapons()) }
    if t.contains("wand, staff or sceptre") { out.extend(["Wand", "Staff", "Sceptre"]) }
    if has("flask") { out.extend(["Flask", "Charm"]) }
    if t.contains("skill gem") { out.push("Gem") }
    out.into_iter().map(String::from).collect()
}
/// PoE 2's, from the items' own text.
fn read2(w: &World) -> Vec<Gives> {
    #[derive(Deserialize, Default)]
    struct Texts { #[serde(default)] stackables: serde_json::Map<String, serde_json::Value> }
    let all: Texts = w.json("poe2/item-text.json");
    all.stackables.into_iter().filter_map(|(name, t)| {
        let text = t["text"].as_str().unwrap_or("");
        let (does, on) = if let Some(m) = re!(r"^Adds quality that enhances (.+?) modifiers on (.+?)(?: Replaces|$)").captures(text) { (format!("{} modifiers", &m[1]), classes_in(&m[2])) }
            else {
                let m = re!(r"^Improves the quality of (.+?)(?:, exceeding|$)").captures(text).filter(|_| !name.starts_with("Vaal "))?;
                let what = m[1].strip_prefix("an ").or(m[1].strip_prefix("a ")).unwrap_or(&m[1]);
                (format!("{what} quality"), classes_in(&m[1]))
            };
        (!on.is_empty()).then_some(Gives { name, does, on })
    }).collect()
}

pub fn look_up(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let cx = &ask.cx;
    let q = plain(typed);
    let Some(m) = re!(r"^(?:(?:quality|catalysts?)(?: (?:for|on|of))? (.+)|(.+) (?:quality|catalysts?)|quality currency|catalysts)$").captures(&q) else { return vec![] };
    let word = m.get(1).or(m.get(2)).map_or("", |m| m.as_str().trim());
    let all = w.kept(|w| All(if w.poe2 { read2(w) } else { table(false, "quality") }));
    let (hits, title): (Vec<&Gives>, String) = if word.is_empty() { (all.0.iter().collect(), "Quality currency".into()) } else {
        let class = asked(word, cx.poe2).class;
        if let Some(c) = class { (all.0.iter().filter(|g| g.on.iter().any(|o| c.has(o))).collect(), format!("Quality for {}", c.label.to_lowercase())) }
        else if ["gem", "gems", "skill gem", "skill gems"].contains(&word) { (all.0.iter().filter(|g| g.on.iter().any(|o| o == "Gem")).collect(), "Quality for gems".into()) }
        else {
            // A kind of mod, in part or in full: "life", "attributes", "ele". One letter is still being typed.
            let kind = re!(r" (?:modifiers?|mods?)$").replace(word, "");
            if kind.chars().count() < 2 { return vec![] }
            let hits: Vec<&Gives> = all.0.iter().filter(|g| {
                let does = format!(" {}", g.does.to_lowercase().trim_end_matches(" modifiers"));
                [&*kind, kind.strip_suffix('s').unwrap_or(&kind)].iter().any(|k| does.contains(&format!(" {k}")))
            }).collect();
            let title = format!("{} for {kind}", if hits.iter().all(|g| g.name.ends_with(" Catalyst")) { "Catalysts" } else { "Quality" });
            (hits, title)
        }
    };
    if hits.is_empty() { return vec![] }
    let rows = hits.iter().map(|g| Row::new(&g.name).item(&g.name).chaos(cx.price(&g.name)).bulk().note(&g.does)).collect();
    vec![Card::new(format!("quality:{title}"), "Answer", title, format!("{} · priced", hits.len()), "fas fa-hammer").section(Section::rows(rows))]
}
