//! What opening a tool shows, from wherever it is opened: a pin, All tools,
//! Ctrl + Space, a hotkey, What's new, a card over the game. By the tool alone,
//! never by what its saved entry happens to hold.

/// An icon and its card over the game, with no window of its own.
pub const CAMPAIGN: &str = "woke-campaign";
/// Windows of the page, all their calls answered.
pub const PAGES: [&str; 32] = ["woke-net-worth", "woke-trade", "woke-session-analytics", "woke-stacked-decks", "woke-market-tracker", "woke-essence-scan", "woke-runeshape-scan",
    "settings", "woke-regex-library", "woke-poe-re", "woke-trade-searches", "woke-boss-runs", "woke-map-mods", "woke-map-check", "woke-megalo", "woke-forbidden",
    "woke-watchers-eye", "woke-lab-gems", "woke-lab", "woke-challenges", "woke-disenchant", "woke-soul-cores", "woke-wickerman", "woke-scrying", "woke-scarab-flip", "woke-pob-builds",
    "woke-mechanics", "woke-run-timer", "woke-atlas-strategies", "woke-craft", "woke-search", "item-check"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opens { /** Its window on the page. */ Page, /** The loot filter's, drawn here. */ Filter, /** Its page in Settings: it has no window. */ Settings, /** Nothing this app knows. */ Unknown }
pub fn opens(kind: &str) -> Opens {
    match kind {
        "woke-loot-filter" => Opens::Filter,
        CAMPAIGN => Opens::Settings,
        k if PAGES.contains(&k) => Opens::Page,
        _ => Opens::Unknown,
    }
}
