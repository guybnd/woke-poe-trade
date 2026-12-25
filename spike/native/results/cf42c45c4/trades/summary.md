# Test of the native app, 2026-12-25 04:43 UTC

Build 45901bef9a7f, screen 2560x1440 at 150 %. 5 PASS, 4 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 13.8 | 21 of 21 |  |
| trades-window | PoE 1 | PASS | 114.1 | 29 of 29 |  |
| trades-item-menu | PoE 1 | PASS | 5.1 | 6 of 6 |  |
| trade-searches-window | PoE 1 | FAIL | 14.4 | 6 of 9 | a click in the page reaches it (and 2 more) |
| alert-live-search | PoE 1 | FAIL | 33.9 | 11 of 12 | one at the trade site, whose browser can't start: it says that it stopped |
| trades-window | PoE 2 | PASS | 114 | 29 of 29 |  |
| trades-item-menu | PoE 2 | PASS | 5.1 | 6 of 6 |  |
| trade-searches-window | PoE 2 | FAIL | 14.3 | 6 of 9 | a click in the page reaches it (and 2 more) |
| alert-live-search | PoE 2 | FAIL | 34 | 11 of 12 | one at the trade site, whose browser can't start: it says that it stopped |

## trade-searches-window, PoE 1

- a click in the page reaches it: ["up"]
- typing there reaches the page: []
- and not the filter: nothing

![](pictures/trade-searches-window-poe1-1.png)

![](pictures/trade-searches-window-poe1-2.png)

![](pictures/trade-searches-window-poe1-3.png)

```
   5.11    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-trade-searches",[103,116,819,324]],["filter",[118,170,789,51]],["box Filter every folder by name, tag…",[162,183,724,28]],["all",[123,226,237,38]],["pinned",[123,265,237,38]],["recent",[123,304,237,38]],["live",[123,343,237,38]],["new-folder",[123,382,237,38]],["list",[366,254,541,171]],["saved-rows",[366,254,541,129]],["saved-3",[366,254,541,42]],["name",[417,2
   5.15  did key 
   5.25  did click 
   5.26    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\trade-searches-poe1-4-10\user\Documents\My Games\Path of Exile
   5.26    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-trade-searches",[103,116,2355,1078]],["filter",[118,170,788,51]],["box Filter every folder by name, tag…",[162,183,723,28]],["all",[123,226,237,38]],["pinned",[123,265,237,38]],["recent",[123,304,237,38]],["live",[123,343,237,38]],["new-folder",[123,382,237,38]],["list",[366,254,540,925]],["saved-rows",[366,254,540,129]],["saved-1",[366,254,540,42]],["name",[417
   5.26    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\trade-searches-poe1-4-10\user\Documents\My Games\Path of Exile
   5.27    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\trade-searches-poe1-4-10\user\Documents\My Games\Path of Exile
   7.07  did shot 0 0
   7.17  did click 
   7.70    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\trade-searches-poe1-4-10\user\Documents\My Games\Path of Exile
   7.70    app: tools: the page opened woke-search (10)
   7.76    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\trade-searches-poe1-4-10\user\Documents\My Games\Path of Exile
   7.76    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\trade-searches-poe1-4-10\user\Documents\My Games\Path of Exile
   7.76    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
   7.77  ## picture taken
   7.82  did type 
   9.76    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\trade-searches-poe1-4-10\user\Documents\My Games\Path of Exile
   9.76    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\trade-searches-poe1-4-10\user\Documents\My Games\Path of Exile
  10.94  ## picture taken
  11.00  ## picture taken
```

## alert-live-search, PoE 1

- one at the trade site, whose browser can't start: it says that it stopped: , All, At the trade site, Pinned, https://www.pathofexile.com/trade/search/Standard/a/live, Live one, Recently opened, Live searches

![](pictures/alert-live-search-poe1-1.png)

