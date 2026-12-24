# Test of the native app, 2026-12-24 22:31 UTC

Build 685904b40907, screen 2560x1440 at 150 %. 15 PASS, 5 FAIL, 8 NOT REACHED.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14.6 | 21 of 21 |  |
| filter-dock-icon | PoE 1 | FAIL | 11.9 | 2 of 3 | the wheel over them steps on |
| dock-cards | PoE 1 | NOT REACHED | 17.9 | 6 of 6 | a right click on the boss-runs icon opened no menu. Open: woke-run-timer. Icons: whats-new, challenges, boss-runs, session-analytics, loot-filter, wickerman. On the screen: icon whats-new, icon challenges, icon boss-runs, icon session-analytics, icon loot-filter, icon wickerman, card boss-runs |
| filter-dock-icon/rebuild | PoE 1 | FAIL | 33.3 | 1 of 2 | the card has Rebuild |
| price-check-settings | PoE 1 | NOT REACHED | 20.6 | 1 of 1 | settings didn't open |
| price-check-switches | PoE 1 | NOT REACHED | 21.2 | 2 of 2 | settings didn't open |
| tips-and-tours/map | PoE 1 | PASS | 16.4 | 7 of 7 |  |
| settings-file | PoE 1 | PASS | 45.8 | 12 of 12 |  |
| taking-over-your-settings/settings-on-both-sides | PoE 1 | PASS | 12.4 | 21 of 21 |  |
| filter-warnings | PoE 1 | NOT REACHED | 25.6 | 5 of 5 | the filter's window didn't open by its key |
| alt-f-card | PoE 1 | FAIL | 21.7 | 18 of 19 | its edge drags it wider |
| filter-editor | PoE 1 | PASS | 33.6 | 23 of 23 |  |
| small-filter-bits | PoE 1 | PASS | 15.3 | 11 of 11 |  |
| filter-editor-keys/undo-anywhere | PoE 1 | PASS | 12.7 | 6 of 6 |  |
| filter-dock-icon | PoE 2 | PASS | 7.1 | 3 of 3 |  |
| dock-cards | PoE 2 | NOT REACHED | 15.1 | 2 of 2 | the boss-runs card didn't open. The mouse went to the icon at [1273,1325,43,43], after it is at [1273,1325,43,43]; a second try didn't either. Open: woke-run-timer. Icons: whats-new, run-timer, boss-runs, session-analytics, loot-filter. On the screen: icon whats-new, icon run-timer, icon boss-runs,  |
| filter-dock-icon/rebuild | PoE 2 | FAIL | 33.7 | 1 of 2 | the card has Rebuild |
| price-check-settings | PoE 2 | NOT REACHED | 20.7 | 1 of 1 | settings didn't open |
| price-check-switches | PoE 2 | NOT REACHED | 21.2 | 2 of 2 | settings didn't open |
| tips-and-tours/map | PoE 2 | PASS | 16.5 | 7 of 7 |  |
| settings-file | PoE 2 | PASS | 45.7 | 12 of 12 |  |
| taking-over-your-settings/settings-on-both-sides | PoE 2 | PASS | 12.3 | 21 of 21 |  |
| filter-warnings | PoE 2 | NOT REACHED | 25.2 | 5 of 5 | the filter's window didn't open by its key |
| alt-f-card | PoE 2 | PASS | 18.2 | 19 of 19 |  |
| filter-editor | PoE 2 | PASS | 33.6 | 23 of 23 |  |
| small-filter-bits | PoE 2 | PASS | 15.3 | 11 of 11 |  |
| filter-editor-keys/undo-anywhere | PoE 2 | PASS | 12.7 | 6 of 6 |  |
| filter-in-ctrl-space/item-step | PoE 2 | FAIL | 102.7 | 11 of 13 | some answer is another at the strictest (and 1 more) |

## filter-dock-icon, PoE 1

- the wheel over them steps on: Strict, then null

![](pictures/filter-dock-icon-poe1-1.png)

