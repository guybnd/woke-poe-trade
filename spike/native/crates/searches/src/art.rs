//! The picture of what a search asks for: from its link, else from its name.
use crate::link;
use crate::saved::{Saved, Search};
use regex::Regex;
use std::sync::LazyLock;
use woke_core::{GameData, Namespace};
use woke_tree::paths;

/// The pictures a folder can have.
pub const FOLDER_ICONS: [&str; 24] = [
    "item:Chaos Orb", "item:Divine Orb", "item:Exalted Orb", "item:Mirror of Kalandra", "item:Orb of Alchemy", "item:Orb of Fusing", "item:Jeweller's Orb", "item:Chromatic Orb",
    "item:Vaal Orb", "item:Gemcutter's Prism", "item:Orb of Annulment", "item:Cartographer's Chisel", "mechanic:map", "mechanic:essence", "mechanic:delve", "mechanic:expedition",
    "mechanic:delirium", "mechanic:blight", "mechanic:harvest", "mechanic:legion", "mechanic:breach", "mechanic:heist", "mechanic:sanctum", "mechanic:stash",
];

fn icon(data: &GameData, ns: Namespace, name: &str) -> Option<String> {
    data.items_by_ref(ns, name)?.first().map(|i| i.icon.clone()).filter(|i| !i.is_empty() && i != "%NOT_FOUND%")
}
fn by_link(url: &str, data: &GameData) -> Option<String> {
    let w = link::wanted(url)?;
    let some = |s: &str| !s.is_empty();
    Some(w.name.as_str()).filter(|n| some(n)).and_then(|n| icon(data, Namespace::Unique, n))
        .or_else(|| Some(w.base.as_str()).filter(|n| some(n)).and_then(|n| icon(data, Namespace::Item, n).or_else(|| icon(data, Namespace::Gem, n))))
}
/// "Two-Toned Boots: Fire Resistance", "Mageblood live snipe", "Spark 21/20": up to a colon or
/// dash, then shorter from its end, four words at most.
fn by_words(name: &str, data: &GameData) -> Option<String> {
    static END: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[:(\x{2013}\x{2014}]| - ").unwrap());
    let head = END.splitn(name, 2).next()?.replace(',', "");
    let words: Vec<&str> = head.split_whitespace().collect();
    (words.len().saturating_sub(4).max(1)..=words.len()).rev().find_map(|n| {
        let part = words[..n].join(" ");
        [Namespace::Unique, Namespace::Item, Namespace::Gem].into_iter().find_map(|ns| icon(data, ns, &part))
    })
}
/// Looks through names: a window keeps the answer.
pub fn of(name: &str, url: &str, data: &GameData) -> Option<String> { by_link(url, data).or_else(|| by_words(name, data)) }

/// The unique it asks for by name: its tooltip is the row's.
pub fn item(url: &str) -> Option<String> { link::wanted(url).filter(|w| w.plain && !w.name.is_empty()).map(|w| w.name) }

#[derive(Clone, Debug, PartialEq)]
pub struct Picture { pub src: String, /** Its folder's, drawn faint. */ pub faint: bool }
pub fn of_row(s: &Search, all: &Saved, data: &GameData) -> Option<Picture> {
    of(&s.name, &s.url, data).map(|src| Picture { src, faint: false }).or_else(|| of_its_folder(s, all, data))
}
/// For a search with no picture of its own.
pub fn of_its_folder(s: &Search, all: &Saved, data: &GameData) -> Option<Picture> { Some(Picture { src: of_folder(all.icon(&paths::clean(&s.folder))?, data)?, faint: true }) }
pub fn of_folder(icon: &str, data: &GameData) -> Option<String> { woke_price::saved_search::icon_art(icon, data) }
