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
    need("atlas-marks", Switch("atlas"), ONE, "Marks a strategy on the game's atlas tree", "Small tools", &["woke/atlas/AtlasOverlay.vue"]),
    need("regexes", Tool("woke-regex-library"), BOTH, "Its icon, with the regexes to put in the game's search", "Small tools", &["woke/regex-library/WidgetRegexLibrary.vue"]),
    need("essence-scan", Tool("woke-essence-scan"), ONE, "Its scan by key, over the game; its icon. Adds the tool, with its key, as it's switched on, which only a page that runs then does", "On-screen reads", &["woke/essence-scan/WidgetEssenceScan.vue", "overlay/OverlayWindow.vue"]),
    need("expedition", Tool("woke-runeshape-scan"), TWO, "Its scan by key, over the game; its icon. Adds the tool, with its key, as it's switched on, which only a page that runs then does", "On-screen reads", &["woke/runeshape/WidgetRuneshapeScan.vue", "overlay/OverlayWindow.vue"]),
    need("wickerman", Tool("woke-wickerman"), ONE, "Its icon", "On-screen reads", &["woke/wickerman/WickermanDock.vue"]),
    need("lab-gems", Tool("woke-lab-gems"), ONE, "Follows prices; its icon", "Craft", &["woke/lab-gems/WidgetLabGems.vue"]),
    need("craft", Tool("woke-craft"), BOTH, "Its key, over an item in the game", "Craft", &["woke/craft/WidgetCraft.vue"]),
    need("builds", Tool("woke-pob-builds"), BOTH, "Follows your character and the build in use; its icon", "PoB builds", &["woke/pob-builds/WidgetPobBuilds.vue", "woke/pob-builds/active.ts", "woke/pob-builds/character.ts"]),
    need("build-marks", Switch("pob-builds"), BOTH, "Marks a build on the game's passive tree", "PoB builds", &["woke/pob-builds/TreeOverlay.vue"]),
    need("net-worth", Tool("woke-net-worth"), BOTH, "Reads your stash and writes down its worth and your sales; its icon and keys", "Net worth",
        &["woke/net-worth/WidgetNetWorth.vue", "woke/net-worth/WidgetSalesPoe2.vue", "woke/net-worth/run-store.ts", "woke/net-worth/sales-store.ts"]),
    need("search", Tool("woke-search"), BOTH, "Its key, over the game", "Ctrl + Space", &["woke/search/WidgetSearch.vue"]),
    need("map-check", Switch("map-mods"), BOTH, "Checks the map under the mouse, by key", "Map mods", &["woke/map-mods/WidgetMapCheck.vue"]),
    need("item-info", Switch("apt-item-info"), BOTH, "The item info window and its keys: wiki, poedb, Craft of Exile, similar items, bookmarks", "Map mods", &["item-check/WidgetItemCheck.vue", "item-check/hotkeyable-actions.ts"]),
    need("no-item", App, BOTH, "Says \"No item under the mouse\"", "Trades", &["woke/WokeOverlay.vue"]),
    need("first-save", Switch("loot-filter"), BOTH, "The pop-up after the loot filter's first save", "Loot filter", &["woke/WokeOverlay.vue", "woke/loot-filter/NewFilePopup.vue"]),
    need("old-settings", App, BOTH, "Brings settings of older versions up to date as it starts", "Find what native still lacks", &["Config.ts"]),
    need("toolkit", App, BOTH, "The Toolkit icon's warnings: keys that another program holds or that are used twice, and in PoE 2 the game files it can't find", "Settings",
        &["woke/dock/ToolkitHealth.vue", "woke/switchboard/hotkey-health.ts", "woke/poe2/game-health.ts"]),
    need("whats-new", App, BOTH, "The What's new icon: an update's news and the Worth knowing line of the day", "Settings", &["woke/WokeOverlay.vue", "woke/dock/WhatsNew.vue"]),
];

