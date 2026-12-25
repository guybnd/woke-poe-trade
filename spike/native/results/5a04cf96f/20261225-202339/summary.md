# Test of the native app, 2026-12-25 09:23 UTC

Build 7b727016caeb, screen 2560x1440 at 150 %. 27 PASS, 1 FAIL, 1 NOT REACHED.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14.8 | 21 of 21 |  |
| taken-key-warning | PoE 1 | PASS | 11.9 | 6 of 6 |  |
| taken-key-warning/goes | PoE 1 | PASS | 6.5 | 6 of 6 |  |
| market | PoE 1 | NOT REACHED | 12.4 | 9 of 9 | no above there: woke-market-tracker, title, settings, small, close, window-keys, market-tabs, tab-Prices, tab-Map, tab-Movers, tab-Watchlist, find, box Search every price, note, note-undo, list, row-0, now, change, star, line, alerts |
| market-alert | PoE 1 | PASS | 5 | 8 of 8 |  |
| hotkeys | PoE 1 | PASS | 77.9 | 63 of 63 |  |
| item-info-pages | PoE 1 | PASS | 14.3 | 10 of 10 |  |
| builds-tree | PoE 1 | PASS | 12.1 | 5 of 5 |  |
| ctrl-space-search | PoE 1 | PASS | 5.1 | 10 of 10 |  |
| ctrl-space-search/keys | PoE 1 | PASS | 5 | 9 of 9 |  |
| ctrl-space-search/answers | PoE 1 | PASS | 4.7 | 2 of 2 |  |
| ctrl-space-search/over | PoE 1 | PASS | 5.3 | 5 of 5 |  |
| ctrl-space-search/recent | PoE 1 | PASS | 10 | 5 of 5 |  |
| ctrl-space-search/quick | PoE 1 | PASS | 10.5 | 1 of 1 |  |
| ctrl-space-search/setting | PoE 1 | PASS | 4.7 | 3 of 3 |  |
| taken-key-warning | PoE 2 | PASS | 11.7 | 6 of 6 |  |
| taken-key-warning/goes | PoE 2 | PASS | 6.5 | 6 of 6 |  |
| market | PoE 2 | FAIL | 12.4 | 8 of 9 | a click on Name sorts by it, a second the other way round |
| market-alert | PoE 2 | PASS | 5 | 8 of 8 |  |
| hotkeys | PoE 2 | PASS | 86.9 | 61 of 61 |  |
| item-info-pages | PoE 2 | PASS | 14.2 | 10 of 10 |  |
| builds-tree | PoE 2 | PASS | 12.1 | 5 of 5 |  |
| ctrl-space-search | PoE 2 | PASS | 5.1 | 10 of 10 |  |
| ctrl-space-search/keys | PoE 2 | PASS | 4.8 | 9 of 9 |  |
| ctrl-space-search/answers | PoE 2 | PASS | 4.9 | 2 of 2 |  |
| ctrl-space-search/over | PoE 2 | PASS | 5.3 | 5 of 5 |  |
| ctrl-space-search/recent | PoE 2 | PASS | 10 | 5 of 5 |  |
| ctrl-space-search/quick | PoE 2 | PASS | 10.5 | 1 of 1 |  |
| ctrl-space-search/setting | PoE 2 | PASS | 4.7 | 3 of 3 |  |

## market, PoE 2

- a click on Name sorts by it, a second the other way round: ["Ancient Infuser","Arcanist's Etcher","Architect's Orb","Armourer's Scrap"], ["Yugul's Orb of Sacrifice","Yaomac's Orb of Sacrifice","Vaal Siphoner","Vaal Orb"]

![](pictures/market-poe2-1.webp)

```
   6.25    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.28    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.31    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.34    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.37    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.40  did type 
   6.87  did move 
   7.33    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   7.34    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   7.44  did shot 0 0
   7.50    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   7.54  did right 
   7.64  did click 
   7.65    app: filters where …\data\market-window-poe2-18-24\user\Documents\My Games\Path of Exile 2
   7.65    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   8.06  did click 
   8.06    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,215]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["find",[795,336,940,32]],["box Search every price",[828,338,897,28]],["list",[784,379,962,38]],["row-0",[784,379,962,37]],["star",[800,384,27,
   8.06    app: filters where …\data\market-window-poe2-18-24\user\Documents\My Games\Path of Exile 2
   8.06    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,215]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["find",[795,336,940,32]],["box Search every price",[828,338,897,28]],["list",[784,379,962,38]],["row-0",[784,379,962,37]],["star",[800,384,27,
   8.46  did click 
```

## market, PoE 1: not reached

```
   6.28    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.31    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.34    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.37    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.40    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.43    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.46  did type 
   6.93  did move 
   7.38    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   7.50  did shot 0 0
   7.56    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   7.60  did right 
   7.70  did click 
   7.70    app: filters where …\data\market-window-poe1-4-10\user\Documents\My Games\Path of Exile
   7.71    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   8.11  did click 
   8.11    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,215]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["find",[795,336,940,32]],["box Search every price",[828,338,897,28]],["list",[784,379,962,38]],["row-0",[784,379,962,37]],["star",[800,384,27,
   8.12    app: filters where …\data\market-window-poe1-4-10\user\Documents\My Games\Path of Exile
   8.12    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,215]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["find",[795,336,940,32]],["box Search every price",[828,338,897,28]],["list",[784,379,962,38]],["row-0",[784,379,962,37]],["star",[800,384,27,
   8.51  did click 
```

## Seen on the way

- hotkeys, PoE 2: the clipboard was busy 1 ms, held by a program Windows won't name

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- taken-key-warning/goes: The game is left by its window closing and opening, not by Alt + Tab.
- market: Only the first list of prices is read. How the map and the graphs look is in the pictures.
- market-alert: Windows' own note of it: whether that shows is Windows' to say.
- hotkeys: That a tool then shows what it should is in tool-hotkeys and hovered-item-keys. Left out: hotkeyExternal opens the player's own browser; listedHotkey is on the net worth list; stricterHotkey saves the filter: filter-level-keys; looserHotkey saves the filter: filter-level-keys; reloadHotkey is only there with another setting on: filter-reload; the saved trade searches, which open the game's own site.
- item-info-pages: The player's browser isn't started: the app only says which address it would open.
- builds-tree: That every passive is in its place: the tests do, and the picture is for a person.
- ctrl-space-search/answers: That every answer is right: the devbox compares those with today's.
- ctrl-space-search/quick: Today's app, for which there is no such line.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