```
  10.91    app: window kept up by: the open overlay
  10.91    app: dock over the game: put away
  10.91    app: hotkey Shift + Space
  10.91    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-90",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1141,1325,22,40]]],"words":[]}
  10.91    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-90",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1116,1325,22,40]]],"words":[]}
  10.91    app: dock where {"areas":[["icon whats-new",[1146,1325,43,43]],["icon challenges",[1197,1325,43,43]],["icon session-analytics",[1248,1325,43,43]],["icon essence-scan",[1299,1325,43,43]],["icon loot-filter",[1350,1325,43,43]],["icon wickerman",[1401,1325,43,43]]],"words":[]}
  10.94  did key 
  10.94  did front false
  11.25  did front false
  11.25    app: window kept up by: dock
  11.25    app: dock over the game: whats-new, challenges, session-analytics, essence-scan, wickerman
  11.25    app: overlay where {"areas":[["row-grip",[1116,1325,22,40]]],"words":[]}
  11.26    app: tools: none open, the browser window rests
  11.26    app: overlay where {"areas":[["row-grip",[1141,1325,22,40]]],"words":[]}
  11.26    app: dock where {"areas":[["icon whats-new",[1171,1325,43,43]],["icon challenges",[1222,1325,43,43]],["icon session-analytics",[1273,1325,43,43]],["icon essence-scan",[1324,1325,43,43]],["icon wickerman",[1375,1325,43,43]]],"words":[]}
  11.29  did key 
  11.29  did front true
  11.35  did move 
  11.35  did got 
  11.35  did front true
```

## filter-dock-icon/rebuild, PoE 1

- the card has Rebuild: layout, all-tools, tool-2, tool-3, tool-19, tool-90, grip, row-grip, pin, filter-keys, level-0, level-1, level-2, level-3, level-4, level-5, level-6, open

![](pictures/filter-dock-icon/rebuild-poe1-1.png)

```
  20.65  ## picture taken
  20.71  did move 
  20.71  did up 
  20.71  did up 
  20.71  did up 
  20.71  did front false
  20.91    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-90",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1116,1325,22,40]]],"words":[]}
  20.91    app: dock where {"areas":[["icon whats-new",[1146,1325,43,43]],["icon challenges",[1197,1325,43,43]],["icon session-analytics",[1248,1325,43,43]],["icon essence-scan",[1299,1325,43,43]],["icon loot-filter",[1350,1325,43,43]],["icon wickerman",[1401,1325,43,43]]],"words":[]}
  21.02  did front false
  21.02    app: window kept up by: dock
  21.02    app: dock over the game: whats-new, challenges, session-analytics, essence-scan, wickerman
  21.02    app: overlay where {"areas":[["row-grip",[1116,1325,22,40]]],"words":[]}
  21.03    app: tools: none open, the browser window rests
  21.03    app: overlay where {"areas":[["row-grip",[1141,1325,22,40]]],"words":[]}
  21.03    app: dock where {"areas":[["icon whats-new",[1171,1325,43,43]],["icon challenges",[1222,1325,43,43]],["icon session-analytics",[1273,1325,43,43]],["icon essence-scan",[1324,1325,43,43]],["icon wickerman",[1375,1325,43,43]]],"words":[]}
  21.06  did key 
  21.06  did front true
  21.13  did move 
  21.13  did got 
  21.13  did front true
```

## alt-f-card, PoE 1

- its edge drags it wider: 1664,524,8,426, then 1754,537,8,401

![](pictures/alt-f-card-poe1-1.png)

```
  20.70    app: window kept up by: the open overlay
  20.70    app: dock over the game: put away
  20.70    app: hotkey Shift + Space
  20.70    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
  20.71    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1192,1325,22,40]]],"words":[]}
  20.71    app: dock where {"areas":[["icon whats-new",[1222,1325,43,43]],["icon regex-library",[1273,1325,43,43]],["icon loot-filter",[1324,1325,43,43]]],"words":[]}
  20.73  did key 
  20.73  did front false
  21.04  did front false
  21.04    app: window kept up by: dock
  21.04    app: dock over the game: whats-new, regex-library
  21.04    app: overlay where {"areas":[["row-grip",[1192,1325,22,40]]],"words":[]}
  21.04    app: tools: none open, the browser window rests
  21.05    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  21.05    app: dock where {"areas":[["icon whats-new",[1248,1325,43,43]],["icon regex-library",[1299,1325,43,43]]],"words":[]}
  21.08  did key 
  21.08  did front true
  21.14  did move 
  21.14  did got 
  21.14  did front true
```

## filter-dock-icon/rebuild, PoE 2

- the card has Rebuild: layout, all-tools, tool-2, tool-3, tool-19, tool-90, grip, row-grip, pin, filter-keys, level-0, level-1, level-2, level-3, level-4, level-5, level-6, open

![](pictures/filter-dock-icon/rebuild-poe2-1.png)

```
  21.04  ## picture taken
  21.10  did move 
  21.10  did up 
  21.10  did up 
  21.10  did up 
  21.10  did front false
  21.30    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-90",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1192,1325,22,40]]],"words":[]}
  21.30    app: dock where {"areas":[["icon whats-new",[1222,1325,43,43]],["icon session-analytics",[1273,1325,43,43]],["icon loot-filter",[1324,1325,43,43]]],"words":[]}
  21.41  did front false
  21.42    app: window kept up by: dock
  21.42    app: dock over the game: whats-new, session-analytics
  21.42    app: overlay where {"areas":[["row-grip",[1192,1325,22,40]]],"words":[]}
  21.42    app: tools: none open, the browser window rests
  21.42    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  21.42    app: dock where {"areas":[["icon whats-new",[1248,1325,43,43]],["icon session-analytics",[1299,1325,43,43]]],"words":[]}
  21.45  did key 
  21.45  did front true
  21.52  did move 
  21.52  did got 
  21.52  did front true
```

