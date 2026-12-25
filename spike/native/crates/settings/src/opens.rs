//! What opening a tool shows, from wherever it is opened: a pin, All tools,
//! Ctrl + Space, a hotkey, What's new, a card over the game. By the tool alone,
//! never by what its saved entry happens to hold.

use std::sync::OnceLock;

/// It has no window among the others: see `Opens::Search`.
pub const SEARCH: &str = "woke-search";
/// An icon and its card over the game, with no window of its own.
pub const CAMPAIGN: &str = "woke-campaign";
/// Windows of the page, all their calls answered.
pub const PAGES: [&str; 32] = ["woke-net-worth", "woke-trade", "woke-session-analytics", "woke-stacked-decks", "woke-market-tracker", "woke-essence-scan", "woke-runeshape-scan",
    "settings", "woke-regex-library", "woke-poe-re", "woke-trade-searches", "woke-boss-runs", "woke-map-mods", "woke-map-check", "woke-megalo", "woke-forbidden",
    "woke-watchers-eye", "woke-lab-gems", "woke-lab", "woke-challenges", "woke-disenchant", "woke-soul-cores", "woke-wickerman", "woke-scrying", "woke-scarab-flip", "woke-pob-builds",
    "woke-mechanics", "woke-run-timer", "woke-atlas-strategies", "woke-craft", "woke-search", "item-check"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opens { /** Its window on the page. */ Page, /** Its window, drawn here (crates/window). */ Native, /** The loot filter's, drawn here. */ Filter, /** The Ctrl + Space search, drawn here over all else. */ Search, /** Its page in Settings: it has no window. */ Settings, /** Nothing this app knows. */ Unknown }
/// The tools whose windows this build draws itself, and those with none whose work
/// is its own: the page leaves them out. Said once as it starts, before any page does.
static DRAWN: OnceLock<[Vec<&'static str>; 2]> = OnceLock::new();
/// `alone`: those of them that have the overlay to themselves while they're open.
pub fn draws(kinds: Vec<&'static str>, alone: Vec<&'static str>) { let _ = DRAWN.set([kinds, alone]); }
pub fn drawn() -> &'static [&'static str] { DRAWN.get().map_or(&[], |k| &k[0]) }
pub fn alone() -> &'static [&'static str] { DRAWN.get().map_or(&[], |k| &k[1]) }

pub fn opens(kind: &str) -> Opens {
    match kind {
        CAMPAIGN => Opens::Settings,
        SEARCH if drawn().contains(&SEARCH) => Opens::Search,
        k if drawn().contains(&k) => Opens::Native,
        "woke-loot-filter" => Opens::Filter,
        k if PAGES.contains(&k) => Opens::Page,
        _ => Opens::Unknown,
    }
}
