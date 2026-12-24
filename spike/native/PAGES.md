# Today's other windows in the native app

What each of today's pages needs to open and work in the native app's browser
window, and who provides it. Read from the pages and today's main process at
`d88b51b69`; the state of the other branches is as of 24 December 2026.

Who provides what:

- **here**: branch `native-spike-windows` (`crates/pages`, additions to `crates/net`)
- **background**: branch `native-spike-background` (`crates/background`): game log, saved lists, stash, sales, character
- **builds**: branch `native-spike-builds` (`crates/pob`, `crates/screen`): Path of Building, screen reading, drawn trees
- **setup**: branch `native-spike-settings` (`crates/setup`, first commit `61eb37e29`): the one owner of the settings file, app options, setup, file pickers. It replaces the stand-in answers in `crates/tools`
- **app**: the laptop's `crates/app`, `crates/web`, `crates/tools`
- **native**: already drawn by the native app, the page isn't used

"Prices" below is always the same thing: poe.ninja through `/proxy/`, which the
app answers already. "Docs" are the small saved records (`doc-*`), also answered
already (`crates/tools/src/docs.rs`).

## Windows

| Window | Type | Games | Needs, besides settings, docs and prices | From |
|---|---|---|---|---|
| Ctrl + Space search | `woke-search` | both | its key; opens other tools; price check of a picked item; stash search; trade site through `/proxy/` (PoE 2 exchange) | here, background (stash, sales) |
| Net worth | `woke-net-worth` | both, opt-in | `stash-*`, `poe2-stash*`, `poe2-sync-exclusions`, `trade-history`, `trade-allowance`, `personal-*`, `game-log-range`, `market-daily-prices`; the sign-in window | background, app (sign-in) |
| Craft | `woke-craft` | both | Alt + C hands it the hovered item | here (message), app (key) |
| Sessions | `woke-session-analytics` | both | game log lines, `sessions-*`, `death-recap-*`, `area-mods-read` | background, builds |
| Boss runs | `woke-boss-runs` | both | game log lines | background |
| Atlas strategies | `woke-atlas-strategies` | PoE 1 | poeplanner through `/proxy/`; `atlas-overlay-*`, `atlas-shot-*`; stash search | builds, here |
| Campaign | `woke-campaign` | both | game log lines, `game-log-tail`, `game-log-range`, three keys | background, here |
| Run timer | `woke-run-timer` | both | the same, two keys | background, here |
| Map mods | `woke-map-mods` | both | Alt + M hands it the hovered map; paste regex key; stash search | here (message), app (key) |
| Builds | `woke-pob-builds` | both | `pob-*`, `tree-overlay-*`, `character-sync` | builds, background |
| Mechanics | `woke-mechanics` | both | game log lines | background |
| Market | `woke-market-tracker` | both | `market-*`; the shared price feed | background |
| Trades | `woke-trade` | both | game log lines, `trades-*`, `offer-history-*`; chat replies; three keys | background, app (chat) |
| Trade searches | `woke-trade-searches` | both | a web page inside the window (`<webview>`) | here |
| Jewel searcher | `woke-megalo` | both | opens the trade site | ready |
| Regex library | `woke-regex-library` | both | stash search; poe.re inside a window (`<webview>`) | here |
| Item lookup, item info | `item-check` | both | six keys with the hovered item; wiki and poedb inside a window (`<webview>`) | here, app (key) |
| Settings | `settings` | both | app options, `path-stat`, `browse-path`, `perf-stats`, `update-check`, `rollback-*`, reports | setup, here |
| First setup | its own window | both | `setup-*`, `config-fresh`, `setup-game-logs` | setup, background |
| Flips | `woke-scarab-flip` | PoE 1 | nothing more | ready |
| Disenchant | `woke-disenchant` | PoE 1 | nothing more | ready |
| Soul cores | `woke-soul-cores` | PoE 1 | nothing more | ready |
| Stacked decks | `woke-stacked-decks` | PoE 1 | game log lines, `deck-sessions-*` | background |
| Wickerman | `woke-wickerman` | PoE 1 | game log lines (its dock icon) | background |
| Scrying | `woke-scrying` | PoE 1 | nothing more | ready |
| Essence scan | `woke-essence-scan` | PoE 1 | `essence-scan-*`, `ocr-check`, two keys | builds, here |
| Expedition Solver | `woke-runeshape-scan` | PoE 2 | `runeshape-scan-*`, `ocr-check`, four keys | builds, here |
| Lab layouts | `woke-lab` | PoE 1 | `lab-layout-image`; poelab inside the window (`<webview>`); two keys | here |
| Lab gems | `woke-lab-gems` | PoE 1 | nothing more | ready |
| Challenges | `woke-challenges` | PoE 1 | the guide and the profile page inside the window (`<webview>`); one key | here |
| Watcher's Eye | `woke-watchers-eye` | PoE 1 | opens the trade site | ready |
| Price check, loot filter, dock row | | both | | native |