## filter-in-ctrl-space/item-step, PoE 2

- some answer is another at the strictest: {"Exalted Orb":"Shown by Loot › Orbs, Small","Orb of Transmutation":"Shown by Loot › Orbs, Small","Sapphire Ring":"Shown by Everything else › Uniques"}, then {"Exalted Orb":"Shown by Loot › Orbs, Small","Orb of Transmutation":"Shown by Loot › Orbs, Small","Sapphire Ring":"Shown by Everything else › Uniques"}
- with the filter off the search says nothing of it: Shown by Loot › Orbs, Small

![](pictures/filter-in-ctrl-space/item-step-poe2-1.png)

![](pictures/filter-in-ctrl-space/item-step-poe2-2.png)

```
   9.19  did up 
   9.19  did up 
   9.19  did up 
   9.19  did front true
   9.20    app: window kept up by: the open overlay
   9.20    app: dock over the game: put away
   9.21    app: hotkey Shift + Space
   9.21    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
   9.23  did key 
   9.23  did front false
   9.54  did front false
   9.54    app: window kept up by: dock
   9.54    app: dock over the game: whats-new
   9.54    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   9.54    app: tools: none open, the browser window rests
   9.58  did key 
   9.58  did front true
   9.64  did move 
   9.64  did got 
   9.64  did front true
```

## dock-cards, PoE 1: not reached

