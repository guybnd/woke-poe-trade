# Test of the native app, 2026-12-25 06:31 UTC

Build cfa234ab0865, screen 2560x1440 at 150 %. 3 PASS, 5 FAIL, 1 NOT REACHED.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14.3 | 21 of 21 |  |
| shared-trade-limit | PoE 1 | PASS | 27.9 | 4 of 4 |  |
| market | PoE 1 | FAIL | 12.6 | 8 of 9 | a click on Name sorts by it, a second the other way round |
| market-alert | PoE 1 | FAIL | 12.9 | 6 of 7 | the prices are saved |
| hotkeys | PoE 1 | NOT REACHED | 66.6 | 59 of 59 | the game is not in front |
| shared-trade-limit | PoE 2 | PASS | 27.7 | 4 of 4 |  |
| market | PoE 2 | FAIL | 12.4 | 6 of 9 | its names are the saved answers' (and 2 more) |
| market-alert | PoE 2 | FAIL | 13 | 6 of 7 | the prices are saved |
| hotkeys | PoE 2 | FAIL | 69 | 55 of 57 | woke-map-mods regexHotkey: heard once, and it does its one thing (and 1 more) |

## market, PoE 1

- a click on Name sorts by it, a second the other way round: ["Divine Orb","Exalted Orb","Gemcutter's Prism","500 div"], ["Wild Crystallised Lifeforce","Vivid Crystallised Lifeforce","Vaal Orb","Stacked Deck"]

![](pictures/market-poe1-1.webp)

```
   6.39    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.42    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.45    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.48    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.51  did type 
   6.97  did move 
   7.43    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   7.53  did shot 0 0
   7.60    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   7.64  did right 
   7.74  did click 
   7.74    app: filters where …\data\market-window-poe1-3-9\user\Documents\My Games\Path of Exile
   7.75    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   7.75    app: filters where …\data\market-window-poe1-3-9\user\Documents\My Games\Path of Exile
   8.15  did click 
   8.15    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,215]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["find",[795,336,940,32]],["box Search every price",[828,338,897,28]],["list",[784,379,962,38]],["row-0",[784,379,962,37]],["star",[800,384,27,
   8.16    app: filters where …\data\market-window-poe1-3-9\user\Documents\My Games\Path of Exile
   8.16    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,215]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["find",[795,336,940,32]],["box Search every price",[828,338,897,28]],["list",[784,379,962,38]],["row-0",[784,379,962,37]],["star",[800,384,27,
   8.16    app: filters where …\data\market-window-poe1-3-9\user\Documents\My Games\Path of Exile
   8.57  did click 
```

## market-alert, PoE 1

- the prices are saved: …\data\market-alert-poe1-4-10\woke-market

![](pictures/market-alert-poe1-1.webp)

```
  11.91  did front true
  11.93    app: window kept up by: the open overlay
  11.93    app: dock over the game: put away
  11.93    app: hotkey Shift + Space
  11.93    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1167,1325,22,40]]],"words":[]}
  11.96  did key 
  11.96  did front false
  11.98    app: the overlay is open, the mouse is on it
  12.26  did front false
  12.27    app: the overlay is shut by overlay.rs:2111
  12.27    app: window kept up by: dock
  12.27    app: dock over the game: whats-new, regex-library, market, scarab-flip
  12.27    app: overlay where {"areas":[["row-grip",[1167,1325,22,40]]],"words":[]}
  12.28    app: another one in front: in front is the game (0x66b06b6), the overlay is shut
  12.31  did key 
  12.31  did front true
  12.37  did move 
  12.37  did got 
  12.37  did front true
```

## market, PoE 2

- its names are the saved answers': 11 of 22: ["6286 div","1925 div","12 div","11 div","8.2 div"]
- each with its price: [["6286 div","Mirror of Kalandra"],["1925 div","Hinekora's Lock"],["12 div","Perfect Chaos Orb"],["11 div","Architect's Orb"]]
- a click on Name sorts by it, a second the other way round: ["Ancient Infuser","Arcanist's Etcher","11 div","Armourer's Scrap"], ["Yugul's Orb of Sacrifice","Yaomac's Orb of Sacrifice","Vaal Siphoner","Vaal Orb"]