Left out because master has dropped them: Map scan, Drop counter, Farming,
League investments, Wealthy Exile, Forbidden pairs (now a tab of the Jewel
searcher), Session story and Death recap (now part of Sessions).

## What nobody had ported

| Call | Used by | Where it goes |
|---|---|---|
| `lab-layout-image` | Lab layouts | here |
| `live-data-cached`, `live-data-check` | every tool that reads game data | here |
| `update-check`, `rollback-*`, updater state | Settings, search | here. The native app has no updater, so it says so |
| `crash-*`, `issue-report`, `renderer-error`, `ui-trace`, the app log | Report an issue, notices, Settings | here |
| `perf-stats` | Settings | here, with the numbers from Windows |
| Trade site searches through `/proxy/` | search (PoE 2 exchange), hideout travel, search counts | here, on the native price check's one count of what the site allows |
| Telling the stash reader a trade call began and ended | Net worth's pauses | here (`crates/net`), used by background |
| Hover zones over the game | pins, dock cards, toasts, kept tooltips | here |
| `<webview>` | Regex library, Lab, Trade searches, Item lookup, Challenges | here, one more browser window each |
| Stash search, chat paste, check for updates, quit asked by a page | most tools | here (message), app (doing it) |
| Hotkeys handed to a page | see the table | here (message), app (key) |
| A page asking for a price check | search, item menus, dock paste | here, handed to the native price check |

## Things that hold for all of them

- **The browser has to stay loaded for some tools.** Sessions, Trades, Mechanics
  and Campaign watch the game log from the page. While the page isn't loaded
  they miss lines. The background README lists what is lost.
- **Pins, card drops and mechanic cards sit on today's dock row**, which the
  native app hides because it draws its own. Those cards need a place on the
  native dock, or the page's row has to show them. Open.
- **Slow calls can't run on the browser window's thread.** `crates/tools`
  answers there today, which is fine for docs but not for a stash read.
- **Loot filter calls (`filter-*`, `game-filter`) aren't answered here.** The
  native loot filter owns them.

## Notices

The page shows its notices (settings back from a backup, a crash last time, an update ready) at the top of the open overlay. With no tool open the app hides the page, so it now says when it has one: `Said::Notices(true)`, and `false` once none is left. The app has to keep the page on screen for it, as for an open tool. In `crates/app/src/tools.rs`:

1. A field `notices: bool` in `Tools`, `false` in `new` and in `shut`.
2. `any_open` answers `self.notices || ...`.
3. In `heard`, above the last `Heard::Said(said)`:
   `Heard::Said(Said::Notices(on)) => { self.notices = on; if on && self.resting { self.wake() } else if !on { self.ask() } }`
   (`ask` ends in `Flushed`, which rests the browser when nothing else is open.)

## Hotkey fields

The page's script takes Escape, Ctrl + W, the overlay's own key and the tools' keys before the page does, as today's main process does. A field that waits for a new hotkey (`data-takes-hotkey`) now gets them all while it waits, also Escape, which cancels there (the few old plain fields leave Escape and Ctrl + W). The app holds no hotkeys while the overlay has the keyboard (`platform.rs`, `unregister` in `on_foreground`), except the rescue key. Left for Windows: Alt with a key in the real web view.

## Hover zones

Not needed. They let the page take the mouse while the game has the keyboard, and the app hides the page then. Dock cards and pins over the game are native (`crates/dock`) and answer the mouse themselves. A toast or a kept tooltip of the page goes with the page. `crates/pages/src/hover.rs` stays unused; it is only needed if the page is ever shown while you play.

## Put off

Put off until the features are in. Measured on 24 December on the devbox, once, headless, short of memory, with made-up prices: sizes are rough.

- **Memory growth per round** (every tool opened and closed, PoE 1, five rounds; PoE 2 and the comparison runs not done). Script memory after a forced collection: 25.5, 25.8, 26.1, 26.2, 26.4 MB, with the same 12,805 elements each time. The page's whole process: 114, 114, 158, 161, 163 MB. So it grows outside the script memory; what holds it isn't found. Next step: a memory-infra trace per round. The page grows in today's app too.
- **Unloading closed windows**: a try is kept in a patch outside the repo, never tested. It loses what a window only holds in memory (tree edits, open tabs, filters, scroll), so each window needs a look first.
- **Layers and web view size**: with everything closed one 14 MB screen layer is left at 2560x1440, in both games. With several windows open 40 to 124 MB, most of it layers that overlap (resize grips, Boss runs' long list at 28 MB, Settings' opening fade at 14 MB). A web view smaller than the overlay could move windows, as their places count from its full size; not checked.
- **The graphics process** (`--disable-gpu`, one process, a memory limit): with the laptop thread.
- **A cap on kept windows**: not started.
- `goldens/pages/memory.config.ts` runs the two measuring tools; they are not tests.