```
   9.19    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-90",[11,664,79,79]],["tool-94",[11,780,79,79]],["grip",[11,866,79,33]],["row-grip",[1116,1325,22,40]],["pin",[1678,939,29,21]],["hit-8",[1272,1004,270,27]],["hit-9",[1681,1004,18,27]],["hit-10",[1272,1034,270,27]],["hit-11",[1681,1034,18,27]],["hit-12",[1272,1063,270,27]],["hit-13",[1681,1063,18,27]],["hit-14",[1272,1093,270,27]],["hit-15",[1681,1093,18,27]],["hit-16",[1272,1123,270,27]],["hit-17",[1681,1123,18,27]]
   9.19    app: dock where {"areas":[["icon whats-new",[1146,1325,43,43]],["icon challenges",[1197,1325,43,43]],["icon boss-runs",[1248,1325,43,43]],["icon session-analytics",[1299,1325,43,43]],["icon loot-filter",[1350,1325,43,43]],["icon wickerman",[1401,1325,43,43]],["card boss-runs",[1248,923,475,394]]],"words":[["The Shaper",[1272,978,95,20]],["Dying Sun",[1272,1007,85,22]],["3.00%",[1556,1007,56,22]],["—",[1681,1007,18,22]],["Orb of Dominance",[1272,1037,151,22]],["3.00%",[1556,1037,56,22]],["—",[1681,1037,18,22]],["Shaper's Exalted Orb",[1272,1066,175,22]],["13.0%",[1556,1066,56,22]],["
   9.22  did key 
   9.22  did front false
   9.70  did move 
  10.18    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-90",[11,664,79,79]],["tool-94",[11,780,79,79]],["grip",[11,866,79,33]],["row-grip",[1116,1325,22,40]],["pin",[1678,939,29,21]],["hit-8",[1272,1004,270,27]],["hit-9",[1681,1004,18,27]],["hit-10",[1272,1034,270,27]],["hit-11",[1681,1034,18,27]],["hit-12",[1272,1063,270,27]],["hit-13",[1681,1063,18,27]],["hit-14",[1272,1093,270,27]],["hit-15",[1681,1093,18,27]],["hit-16",[1272,1123,270,27]],["hit-17",[1681,1123,18,27]]
  10.19    app: dock where {"areas":[["icon whats-new",[1146,1325,43,43]],["icon challenges",[1197,1325,43,43]],["icon boss-runs",[1248,1325,43,43]],["icon session-analytics",[1299,1325,43,43]],["icon loot-filter",[1350,1325,43,43]],["icon wickerman",[1401,1325,43,43]],["card boss-runs",[1248,923,475,394]],["item menu",[1285,1018,432,148]]],"words":[["The Shaper",[1272,978,95,20]],["Dying Sun",[1272,1007,85,22]],["3.00%",[1556,1007,56,22]],["—",[1681,1007,18,22]],["Orb of Dominance",[1272,1037,151,22]],["3.00%",[1556,1037,56,22]],["—",[1681,1037,18,22]],["Shaper's Exalted Orb",[1272,1066,175,2
  10.22  did right 
  10.62  did click 
  10.63  did clip (30 characters)
  10.63    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-90",[11,664,79,79]],["tool-94",[11,780,79,79]],["grip",[11,866,79,33]],["row-grip",[1116,1325,22,40]],["pin",[1678,939,29,21]],["hit-8",[1272,1004,270,27]],["hit-9",[1681,1004,18,27]],["hit-10",[1272,1034,270,27]],["hit-11",[1681,1034,18,27]],["hit-12",[1272,1063,270,27]],["hit-13",[1681,1063,18,27]],["hit-14",[1272,1093,270,27]],["hit-15",[1681,1093,18,27]],["hit-16",[1272,1123,270,27]],["hit-17",[1681,1123,18,27]]
  10.63    app: dock where {"areas":[["icon whats-new",[1146,1325,43,43]],["icon challenges",[1197,1325,43,43]],["icon boss-runs",[1248,1325,43,43]],["icon session-analytics",[1299,1325,43,43]],["icon loot-filter",[1350,1325,43,43]],["icon wickerman",[1401,1325,43,43]],["card boss-runs",[1248,923,475,394]]],"words":[["The Shaper",[1272,978,95,20]],["Dying Sun",[1272,1007,85,22]],["3.00%",[1556,1007,56,22]],["—",[1681,1007,18,22]],["Orb of Dominance",[1272,1037,151,22]],["3.00%",[1556,1037,56,22]],["—",[1681,1037,18,22]],["Shaper's Exalted Orb",[1272,1066,175,22]],["13.0%",[1556,1066,56,22]],["
  10.72    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-90",[11,664,79,79]],["tool-94",[11,780,79,79]],["grip",[11,866,79,33]],["row-grip",[1116,1325,22,40]],["pin",[1678,939,29,21]],["hit-8",[1272,1004,270,27]],["hit-9",[1681,1004,18,27]],["hit-10",[1272,1034,270,27]],["hit-11",[1681,1034,18,27]],["hit-12",[1272,1063,270,27]],["hit-13",[1681,1063,18,27]],["hit-14",[1272,1093,270,27]],["hit-15",[1681,1093,18,27]],["hit-16",[1272,1123,270,27]],["hit-17",[1681,1123,18,27]]
  10.72    app: dock where {"areas":[["icon whats-new",[1146,1325,43,43]],["icon challenges",[1197,1325,43,43]],["icon boss-runs",[1248,1325,43,43]],["icon session-analytics",[1299,1325,43,43]],["icon loot-filter",[1350,1325,43,43]],["icon wickerman",[1401,1325,43,43]],["card boss-runs",[1248,923,475,394]]],"words":[["The Shaper",[1272,978,95,20]],["Dying Sun",[1272,1007,85,22]],["3.00%",[1556,1007,56,22]],["—",[1681,1007,18,22]],["Orb of Dominance",[1272,1037,151,22]],["3.00%",[1556,1037,56,22]],["—",[1681,1037,18,22]],["Shaper's Exalted Orb",[1272,1066,175,22]],["13.0%",[1556,1066,56,22]],["
  10.78  did clip (9 characters)
  10.85  did move 
  13.85  did front false
  14.36    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-90",[11,664,79,79]],["tool-94",[11,780,79,79]],["grip",[11,866,79,33]],["row-grip",[1116,1325,22,40]],["pin",[1678,939,29,21]],["hit-8",[1272,1004,270,27]],["hit-9",[1681,1004,18,27]],["hit-10",[1272,1034,270,27]],["hit-11",[1681,1034,18,27]],["hit-12",[1272,1063,270,27]],["hit-13",[1681,1063,18,27]],["hit-14",[1272,1093,270,27]],["hit-15",[1681,1093,18,27]],["hit-16",[1272,1123,270,27]],["hit-17",[1681,1123,18,27]]
  14.36    app: dock where {"areas":[["icon whats-new",[1146,1325,43,43]],["icon challenges",[1197,1325,43,43]],["icon boss-runs",[1248,1325,43,43]],["icon session-analytics",[1299,1325,43,43]],["icon loot-filter",[1350,1325,43,43]],["icon wickerman",[1401,1325,43,43]],["card boss-runs",[1248,923,475,394]]],"words":[["The Shaper",[1272,978,95,20]],["Dying Sun",[1272,1007,85,22]],["3.00%",[1556,1007,56,22]],["—",[1681,1007,18,22]],["Orb of Dominance",[1272,1037,151,22]],["3.00%",[1556,1037,56,22]],["—",[1681,1037,18,22]],["Shaper's Exalted Orb",[1272,1066,175,22]],["13.0%",[1556,1066,56,22]],["
  14.36  did right 
```