![](pictures/market-poe2-1.webp)

![](pictures/market-poe2-2.webp)

![](pictures/market-poe2-3.webp)

```
   6.40    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.43    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.46    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.49  did type 
   6.96  did move 
   7.42    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   7.42    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   7.53  did shot 0 0
   7.59    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   7.63  did right 
   7.74  did click 
   7.74    app: filters where …\data\market-window-poe2-7-13\user\Documents\My Games\Path of Exile 2
   7.74    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   7.74    app: filters where …\data\market-window-poe2-7-13\user\Documents\My Games\Path of Exile 2
   8.14  did click 
   8.15    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,357,28]],["range-is",[1203,336,336,32]],["range",[1204,337,334,30]],["0",[1204,337
   8.15    app: filters where …\data\market-window-poe2-7-13\user\Documents\My Games\Path of Exile 2
   8.15    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,215]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["find",[795,336,940,32]],["box Search every price",[828,338,897,28]],["list",[784,379,962,38]],["row-0",[784,379,962,37]],["star",[800,384,27,
   8.16    app: filters where …\data\market-window-poe2-7-13\user\Documents\My Games\Path of Exile 2
   8.55  did click 
```

## market-alert, PoE 2

- the prices are saved: …\data\market-alert-poe2-8-14\woke-market-poe2

![](pictures/market-alert-poe2-1.webp)

```
  11.97  did up 
  11.97  did front true
  11.98    app: window kept up by: the open overlay
  11.98    app: dock over the game: put away
  11.99    app: hotkey Shift + Space
  11.99    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1192,1325,22,40]]],"words":[]}
  12.01  did key 
  12.01  did front false
  12.04    app: the overlay is open, the mouse is on it
  12.31  did front false
  12.32    app: the overlay is shut by overlay.rs:2111
  12.32    app: window kept up by: dock
  12.32    app: dock over the game: whats-new, regex-library, market
  12.32    app: overlay where {"areas":[["row-grip",[1192,1325,22,40]]],"words":[]}
  12.34    app: another one in front: in front is the game (0x71d086a), the overlay is shut
  12.36  did key 
  12.36  did front true
  12.42  did move 
  12.42  did got 
  12.43  did front true
```

## hotkeys, PoE 2

- woke-map-mods regexHotkey: heard once, and it does its one thing: heard 0 times, the game got "Ctrl+P", in front the game
- woke-map-mods regexHotkey: the key doesn't reach the game and none stays held: the game got "Ctrl+P", held: none

![](pictures/hotkeys-poe2-1.webp)

![](pictures/hotkeys-poe2-2.webp)

```
  60.88  did front false
  60.94  did front false
  61.01  did front false
  61.07  did front false
  61.13  did front false
  61.19  did front false
  61.26  did front false
  61.32  did front false
  61.38  did front false
  61.44  did front false
  61.50  did front false
  61.57  did front false
  61.63  did front false
  61.69  did front false
  61.75  did front false
  61.81  did front false
  61.88  did front false
  61.94  did front false
  62.01  did front false
```

## hotkeys, PoE 1: not reached

```
  58.21  did front false
  58.27  did front false
  58.33  did front false
  58.40  did front false
  58.46  did front false
  58.52  did front false
  58.58  did front false
  58.64  did front false
  58.71  did front false
  58.77  did front false
  58.83  did front false
  58.89  did front false
  58.96  did front false
  59.02  did front false
  59.08  did front false
  59.15  did front false
  59.21  did front false
  59.27  did front false
  59.34  did front false
  59.40  did front false
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- shared-trade-limit: That nothing goes past the limit is in small-price-check-bits.
- market: Only the first list of prices is read. How the map and the graphs look is in the pictures.
- market-alert: Windows' own note of it: whether that shows is Windows' to say.
- hotkeys: That a tool then shows what it should is in tool-hotkeys and hovered-item-keys. Left out: hotkeyExternal opens the player's own browser; listedHotkey is on the net worth list; stricterHotkey saves the filter: filter-level-keys; looserHotkey saves the filter: filter-level-keys; reloadHotkey is only there with another setting on: filter-reload; the saved trade searches, which open the game's own site.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
