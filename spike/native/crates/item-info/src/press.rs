//! What one of Item info's keys does with the item it copied: read once, on the
//! app's own thread, where the game's items are.
use crate::links::{Named, Site, name_plate};
use woke_core::{GameData, ParsedItem};
use woke_price::maps::check::is_map_like;

/// Also the target of the key that opens the saved pages, with no item.
pub use woke_settings::keys::BOOKMARKS;
pub const CARD: &str = "item-check";
const SIMILAR: &str = "search-similar";
/// It has that target's keys.
pub fn is_ours(target: &str) -> bool { matches!(target, CARD | SIMILAR | BOOKMARKS) || Site::of_target(target).is_some() }

/// The card of an item.
#[derive(Clone, Debug, PartialEq)]
pub struct About { pub item: Named, /** Physical, elemental and both: a weapon's. */ pub dps: Option<[f64; 3]>, pub dust: Option<f64>, /** A map, with Map mods switched off. */ pub unrated: bool }
#[derive(Clone, Debug, PartialEq)]
pub enum Press {
    Card(About),
    Page(Named, Site),
    Bookmarks,
    /// Its name goes into the stash's search.
    Similar(String),
    /// The map check has more to say of it.
    Map,
    /// Nothing opens, and the player reads why.
    No(&'static str),
}
const NO_PAGE: &str = "Woke can't read this item yet, so it can't find its page.";
const NO_ITEM: &str = "Woke can't read this item yet.";
const NOT_YET: &str = "The item data is still loading. Try again in a moment.";

fn about(item: &ParsedItem, poe2: bool, unrated: bool) -> About {
    let round = |v: f64| (v + 0.5).floor();
    let dps = item.weapon_as.filter(|s| *s != 0.).map(|speed| {
        let (phys, elem) = (round(speed * item.weapon_physical.unwrap_or(0.)), round(speed * item.weapon_elemental.unwrap_or(0.)));
        [phys, elem, phys + elem]
    });
    About { item: Named::of(item, poe2), dps, dust: item.dust_equivalent.filter(|d| *d != 0.), unrated }
}
/// `data`: none while it's read after the game's start. `rates`: Map mods is on.
pub fn of(target: &str, text: &str, data: Option<&GameData>, poe2: bool, rates: bool) -> Press {
    if target == BOOKMARKS { return Press::Bookmarks }
    let site = Site::of_target(target);
    let item = data.and_then(|d| woke_core::parse(d, text).ok());
    match (item, site) {
        (Some(item), Some(site)) => Press::Page(Named::of(&item, poe2), site),
        (Some(item), None) if target == SIMILAR => Press::Similar(item.info.name.clone()),
        (Some(item), None) => { let map = !poe2 && is_map_like(&item); if map && rates { Press::Map } else { Press::Card(about(&item, poe2, map)) } }
        (None, _) if data.is_none() => Press::No(NOT_YET),
        // Its page is found by its name.
        (None, Some(site)) => name_plate(text).map_or(Press::No(NO_PAGE), |n| Press::Page(n, site)),
        (None, None) => Press::No(NO_ITEM),
    }
}
/// What is typed into the stash's search: the name in quotes.
pub fn in_quotes(name: &str) -> String { serde_json::Value::from(name).to_string() }
