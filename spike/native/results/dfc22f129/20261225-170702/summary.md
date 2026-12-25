# Test of the native app, 2026-12-25 06:07 UTC

Build 2307990d8323, screen 2560x1440 at 150 %. 16 PASS, 10 FAIL, 4 NOT REACHED.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14.6 | 21 of 21 |  |
| craft-scratch | PoE 1 | NOT REACHED | 13.5 | 7 of 7 | no Remove it: layout, all-tools, tool-2, tool-3, tool-16, grip, row-grip, woke-craft, craft-type, craft-base, rarity-normal, rarity-magic, rarity-rare, ilvl-box, box , ilvl-slider, ilvl-range, ilvl-tick-68, ilvl-tick-75, ilvl-tick-82, ilvl-tick-84, ilvl-tick-86, uncorrupt, white, rail, orb-chaos, or |
| craft-item | PoE 1 | FAIL | 25.2 | 16 of 19 | Undo goes one back, to what it was (and 2 more) |
| craft-pin | PoE 1 | NOT REACHED | 11.9 | 1 of 1 | the game is not in front |
| market | PoE 1 | FAIL | 12.5 | 8 of 9 | a click on Name sorts by it, a second the other way round |
| market-alert | PoE 1 | FAIL | 13.2 | 6 of 7 | the prices are saved |
| hovered-item-keys | PoE 1 | PASS | 14.8 | 13 of 13 |  |
| item-info-card | PoE 1 | FAIL | 8.3 | 12 of 13 | in a big window, on the same side |
| item-info-pages | PoE 1 | FAIL | 18.1 | 9 of 10 | pressed again, it is the player's own browser |
| scan-results-essence | PoE 1 | PASS | 15.7 | 8 of 8 |  |
| scan-key-from-the-start | PoE 1 | PASS | 3.7 | 3 of 3 |  |
| scan-key-switched-on | PoE 1 | PASS | 12.8 | 6 of 6 |  |
| mechanics-window | PoE 1 | PASS | 21.8 | 17 of 17 |  |
| regex-window | PoE 1 | PASS | 24.3 | 9 of 9 |  |
| regex-site | PoE 1 | PASS | 11.4 | 9 of 9 |  |
| craft-scratch | PoE 2 | NOT REACHED | 13.4 | 7 of 7 | no Remove it: layout, all-tools, tool-2, tool-3, tool-16, grip, row-grip, woke-craft, craft-type, craft-base, rarity-normal, rarity-magic, rarity-rare, ilvl-box, box , ilvl-slider, ilvl-range, ilvl-tick-68, ilvl-tick-75, ilvl-tick-82, ilvl-tick-84, ilvl-tick-86, uncorrupt, white, rail, orb-exalt, or |
| craft-item | PoE 2 | FAIL | 31 | 16 of 19 | Undo goes one back, to what it was (and 2 more) |
| craft-pin | PoE 2 | NOT REACHED | 11.9 | 1 of 1 | the game is not in front |
| market | PoE 2 | FAIL | 12.4 | 6 of 9 | its names are the saved answers' (and 2 more) |
| market-alert | PoE 2 | FAIL | 12.9 | 6 of 7 | the prices are saved |
| hovered-item-keys | PoE 2 | PASS | 14.9 | 13 of 13 |  |
| item-info-card | PoE 2 | FAIL | 8.2 | 12 of 13 | in a big window, on the same side |
| item-info-pages | PoE 2 | FAIL | 18.1 | 9 of 10 | pressed again, it is the player's own browser |
| scan-results-expedition | PoE 2 | PASS | 15.4 | 5 of 5 |  |
| scan-results-area | PoE 2 | PASS | 15.6 | 8 of 8 |  |
| scan-key-from-the-start | PoE 2 | PASS | 3.6 | 3 of 3 |  |
| scan-key-switched-on | PoE 2 | PASS | 13 | 6 of 6 |  |
| mechanics-window | PoE 2 | PASS | 21.8 | 17 of 17 |  |
| regex-window | PoE 2 | PASS | 24.3 | 9 of 9 |  |
| regex-site | PoE 2 | PASS | 11.4 | 9 of 9 |  |

