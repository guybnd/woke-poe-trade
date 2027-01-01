//! Every page of Settings, said as rows.
pub(crate) use general::{game_log, module, setup_league, setup_tools, setup_updates};
mod general;
pub(crate) use general::signed_name;
mod lists;
mod numbers;
#[cfg(test)]
pub(crate) mod tests;
mod tools;

use woke_options::Page;

/// A tool's own settings. None: it has none.
pub fn of_tool(kind: &str, poe2: bool) -> Option<Page> {
    Some(match kind {
        "woke-regex-library" => lists::regex_library(poe2),
        "woke-trade-searches" => lists::trade_searches(poe2),
        "woke-atlas-strategies" => lists::atlas(poe2),
        "woke-pob-builds" => tools::pob_builds(poe2),
        "woke-campaign" => tools::campaign(poe2),
        "woke-run-timer" => tools::run_timer(poe2),
        "woke-lab" => tools::lab(poe2),
        "woke-lab-gems" => tools::lab_gems(poe2),
        "woke-challenges" => tools::challenges(poe2),
        "woke-session-analytics" => tools::sessions(poe2),
        "woke-stacked-decks" => tools::stacked_decks(poe2),
        "woke-map-mods" => tools::map_mods(poe2),
        "woke-essence-scan" => tools::essence_scan(poe2),
        "woke-runeshape-scan" => tools::runeshape(poe2),
        "woke-loot-filter" => tools::loot_filter(poe2),
        "woke-trade" => tools::trades(poe2),
        "woke-scarab-flip" => tools::flips(poe2),
        "woke-disenchant" => tools::disenchant(poe2),
        "woke-boss-runs" => tools::boss_runs(poe2),
        "woke-market-tracker" => tools::market(poe2),
        "woke-net-worth" => tools::net_worth(poe2),
        "woke-mechanics" => tools::mechanics(poe2),
        "woke-search" => tools::search(poe2),
        _ => return None,
    })
}

/// What a page has beside its tools' own.
pub fn of_page(id: &str, poe2: bool) -> Option<Page> {
    Some(match id {
        "game" => general::game(poe2),
        "look" => general::look_page(poe2),
        "screen" => general::screen(poe2),
        "modules" => general::modules_page(poe2),
        "price-check" => general::price_check(poe2),
        "item-info" => general::item_info(poe2),
        "chat" => general::chat(poe2),
        "hotkeys" => general::hotkeys(poe2),
        "install" => general::install(poe2),
        "performance" => general::performance(poe2),
        "debug" => general::debug(poe2),
        "about" => general::about(poe2),
        "credits" => general::credits(poe2),
        "net-worth" if poe2 => Page::new("").part("PoE 2 Stash Sync", general::sync()).ask(general::SYNC_KINDS, serde_json::json!({})),
        _ => return None,
    })
}
