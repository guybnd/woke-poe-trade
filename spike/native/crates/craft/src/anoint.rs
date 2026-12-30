//! Anointing an amulet: pick a notable, see the three oils (PoE 1) or Distilled
//! Emotions (PoE 2) it takes, and put "Allocates <notable>" on the card.
use crate::Str;
use crate::item::CraftItem;
use crate::text::re;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashSet;
use std::path::Path;
use woke_base::names::by_name;
use woke_core::data::{Stat, StatOrGroup};
use woke_core::{Game, GameData};
use woke_price::filters::pick_list::stat_lines;
use woke_price::filters::pseudo::small::oils_of;

/// A notable, what it gives, and the three oils or emotions it takes.
#[derive(Clone, Debug, PartialEq)]
pub struct Recipe { pub name: Str, pub stats: Vec<String>, pub oils: Vec<Str> }

/// Every notable or keystone an amulet can be anointed with, once with each recipe.
pub fn recipes(root: &Path, data: &GameData) -> Result<Vec<Recipe>, String> {
    let read = |name: &str| std::fs::read(root.join("data").join(name)).map_err(|e| format!("{name}: {e}"));
    fn json<T: for<'de> Deserialize<'de>>(name: &str, text: &[u8]) -> Result<T, String> { serde_json::from_slice(text).map_err(|e| format!("{name}: {e}")) }
    let all: Vec<(String, Vec<String>, Vec<Str>)> = if data.game == Game::Poe2 {
        #[derive(Default, Deserialize)]
        #[serde(default)]
        struct Node { kind: String, name: String, stats: Vec<String>, asc: Option<String>, recipe: Vec<Str> }
        #[derive(Deserialize)]
        struct File { nodes: Vec<Node> }
        const NAME: &str = "poe2/passive-tree.json";
        let file: File = json(NAME, &read(NAME)?)?;
        file.nodes.into_iter().filter(|n| n.asc.is_none() && matches!(&*n.kind, "notable" | "keystone")).map(|n| (n.name, n.stats, n.recipe)).collect()
    } else {
        #[derive(Deserialize)]
        struct File { nodes: Vec<Vec<Value>> }
        const NAME: &str = "tree/passive-tree.json";
        let file: File = json(NAME, &read(NAME)?)?;
        // [id, x, y, kind, name, stats, ..]
        file.nodes.iter().filter(|n| matches!(n.get(3).and_then(Value::as_str), Some("notable" | "key"))).filter_map(|n| {
            let name = n.get(4)?.as_str()?.trim();
            Some((name.to_owned(), n.get(5).and_then(|s| Vec::deserialize(s).ok()).unwrap_or_default(), oils(data, name).unwrap_or_default()))
        }).collect()
    };
    let mut seen = HashSet::new();
    Ok(all.into_iter().filter(|(name, _, oils)| !name.trim().is_empty() && oils.len() == 3 && seen.insert((name.trim().to_owned(), oils.clone())))
        .map(|(name, stats, oils)| Recipe { name: name.trim().into(), stats: stats.iter().flat_map(|s| stat_lines(s)).collect(), oils }).collect())
}
/// The oils of a notable's enchant.
fn oils(data: &GameData, name: &str) -> Option<Vec<Str>> {
    let said = format!("Allocates {name}");
    let recipe = |s: &Stat| s.anointments.as_ref()?.first().map(|a| a.oils.clone());
    let found = match data.stat_by_ref(&said)? { StatOrGroup::Stat(s) => recipe(&s), StatOrGroup::Group(g) => g.stats.iter().find(|s| s.ref_ == said).and_then(recipe) }?;
    Some(oils_of(&found)?.into_iter().map(Str::from).collect())
}

/// Only amulets take one (PoE 1 talismans are amulets too).
pub fn takes_anoint(class: &str) -> bool { matches!(class, "Amulet" | "Amulets") }

/// The notables a copy's anoint allocates: "Allocates X (enchant)", or an advanced copy's bare
/// line under "{ Enhancement }". One elsewhere is a mod (Megalomaniac, Forbidden Flame).
pub fn anoint_lines(text: &str) -> Vec<String> {
    let mut out = vec![];
    for section in text.split("\n--------\n") {
        let enhancement = re!(r"(?m)^\{ Enhancement\b").is_match(section);
        for l in section.split('\n').filter_map(|l| l.strip_prefix("Allocates ")) {
            let bare = l.strip_suffix(" (enchant)");
            if bare.is_some() || enhancement { out.push(bare.unwrap_or(l).trim().to_owned()) }
        }
    }
    out
}

fn plain(s: &str) -> String {
    let s: String = s.to_lowercase().chars().map(|c| if c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '%' | '+') { c } else { ' ' }).collect();
    s.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}
/// The notables a search finds: name starts first, then name words, then what they do.
pub fn find_anoints<'a>(list: &'a [Recipe], query: &str, limit: usize) -> Vec<&'a Recipe> {
    let q = plain(query);
    if q.is_empty() { return vec![] }
    let all = |text: &str| q.split(' ').all(|w| text.contains(w));
    let mut found: Vec<(u8, &Recipe)> = list.iter().filter_map(|r| {
        let name = plain(&r.name);
        if name.starts_with(&q) { return Some((0, r)) }
        if all(&name) { return Some((1, r)) }
        all(&format!("{name} {} {}", plain(&r.stats.join(" ")), plain(&r.oils.join(" ")))).then_some((2, r))
    }).collect();
    found.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| by_name(&a.1.name, &b.1.name)));
    found.into_iter().take(limit).map(|x| x.1).collect()
}
/// Why the item can't take one now.
pub fn refusal(item: &CraftItem) -> Option<&'static str> {
    if !takes_anoint(&item.class) { return Some("Only amulets take an anoint.") }
    if item.sanctified { return Some("The amulet is sanctified: it can't be anointed.") }
    // PoE 1 talismans are always corrupted, and still take one.
    if item.corrupted && !(item.game == Game::Poe1 && item.base.ends_with("Talisman")) { return Some("The amulet is corrupted: it can't be anointed.") }
    if item.mirrored { return Some("The amulet is mirrored: it can't be changed.") }
    None
}
