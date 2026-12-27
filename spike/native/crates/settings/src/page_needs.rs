//! What the tools' page still does by itself, with none of its windows open.
//! While any of it is wanted the page starts with the app and stays; with none
//! it starts for a tool that is opened, and ends some time after
//! (crates/app/src/life.rs, tools.rs).
//!
//! PAGE-NEEDS.md, beside GAPS.md, is this list to read: `WOKE_WRITE=1 cargo
//! test -p woke-settings page_needs` writes it, and the same test fails while
//! the two differ. When unsure whether something needs the page: it does.
use crate::Game;

/// Whose work it is, and so when it's wanted and when it ends for good.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Whose {
    /// A tool's, while it's switched on. Its line drops out by itself in a
    /// build that draws the tool's window (crates/app/src/features.rs).
    Tool(&'static str),
    /// While that switch in Settings is on. Whoever takes it over removes the line.
    Switch(&'static str),
    /// Always. Whoever takes it over removes the line.
    App,
}
use Whose::*;

pub struct Need {
    /// For the log and for tests (`WOKE_PAGE_DONE`).
    pub id: &'static str,
    pub whose: Whose,
    pub games: &'static [Game],
    pub what: &'static str,
    /// The work that takes it over.
    pub port: &'static str,
    /// Where the page does it, from renderer/src/web.
    pub files: &'static [&'static str],
}

const BOTH: &[Game] = &[Game::Poe1, Game::Poe2];
const ONE: &[Game] = &[Game::Poe1];
const TWO: &[Game] = &[Game::Poe2];

const fn need(id: &'static str, whose: Whose, games: &'static [Game], what: &'static str, port: &'static str, files: &'static [&'static str]) -> Need { Need { id, whose, games, what, port, files } }

pub const NEEDS: &[Need] = &[
    need("sessions", Tool("woke-session-analytics"), BOTH, "Writes down maps, sessions and deaths from the game's log, with the map of a price check; its icon", "Sessions",
        &["woke/analytics/WidgetSessionAnalytics.vue", "woke/analytics/PlayRecorder.ts", "woke/session-story/record.ts", "woke/death-recap/record.ts"]),
    need("market", Tool("woke-market-tracker"), BOTH, "Price history and price alerts; its icon", "Market",
        &["woke/market/WidgetMarketTracker.vue", "woke/market/collector.ts", "woke/market/price-index.ts"]),
    need("flips", Tool("woke-scarab-flip"), ONE, "Follows prices; its icon", "Market", &["woke/scarab-flip/WidgetScarabFlip.vue"]),
    need("stacked-decks", Tool("woke-stacked-decks"), ONE, "Counts opened decks from the game's log; its icon", "Market", &["woke/stacked-decks/WidgetStackedDecks.vue"]),
    need("mechanics", Tool("woke-mechanics"), BOTH, "Follows the area you are in and prices; its icon, and its key over the game", "Small tools", &["woke/mechanics/WidgetMechanics.vue", "woke/mechanics/zone.ts"]),
    need("challenges", Tool("woke-challenges"), ONE, "Its icon, and its key over the game", "Small tools", &["woke/challenges/WidgetChallenges.vue"]),
    need("atlas", Tool("woke-atlas-strategies"), ONE, "Its icon, by the area you are in", "Small tools", &["woke/atlas/WidgetAtlas.vue"]),
    need("regexes", Tool("woke-regex-library"), BOTH, "Its icon, with the regexes to put in the game's search", "Small tools", &["woke/regex-library/WidgetRegexLibrary.vue"]),
    need("essence-scan", Tool("woke-essence-scan"), ONE, "Its scan by key, over the game; its icon. Adds the tool, with its key, as it's switched on, which only a page that runs then does", "On-screen reads", &["woke/essence-scan/WidgetEssenceScan.vue", "overlay/OverlayWindow.vue"]),
    need("expedition", Tool("woke-runeshape-scan"), TWO, "Its scan by key, over the game; its icon. Adds the tool, with its key, as it's switched on, which only a page that runs then does", "On-screen reads", &["woke/runeshape/WidgetRuneshapeScan.vue", "overlay/OverlayWindow.vue"]),
    need("wickerman", Tool("woke-wickerman"), ONE, "Its icon", "On-screen reads", &["woke/wickerman/WickermanDock.vue"]),
    need("lab-gems", Tool("woke-lab-gems"), ONE, "Follows prices; its icon", "Craft", &["woke/lab-gems/WidgetLabGems.vue"]),
    need("craft", Tool("woke-craft"), BOTH, "Its key, over an item in the game", "Craft", &["woke/craft/WidgetCraft.vue"]),
    need("builds", Tool("woke-pob-builds"), BOTH, "Follows your character and the build in use; its icon", "PoB builds", &["woke/pob-builds/WidgetPobBuilds.vue", "woke/pob-builds/active.ts", "woke/pob-builds/character.ts"]),
    need("net-worth", Tool("woke-net-worth"), BOTH, "Reads your stash and writes down its worth and your sales; its icon and keys", "Net worth",
        &["woke/net-worth/WidgetNetWorth.vue", "woke/net-worth/WidgetSalesPoe2.vue", "woke/net-worth/run-store.ts", "woke/net-worth/sales-store.ts"]),
    need("search", Tool("woke-search"), BOTH, "Its key, over the game", "Ctrl + Space", &["woke/search/WidgetSearch.vue"]),
];

