# What the native app still lacks

Today's app compared with the native one, feature by feature, in PoE 1 and PoE 2. Made on 24 December 2026 by reading the code of both. Nothing was run for it: "done" means the native code does it and the app calls it, not that it was seen over a real game.

## Counts

| | PoE 1 | PoE 2 | Rows |
|---|---|---|---|
| missing | 54 | 50 | 54 |
| written, not connected | 20 | 18 | 22 |
| being built | 15 | 15 | 16 |
| unclear | 6 | 6 | 6 |
| done | 21 | 21 | 22 |
| all | 116 | 110 | 120 |

A row is a feature or a group of small ones, so the counts show where work is left, not how much. A feature that is there but lacks a part has a row for the part. The "done" rows are the widest groups.

- **missing**: no native code does it. A stand-in or a fixed answer counts as missing.
- **written, not connected**: the code is there, the app never calls it.
- **being built**: a branch is on it now, or its branch exists for it.
- **unclear**: connected, but nothing shows that it works.

## Checked against

| What | Commit |
|---|---|
| Today's app, `master` | `3cbad2fc1` |
| All native parts, `claude/project-thread-b0g92h` (the merge branch) | `278c1ad8a` |
| `native-spike-windows` | `14bb52bb6` |
| `native-spike-background` | `6ae9ebc1e` |
| `native-spike-builds` | `d0ecdfe50` |
| `native-spike-settings` | `ff6b1547f` |

`native-spike-signin`, `native-spike-game-actions` and `native-spike-installer` are not on the remote. They exist on the devbox only: sign-in has a first draft, game actions one new file, the installer nothing yet. What they say they will do is marked "being built" and was not checked.

The merge branch moved while this was made: settings, setup, game log, builds, tray icon and single copy were connected in it today. This list has that in.

## The larger gaps, most noticed first

| # | Gap | Games | Size | Files it touches | At the same time as others? |
|---|---|---|---|---|---|
| 1 | Settings that change nothing: league, price check settings, look settings | both | M | new crate for reading them; then `app/src/overlay.rs`, `overlay/leagues.rs`, `panel`, `ui/src/theme.rs` | the reading part yes; the look part alone in `ui` |
| 2 | Dock while you play: icons and cards over the game, tools kept on screen, pins, loot filter card, What's new, Toolkit icon | both | L | `crates/dock`, `app/src/overlay.rs`, `app/src/platform.rs`, `pages/src/hover.rs` | yes, if one session owns the dock |
| 3 | Work with no tool open: sessions, deaths, trade whispers, price history, auto strictness, area level | both | L, or S if the browser stays loaded | `app/src/{host,tools}.rs`, `crates/background`, `filter-ui/src/ladder.rs` | needs Guy's choice: a loaded browser costs about 87 MB |
| 4 | Installer and updates | both | L | new crate, `app/src/{again,tray}.rs`, `pages/src/updates.rs` | yes |
| 5 | Loot filter in the game's folder: write, reload, banners, sounds | both | M | `app/src/{loot,overlay}.rs`, `filter-ui/src/{store,model,in_game}.rs` | yes; waits for Guy's yes |
| 6 | Newer item data for the native price check and filter | both | M | `app/src/{paths,overlay}.rs`, `pages/src/live_data.rs` | yes |
| 7 | Screen reading connected: essence scan, Expedition Solver, tree and atlas drawings, unidentified pictures | both | M | `app/src/{host,overlay,platform}.rs`, `panel/src/unid.rs` | after game actions, same files |
| 8 | Price check: item pickers, tier table, slow and no answer strips, save search, cluster picker | both | M to L | `crates/panel` only | yes |
| 9 | The game runs as admin: notice and restart as admin | both | S to M | new code, one call in `app/src/platform.rs`, `tray.rs` | yes |
| 10 | Alt to see through, screenshot tools, hide all, mouse Back, Ctrl + W | both | S to M | `app/src/{platform,overlay}.rs` | after game actions, same files |

