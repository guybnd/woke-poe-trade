//! Anointing an amulet: pick a notable, see the three oils (PoE 1) or Distilled
//! Emotions (PoE 2) it takes, and put "Allocates <notable>" on the card.
use crate::Str;
use crate::item::CraftItem;
use crate::text::re;
use woke_base::names::by_name;
use woke_core::Game;

/// A notable, what it gives, and the three oils or emotions it takes.
#[derive(Clone, Debug, PartialEq)]
pub struct Recipe { pub name: Str, pub stats: Vec<String>, pub oils: Vec<Str> }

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
    // PoE 1 talismans are always corrupted, and still take one.
    if item.corrupted && !(item.game == Game::Poe1 && item.base.ends_with("Talisman")) { return Some("The amulet is corrupted: it can't be anointed.") }
    if item.mirrored { return Some("The amulet is mirrored: it can't be changed.") }
    None
}