## price-check-settings, PoE 1: not reached

```
   5.14  did click 
   5.14    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[904,61,689,1175]],["filters",[928,79,641,646]],["name",[928,79,78,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["num-6",[1403,80,165,34]],["word",[1415,81,56,32]],["swap",[1472,90,20,13]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["all",[928,200,53,31]],["fold",[993,198,144,36]],["details",[1149,200,137,31]],["Base",[983,242,75,33]],["Any",[1058,242,71,33]],["Near",[1130,242,81,33]],["Top",[1212,242,69,33]],["By value",[1282,242,130,33]],["hidden",[1480,242,89,
   5.21    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[904,61,689,1175]],["filters",[928,79,641,646]],["name",[928,79,78,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["num-6",[1403,80,165,34]],["word",[1415,81,56,32]],["swap",[1472,90,20,13]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["all",[928,200,53,31]],["fold",[993,198,144,36]],["details",[1149,200,137,31]],["Base",[983,242,75,33]],["Any",[1058,242,71,33]],["Near",[1130,242,81,33]],["Top",[1212,242,69,33]],["By value",[1282,242,130,33]],["hidden",[1480,242,89,
   5.27    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[904,61,689,1175]],["filters",[928,79,641,646]],["name",[928,79,78,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["num-6",[1403,80,165,34]],["word",[1415,81,56,32]],["swap",[1472,90,20,13]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["all",[928,200,53,31]],["fold",[993,198,144,36]],["details",[1149,200,137,31]],["Base",[983,242,75,33]],["Any",[1058,242,71,33]],["Near",[1130,242,81,33]],["Top",[1212,242,69,33]],["By value",[1282,242,130,33]],["hidden",[1480,242,89,
   5.37    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[904,61,689,1256]],["filters",[928,79,641,646]],["name",[928,79,78,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["num-6",[1403,80,165,34]],["word",[1415,81,56,32]],["swap",[1472,90,20,13]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["all",[928,200,53,31]],["fold",[993,198,144,36]],["details",[1149,200,137,31]],["Base",[983,242,75,33]],["Any",[1058,242,71,33]],["Near",[1130,242,81,33]],["Top",[1212,242,69,33]],["By value",[1282,242,130,33]],["hidden",[1480,242,89,
   5.40  did shot 0 0
   5.46  did shot 0 0
   5.62  did front false
   8.39  did front false
   8.46    app: window kept up by: a price check, dock
   8.46    app: window kept up by: dock
   8.46    app: dock over the game: whats-new
   8.46    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   8.49  did click 
   9.20  did type 
   9.59  did key 
  10.68    app: memory: spare parts given back in 0.2 ms
```

## price-check-switches, PoE 1: not reached

```
   5.35    app: dock over the game: put away
   5.36  did key 
   5.38    app: steps: frame 15.3, render 15.3, painted 21.0, render 27.5, painted 28.5, frame 31.1, render 31.9, painted 33.2, frame 34.7, render 34.8, painted 35.6, frame 38.8, render 38.8, painted 39.8, frame 43.2, render 43.2, painted 44.2, frame 47.7, render 47.7, painted 48.8, frame 51.7, render 51.8, painted 52.6, frame 55.4, render 55.4, painted 56.5, frame 60.2
   5.40    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[904,61,689,1036]],["filters",[928,79,641,507]],["name",[928,79,206,36]],["corrupted",[929,141,106,34]],["num-6",[1442,80,126,34]],["word",[1454,81,38,32]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["viscera-0",[935,217,627,30]],["viscera-1",[935,250,627,31]],["viscera-2",[935,284,627,30]],["drops-0",[1001,328,354,28]],["all",[928,380,53,31]],["fold",[993,377,144,36]],["Any",[1346,379,71,33]],["Near",[1417,379,81,33]],["Top",[1499,379,69,33]],["row-1",[930,440,637,87]],["tier-1",[9
   5.46    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[904,61,689,1036]],["filters",[928,79,641,507]],["name",[928,79,206,36]],["corrupted",[929,141,106,34]],["num-6",[1442,80,126,34]],["word",[1454,81,38,32]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["viscera-0",[935,217,627,30]],["viscera-1",[935,250,627,31]],["viscera-2",[935,284,627,30]],["drops-0",[1001,328,354,28]],["all",[928,380,53,31]],["fold",[993,377,144,36]],["Any",[1346,379,71,33]],["Near",[1417,379,81,33]],["Top",[1499,379,69,33]],["row-1",[930,440,637,87]],["tier-1",[9
   5.56    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[904,61,689,1117]],["filters",[928,79,641,507]],["name",[928,79,206,36]],["corrupted",[929,141,106,34]],["num-6",[1442,80,126,34]],["word",[1454,81,38,32]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["viscera-0",[935,217,627,30]],["viscera-1",[935,250,627,31]],["viscera-2",[935,284,627,30]],["drops-0",[1001,328,354,28]],["all",[928,380,53,31]],["fold",[993,377,144,36]],["Any",[1346,379,71,33]],["Near",[1417,379,81,33]],["Top",[1499,379,69,33]],["row-1",[930,440,637,87]],["tier-1",[9
   6.13  did shot 0 0
   6.13  did front false
   8.94  did front false
   9.01    app: window kept up by: a price check, dock
   9.01    app: window kept up by: dock
   9.01    app: dock over the game: whats-new
   9.01    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   9.05  did click 
   9.75  did type 
  10.16  did key 
  10.66    app: memory: spare parts given back in 0.3 ms
```