## craft-item, PoE 1

- Undo goes one back, to what it was: at step-1: ["+75 to maximum Life","Minions have 13% increased Movement Speed","36% increased Mana Regeneration Rate","20% increased Lightning Damage"], not ["+75 to maximum Life","","","Minions have 13% increased Movement Speed","36% increased Mana Regeneration Rate","20% increased Lightning Damage","","",""]
- Redo goes forward: at step-1: ["+75 to maximum Life","Minions have 13% increased Movement Speed","36% increased Mana Regeneration Rate","20% increased Lightning Damage"]
- not pinned it goes with the overlay

![](pictures/craft-item-poe1-1.webp)

![](pictures/craft-item-poe1-2.webp)

![](pictures/craft-item-poe1-3.webp)

```
   3.14  did front true
   3.15    app: window kept up by: the open overlay
   3.15    app: dock over the game: put away
   3.15    app: hotkey Shift + Space
   3.15    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
   3.18  did key 
   3.18  did front false
   3.20    app: the overlay is open, the mouse is on it
   3.49  did front false
   3.49    app: the overlay is shut by overlay.rs:2111
   3.49    app: window kept up by: dock
   3.49    app: dock over the game: whats-new
   3.50    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   3.50    app: tools: none open, the browser window rests
   3.51    app: another one in front: in front is the game (0x75e0462), the overlay is shut
   3.53  did key 
   3.53  did front true
   3.60  did move 
   3.60  did got Ctrl+C
   3.60  did front true
```

## market, PoE 1

- a click on Name sorts by it, a second the other way round: ["Divine Orb","Exalted Orb","Gemcutter's Prism","500 div"], ["Wild Crystallised Lifeforce","Vivid Crystallised Lifeforce","Vaal Orb","Stacked Deck"]

![](pictures/market-poe1-1.webp)

```
   6.38    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,337,334,30]],["0",[1204,337
   6.42    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,337,334,30]],["0",[1204,337
   6.45    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,337,334,30]],["0",[1204,337
   6.48    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,337,334,30]],["0",[1204,337
   6.50  did type 
   6.98  did move 
   7.44    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,337,334,30]],["0",[1204,337
   7.54  did shot 0 0
   7.61    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,337,334,30]],["0",[1204,337
   7.65  did right 
   7.75  did click 
   7.75    app: filters where …\data\market-window-poe1-5-11\user\Documents\My Games\Path of Exile
   7.76    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,337,334,30]],["0",[1204,337
   7.76    app: filters where …\data\market-window-poe1-5-11\user\Documents\My Games\Path of Exile
   8.16  did click 
   8.17    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,215]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["find",[795,336,940,32]],["box Search every price",[828,338,897,28]],["list",[784,379,962,38]],["row-0",[784,379,962,37]],["star",[800,384,27,27]],["alerts",[1304,385,14
   8.17    app: filters where …\data\market-window-poe1-5-11\user\Documents\My Games\Path of Exile
   8.17    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,215]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["find",[795,336,940,32]],["box Search every price",[828,338,897,28]],["list",[784,379,962,38]],["row-0",[784,379,962,37]],["star",[800,384,27,27]],["alerts",[1304,385,14
   8.18    app: filters where …\data\market-window-poe1-5-11\user\Documents\My Games\Path of Exile
   8.58  did click 
```

## market-alert, PoE 1

- the prices are saved: …\data\market-alert-poe1-6-12\woke-market

![](pictures/market-alert-poe1-1.webp)

```
  12.08  did up 
  12.08  did front true
  12.09    app: window kept up by: the open overlay
  12.09    app: dock over the game: put away
  12.09    app: hotkey Shift + Space
  12.09    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1167,1325,22,40]]],"words":[]}
  12.12  did key 
  12.12  did front false
  12.14    app: the overlay is open, the mouse is on it
  12.42  did front false
  12.43    app: the overlay is shut by overlay.rs:2111
  12.43    app: window kept up by: dock
  12.43    app: dock over the game: whats-new, regex-library, market, scarab-flip
  12.43    app: overlay where {"areas":[["row-grip",[1167,1325,22,40]]],"words":[]}
  12.45    app: another one in front: in front is the game (0x5ca0918), the overlay is shut
  12.47  did key 
  12.47  did front true
  12.53  did move 
  12.53  did got 
  12.53  did front true
```

