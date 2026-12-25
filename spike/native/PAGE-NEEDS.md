# What still needs the tools' page

The native app shows the tools that aren't native yet on one page of today's app, in WebView2. This is what that page does by itself, with none of its windows open. While any of it is wanted, the page starts with the app and stays. With none of it left, or all of it switched off, the page isn't started: it comes when a tool of it is opened or its key is pressed, and ends some time after the last one is shut.

Written from `crates/settings/src/page_needs.rs`. Don't edit it here: change the list there and run `WOKE_WRITE=1 cargo test -p woke-settings page_needs`. A test fails while the two differ.

How a line goes away:

- **a tool**: by itself, as soon as the build draws its window natively (`windows` in `crates/app/src/features.rs`). Its port has to do the work named here too. Wanted only while the tool is switched on.
- **a switch in Settings**, and **the app**: whoever takes the work over removes the line. The first is wanted only while that switch is on, the second always.

| Id | What the page does | Whose | Games | Taken over by | Where, in renderer/src/web |
|---|---|---|---|---|---|
| sessions | Writes down maps, sessions and deaths from the game's log, with the map of a price check; its icon | a tool: Sessions | both | Sessions | woke/analytics/WidgetSessionAnalytics.vue, woke/analytics/PlayRecorder.ts, woke/session-story/record.ts, woke/death-recap/record.ts |
| market | Price history and price alerts; its icon | a tool: Market | both | Market | woke/market/WidgetMarketTracker.vue, woke/market/collector.ts, woke/market/price-index.ts |
| flips | Follows prices; its icon | a tool: Flips | PoE 1 | Market | woke/scarab-flip/WidgetScarabFlip.vue |
| stacked-decks | Counts opened decks from the game's log; its icon | a tool: Stacked decks | PoE 1 | Market | woke/stacked-decks/WidgetStackedDecks.vue |
| mechanics | Follows the area you are in and prices; its icon, and its key over the game | a tool: League mechanics | both | Small tools | woke/mechanics/WidgetMechanics.vue, woke/mechanics/zone.ts |
| challenges | Its icon, and its key over the game | a tool: Challenges | PoE 1 | Small tools | woke/challenges/WidgetChallenges.vue |
| atlas | Its icon, by the area you are in | a tool: Atlas strategies | PoE 1 | Small tools | woke/atlas/WidgetAtlas.vue |
| atlas-marks | Marks a strategy on the game's atlas tree | a switch in Settings: Atlas strategies | PoE 1 | Small tools | woke/atlas/AtlasOverlay.vue |
| regexes | Its icon, with the regexes to put in the game's search | a tool: Regex library | both | Small tools | woke/regex-library/WidgetRegexLibrary.vue |
| essence-scan | Its scan by key, over the game; its icon. Adds the tool, with its key, as it's switched on, which only a page that runs then does | a tool: Essence scan | PoE 1 | On-screen reads | woke/essence-scan/WidgetEssenceScan.vue, overlay/OverlayWindow.vue |
| expedition | Its scan by key, over the game; its icon. Adds the tool, with its key, as it's switched on, which only a page that runs then does | a tool: Expedition Solver | PoE 2 | On-screen reads | woke/runeshape/WidgetRuneshapeScan.vue, overlay/OverlayWindow.vue |
| wickerman | Its icon | a tool: Wickerman | PoE 1 | On-screen reads | woke/wickerman/WickermanDock.vue |
| lab-gems | Follows prices; its icon | a tool: Lab gems | PoE 1 | Craft | woke/lab-gems/WidgetLabGems.vue |
| craft | Its key, over an item in the game | a tool: Craft | both | Craft | woke/craft/WidgetCraft.vue |
| builds | Follows your character and the build in use; its icon | a tool: PoB builds | both | PoB builds | woke/pob-builds/WidgetPobBuilds.vue, woke/pob-builds/active.ts, woke/pob-builds/character.ts |
| build-marks | Marks a build on the game's passive tree | a switch in Settings: PoB builds | both | PoB builds | woke/pob-builds/TreeOverlay.vue |
| net-worth | Reads your stash and writes down its worth and your sales; its icon and keys | a tool: Net worth | both | Net worth | woke/net-worth/WidgetNetWorth.vue, woke/net-worth/WidgetSalesPoe2.vue, woke/net-worth/run-store.ts, woke/net-worth/sales-store.ts |
| search | Its key, over the game | a tool: Search | both | Ctrl + Space | woke/search/WidgetSearch.vue |
| map-check | Checks the map under the mouse, by key | a switch in Settings: Map mods | both | Map mods | woke/map-mods/WidgetMapCheck.vue |
| item-info | The item info window and its keys: wiki, poedb, Craft of Exile, similar items, bookmarks | a switch in Settings: Item info hotkeys | both | Map mods | item-check/WidgetItemCheck.vue, item-check/hotkeyable-actions.ts |
| no-item | Says "No item under the mouse" | the app | both | Trades | woke/WokeOverlay.vue |
| first-save | The pop-up after the loot filter's first save | a switch in Settings: Loot filter editor | both | Loot filter | woke/WokeOverlay.vue, woke/loot-filter/NewFilePopup.vue |
| old-settings | Brings settings of older versions up to date as it starts | the app | both | Find what native still lacks | Config.ts |
| toolkit | The Toolkit icon's warnings: keys that another program holds or that are used twice, and in PoE 2 the game files it can't find | the app | both | nobody yet | woke/dock/ToolkitHealth.vue, woke/switchboard/hotkey-health.ts, woke/poe2/game-health.ts |
| whats-new | The What's new icon: an update's news and the Worth knowing line of the day | the app | both | nobody yet | woke/WokeOverlay.vue, woke/dock/WhatsNew.vue |

## Tools of the page that do nothing while they are shut

| Tool | Why it can wait |
|---|---|
| Disenchant (`woke-disenchant`) | Prices are followed only while it's open |
| Soul cores (`woke-soul-cores`) | Prices are followed only while it's open |
| Scrying (`woke-scrying`) | Reads your maps when it opens |
| Map mods (`woke-map-mods`) | Its window only makes regexes. The check by key has a line of its own |
| woke-map-check (`woke-map-check`) | The card of the check by key, which has a line of its own |
| Jewel searcher (`woke-megalo`) | Searches only while it's open |
| Watcher's Eye finder (`woke-watchers-eye`) | Searches only while it's open |
| woke-poe-re (`woke-poe-re`) | Another site in a window |
| Jewel searcher: Forbidden Flame and Flesh (`woke-forbidden`) | A tab of the Jewel searcher now |
| Settings (`settings`) | Saves as you change something, and as it shuts |
| item-check (`item-check`) | Its keys have a line of their own |
| Item search (`item-search`) | Opens Ctrl + Space, which has a line of its own |