## filter-warnings, PoE 1: not reached

```
  15.50  did front false
  15.56  did front false
  15.62  did front false
  15.69  did front false
  15.75  did front false
  15.81  did front false
  15.88  did front false
  15.94  did front false
  16.00  did front false
  16.06  did move 
  16.13    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1153,1325,22,40]],["pin",[1758,822,29,21]],["filter-keys",[1747,861,32,32]],["level-0",[1309,902,65,41]],["level-1",[1377,902,64,41]],["level-2",[1444,902,65,41]],["level-3",[1512,902,64,41]],["level-4",[1579,902,65,41]],["level-5",[1647,902,64,41]],["level-6",[1714,902,65,41]],["reload",[1322,1055,117,30]],["see",[1310,1195,116,30]],["got-it",[1438,1195,68,30]],["open",[1293,1272,502,3
  16.13    app: dock where {"areas":[["icon whats-new",[1183,1325,43,43]],["icon regex-library",[1234,1325,43,43]],["icon loot-filter",[1285,1325,121,43]],["card loot-filter",[1285,806,518,511]]],"words":[]}
  16.24    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1153,1325,22,40]],["pin",[1758,877,29,21]],["filter-keys",[1747,916,32,32]],["level-0",[1309,957,65,41]],["level-1",[1377,957,64,41]],["level-2",[1444,957,65,41]],["level-3",[1512,957,64,41]],["level-4",[1579,957,65,41]],["level-5",[1647,957,64,41]],["level-6",[1714,957,65,41]],["reload",[1322,1110,117,30]],["see",[1310,1195,117,30]],["got-it",[1439,1195,68,30]],["open",[1293,1272,502,3
  16.24    app: dock where {"areas":[["icon whats-new",[1183,1325,43,43]],["icon regex-library",[1234,1325,43,43]],["icon loot-filter",[1285,1325,121,43]],["card loot-filter",[1285,861,518,456]]],"words":[]}
  16.75  did shot 0 0
  16.81  did move 
  17.00    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1153,1325,22,40]]],"words":[["Reload",[1340,1333,53,27]],["Loot filter updated. Press Alt + L to use it.",[1138,1281,288,27]]]}
  17.00    app: dock where {"areas":[["icon whats-new",[1183,1325,43,43]],["icon regex-library",[1234,1325,43,43]],["icon loot-filter",[1285,1325,121,43]]],"words":[]}
  17.10  did key 
  19.94    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1153,1325,22,40]]],"words":[["Reload",[1340,1333,53,27]]]}
```

## dock-cards, PoE 2: not reached

```
   6.56  did front true
   6.62  did move 
   6.65    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\toolbar-cards-poe2-16-24\user\Documents\My Games\Path of Exile 2
   6.65    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\toolbar-cards-poe2-16-24\user\Documents\My Games\Path of Exile 2
   6.68    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   6.71    app: overlay where {"areas":[["row-grip",[1167,1325,22,40]]],"words":[]}
   6.71    app: dock where {"areas":[["icon whats-new",[1197,1325,43,43]],["icon run-timer",[1248,1325,43,43]],["icon boss-runs",[1299,1325,43,43]],["icon session-analytics",[1350,1325,43,43]]],"words":[]}
   7.16  did front true
   7.17    app: window kept up by: the open overlay
   7.17    app: dock over the game: put away
   7.17    app: tools: the browser window comes back
   7.17    app: hotkey Shift + Space
   7.17    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-90",[11,664,79,79]],["tool-92",[11,780,79,79]],["grip",[11,866,79,33]],["row-grip",[1167,1325,22,40]]],"words":[]}
   7.18    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-90",[11,664,79,79]],["tool-92",[11,780,79,79]],["grip",[11,866,79,33]],["row-grip",[1141,1325,22,40]]],"words":[]}
   7.18    app: dock where {"areas":[["icon whats-new",[1171,1325,43,43]],["icon run-timer",[1222,1325,43,43]],["icon boss-runs",[1273,1325,43,43]],["icon session-analytics",[1324,1325,43,43]],["icon loot-filter",[1375,1325,43,43]]],"words":[]}
   7.20  did key 
   7.20  did front false
   7.67  did move 
  11.14  did move 
  11.20  did move 
```