## item-info-card, PoE 1

- in a big window, on the same side: [1188,600,484,240], then [888,87,1534,1265]

![](pictures/item-info-card-poe1-1.webp)

```
   7.24  did front true
   7.25    app: window kept up by: the open overlay
   7.25    app: dock over the game: put away
   7.25    app: hotkey Shift + Space
   7.25    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
   7.29  did key 
   7.29  did front false
   7.29    app: the overlay is open, the mouse is on it
   7.59  did front false
   7.59    app: the overlay is shut by overlay.rs:2111
   7.59    app: window kept up by: dock
   7.59    app: dock over the game: whats-new
   7.59    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   7.59    app: tools: none open, the browser window rests
   7.61    app: another one in front: in front is the game (0x4c40836), the overlay is shut
   7.63  did key 
   7.63  did front true
   7.69  did move 
   7.69  did got Ctrl+C
   7.69  did front true
```

## item-info-pages, PoE 1

- pressed again, it is the player's own browser: not said of https://poedb.tw/us/Reaver_Sword

![](pictures/item-info-pages-poe1-1.webp)

```
   5.50  did front true
   5.51    app: window kept up by: the open overlay
   5.51    app: dock over the game: put away
   5.51    app: hotkey Shift + Space
   5.51    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
   5.54  did key 
   5.54  did front false
   5.56    app: the overlay is open, the mouse is on it
   5.86  did front false
   5.86    app: the overlay is shut by overlay.rs:2111
   5.86    app: window kept up by: dock
   5.86    app: dock over the game: whats-new
   5.86    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   5.86    app: tools: none open, the browser window rests
   5.87    app: another one in front: in front is the game (0x116002e), the overlay is shut
   5.90  did key 
   5.90  did front true
   5.96  did move 
   5.96  did got 
   5.96  did front true
```

## craft-item, PoE 2

- Undo goes one back, to what it was: at step-1: ["+94 to maximum Life","12% increased Chaos Damage","+37% to Fire Resistance","+33% to Lightning Resistance","+34% to Cold Resistance"], not ["+94 to maximum Life","12% increased Chaos Damage","","+37% to Fire Resistance","+33% to Lightning Resistance","+34% to Cold Resistance"]
- Redo goes forward: at step-1: ["+94 to maximum Life","12% increased Chaos Damage","+37% to Fire Resistance","+33% to Lightning Resistance","+34% to Cold Resistance"]
- not pinned it goes with the overlay

![](pictures/craft-item-poe2-1.webp)

![](pictures/craft-item-poe2-2.webp)

![](pictures/craft-item-poe2-3.webp)

```
   8.56  did front false
   8.62  did front false
   8.69  did front false
   8.75  did front false
   8.81  did front false
   8.87  did front false
   8.94  did front false
   9.00  did front false
   9.06  did front false
   9.12  did front false
   9.19  did front false
   9.25  did front false
   9.31  did front false
   9.37  did front false
   9.44  did front false
   9.50  did front false
   9.56  did front false
   9.62  did move 
   9.62  did got Ctrl+C
   9.62  did front false
```

## market, PoE 2

- its names are the saved answers': 11 of 22: ["6286 div","1925 div","12 div","11 div","8.2 div"]
- each with its price: [["6286 div","Mirror of Kalandra"],["1925 div","Hinekora's Lock"],["12 div","Perfect Chaos Orb"],["11 div","Architect's Orb"]]
- a click on Name sorts by it, a second the other way round: ["Ancient Infuser","Arcanist's Etcher","11 div","Armourer's Scrap"], ["Yugul's Orb of Sacrifice","Yaomac's Orb of Sacrifice","Vaal Siphoner","Vaal Orb"]

![](pictures/market-poe2-1.webp)

![](pictures/market-poe2-2.webp)

![](pictures/market-poe2-3.webp)

