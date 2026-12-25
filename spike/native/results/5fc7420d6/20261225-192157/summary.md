# Test of the native app, 2026-12-25 08:21 UTC

Build fb34b65c09be, screen 2560x1440 at 150 %. 28 PASS, 1 FAIL, 1 NOT REACHED.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14 | 21 of 21 |  |
| craft-scratch | PoE 1 | PASS | 10.8 | 8 of 8 |  |
| craft-item | PoE 1 | PASS | 16.1 | 19 of 19 |  |
| craft-pin | PoE 1 | PASS | 12.3 | 12 of 12 |  |
| lab-gems-card | PoE 1 | PASS | 6.5 | 6 of 6 |  |
| lab-gems | PoE 1 | PASS | 18.9 | 12 of 12 |  |
| market | PoE 1 | NOT REACHED | 12.4 | 9 of 9 | no above there: woke-market-tracker, title, settings, small, close, window-keys, market-tabs, tab-Prices, tab-Map, tab-Movers, tab-Watchlist, find, box Search every price, note, note-undo, list, row-0, now, change, star, line, alerts |
| market-alert | PoE 1 | PASS | 4.9 | 8 of 8 |  |
| flips-and-disenchant | PoE 1 | PASS | 28.2 | 21 of 21 |  |
| hotkeys | PoE 1 | PASS | 78.2 | 63 of 63 |  |
| item-info-card | PoE 1 | PASS | 8.2 | 13 of 13 |  |
| item-info-pages | PoE 1 | PASS | 14.3 | 10 of 10 |  |
| sessions-window | PoE 1 | PASS | 13.7 | 6 of 6 |  |
| sessions-record | PoE 1 | PASS | 22.6 | 9 of 9 |  |
| sessions-farming | PoE 1 | PASS | 13.2 | 9 of 9 |  |
| builds-window | PoE 1 | PASS | 19.5 | 10 of 10 |  |
| builds-tree | PoE 1 | PASS | 12.2 | 5 of 5 |  |
| craft-scratch | PoE 2 | PASS | 10.8 | 8 of 8 |  |
| craft-item | PoE 2 | PASS | 16.1 | 19 of 19 |  |
| craft-pin | PoE 2 | PASS | 12.2 | 12 of 12 |  |
| market | PoE 2 | FAIL | 12.3 | 8 of 9 | a click on Name sorts by it, a second the other way round |
| market-alert | PoE 2 | PASS | 4.9 | 8 of 8 |  |
| hotkeys | PoE 2 | PASS | 86.9 | 61 of 61 |  |
| item-info-card | PoE 2 | PASS | 8.1 | 13 of 13 |  |
| item-info-pages | PoE 2 | PASS | 14.1 | 10 of 10 |  |
| sessions-window | PoE 2 | PASS | 13.6 | 6 of 6 |  |
| sessions-record | PoE 2 | PASS | 22.4 | 9 of 9 |  |
| sessions-farming | PoE 2 | PASS | 13.1 | 9 of 9 |  |
| builds-window | PoE 2 | PASS | 19.4 | 10 of 10 |  |
| builds-tree | PoE 2 | PASS | 12.2 | 5 of 5 |  |

## market, PoE 2

- a click on Name sorts by it, a second the other way round: ["Ancient Infuser","Arcanist's Etcher","Architect's Orb","Armourer's Scrap"], ["Yugul's Orb of Sacrifice","Yaomac's Orb of Sacrifice","Vaal Siphoner","Vaal Orb"]

![](pictures/market-poe2-1.webp)

```
   6.24    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.27    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.30    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.33    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.36    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.39  did type 
   6.86  did move 
   7.32    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   7.33    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   7.42  did shot 0 0
   7.50    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   7.53  did right 
   7.63  did click 
   7.64    app: filters where …\data\market-window-poe2-21-27\user\Documents\My Games\Path of Exile 2
   7.64    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   8.04  did click 
   8.05    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,357,28]],["range-is",[1203,336,336,32]],["range",[1204,337,334,30]],["0",[1204,337
   8.05    app: filters where …\data\market-window-poe2-21-27\user\Documents\My Games\Path of Exile 2
   8.06    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,215]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["find",[795,336,940,32]],["box Search every price",[828,338,897,28]],["list",[784,379,962,38]],["row-0",[784,379,962,37]],["star",[800,384,27,
   8.45  did click 
```

## market, PoE 1: not reached

```
   6.28    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.31    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.34    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.38    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.41    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.44    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   6.46  did type 
   6.94  did move 
   7.38    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   7.50  did shot 0 0
   7.57    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   7.61  did right 
   7.71  did click 
   7.71    app: filters where …\data\market-window-poe1-7-13\user\Documents\My Games\Path of Exile
   7.72    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,
   8.12  did click 
   8.12    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,215]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["find",[795,336,940,32]],["box Search every price",[828,338,897,28]],["list",[784,379,962,38]],["row-0",[784,379,962,37]],["star",[800,384,27,
   8.13    app: filters where …\data\market-window-poe1-7-13\user\Documents\My Games\Path of Exile
   8.13    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-21",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]],["woke-market-tracker",[769,217,992,215]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["find",[795,336,940,32]],["box Search every price",[828,338,897,28]],["list",[784,379,962,38]],["row-0",[784,379,962,37]],["star",[800,384,27,
   8.53  did click 
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- craft-item: The odds: they are compared with today's in the unit tests.
- craft-pin: How it looks over the game: that is in the picture.
- lab-gems: What the numbers say: the same sums are compared with today's in the unit tests.
- market: Only the first list of prices is read. How the map and the graphs look is in the pictures.
- market-alert: Windows' own note of it: whether that shows is Windows' to say.
- flips-and-disenchant: What the numbers say: the same sums are compared with today's in the unit tests.
- hotkeys: That a tool then shows what it should is in tool-hotkeys and hovered-item-keys. Left out: hotkeyExternal opens the player's own browser; listedHotkey is on the net worth list; stricterHotkey saves the filter: filter-level-keys; looserHotkey saves the filter: filter-level-keys; reloadHotkey is only there with another setting on: filter-reload; the saved trade searches, which open the game's own site.
- item-info-card: The sites themselves don't load: only this PC answers. The damage of every kind of item: the tests hold it against today's app.
- item-info-pages: The player's browser isn't started: the app only says which address it would open.
- sessions-window: That the numbers are right: the part "sessions" and the tests hold them against today's app.
- builds-window: That gear, gems and levels are right: the tests hold them against today's app.
- builds-tree: That every passive is in its place: the tests do, and the picture is for a person.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