/// Tools of the page that do nothing with their window shut: the page can go. With why it is so.
pub const QUIET: &[(&str, &str)] = &[
    ("woke-disenchant", "Prices are followed only while it's open"),
    ("woke-soul-cores", "Prices are followed only while it's open"),
    ("woke-scrying", "Reads your maps when it opens"),
    ("woke-map-mods", "Its window only makes regexes, and the check by key is the app's own"),
    ("woke-map-check", "The card of the check by key, which is the app's own"),
    ("woke-megalo", "Searches only while it's open"),
    ("woke-watchers-eye", "Searches only while it's open"),
    ("woke-poe-re", "Another site in a window"),
    ("woke-forbidden", "A tab of the Jewel searcher now"),
    ("settings", "Saves as you change something, and as it shuts"),
    ("item-check", "Its keys are the app's own"),
    ("item-search", "Opens Ctrl + Space, which has a line of its own"),
];

/// What the page still has to do with nothing open. `tool`: that tool is
/// switched on. `switch`: that one in Settings is. `native`: nothing of that
/// tool is on the page in this build. `done`: ids that count as taken over, for tests; "all".
pub fn left(game: Game, tool: impl Fn(&str) -> bool, switch: impl Fn(&str) -> bool, native: impl Fn(&str) -> bool, done: &str) -> Vec<&'static Need> {
    let told = |id: &str| done == "all" || done.split(',').any(|d| d.trim() == id);
    NEEDS.iter().filter(|n| n.games.contains(&game) && !told(n.id) && match n.whose {
        Tool(kind) => !native(kind) && tool(kind),
        Switch(id) => switch(id),
        App => true,
    }).collect()
}

/// PAGE-NEEDS.md.
pub fn text() -> String {
    let games = |g: &[Game]| if g.len() == 2 { "both" } else if g[0] == Game::Poe1 { "PoE 1" } else { "PoE 2" };
    let name = |kind: &str| [Game::Poe1, Game::Poe2].iter().find_map(|g| crate::Book::of(*g).tool(kind)).map_or(kind, |t| t.name.as_str()).to_string();
    let module = |id: &str| [Game::Poe1, Game::Poe2].iter().find_map(|g| crate::Book::of(*g).modules.iter().find(|m| m.id == id)).map_or(id, |m| m.name.as_str()).to_string();
    let mut out = String::from("\
# What still needs the tools' page

The native app shows the tools that aren't native yet on one page of today's app, in WebView2. This is what that page does by itself, with none of its windows open. While any of it is wanted, the page starts with the app and stays. With none of it left, or all of it switched off, the page isn't started: it comes when a tool of it is opened or its key is pressed, and ends some time after the last one is shut.

Written from `crates/settings/src/page_needs.rs`. Don't edit it here: change the list there and run `WOKE_WRITE=1 cargo test -p woke-settings page_needs`. A test fails while the two differ.

How a line goes away:

- **a tool**: by itself, as soon as the build draws its window natively (`windows` in `crates/app/src/features.rs`). Its port has to do the work named here too. Wanted only while the tool is switched on.
- **a switch in Settings**, and **the app**: whoever takes the work over removes the line. The first is wanted only while that switch is on, the second always.

| Id | What the page does | Whose | Games | Taken over by | Where, in renderer/src/web |
|---|---|---|---|---|---|
");
    for n in NEEDS {
        let whose = match n.whose { Tool(k) => format!("a tool: {}", name(k)), Switch(id) => format!("a switch in Settings: {}", module(id)), App => "the app".into() };
        out += &format!("| {} | {} | {whose} | {} | {} | {} |\n", n.id, n.what, games(n.games), n.port, n.files.join(", "));
    }
    out += "\n## Tools of the page that do nothing while they are shut\n\n| Tool | Why it can wait |\n|---|---|\n";
    for (kind, why) in QUIET { out += &format!("| {} (`{kind}`) | {why} |\n", name(kind)) }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Book, Settings};
    use std::path::{Path, PathBuf};

    fn repo() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..") }
    fn ids(all: &[&Need]) -> Vec<&'static str> { all.iter().map(|n| n.id).collect() }
    /// As a new player has it, with these switched off.
    fn wanted(game: Game, off: &[&str], native: &[&str], done: &str) -> Vec<&'static str> {
        let mut s = Settings::new(game, Book::of(game).default.clone());
        for id in off { s.set_module(id, false) }
        ids(&left(game, |k| s.widget_on(k), |id| s.module_on(id), |k| native.contains(&k), done))
    }

    fn leak(s: &str) -> &'static str { Box::leak(s.to_string().into_boxed_str()) }

}