## price-check-settings, PoE 2: not reached

```
   5.14  did click 
   5.14    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[904,61,689,1157]],["filters",[928,79,641,628]],["name",[928,79,87,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["num-6",[1403,80,165,34]],["word",[1415,81,56,32]],["swap",[1472,90,20,13]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["num-11",[1403,125,165,34]],["word",[1415,126,71,32]],["less",[1494,126,18,32]],["box ",[1513,126,33,31]],["more",[1547,126,18,32]],["all",[928,203,53,31]],["fold",[993,200,144,36]],["details",[1149,203,137,31]],["hidden",[1480,203,89
   5.21    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[904,61,689,1157]],["filters",[928,79,641,628]],["name",[928,79,87,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["num-6",[1403,80,165,34]],["word",[1415,81,56,32]],["swap",[1472,90,20,13]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["num-11",[1403,125,165,34]],["word",[1415,126,71,32]],["less",[1494,126,18,32]],["box ",[1513,126,33,31]],["more",[1547,126,18,32]],["all",[928,203,53,31]],["fold",[993,200,144,36]],["details",[1149,203,137,31]],["hidden",[1480,203,89
   5.27    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[904,61,689,1157]],["filters",[928,79,641,628]],["name",[928,79,87,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["num-6",[1403,80,165,34]],["word",[1415,81,56,32]],["swap",[1472,90,20,13]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["num-11",[1403,125,165,34]],["word",[1415,126,71,32]],["less",[1494,126,18,32]],["box ",[1513,126,33,31]],["more",[1547,126,18,32]],["all",[928,203,53,31]],["fold",[993,200,144,36]],["details",[1149,203,137,31]],["hidden",[1480,203,89
   5.37    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[904,61,689,1238]],["filters",[928,79,641,628]],["name",[928,79,87,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["num-6",[1403,80,165,34]],["word",[1415,81,56,32]],["swap",[1472,90,20,13]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["num-11",[1403,125,165,34]],["word",[1415,126,71,32]],["less",[1494,126,18,32]],["box ",[1513,126,33,31]],["more",[1547,126,18,32]],["all",[928,203,53,31]],["fold",[993,200,144,36]],["details",[1149,203,137,31]],["hidden",[1480,203,89
   5.40  did shot 0 0
   5.46  did shot 0 0
   5.66  did front false
   8.43  did front false
   8.49    app: window kept up by: a price check, dock
   8.49    app: window kept up by: dock
   8.49    app: dock over the game: whats-new
   8.49    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   8.53  did click 
   9.23  did type 
   9.64  did key 
  10.66    app: memory: spare parts given back in 0.2 ms
```

## price-check-switches, PoE 2: not reached

```
   5.36    app: dock over the game: put away
   5.37  did key 
   5.38    app: steps: frame 13.4, render 13.4, painted 18.0, render 24.6, painted 26.0, frame 33.5, render 34.4, painted 35.6, frame 36.4, render 36.4, painted 37.3, frame 40.4, render 40.4, painted 41.4, frame 44.5, render 44.5, painted 45.4, frame 48.1, render 48.1, painted 48.9, frame 52.3, render 52.4, painted 53.2, frame 57.4, render 57.5, painted 58.3, frame 61.2
   5.40    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[904,61,689,953]],["filters",[928,79,641,424]],["name",[928,79,216,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["all",[928,203,53,31]],["fold",[993,200,144,36]],["row-1",[930,263,637,54]],["tier-1",[936,276,30,27]],["text",[1094,272,302,29]],["min-1",[1411,273,70,34]],["box min",[1411,274,70,31]],["max-1",[1484,273,70,34]],["box max",[1484,274,70,31]],["any-value-1",[1383,273,26,34]],["row-2",[930,325,637,54]],["tier-2",[936,338,30,27]],["text",[1060,334,350,29]],["min-2",[1411,335,70,34]],["b
   5.46    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[904,61,689,953]],["filters",[928,79,641,424]],["name",[928,79,216,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["all",[928,203,53,31]],["fold",[993,200,144,36]],["row-1",[930,263,637,54]],["tier-1",[936,276,30,27]],["text",[1094,272,302,29]],["min-1",[1411,273,70,34]],["box min",[1411,274,70,31]],["max-1",[1484,273,70,34]],["box max",[1484,274,70,31]],["any-value-1",[1383,273,26,34]],["row-2",[930,325,637,54]],["tier-2",[936,338,30,27]],["text",[1060,334,350,29]],["min-2",[1411,335,70,34]],["b
   5.56    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[904,61,689,1034]],["filters",[928,79,641,424]],["name",[928,79,216,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["all",[928,203,53,31]],["fold",[993,200,144,36]],["row-1",[930,263,637,54]],["tier-1",[936,276,30,27]],["text",[1094,272,302,29]],["min-1",[1411,273,70,34]],["box min",[1411,274,70,31]],["max-1",[1484,273,70,34]],["box max",[1484,274,70,31]],["any-value-1",[1383,273,26,34]],["row-2",[930,325,637,54]],["tier-2",[936,338,30,27]],["text",[1060,334,350,29]],["min-2",[1411,335,70,34]],["
   6.13  did shot 0 0
   6.13  did front false
   8.89  did front false
   8.95    app: window kept up by: a price check, dock
   8.95    app: window kept up by: dock
   8.95    app: dock over the game: whats-new
   8.95    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   8.99  did click 
   9.70  did type 
  10.10  did key 
  10.67    app: memory: spare parts given back in 0.3 ms
```