/// Tools of the page that do nothing with their window shut: the page can go. With why it is so.
pub const QUIET: &[(&str, &str)] = &[
    ("woke-disenchant", "Prices are followed only while it's open"),
    ("woke-soul-cores", "Prices are followed only while it's open"),
    ("woke-scrying", "Reads your maps when it opens"),
    ("woke-map-mods", "Its window only makes regexes. The check by key has a line of its own"),
    ("woke-map-check", "The card of the check by key, which has a line of its own"),
    ("woke-megalo", "Searches only while it's open"),
    ("woke-watchers-eye", "Searches only while it's open"),
    ("woke-poe-re", "Another site in a window"),
    ("woke-forbidden", "A tab of the Jewel searcher now"),
    ("settings", "Saves as you change something, and as it shuts"),
    ("item-check", "Its keys have a line of their own"),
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

    #[test]
    fn page_needs_file_is_this_list() {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../PAGE-NEEDS.md");
        if std::env::var_os("WOKE_WRITE").is_some() { std::fs::write(&file, text()).unwrap() }
        let there = std::fs::read_to_string(&file).unwrap_or_default().replace("\r\n", "\n");
        assert!(there == text(), "PAGE-NEEDS.md isn't the list of page_needs.rs: run `WOKE_WRITE=1 cargo test -p woke-settings page_needs`");
    }

    #[test]
    fn page_needs_names_what_there_is() {
        let mut seen = std::collections::HashSet::new();
        for n in NEEDS {
            assert!(seen.insert(n.id), "{} is there twice", n.id);
            for g in n.games {
                match n.whose {
                    // Net worth is a tool only with its reader (`Settings::widget_on`).
                    Tool(k) => assert!(Book::of(*g).tool(k).is_some() && (k == crate::NET_WORTH || !Book::of(*g).removed.iter().any(|r| r == k)), "{}: {g:?} has no {k}", n.id),
                    Switch(id) => assert!(Book::of(*g).modules.iter().any(|m| m.id == id), "{}: {g:?} has no switch {id}", n.id),
                    App => {}
                }
            }
            for f in n.files { assert!(repo().join("renderer/src/web").join(f).is_file(), "{}: no file {f}", n.id) }
        }
    }

    /// Each tool today's app has is native, on the list, or known to do nothing while shut.
    #[test]
    fn page_needs_leaves_no_tool_out() {
        // Drawn by the app itself: NATIVE in crates/app/src/host.rs, and features.rs.
        const NATIVE: [&str; 9] = ["menu", "price-check", "woke-loot-filter", "woke-trade", "woke-trade-searches", "woke-campaign", "woke-run-timer", "woke-lab", "woke-boss-runs"];
        for game in [Game::Poe1, Game::Poe2] {
            let book = Book::of(game);
            for t in book.tools.iter().filter(|t| t.kind == crate::NET_WORTH || !book.removed.iter().any(|r| *r == t.kind)) {
                let listed = NEEDS.iter().any(|n| n.whose == Tool(leak(&t.kind)) && n.games.contains(&game));
                let quiet = QUIET.iter().any(|q| q.0 == t.kind);
                assert!(NATIVE.contains(&t.kind.as_str()) || listed || quiet, "{game:?}: does the page do anything for {} with its window shut? Add it to NEEDS, or to QUIET with why not", t.kind);
                assert!(!(listed && quiet), "{} is on both lists", t.kind);
            }
        }
    }
    fn leak(s: &str) -> &'static str { Box::leak(s.to_string().into_boxed_str()) }

    /// An icon over the game, the game's log, an item or a key from the game: what the page hears
    /// with nothing open. Every file that does has to be known here.
    #[test]
    fn page_needs_knows_who_listens() {
        // Of native tools; what the others are built on; and what only hears with its window open.
        const KNOWN: &[(&str, &str)] = &[
            ("woke/boss-runs/", "native"), ("woke/campaign/", "native"), ("woke/lab/", "native"), ("woke/trade/", "native"), ("woke/trade-searches/", "native"), ("price-check/", "native"),
            ("woke/loot-filter/", "native; the page only keeps its settings"),
            ("woke/dock/DockItem.vue", "what icons are made of"), ("woke/dock/dock.ts", "what icons are made of"), ("woke/shared/", "what the tools are built on"), ("woke/ui/", "what the tools are built on"),
            ("woke/craft/open.ts", "opens Craft from a button in another tool"), ("woke/index.ts", "keeps a key until the code of its tool is there"), ("woke/early-keys.ts", "keeps a key until the code of its tool is there"),
            ("woke/pob-builds/BuildTrades.vue", "only presses such a key itself, from its window"), ("woke/search/", "part of Ctrl + Space"), ("overlay/WidgetMenu.vue", "native"),
        ];
        const HEARD: [&str; 5] = ["<DockItem", "followGameLog(", "useMarketCollector(", "'MAIN->CLIENT::item-text'", "'MAIN->CLIENT::widget-action'"];
        let web = repo().join("renderer/src/web");
        let (mut dirs, mut found, mut new) = (vec![web.clone()], 0, vec![]);
        while let Some(dir) = dirs.pop() {
            for e in std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()) {
                if e.is_dir() { dirs.push(e); continue }
                if !e.extension().is_some_and(|x| x == "vue" || x == "ts") { continue }
                let text = std::fs::read_to_string(&e).unwrap();
                let Some(what) = HEARD.iter().find(|h| text.contains(**h)) else { continue };
                found += 1;
                let name = e.strip_prefix(&web).unwrap().to_string_lossy().replace('\\', "/");
                if !NEEDS.iter().any(|n| n.files.contains(&name.as_str())) && !KNOWN.iter().any(|k| name.starts_with(k.0)) { new.push(format!("{name} has {what}")) }
            }
        }
        assert!(new.is_empty(), "do these work with nothing open? Name them in NEEDS, or in KNOWN with why not: {new:#?}");
        assert!(found > 20, "only {found} files hear anything: the search is wrong");
    }

    #[test]
    fn page_needs_go_with_their_tool() {
        let two = wanted(Game::Poe2, &[], &[], "");
        assert!(["sessions", "market", "expedition", "map-check", "no-item"].iter().all(|id| two.contains(id)) && !two.contains(&"flips") && !two.contains(&"essence-scan"));
        let one = wanted(Game::Poe1, &[], &[], "");
        assert!(["sessions", "flips", "essence-scan", "atlas-marks", "no-item"].iter().all(|id| one.contains(id)) && !one.contains(&"expedition"));
        for game in [Game::Poe1, Game::Poe2] {
            // Its window is native: the tool's own line goes, a switch's stays until its owner removes it.
            let native = wanted(game, &[], &["woke-session-analytics", "woke-pob-builds"], "");
            assert!(!native.contains(&"sessions") && !native.contains(&"builds") && native.contains(&"build-marks"));
            // Switched off, both go.
            let off = wanted(game, &["session-analytics", "pob-builds"], &[], "");
            assert!(!off.contains(&"sessions") && !off.contains(&"builds") && !off.contains(&"build-marks"));
            // Everything off: what is the app's own is still wanted, as long as it's on the list.
            let all: Vec<&str> = Book::of(game).modules.iter().map(|m| m.id.as_str()).collect();
            assert_eq!(wanted(game, &all, &[], ""), ["search", "no-item", "old-settings", "toolkit", "whats-new"]);
            assert_eq!(wanted(game, &all, &["woke-search"], "no-item, old-settings,toolkit,whats-new"), [""; 0]);
            assert_eq!(wanted(game, &[], &[], "all"), [""; 0]);
        }
    }
    /// Net worth is a tool only with the stash reader on.
    #[test]
    fn page_needs_net_worth_goes_by_its_reader() {
        for game in [Game::Poe1, Game::Poe2] {
            let mut s = Settings::new(game, Book::of(game).default.clone());
            let on = |s: &Settings| ids(&left(game, |k| s.widget_on(k), |id| s.module_on(id), |_| false, "")).contains(&"net-worth");
            assert!(!on(&s));
            s.reader = true;
            assert!(on(&s));
        }
    }
}
