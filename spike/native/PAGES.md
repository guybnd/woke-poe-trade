# Today's other windows in the native app

What each of today's pages needs to open and work in the native app's browser
window, and who provides it. Read from the pages and today's main process at
`d88b51b69`; the state of the other branches is as of 24 December 2026.

Who provides what:

- **here**: branch `native-spike-windows` (`crates/pages`, additions to `crates/net`)
- **background**: branch `native-spike-background` (`crates/background`): game log, saved lists, stash, sales, character
- **builds**: branch `native-spike-builds` (`crates/pob`, `crates/screen`): Path of Building, screen reading, drawn trees
- **setup**: branch `native-spike-settings` (`crates/setup`, first commit `61eb37e29`): the one owner of the settings file, app options, setup, file pickers. It replaces the stand-in answers in `crates/pages`
- **app**: the laptop's `crates/app`, `crates/web`
- **native**: already drawn by the native app, the page isn't used

"Prices" below is always the same thing: poe.ninja through `/proxy/`, which the
app answers already. "Docs" are the small saved records (`doc-*`), also answered
already (`crates/pages/src/docs.rs`).

## Windows

| Window | Type | Games | Needs, besides settings, docs and prices | From |
|---|---|---|---|---|
| Ctrl + Space search | `woke-search` | both | its key; opens other tools; price check of a picked item; stash search; trade site through `/proxy/` (PoE 2 exchange) | here, background (stash, sales) |
| Net worth | `woke-net-worth` | both, opt-in | `stash-*`, `poe2-stash*`, `poe2-sync-exclusions`, `trade-history`, `trade-allowance`, `personal-*`, `game-log-range`, `market-daily-prices`; the sign-in window | background, app (sign-in) |
| Craft | `woke-craft` | both | Alt + C hands it the hovered item | here (message), app (key) |
| Sessions | `woke-session-analytics` | both | game log lines, `sessions-*`, `death-recap-*`, `area-mods-read` | background, builds |
| Boss runs | `woke-boss-runs` | both | game log lines | background |
| Atlas strategies | `woke-atlas-strategies` | PoE 1 | nothing more: drawn by the app, crates/atlas (its calls are in crates/pages/src/atlas.rs) | crates/atlas |
| Campaign | `woke-campaign` | both | game log lines, `game-log-tail`, `game-log-range`, three keys | background, here |
| Run timer | `woke-run-timer` | both | the same, two keys | background, here |
| Map mods | `woke-map-mods` | both | Alt + M hands it the hovered map; paste regex key; stash search | here (message), app (key) |
| Builds | `woke-pob-builds` | both | `pob-*`, `tree-overlay-*`, `character-sync` | builds, background |
| Mechanics | `woke-mechanics` | both | game log lines | background |
| Market | `woke-market-tracker` | both | `market-*`; the shared price feed | background |
| Trades | `woke-trade` | both | game log lines, `trades-*`, `offer-history-*`; chat replies; three keys | background, app (chat) |
| Trade searches | `woke-trade-searches` | both | a web page inside the window (`<webview>`) | here |
| Jewel searcher | `woke-megalo` | both | opens the trade site | native window (crates/jewels) |
| Regex library | `woke-regex-library` | both | stash search; poe.re inside a window (`<webview>`) | here |
| Item lookup, item info | `item-check` | both | six keys with the hovered item; wiki, poedb and Craft of Exile inside a window | native window (crates/item-info) |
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
| Watcher's Eye | `woke-watchers-eye` | PoE 1 | opens the trade site | native window (crates/jewels) |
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
- **Slow calls can't run on the browser window's thread.** `crates/pages`
  answers each on another one.
- **Loot filter calls (`filter-*`, `game-filter`) aren't answered here.** The
  native loot filter owns them.

## Hotkey fields

The page's script takes Escape, Ctrl + W, the overlay's own key and the tools' keys before the page does, as today's main process does. A field that waits for a new hotkey (`data-takes-hotkey`) now gets them all while it waits, also Escape, which cancels there (the few old plain fields leave Escape and Ctrl + W). The app holds no hotkeys while the overlay has the keyboard (`platform.rs`, `unregister` in `on_foreground`), except the rescue key. Left for Windows: Alt with a key in the real web view.

## Hover zones and the page's notes

The page's hover zones let it take the mouse while the game has the keyboard. The app hides the page then, so what the page says of them is dropped. Dock cards and pins over the game are native and answer the mouse themselves; `crates/pages/src/hover.rs` stays for them (`app/src/touch.rs`).

A note ("Window hidden", with Undo) made while the page is off screen, or still up when it goes, was seen by nobody. `web/woke/dock/notes-out.ts` tells the app of all that are up: words, time left, Undo or not, the dock icon each is about or where it stands, and whether the page is on screen and shows them itself. The app keeps them with its own (`dock/src/play/notes.rs`) and draws them over everything, also over a price check and with every panel hidden. As today, a newer note takes the older one's place, and one elsewhere stays until its own time is up; those that would cover each other stand in one column. Ctrl + Z is for the newest with an Undo, the page's own included. Undo goes back as `note-undo` and works while the page is hidden.

## Sites inside a window