## filter-warnings, PoE 2: not reached

```
  14.97  did front false
  15.03  did front false
  15.10  did front false
  15.16  did front false
  15.22  did front false
  15.28  did front false
  15.35  did front false
  15.41  did front false
  15.47  did front false
  15.53  did front false
  15.60  did move 
  15.66    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1192,1325,22,40]],["pin",[1797,947,29,21]],["filter-keys",[1786,986,32,32]],["level-0",[1348,1027,65,41]],["level-1",[1416,1027,64,41]],["level-2",[1483,1027,65,41]],["level-3",[1551,1027,64,41]],["level-4",[1618,1027,65,41]],["level-5",[1686,1027,64,41]],["level-6",[1753,1027,65,41]],["see",[1349,1195,116,30]],["got-it",[1477,1195,68,30]],["open",[1332,1272,502,37]]],"words":[["Loot fi
  15.66    app: dock where {"areas":[["icon whats-new",[1222,1325,43,43]],["icon regex-library",[1273,1325,43,43]],["icon loot-filter",[1324,1325,43,43]],["card loot-filter",[1324,931,518,386]]],"words":[]}
  15.74    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1192,1325,22,40]],["pin",[1797,1002,29,21]],["filter-keys",[1786,1041,32,32]],["level-0",[1348,1082,65,41]],["level-1",[1416,1082,64,41]],["level-2",[1483,1082,65,41]],["level-3",[1551,1082,64,41]],["level-4",[1618,1082,65,41]],["level-5",[1686,1082,64,41]],["level-6",[1753,1082,65,41]],["see",[1349,1195,117,30]],["got-it",[1478,1195,68,30]],["open",[1332,1272,502,37]]],"words":[["Loot 
  15.74    app: dock where {"areas":[["icon whats-new",[1222,1325,43,43]],["icon regex-library",[1273,1325,43,43]],["icon loot-filter",[1324,1325,43,43]],["card loot-filter",[1324,986,518,331]]],"words":[]}
  16.28  did shot 0 0
  16.34  did move 
  16.54    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1192,1325,22,40]]],"words":[]}
  16.54    app: dock where {"areas":[["icon whats-new",[1222,1325,43,43]],["icon regex-library",[1273,1325,43,43]],["icon loot-filter",[1324,1325,43,43]]],"words":[]}
  16.64  did key 
```

## Seen on the way

- filter-editor, PoE 2: the clipboard was busy 1 ms, held by parsecd.exe

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- filter-dock-icon: Rebuild is in filter-dock-icon/rebuild. That the icon is there at once after a start in a map is in dock-layout.
- dock-cards: Step done, the character switch and the gems are only looked for and in the picture: they aren't pressed.
- price-check-settings: That the trade site is asked in that currency: the answers are saved ones. How the columns look is in the pictures.
- price-check-switches: What the extra wait for the trade site does: only that it is saved. No search on the real site.
- tips-and-tours/map: The area is a line in the game's log, not a real one. The short tips at the foot of a window are in the pictures.
- settings-file: A PC that loses its power.
- taking-over-your-settings/settings-on-both-sides: The login's files are made up: that a real one still counts is seen at the real start. The folder that Old settings opens isn't opened.
- filter-warnings: The toolbar's icon says nothing of a file changed from outside, as in today's app: that picture is of the window.
- filter-editor: The colours of the pictures.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
