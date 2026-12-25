//! Every page of Settings, said as rows.
mod lists;
#[cfg(test)]
mod tests;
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