Each `<webview>` is a browser of its own (`pages/src/windows.rs`) in a frame of ours, a child of the page's window. The page script (`shim.js`, `coversOf`) tells where it goes and what of the page lies over it: a window in front, a menu, a tooltip. The frame is cut there, so the page shows through and takes the mouse. It moves with a drag, at most once a frame, as today.

- **The white trail**: a browser paints its white ground into the page's window, under the page. A repaint can't clear it, as the page covers that place. `stand` clears the place it left itself. Worked out from the code; not seen on Windows yet.
- A layer that only dims the page doesn't cut a site: it stays bright under it.
- poelab stops at its own visitor check. We don't get around it; the page has the button that opens it in the player's browser.
- `testing/e2e/native-sites.spec.ts` checks what the page tells, in both games.

## The keyboard

`app/src/asked.rs` decides who gets it when a page opens a tool. A click in one of our own windows, or typing in a box there, keeps it there however late the page opens what was asked for. All tools and the dock's menus are cut out of the browser window while they are open (`Dock::popup_at`, `Tools::under`).

## Same as today, looked at again

- Net worth in All tools opens Settings while it is off: today's does too ("Off. Click for its switch in Settings").
- The run timer's strip has no close button in either game: today's has none. It is shut from the dock.

## Without a window, on a site, with the game closed

- **Price alerts** come from the icon by the clock (`tray::say`): the page script stands in for the browser's `Notification`, so no page is given a permission. Other sites get none, as before.
- **Boxes outside a tool** (Report an issue, the scan's area, a tooltip parked beside a tool that was shut): the page says `box` while one is up (`shared/native.ts` `tellBox`) and `Tools::any_open` counts it as an open tool. A new box of that kind has to say it too, or it isn't seen with no tool open.
- **Keys on a site**: the browser tells the app of Escape, Ctrl and Alt combinations and F keys before the site has them (`pages/src/windows.rs` `listen`); Escape, Ctrl + W, the overlay's key and the page's own go on to the page script. A key that types something (Shift + Space) it tells nobody of: that one is a Windows hotkey while a site has the keyboard (`platform.rs` `SiteKey`), gone again before the game's own hotkeys are set.
- **Sound**: `--autoplay-policy=no-user-gesture-required` only in the tools' browser folder. A site inside a tool is muted until the player clicks into it; the trade site beside a check and the sign-in window don't have the flag.
- **The game closes**: today's app goes on, so the page stays too: price history and alerts, whispers, live searches, a session that ends, saves. It says what it holds, hides, and goes to the low memory level after a second. The game's log is still followed. The same game again goes on with the same page, trade client and screen reader (`host.rs` `play`). For the other game the old page saves first, half a second at most, and then the new one starts (`tools.rs` `change_game`). The loot filter in use keeps asking for prices too, and writes them as with the game open.
- **No game yet**: two seconds after the overlay's window is up, the page starts for the game today's app would pick (the one chosen in Settings, else the last one played), hidden and resting (`overlay.rs` `before_game`). Not before first setup is done. Finding that game goes on with the same page; finding the other one changes game as above.
- **The trade site inside a tool is signed in**, as in today's app: pathofexile.com is shown there by the browser that has the login (folder `web`), every other site by the tools' own. Which goes where, and when its page sleeps and ends: `pages/src/signed.rs`; how it is joined and how to check it: `crates/signin/README.md`. An earlier build let the player sign in on the site inside the tools' own browser: that one drops the site's cookies and storage, and no other site's, each time it starts and at a sign-out.

## Put off

Put off until the features are in. Measured on 24 December on the devbox, once, headless, short of memory, with made-up prices: sizes are rough.

- **Memory growth per round** (every tool opened and closed, PoE 1, five rounds; PoE 2 and the comparison runs not done). Script memory after a forced collection: 25.5, 25.8, 26.1, 26.2, 26.4 MB, with the same 12,805 elements each time. The page's whole process: 114, 114, 158, 161, 163 MB. So it grows outside the script memory; what holds it isn't found. Next step: a memory-infra trace per round. The page grows in today's app too.
- **Unloading closed windows**: a try is kept in a patch outside the repo, never tested. It loses what a window only holds in memory (tree edits, open tabs, filters, scroll), so each window needs a look first.
- **Layers and web view size**: with everything closed one 14 MB screen layer is left at 2560x1440, in both games. With several windows open 40 to 124 MB, most of it layers that overlap (resize grips, Boss runs' long list at 28 MB, Settings' opening fade at 14 MB). A web view smaller than the overlay could move windows, as their places count from its full size; not checked.
- **The graphics process** (`--disable-gpu`, one process, a memory limit): with the laptop thread.
- **A cap on kept windows**: not started.
- **The first window** opens in 216 to 250 ms on the laptop, today's in 124.
- **PoE 2 memory** after opening every window: 402 MB on the laptop against 280 today, 209 of it in the page.
- **PoE 2 on Linux**: the page holds about 23 MB less in native than in today's app, before and after opening every window, and Ctrl + Space keeps about 30 MB after it closes.
- `goldens/pages/memory.config.ts` runs the two measuring tools; they are not tests.