Rows 2, 3, 5, 7 and 10 all meet in `app/src/overlay.rs`, so they need one session to join them.

## Spot checks of PAGES.md

- Nothing found against its "ready" windows: every call they make has an answer in the app. Read, not run.
- 26 windows open in the app, but only 13 are on the list of windows whose tests pass (`pages/src/lib.rs`). The other 13 are "unclear" below.
- Sites inside a tool: connected, but its own note says it was never run.
- Hover zones: written, and the app drops the message.
- Reports and performance: the pages' calls are answered, but nothing starts catching the native app's own crashes or counting its memory.

## All of it

In "Today", `web/` is `renderer/src/web/`. In "Native", paths start at `spike/native/crates/`. "Notice" is a guess at how much a player would miss it. "-" means the game doesn't have the feature.

| Feature | PoE 1 | PoE 2 | State | Who has it | Today | Native | Notice |
|---|---|---|---|---|---|---|---|
| League picked in Settings or by the setup window is used by the price check, prices and loot filter | missing | missing | missing | nobody | web/price-check, web/woke/shared/league-pick.ts (`leagueId`, `woke.poe2.leagueId`) | app/src/overlay/leagues.rs keeps its own pick in poe1/ or poe2/leagues.json; nothing reads the setting, so a league brought over from today's app is not used either | a lot |
| Dock cards: hover an icon while playing and get its card (offers, campaign step, essence, run timer and so on), its lines and counts | missing | missing | missing | nobody | web/woke/dock/{DockIcon,DockItem,DockShelf,shelf} | the native dock has icons only. The page's own row is hidden (app/src/host.rs `NATIVE`) | a lot |
| Dock icons that show in play, and take the mouse without opening the overlay | missing | missing | missing | nobody | main/src/woke/hover.ts, main/src/windowing/OverlayWindow.ts | native dock shows only while the overlay is open (app/src/overlay.rs `dock_up`) | a lot |
| Tools kept on screen while you play (run timer, campaign card) | missing | missing | missing | nobody | web/overlay/window-manager.ts (`invisible-on-blur`) | app/src/tools.rs `show(false)` hides the browser with the game in front | a lot |
| Work that goes on with no tool open: sessions and maps, deaths, trade whispers with sound, league mechanics, price history, auto strictness | missing | missing | missing | nobody | the page is always loaded: web/woke/{analytics,death-recap,trade,mechanics,market} | app/src/tools.rs ends the browser when the last tool shuts, and host.rs `rest` stops the log. crates/background/README.md lists what is lost. `WOKE_BROWSER=loaded` would keep the page | a lot |
| Newer item and stat data without an update, used by the native price check and loot filter | missing | missing | missing | nobody | web/woke/app/live-data.ts, main/src/woke/live-data.ts | pages/src/live_data.rs downloads for the pages only; app/src/paths.rs reads the files packed with the app. New league items stay unknown until an update | a lot |
| Path of Exile runs as admin: notice, Restart as admin, Always start as admin | missing | missing | missing | nobody | main/src/woke/run-as-admin.ts, main/src/AppTray.ts | setup/src/prefs.rs only stores the switch. Keys then silently do nothing | a lot |
| Trade site doesn't answer: strip with Try again and Browser, Try again after 5 s, stop at 10 s | missing | missing | missing | nobody | web/price-check/trade/{NoAnswer,SlowAnswer}.vue, ask-again.ts | panel/src/listings.rs shows only a clock | a lot |
| Dock card and icon: level buttons, wheel, reload, notice count, right-click Stricter and Looser | missing | missing | missing | nobody | web/woke/loot-filter/WidgetLootFilter.vue | the dock icon only opens the window | a lot |
| Price check switches: auto search (both keys), poe.ninja price first, instant price card, show seller, extra wait for the trade site | missing | missing | missing | nobody | web/price-check/settings-price-check.vue | always on or at the default; no code reads these keys | some |
| Pins: a card kept on screen, its place in town and in maps, see-through level | missing | missing | missing | nobody | web/woke/pins/ | no code | some |
| Note that the overlay is ready, with its key and version ("Say when the overlay is ready") | done | done | done | merge branch | web/overlay/LoadingAnimation.vue | app/src/overlay/ready.rs, 3 s once the game is in front. Never seen running |  |
| Start with Windows | missing | missing | missing | native-spike-settings (will build) | main/src/woke/setup.ts | setup/src/lib.rs has the switch, but the app gives no way to set it, so it is greyed out | some |
| A key another program holds, or two actions on one key: the warning on the dock (Toolkit icon) | missing | missing | missing | nobody | web/woke/dock/ToolkitHealth.vue, web/woke/switchboard/hotkey-health.ts | the Hotkeys page in Settings shows it (setup `hotkeys_failed`); nothing on the dock. Also for a missing Client.txt | some |
| Look settings on the native windows: UI size, text size, panel opacity, app colours, window art, Prices in | missing | missing | missing | nobody | web/woke/ui/{ui-size,text-scale,panel-opacity,app-colors,ui-art}.ts | ui/src/theme.rs is one fixed look. Tool pages do follow them | some |
| Hide all panels: the key hides everything and brings it back, with a note | missing | missing | missing | nobody | web/woke/shared/hide-all.ts, web/woke/switchboard/HiddenNote.vue | app/src/overlay.rs `HIDE_ALL` only closes what is open | some |
| Hold Alt to see the game through the overlay | missing | missing | missing | nobody | main/src/windowing/OverlayVisibility.ts | no code in app/src/platform.rs | some |
| Screenshot tools (Win+Shift+S, Print Screen) catch the overlay | missing | missing | missing | nobody | main/src/windowing/{snip-hold,foreground-watch}.ts | app/src/platform.rs hides the window as soon as the game loses focus | some |
| What's new in the dock: count, lines with Show me, New seals, Worth knowing | missing | missing | missing | nobody | web/woke/dock/WhatsNew.vue, web/woke/tab-bar/{news,worth-knowing}.ts | no code | some |
| First-run help: welcome card, names beside the dock's buttons | missing | missing | missing | nobody | web/woke/tab-bar/{WelcomeCard,RailWelcome}.vue | no code | some |
| Wickerman dock icon and viscera strip while playing | missing | - | missing | nobody | web/woke/wickerman/WickermanDock.vue | hidden with the page's dock row; the window itself opens | some |
| Cluster jewel size and type picker | missing | - | missing | nobody | web/woke/cluster-type/ClusterTypePick.vue | crates/panel shows the type, no picker | some |
| Mod tier table when you hover a mod | missing | missing | missing | nobody | web/woke/price-insight/mod-tip.ts | panel/src/row.rs | some |
| Save search button on listings and bulk | missing | missing | missing | nobody | web/woke/trade-searches/SaveSearchButton.vue | no code | some |
| A unique checked by name shows its mods as rows | missing | missing | missing | nobody | web/woke/item-lookup, RelatedItems.vue | app/src/overlay.rs `check_named` makes a check with no mods | some |
| Craft button in the price check's title bar | missing | missing | missing | nobody | web/price-check/PriceCheckWindow.vue | no code | some |
| Type a private league, refresh the league list | missing | missing | missing | nobody | web/woke/settings/LeagueChips.vue | the settings page takes one, but the native check doesn't follow it (first row) | some |
| Notices: prices waiting, old prices, wrong league, lost changes, update waiting | missing | missing | missing | nobody | web/woke/loot-filter/notices.ts | no code; History's switch for it changes nothing | some |
| Loot filter settings page: folder, reload through chat | missing | missing | missing | nobody | web/woke/loot-filter/loot-filter-editor.vue | the page opens in Settings; the native filter doesn't read the folder | some |
| Prices keep refreshing while you play, so the filter keeps being rewritten | missing | missing | missing | nobody | web/woke/market/collector.ts | net/src/prices/store.rs stops 20 minutes after prices were last asked for; nothing asks while you only play | some |
| Prices over a day old warn, over 3 days old write nothing | missing | missing | missing | nobody | web/woke/loot-filter/store.ts | filter-ui/src/store.rs `keep_written` has no age check | some |
| Current area level in the Alt + F card, chip and Preview; reminders in town | missing | missing | missing | nobody | web/woke/loot-filter/{store.ts,WidgetLootFilter.vue} | fixed at 83; needs the game log | some |
| Editor window: move, resize, stays open beside a check | missing | missing | missing | nobody | web/woke/loot-filter/FilterEditor.vue | app/src/overlay.rs `loot_place`: centred, and a check closes it | some |
| Mouse Back button closes the native windows and the overlay | missing | missing | missing | nobody | web/woke/ui/mouse-back-close.ts | only inside the loot filter (filter-ui/src/window.rs) | small |
| Ctrl + W goes back to the game, as Escape does | missing | missing | missing | nobody | main/src/windowing/OverlayWindow.ts `handleExtraCommands` | only `escape` is bound (app/src/overlay.rs) | small |
| Prices and answers in All tools' find box | missing | missing | missing | nobody | web/woke/tab-bar/TabBar.vue | dock/src/launcher.rs finds tools and takes a pasted item | small |
| Theme and size in the dock's layout pop-up; "Next time" keys | missing | missing | missing | nobody | web/woke/tab-bar/TabBar.vue, web/woke/dock/DockSettings.vue | dock/src/menus.rs | small |
| Game choice: Auto, PoE 1 or PoE 2, and the last game | missing | missing | missing | nobody | main/src/woke/game.ts, web/woke/settings/InstallPage.vue | always the game window that is found (app/src/overlay.rs `GameFound`). Usually right, and it switches without a restart; the setting does nothing | small |
| Own title of the game window (renamed or streamed clients) | done | done | done | merge branch | main/src/windowing/GameWindow.ts (`windowTitle`) | setup/src/game.rs `titles`; also the game picked in Settings, both without a restart. Never seen running |  |
| Second start says the app is already running | done | done | done | merge branch | main/src/AppTray.ts `notifyAlreadyRunning` | the first copy says it with a note from its icon (app/src/tray.rs). Never seen running |  |
| App log with what the native windows and hotkeys do; Log keys switch | done, but the switch | done, but the switch | done, but the switch | merge branch | main/src/RemoteLogger.ts, web/settings/debug.vue | one log for the app and its pages, also kept in `native-log.txt` in the data folder. Each hotkey is in it; "Log keys" (every key) isn't read | small |
| Old settings files (before version 18) are brought up to date when they are taken over | missing | missing | missing | nobody | web/Config.ts `upgradeConfig` | setup copies the file as it is; the page fixes it when a tool first opens. Until then the native keys read the old form | small |
| Open in a browser tab, `--listen` | missing | missing | missing | nobody | main/src/server.ts, main/src/AppTray.ts | no server | small |
| Taskbar id, so a pinned icon stays after an update | missing | missing | missing | native-spike-installer (devbox only, no code yet) | main/src/woke/app-id.ts | no code | small |
| Listed price bar for an item you have for sale | missing | missing | missing | nobody | web/woke/net-worth/ListedPriceBar.vue | no code; needs the sales log first | small |
| Magic items: remembered base type choice, its menu and thumbtack | missing | missing | missing | nobody | web/price-check/filters/FilterName.vue | panel/src/header.rs has a plain switch | small |
| Unidentified chip swaps in your identified copy of a rolled unique | missing | missing | missing | nobody | web/price-check/filters/FilterName.vue | panel/src/header.rs only switches the filter | small |
| Number tiles: right-click menu, Ctrl and Alt click | missing | missing | missing | nobody | web/woke/price-insight/StatHeader.vue | panel/src/list.rs | small |
| Gem tooltip on skill rows; rune names with tooltips | missing | missing | missing | nobody | web/price-check/filters/FilterModifier.vue | panel/src/{row,list}.rs, plain text | small |
| Disenchant or sell verdict | missing | - | missing | nobody | web/woke/disenchant | panel/src/chips.rs reads disenchant-verdict.json, which nothing writes | small |
| Search errors: countdown to the next try, why it waits, failure text on Load more | missing | missing | missing | nobody | web/price-check/trade/TradeListing.vue | panel/src/listings.rs shows a shorter message | small |
| Loot filter step on the unique's line in the side list | missing | - | missing | nobody | web/woke/loot-filter/UniqueTierLine.vue | panel/src/related.rs shows drop rarity only | small |
| Small listing texts: hover lines, count bar, Currency Exchange note, bulk menu on hover | missing | missing | missing | nobody | web/price-check/trade/TradeListing.vue | panel/src/listings.rs | small |
| Small filter pieces: card keeps its place after a restart, Retry on a failed load, Undo on the key note, file window for sharing, falling labels in Preview, pasted mods in search, settled league start | missing | missing | missing | nobody | web/woke/loot-filter/ | filter-ui/src/{card/mod,window,share_box,find}.rs, pages/preview.rs | small |
| Price check settings page: currency, Merchant only, rolls %, mods ticked on rares, magic base, stock filter, folded listings, account name ("You") | written, not connected | written, not connected | written, not connected | nobody | web/price-check/settings-price-check.vue, create-item-filters.ts | price/src/filters/item_filters.rs `Options` has them, but app/src/overlay.rs always uses `Options::new(league)` and net/src/client.rs an empty account name. The page opens and changes nothing | a lot |
| Essence scan | written, not connected | - | written, not connected | native-spike-builds | main/src/woke/essence-scan-vision.ts | crates/screen; the app doesn't include it | a lot |
| Expedition Solver | - | written, not connected | written, not connected | native-spike-builds | main/src/woke/runeshape-*.ts | same | a lot |
| Item pickers: Megalomaniac, Forbidden jewels, keystones, rings, radius and so on | written, not connected | written, not connected | written, not connected | nobody | web/price-check/filters/pickers/ | price/src/filters/pickers.rs and the search; no screen in crates/panel | a lot |
| Filter written to the game's own folder | written, not connected | written, not connected | written, not connected | native-spike-filter; waits for Guy's yes | main/src/woke/loot-filter.ts | filter-ui/src/store.rs `Disk::for_game`; app/src/loot.rs `IN_GAME` is false on purpose. Guy has to say yes | a lot |
| Reload the filter in the game: buttons and key | written, not connected | written, not connected | written, not connected | native-spike-filter; waits for Guy's yes | web/woke/loot-filter/store.ts | app/src/loot.rs `reload`, held back by `IN_GAME`. The key would still do nothing with it on (app/src/overlay.rs `filter_key`) | a lot |
| Auto strictness follows your maps, with a note, Undo and Resume | written, not connected | written, not connected | written, not connected | nobody | web/woke/loot-filter/store.ts | filter-ui/src/ladder.rs `target` and `push_area` are called only by tests; needs the game log | a lot |
| Warning that the game is in true fullscreen, where nothing can draw over it | done | done | done | merge branch | main/src/main.ts:96 | app/src/host.rs `play`, a note from the icon once a run. Never seen running |  |
| Hover zones: pins, cards, toasts and kept tooltips of the pages take the mouse over the game | written, not connected | written, not connected | written, not connected | native-spike-windows | main/src/woke/hover.ts | pages/src/hover.rs; app/src/overlay.rs `asked` drops `Said::Zones` | some |
| Crash of the native app is caught and offered to report | written, not connected | written, not connected | written, not connected | native-spike-windows | main/src/woke/crash-reports.ts | pages/src/reports.rs `catch_panics` has no caller. Problems in the pages are kept and offered | some |
| Your build drawn on the game's passive tree | written, not connected | written, not connected | written, not connected | native-spike-builds | main/src/woke/tree-overlay.ts, web/woke/pob-builds/TreeOverlay.vue | same | some |
| Atlas tree drawn in the game, and read from a picture | written, not connected | - | written, not connected | native-spike-builds | web/woke/atlas/AtlasOverlay.vue | same | some |
| Unidentified uniques: likeliest first, from the item's picture | written, not connected | written, not connected | written, not connected | native-spike-builds | main/src/woke/unid-art.ts | screen/src/{art,unid}.rs; neither the app nor the native picker asks it | some |
| 24 h prices and your own checks in the price chart | written, not connected | written, not connected | written, not connected | nobody | web/woke/price-insight/{PriceHistoryChart.vue,useCheckLog.ts} | panel/src/prices.rs always gives an empty `Kept` | some |
| Banners: wrong filter in game, game couldn't load it, older version | written, not connected | written, not connected | written, not connected | native-spike-filter | web/woke/loot-filter/store.ts | filter-ui/src/in_game.rs `game_uses` has no caller in the app | some |
| Your Path of Building build in the filter | written, not connected | written, not connected | written, not connected | nobody | web/woke/loot-filter/{BuildSection.vue,build-input.ts} | the rules are written; filter-ui/src/store.rs always gives `build: None` | some |
| Sounds of a pack are copied beside the filter on every save; your own sounds in subfolders | written, not connected | written, not connected | written, not connected | native-spike-filter | main/src/woke/loot-filter.ts | filter-ui/src/model.rs copies only when you pick one. Once the filter is in the game, those rules would be silent | some |
| Last league's first-day prices as a fallback in a packed app | written, not connected | - | written, not connected | nobody | web/woke/loot-filter/day1-prices.ts | app/src/loot.rs `day1` reads a path in the source tree, so a packed app finds none | some |
| Performance page counts the native app | written, not connected | written, not connected | written, not connected | native-spike-windows | main/src/woke/perf.ts | pages/src/perf.rs `watch` has no caller, so the page is empty | small |
| Trade calls of the pages wait for each other with the stash sync | written, not connected | written, not connected | written, not connected | native-spike-background | main/src/woke/trade-traffic.ts | background `trade_started` has no caller | small |
| Map mods read off the screen for Sessions and deaths | written, not connected | - | written, not connected | native-spike-builds | main/src/woke/map-scan.ts | same | small |
| Mageblood legacy lookup | - | written, not connected | written, not connected | nobody | web/price-check/filters/poe2/MagebloodLookup.vue | price/src/trade/request.rs; no screen | small |
| Installer | being built | being built | being built | native-spike-installer (devbox only, no code yet) | main/electron-builder.yml | no code yet; the app runs from a folder | a lot |
| Updates by themselves: check at start and every 6 h, download, install on quit, with the game closed or while idle, the "ready" note, release notes | being built | being built | being built | native-spike-installer (devbox only, no code yet) | main/src/AppUpdater.ts, main/src/woke/update-install.ts | pages/src/updates.rs only asks GitHub when you click Check, and links to the release | a lot |
| Hovered item to a tool: Alt + C craft, Alt + M map check, item info, wiki, poedb, Craft of Exile, similar items, bookmarks | being built | being built | being built | native-spike-game-actions (devbox only, not pushed) | main/src/shortcuts/Shortcuts.ts, web/woke/hotkey-defs.ts | app/src/overlay.rs `other` says "This tool isn't in the native app yet"; pages `tell::item` is ready | a lot |
| Tool keys that aren't "open the window": Ctrl + Space search, lab, trade search, Alt + T tree, campaign, run timer | being built | being built | being built | native-spike-game-actions (devbox only, not pushed) | web/woke/hotkey-defs.ts | same; only a plain `tool:id` key opens a window | a lot |
| Stash search asked by a tool (regex library, map mods, search, atlas) | being built | being built | being built | native-spike-game-actions (devbox only, not pushed) | main/src/shortcuts/text-box.ts | app/src/overlay.rs `asked` drops `Said::StashSearch`; the saved searches' own keys work | a lot |
| Sessions window | being built | being built | being built | native-spike-background | web/woke/analytics | app/src/tools.rs leaves it out of `READY`; answers are in crates/background and its last commits aren't merged | a lot |
| Trades window: offers, replies, sales log | being built | being built | being built | native-spike-background | web/woke/trade | same | a lot |
| Market window and price history | being built | being built | being built | native-spike-background | web/woke/market, main/src/woke/market-store.ts | same | a lot |
| Net worth: stash, sales, history | being built | being built | being built | native-spike-background, native-spike-signin (devbox only, not pushed) | web/woke/net-worth, main/src/woke/personal | crates/background `site`; never `signed` in the app, never run against the site | a lot |
| One pathofexile.com login for every tool, and sign-in from Settings and Net worth | being built | being built | being built | native-spike-signin (devbox only, not pushed) | main/src/woke/personal | today's native sign-in serves the price check only (app/src/web.rs) and was never tried with a real login | a lot |
| Trade keys: next step, busy, skip | being built | being built | being built | native-spike-game-actions (devbox only, not pushed) | web/woke/hotkey-defs.ts | same. The Trades window itself isn't open yet either | some |
| Chat lines asked by a tool (invite, trade, whisper back) | being built | being built | being built | native-spike-game-actions (devbox only, not pushed) | main/src/shortcuts/text-box.ts | `Said::Chat` is dropped; the price check's own whispers work | some |
| Stacked decks window | being built | - | being built | native-spike-background | web/woke/stacked-decks | as Sessions | some |
| PoE 2 stash sync on entering a town | - | being built | being built | native-spike-background, native-spike-signin (devbox only, not pushed) | main/src/woke/personal/poe2-stash-sync.ts | as Net worth | some |
| Character sync (Builds, challenges, trees) | being built | being built | being built | native-spike-background, native-spike-signin (devbox only, not pushed) | main/src/woke/personal | as Net worth | some |
| Go back to the previous version | being built | being built | being built | native-spike-installer (devbox only, no code yet) | main/src/woke/rollback.ts | pages/src/updates.rs says it isn't offered | small |
| Click a hotkey field and press the new key | unclear | unclear | unclear | native-spike-windows | web/settings/HotkeyInput.vue | Settings opens now; whether Alt or the overlay's own key reach the field was not tried | some |
| Sites inside a tool: poe.re, poelab, trade site, wiki, poedb, challenge guide | unclear | unclear | unclear | native-spike-windows | `<webview>` in web/woke/{regex-library,lab,trade-searches,challenges} | pages/src/{sites,windows}.rs, connected in app/src/tools.rs. Its own note says "Not run yet" | some |
| Settings, Craft, search, item info, map check, Campaign, Run timer, Mechanics, Builds, Atlas, Lab, poe.re, Forbidden: the window opens and works | unclear | unclear | unclear | native-spike-windows | web/woke, web/item-check, web/settings | app/src/tools.rs `READY` opens them, but they are not on pages/src/lib.rs `READY` (the 13 whose tests pass) | some |
| First setup window | unclear | unclear | unclear | native-spike-settings | main/src/woke/setup.ts, web/woke/setup | app/src/host.rs `open_setup`, from the tray. Answers compared with today's; the window itself was never seen. It opens by itself on a first start too | some |
| Notices in the overlay: settings restored from a backup, crash last time, update ready | unclear | unclear | unclear | merge branch | web/woke/app/AppNotices.vue | the page can show them, but only while a tool is open; not seen running | small |
| Loot filter chip's menu, focus after dragging a roll bar | unclear | unclear | unclear | nobody | web/woke/loot-filter/FilterVerdictChip.vue | panel/src/{filter_chip,slider}.rs, not compared fully | small |
| Reading items, search filters, presets, trade searches, listings, bulk exchange | done | done | done | merge branch | web/price-check, parser | crates/core, price, net, panel. Compared with today's answers on real items |  |
| Price check keys, pin, drag, resize, reopen, fade, circle on the item, first-use tour | done | done | done | merge branch | web/price-check/PriceCheckWindow.vue | app/src/overlay.rs, app/src/overlay/place.rs |  |
| Instant poe.ninja card and side lists | done | done | done | merge branch | web/woke/price-insight, related items | app/src/overlay.rs, panel/src/{ninja,related}.rs |  |
| Map, waystone, Valdo, Nightmare, Ultimatum and Temple strips; item chips; roll bar; add a mod; gem versions | done | done | done | merge branch | web/woke/{map-mods,valdo,vaults}, web/price-check | panel/src |  |
| League list and new league offer on the check itself | done | done | done | merge branch | web/background/Leagues.ts | app/src/overlay/leagues.rs |  |
| Hideout travel, whispers, sign-in from the check (never tried on the real site) | done | done | done | merge branch | web/woke/hideout-travel | panel/src/travel.rs, app/src/web.rs |  |
| Loot filter editor: all pages, profiles, share codes, history, steps, base ranks, own rules (in the app's own folder) | done | done | done | merge branch | web/woke/loot-filter | crates/filter-ui, crates/loot |  |
| Alt + F card, Go to rule, stricter and looser keys | done | done | done | merge branch | web/woke/loot-filter/WidgetLootFilter.vue | filter-ui/src/card, app/src/overlay.rs |  |
| PoE 2: only names the game knows are written | - | done | done | merge branch | web/woke/loot-filter/poe2/filter-names.ts | loot/src/names2.rs |  |
| Dock: icons, pin, reorder, move, rename, remove and undo, layout and size, All tools, paste an item | done | done | done | merge branch | web/woke/tab-bar/TabBar.vue | crates/dock |  |
| Every key registered from the settings, the game's own keys kept free, rescue key | done | done | done | merge branch | main/src/shortcuts/Shortcuts.ts | settings/src/keys.rs, app/src/platform.rs |  |
| Chat command keys (/hideout, /exit, @last), saved stash searches' keys, Ctrl + wheel in the stash, clipboard put back | done | done | done | merge branch | main/src/shortcuts | app/src/platform.rs |  |
| Overlay follows the game window, both games, dimmed background, click beside to leave | done | done | done | merge branch | main/src/windowing | app/src/platform.rs, app/src/overlay.rs |  |
| Icon by the clock with settings, setup, config folder, reset key and quit; one copy at a time; app icon choice | done | done | done | merge branch | main/src/AppTray.ts | app/src/{tray,again}.rs. Landed today, never seen running |  |
| Taking over today's settings, looks, filters and saved lists on the first start | done | done | done | merge branch | (new) | setup/src/{import,storage}.rs, app/src/host.rs `today`. Logins stay behind on purpose |  |
| One settings file with backups, damaged-file rescue and the app's own switches | done | done | done | merge branch | main/src/host-files/ConfigStore.ts, main/src/woke/app-prefs.ts | crates/setup |  |
| Regex library, Trade searches, Boss runs, Map mods, Jewel searcher windows | done | done | done | merge branch | web/woke | app/src/tools.rs, crates/pages |  |
| Lab gems, Disenchant, Soul cores, Wickerman, Scrying, Challenges, Flips, Watcher's Eye windows | done | - | done | merge branch | web/woke | app/src/tools.rs, crates/pages |  |
| Path of Building files: read, import, move, delete, timeless jewels | done | done | done | merge branch | main/src/woke/pob-*.ts | crates/pob, joined in app/src/host.rs |  |
| Following Client.txt while a tool is open | done | done | done | merge branch | main/src/host-files/GameLogWatcher.ts | crates/background, joined in app/src/host.rs |  |
| Pages: prices, trade calls counted with the price check, lab picture, issue report, newer data for the pages | done | done | done | merge branch | main/src/{proxy,server}.ts | crates/pages |  |
| Not needed: draw with the graphics card (native always does), restart to change game, restarting the input hook after sleep (native keeps no hook all the time) | done | done | done | merge branch | main/src/woke/app-prefs.ts, main/src/main.ts |  |  |