```
   6.37    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,337,334,30]],["0",[1204,337
   6.40    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,337,334,30]],["0",[1204,337
   6.43    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,337,334,30]],["0",[1204,337
   6.46  did type 
   6.93  did move 
   7.39    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,337,334,30]],["0",[1204,337
   7.40    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,337,334,30]],["0",[1204,337
   7.50  did shot 0 0
   7.57    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,337,334,30]],["0",[1204,337
   7.61  did right 
   7.71  did click 
   7.71    app: filters where …\data\market-window-poe2-19-27\user\Documents\My Games\Path of Exile 2
   7.71    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,322,28]],["clear",[1158,338,27,27]],["range-is",[1203,336,336,32]],["range",[1204,337,334,30]],["0",[1204,337
   7.72    app: filters where …\data\market-window-poe2-19-27\user\Documents\My Games\Path of Exile 2
   8.12  did click 
   8.12    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,1150]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["filter",[795,336,400,32]],["box Filter Currency",[828,338,357,28]],["range-is",[1203,336,336,32]],["range",[1204,337,334,30]],["0",[1204,337,45,30]],["1",[1250,337,45,
   8.13    app: filters where …\data\market-window-poe2-19-27\user\Documents\My Games\Path of Exile 2
   8.13    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-market-tracker",[769,217,992,215]],["market-tabs",[795,282,940,42]],["tab-Prices",[806,282,56,42]],["tab-Map",[892,282,40,42]],["tab-Movers",[962,282,67,42]],["tab-Watchlist",[1059,282,106,42]],["find",[795,336,940,32]],["box Search every price",[828,338,897,28]],["list",[784,379,962,38]],["row-0",[784,379,962,37]],["star",[800,384,27,27]],["alerts",[1304,385,14
   8.13    app: filters where …\data\market-window-poe2-19-27\user\Documents\My Games\Path of Exile 2
   8.54  did click 
```

## market-alert, PoE 2

- the prices are saved: …\data\market-alert-poe2-20-28\woke-market-poe2

![](pictures/market-alert-poe2-1.webp)

```
  11.91  did up 
  11.91  did front true
  11.93    app: window kept up by: the open overlay
  11.93    app: dock over the game: put away
  11.93    app: hotkey Shift + Space
  11.93    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1192,1325,22,40]]],"words":[]}
  11.95  did key 
  11.95  did front false
  11.97    app: the overlay is open, the mouse is on it
  12.26  did front false
  12.27    app: the overlay is shut by overlay.rs:2111
  12.27    app: window kept up by: dock
  12.27    app: dock over the game: whats-new, regex-library, market
  12.27    app: overlay where {"areas":[["row-grip",[1192,1325,22,40]]],"words":[]}
  12.28    app: another one in front: in front is the game (0x7dd08f0), the overlay is shut
  12.30  did key 
  12.30  did front true
  12.37  did move 
  12.37  did got 
  12.37  did front true
```

## item-info-card, PoE 2

- in a big window, on the same side: [1188,600,484,240], then [888,87,1534,1265]

![](pictures/item-info-card-poe2-1.webp)

```
   7.16  did front true
   7.17    app: window kept up by: the open overlay
   7.17    app: dock over the game: put away
   7.17    app: hotkey Shift + Space
   7.17    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
   7.20  did key 
   7.20  did front false
   7.21    app: the overlay is open, the mouse is on it
   7.51  did front false
   7.51    app: the overlay is shut by overlay.rs:2111
   7.51    app: window kept up by: dock
   7.51    app: dock over the game: whats-new
   7.51    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   7.51    app: tools: none open, the browser window rests
   7.52    app: another one in front: in front is the game (0x6b90780), the overlay is shut
   7.55  did key 
   7.55  did front true
   7.61  did move 
   7.61  did got Ctrl+C
   7.61  did front true
```

## item-info-pages, PoE 2

- pressed again, it is the player's own browser: not said of https://poe2db.tw/us/Spiked_Spear

![](pictures/item-info-pages-poe2-1.webp)