```
  32.93  did up 
  32.93  did front true
  32.94    app: window kept up by: the open overlay
  32.94    app: dock over the game: put away
  32.94    app: hotkey Shift + Space
  32.94    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
  32.97  did key 
  32.97  did front false
  32.99    app: the overlay is open, the mouse is on it
  33.27  did front false
  33.28    app: the overlay is shut by overlay.rs:2027
  33.28    app: window kept up by: dock
  33.28    app: dock over the game: whats-new
  33.28    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
  33.29    app: another one in front: in front is the game (0x24609a8), the overlay is shut
  33.31  did key 
  33.31  did front true
  33.38  did move 
  33.38  did got 
  33.38  did front true
```

## trade-searches-window, PoE 2

- a click in the page reaches it: ["up"]
- typing there reaches the page: []
- and not the filter: nothing

![](pictures/trade-searches-window-poe2-1.png)

![](pictures/trade-searches-window-poe2-2.png)

![](pictures/trade-searches-window-poe2-3.png)

```
   5.10    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-trade-searches",[103,116,819,324]],["filter",[118,170,789,51]],["box Filter every folder by name, tag…",[162,183,724,28]],["all",[123,226,237,38]],["pinned",[123,265,237,38]],["recent",[123,304,237,38]],["live",[123,343,237,38]],["new-folder",[123,382,237,38]],["list",[366,254,541,171]],["saved-rows",[366,254,541,129]],["saved-3",[366,254,541,42]],["name",[417,2
   5.14  did key 
   5.25  did click 
   5.25    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\trade-searches-poe2-8-14\user\Documents\My Games\Path of Exile 2
   5.25    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-trade-searches",[103,116,2355,1078]],["filter",[118,170,788,51]],["box Filter every folder by name, tag…",[162,183,723,28]],["all",[123,226,237,38]],["pinned",[123,265,237,38]],["recent",[123,304,237,38]],["live",[123,343,237,38]],["new-folder",[123,382,237,38]],["list",[366,254,540,925]],["saved-rows",[366,254,540,129]],["saved-1",[366,254,540,42]],["name",[417
   5.26    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\trade-searches-poe2-8-14\user\Documents\My Games\Path of Exile 2
   5.27    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\trade-searches-poe2-8-14\user\Documents\My Games\Path of Exile 2
   7.06  did shot 0 0
   7.16  did click 
   7.69    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\trade-searches-poe2-8-14\user\Documents\My Games\Path of Exile 2
   7.70    app: tools: the page opened woke-search (10)
   7.74    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\trade-searches-poe2-8-14\user\Documents\My Games\Path of Exile 2
   7.76    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\trade-searches-poe2-8-14\user\Documents\My Games\Path of Exile 2
   7.76  ## picture taken
   7.76    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
   7.81  did type 
   9.76    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\trade-searches-poe2-8-14\user\Documents\My Games\Path of Exile 2
   9.76    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\trade-searches-poe2-8-14\user\Documents\My Games\Path of Exile 2
  10.87  ## picture taken
  10.93  ## picture taken
```

## alert-live-search, PoE 2

- one at the trade site, whose browser can't start: it says that it stopped: , All, At the trade site, Pinned, https://www.pathofexile.com/trade2/search/poe2/Standard/a/live, Live one, Recently opened, Live searches

![](pictures/alert-live-search-poe2-1.png)

```
  32.97  did up 
  32.97  did front true
  32.98    app: window kept up by: the open overlay
  32.98    app: dock over the game: put away
  32.98    app: hotkey Shift + Space
  32.98    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
  33.01  did key 
  33.01  did front false
  33.03    app: the overlay is open, the mouse is on it
  33.32  did front false
  33.32    app: the overlay is shut by overlay.rs:2027
  33.32    app: window kept up by: dock
  33.32    app: dock over the game: whats-new
  33.32    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
  33.33    app: another one in front: in front is the game (0x3240914), the overlay is shut
  33.36  did key 
  33.36  did front true
  33.42  did move 
  33.42  did got 
  33.42  did front true
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- trades-window: The game is a stand-in: nobody is invited. Whether the real game takes the lines.
- trades-item-menu: What Price, Trade and Wiki open: that is the price check's own test.
- trade-searches-window: The trade site itself: the page is one of this PC. A real search stays for a player's own session.
- alert-live-search: Its results are a page of this PC. The real trade site is never asked.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