```
   5.52  did front true
   5.53    app: window kept up by: the open overlay
   5.53    app: dock over the game: put away
   5.53    app: hotkey Shift + Space
   5.53    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
   5.56  did key 
   5.57  did front false
   5.59    app: the overlay is open, the mouse is on it
   5.87  did front false
   5.87    app: the overlay is shut by overlay.rs:2111
   5.87    app: window kept up by: dock
   5.87    app: dock over the game: whats-new
   5.87    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   5.87    app: tools: none open, the browser window rests
   5.88    app: another one in front: in front is the game (0x4e70836), the overlay is shut
   5.91  did key 
   5.91  did front true
   5.97  did move 
   5.97  did got 
   5.97  did front true
```

## craft-scratch, PoE 1: not reached

```
   7.56    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   7.59    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   7.62    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   7.65    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   7.68    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   7.71    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   7.74    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   7.77    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   7.80    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   7.83    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   7.86  did type 
   8.37    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   8.47  did click 
   8.48    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   8.62  did shot 0 0
   8.62    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   8.72  did click 
   8.73    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   8.85    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   8.88  did right 
```

## craft-pin, PoE 1: not reached

```
  10.15  did front false
  10.21  did front false
  10.28  did front false
  10.34  did front false
  10.40  did front false
  10.46  did front false
  10.53  did front false
  10.59  did front false
  10.65  did front false
  10.71  did front false
  10.78  did front false
  10.84  did front false
  10.90  did front false
  10.96  did front false
  11.03  did front false
  11.09  did front false
  11.15  did front false
  11.21  did front false
  11.28  did front false
  11.34  did front false
```

## craft-scratch, PoE 2: not reached

```
   7.53    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   7.56    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   7.59    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   7.62    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   7.65    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   7.68    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   7.71    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   7.74    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   7.78    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   7.80    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   7.83  did type 
   8.35    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   8.45  did click 
   8.46    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   8.59  did shot 0 0
   8.59    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   8.69  did click 
   8.70    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   8.82    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-16",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-craft",[201,59,2158,1323]],["craft-type",[240,134,112,30]],["craft-base",[359,134,236,30]],["rarity-normal",[612,133,67,29]],["rarity-magic",[690,133,54,29]],["rarity-rare",[755,133,40,29]],["ilvl-box",[866,134,59,30]],["box ",[874,135,43,28]],["ilvl-slider",[936,130,346,38]],["ilvl-range",[936,130,346,19]],["ilvl-tick-68",[1023,149,24,19]],["ilvl-tick-75",[1109
   8.86  did right 
```

## craft-pin, PoE 2: not reached

```
  10.19  did front false
  10.26  did front false
  10.32  did front false
  10.38  did front false
  10.44  did front false
  10.51  did front false
  10.57  did front false
  10.63  did front false
  10.70  did front false
  10.76  did front false
  10.82  did front false
  10.88  did front false
  10.94  did front false
  11.01  did front false
  11.07  did front false
  11.13  did front false
  11.20  did front false
  11.26  did front false
  11.32  did front false
  11.38  did front false
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- craft-item: The odds: they are compared with today's in the unit tests.
- craft-pin: How it looks over the game: that is in the picture.
- market: Only the first list of prices is read. How the map and the graphs look is in the pictures.
- market-alert: Windows' own note of it: whether that shows is Windows' to say.
- hovered-item-keys: The sites themselves don't load: only this PC answers. The address is what is checked.
- item-info-card: The sites themselves don't load: only this PC answers. The damage of every kind of item: the tests hold it against today's app.
- item-info-pages: The player's browser isn't started: the app only says which address it would open.
- scan-results-essence: That prices are right: the tests hold them against today's app.
- scan-key-from-the-start: Setup's own window is not used: it changes the same settings. That the page adds nothing is certain, since an empty file stands in for it.
- scan-key-switched-on: Setup's own window is not used: it changes the same settings. That the page adds nothing is certain, since an empty file stands in for it.
- mechanics-window: What the numbers say: the tests hold them against today's app.
- regex-window: That the game's stash finds the item. The tests hold what is sent against today's app.
- regex-site: The site is a made-up page at its own address, with the same result box.
- scan-results-expedition: Naming a rune: no picture here leaves one unnamed. What Watch marks is in the reads. Whether "watching" looks right: its picture.
- scan-results-area: That the reader looks there: the reads' own tests.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
