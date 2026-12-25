# Test of the native app, 2026-12-25 04:34 UTC

Build 45901bef9a7f, screen 2560x1440 at 150 %. 11 PASS, 8 FAIL, 3 NOT REACHED.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14 | 21 of 21 |  |
| campaign-guide | PoE 1 | PASS | 10.3 | 12 of 12 |  |
| campaign-pinned | PoE 1 | PASS | 7.7 | 5 of 5 |  |
| campaign-step-keys | PoE 1 | FAIL | 17 | 4 of 5 | the wheel up moves it back |
| run-timer-by-hand | PoE 1 | PASS | 12.6 | 4 of 4 |  |
| run-timer-window | PoE 1 | PASS | 17 | 15 of 15 |  |
| run-timer-pause | PoE 1 | PASS | 15.5 | 5 of 5 |  |
| lab | PoE 1 | NOT REACHED | 18 | 6 of 6 | lab layouts didn't open: icon whats-new, icon regex-library, icon scarab-flip, popup, layout, all-tools, tool-2, tool-3, grip, box Find a tool or an item, or paste an item (Ctrl V), clear, row-grip |
| run-timer-pause/search | PoE 1 | PASS | 16 | 7 of 7 |  |
| campaign-off-and-on | PoE 1 | NOT REACHED | 17.5 | 3 of 3 | [data-setting="Campaign"] [role="switch"] isn't on the page |
| campaign-added | PoE 1 | FAIL | 28.2 | 6 of 7 | it is in the settings |
| campaign-wrong-log | PoE 1 | FAIL | 65.2 | 1 of 2 | the Toolkit's icon comes |
| campaign-guide | PoE 2 | PASS | 10.2 | 12 of 12 |  |
| campaign-pinned | PoE 2 | FAIL | 17.7 | 3 of 5 | it names the zone (and 1 more) |
| campaign-step-keys | PoE 2 | FAIL | 17.1 | 4 of 5 | the wheel up moves it back |
| run-timer-by-hand | PoE 2 | PASS | 12.7 | 4 of 4 |  |
| run-timer-window | PoE 2 | FAIL | 17.2 | 14 of 15 | the best one is marked, and no other |
| run-timer-pause | PoE 2 | PASS | 15.5 | 5 of 5 |  |
| run-timer-pause/search | PoE 2 | PASS | 16 | 7 of 7 |  |
| campaign-off-and-on | PoE 2 | NOT REACHED | 17.4 | 3 of 3 | [data-setting="Campaign"] [role="switch"] isn't on the page |
| campaign-added | PoE 2 | FAIL | 32.3 | 2 of 4 | it is in the settings (and 1 more) |
| campaign-wrong-log | PoE 2 | FAIL | 65.2 | 1 of 2 | the Toolkit's icon comes |

## campaign-step-keys, PoE 1

- the wheel up moves it back: 5, then 5

![](pictures/campaign-step-keys-poe1-1.png)

```
  16.00  did front true
  16.01    app: window kept up by: the open overlay
  16.01    app: dock over the game: put away
  16.01    app: hotkey Shift + Space
  16.02    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1101,1325,22,40]],["shelf-icon-1",[1136,1284,27,27]],["shelf-close-1",[1442,1283,30,30]]],"words":[["0:13",[1237,1333,68,27]],["Lv 2 ±0",[1317,1333,78,27]],["Next: ➞ The Mud Flats",[1171,1284,226,27]]]}
  16.04  did key 
  16.04  did front false
  16.06    app: the overlay is open, the mouse is on it
  16.34    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1101,1325,22,40]],["shelf-icon-1",[1136,1284,27,27]],["shelf-close-1",[1442,1283,30,30]]],"words":[["0:14",[1237,1333,68,27]],["Lv 2 ±0",[1317,1333,78,27]],["Next: ➞ The Mud Flats",[1171,1284,226,27]]]}
  16.34  did front false
  16.35    app: the overlay is shut by overlay.rs:2027
  16.35    app: window kept up by: dock
  16.35    app: dock over the game: whats-new, campaign, wickerman
  16.35    app: overlay where {"areas":[["row-grip",[1101,1325,22,40]],["shelf-icon-1",[1136,1284,27,27]],["shelf-close-1",[1442,1283,30,30]]],"words":[["0:14",[1237,1333,68,27]],["Lv 2 ±0",[1317,1333,78,27]],["Next: ➞ The Mud Flats",[1171,1284,226,27]]]}
  16.36    app: another one in front: in front is the game (0x6b80462), the overlay is shut
  16.39  did key 
  16.39  did front true
  16.45  did move 
  16.45  did got 
  16.45  did front true
```

## campaign-added, PoE 1

- it is in the settings: ["menu","settings","item-search","price-check","item-check","woke-regex-library","woke-stacked-decks","woke-map-check","woke-session-analytics","woke-search","woke-poe-re","woke-megalo","woke-forbidden","woke-scrying","woke-watchers-eye","woke-craft","delve-grid","woke-loot-filter","woke-essence-scan"]

![](pictures/campaign-added-poe1-1.png)

```
   4.15  did front true
   4.17    app: window kept up by: the open overlay
   4.17    app: dock over the game: put away
   4.17    app: hotkey Shift + Space
   4.17    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1192,1325,22,40]]],"words":[]}
   4.20  did key 
   4.20  did front false
   4.22    app: the overlay is open, the mouse is on it
   4.50  did front false
   4.51    app: the overlay is shut by overlay.rs:2027
   4.51    app: window kept up by: dock
   4.51    app: dock over the game: whats-new, campaign, wickerman
   4.51    app: overlay where {"areas":[["row-grip",[1192,1325,22,40]]],"words":[]}
   4.51    app: tools: none open, the browser window rests
   4.53    app: another one in front: in front is the game (0x65400a8), the overlay is shut
   4.55  did key 
   4.55  did front true
   4.61  did move 
   4.61  did got 
   4.61  did front true
```

## campaign-wrong-log, PoE 1

- the Toolkit's icon comes: icon whats-new, row-grip

![](pictures/campaign-wrong-log-poe1-1.png)

```
  64.26  did up 
  64.26  did front true
  64.27    app: window kept up by: the open overlay
  64.27    app: dock over the game: put away
  64.27    app: hotkey Shift + Space
  64.28    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
  64.30  did key 
  64.30  did front false
  64.32    app: the overlay is open, the mouse is on it
  64.61  did front false
  64.62    app: the overlay is shut by overlay.rs:2027
  64.62    app: window kept up by: dock
  64.62    app: dock over the game: whats-new
  64.62    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
  64.64    app: another one in front: in front is the game (0x55109ce), the overlay is shut
  64.66  did key 
  64.66  did front true
  64.72  did move 
  64.72  did got 
  64.72  did front true
```

## campaign-pinned, PoE 2

- it names the zone: The Riverbank | Kill The Bloated Miller | Enter Clearfell Encampment | Renly: Uncut Skill Gem → enter Clearfell | 0:08
- in the next zone it names that one: The Riverbank | Kill The Bloated Miller | Enter Clearfell Encampment | Renly: Uncut Skill Gem → enter Clearfell | 0:13

![](pictures/campaign-pinned-poe2-1.png)

![](pictures/campaign-pinned-poe2-2.png)

```
  16.68  did up 
  16.68  did front true
  16.69    app: window kept up by: the open overlay
  16.69    app: dock over the game: put away
  16.69    app: hotkey Shift + Space
  16.69    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1171,1325,22,40]]],"words":[["0:14",[1307,1333,68,27]]]}
  16.72  did key 
  16.72  did front false
  16.75    app: the overlay is open, the mouse is on it
  17.03  did front false
  17.03    app: the overlay is shut by overlay.rs:2027
  17.03    app: window kept up by: dock
  17.03    app: dock over the game: whats-new, campaign
  17.03    app: overlay where {"areas":[["row-grip",[1171,1325,22,40]]],"words":[["0:14",[1307,1333,68,27]]]}
  17.05    app: another one in front: in front is the game (0x428096e), the overlay is shut
  17.07  did key 
  17.07  did front true
  17.13  did move 
  17.13  did got 
  17.13  did front true
```

## campaign-step-keys, PoE 2

- the wheel up moves it back: 4, then 4

![](pictures/campaign-step-keys-poe2-1.png)

```
  16.09  did front true
  16.10    app: window kept up by: the open overlay
  16.10    app: dock over the game: put away
  16.10    app: hotkey Shift + Space
  16.11    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1126,1325,22,40]],["shelf-icon-1",[1161,1284,27,27]],["shelf-close-1",[1532,1283,30,30]]],"words":[["0:13",[1262,1333,68,27]],["Lv 2 ±0",[1342,1333,78,27]],["Next: Follow 2: glow-roots for waypoint",[1196,1284,291,27]]]}
  16.13  did key 
  16.13  did front false
  16.15    app: the overlay is open, the mouse is on it
  16.40    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1126,1325,22,40]],["shelf-icon-1",[1161,1284,27,27]],["shelf-close-1",[1532,1283,30,30]]],"words":[["0:14",[1262,1333,68,27]],["Lv 2 ±0",[1342,1333,78,27]],["Next: Follow 2: glow-roots for waypoint",[1196,1284,291,27]]]}
  16.43  did front false
  16.44    app: the overlay is shut by overlay.rs:2027
  16.44    app: window kept up by: dock
  16.44    app: dock over the game: whats-new, campaign
  16.44    app: overlay where {"areas":[["row-grip",[1126,1325,22,40]],["shelf-icon-1",[1161,1284,27,27]],["shelf-close-1",[1532,1283,30,30]]],"words":[["0:14",[1262,1333,68,27]],["Lv 2 ±0",[1342,1333,78,27]],["Next: Follow 2: glow-roots for waypoint",[1196,1284,291,27]]]}
  16.46    app: another one in front: in front is the game (0x478090e), the overlay is shut
  16.48  did key 
  16.48  did front true
  16.54  did move 
  16.54  did got 
  16.54  did front true
```

## run-timer-window, PoE 2

- the best one is marked, and no other: undefined, its row [784,384,422,37]

![](pictures/run-timer-window-poe2-1.png)

```
  16.25    app: window kept up by: the open overlay
  16.25    app: dock over the game: put away
  16.25    app: hotkey Shift + Space
  16.26    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1126,1325,22,40]],["shelf-icon-1",[1161,1284,27,27]],["shelf-close-1",[1518,1283,30,30]]],"words":[["0:13",[1262,1333,68,27]],["Lv 2 ±0",[1342,1333,78,27]],["Next: Kill Beira → enter The Grelwood",[1196,1284,277,27]]]}
  16.29  did key 
  16.29  did front false
  16.30    app: the overlay is open, the mouse is on it
  16.42    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1126,1325,22,40]],["shelf-icon-1",[1161,1284,27,27]],["shelf-close-1",[1518,1283,30,30]]],"words":[["0:14",[1262,1333,68,27]],["Lv 2 ±0",[1342,1333,78,27]],["Next: Kill Beira → enter The Grelwood",[1196,1284,277,27]]]}
  16.59  did front false
  16.59    app: the overlay is shut by overlay.rs:2027
  16.59    app: window kept up by: dock
  16.59    app: dock over the game: whats-new, campaign
  16.60    app: overlay where {"areas":[["row-grip",[1126,1325,22,40]],["shelf-icon-1",[1161,1284,27,27]],["shelf-close-1",[1518,1283,30,30]]],"words":[["0:14",[1262,1333,68,27]],["Lv 2 ±0",[1342,1333,78,27]],["Next: Kill Beira → enter The Grelwood",[1196,1284,277,27]]]}
  16.60    app: tools: none open, the browser window rests
  16.61    app: another one in front: in front is the game (0x14c030e), the overlay is shut
  16.63  did key 
  16.63  did front true
  16.69  did move 
  16.69  did got 
  16.69  did front true
```

## campaign-added, PoE 2

- it is in the settings: ["menu","settings","item-search","price-check","item-check","woke-regex-library","woke-stacked-decks","woke-map-check","woke-session-analytics","woke-search","woke-poe-re","woke-megalo","woke-forbidden","woke-scrying","woke-watchers-eye","woke-craft","delve-grid","woke-loot-filter","woke-runeshape-scan"]
- its icon comes: icon whats-new, row-grip, settings-left-open

![](pictures/campaign-added-poe2-1.png)

![](pictures/campaign-added-poe2-2.png)

```
  31.29    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\campaign-new-poe2-21-27\user\Documents\My Games\Path of Exile 2
  31.30    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1280,1325,22,40]]],"words":[]}
  31.30    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
  31.30    app: dock where {"areas":[["icon whats-new",[1273,1325,43,43]]],"words":[]}
  31.45    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\campaign-new-poe2-21-27\user\Documents\My Games\Path of Exile 2
  31.45    app: tools: none open, the browser window waits
  31.55  did front false
  31.68  did front false
  31.68  did front false
  31.68    app: the overlay is shut by overlay.rs:2027
  31.68    app: window kept up by: dock
  31.68    app: dock over the game: whats-new
  31.68    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
  31.68    app: tools: none open, the browser window rests
  31.70    app: another one in front: in front is the game (0x3170914), the overlay is shut
  31.72  did key 
  31.72  did front true
  31.78  did move 
  31.78  did got 
  31.78  did front true
```

## campaign-wrong-log, PoE 2

- the Toolkit's icon comes: icon whats-new, row-grip

![](pictures/campaign-wrong-log-poe2-1.png)

```
  64.25  did up 
  64.25  did front true
  64.27    app: window kept up by: the open overlay
  64.27    app: dock over the game: put away
  64.27    app: hotkey Shift + Space
  64.27    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
  64.29  did key 
  64.30  did front false
  64.31    app: the overlay is open, the mouse is on it
  64.61  did front false
  64.62    app: the overlay is shut by overlay.rs:2027
  64.62    app: window kept up by: dock
  64.62    app: dock over the game: whats-new
  64.62    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
  64.63    app: another one in front: in front is the game (0x23c09a8), the overlay is shut
  64.66  did key 
  64.66  did front true
  64.72  did move 
  64.72  did got 
  64.72  did front true
```

## lab, PoE 1: not reached

```
   8.09    app: overlay where {"areas":[["popup",[107,151,2040,435]],["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["box Find a tool or an item, or paste an item (Ctrl V)",[183,187,1924,36]],["woke-scarab-flip",[131,304,382,63]],["woke-soul-cores",[131,367,382,63]],["w21",[534,304,382,63]],["pin",[877,319,33,33]],["woke-atlas-strategies",[534,367,382,63]],["woke-mechanics",[534,430,382,63]],["w20",[937,304,382,63]],["pin",[1280,319,33,33]],["woke-lab-gems",[937,367,382,63]],["woke-challenges",[937,430,382,63]]
   8.12    app: overlay where {"areas":[["popup",[107,151,2040,435]],["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["box Find a tool or an item, or paste an item (Ctrl V)",[183,187,1924,36]],["price-0",[131,293,1992,48]],["price-1",[131,341,1992,48]],["price-2",[131,389,1992,48]],["price-3",[131,437,1992,48]],["price-4",[131,485,1992,48]],["woke-atlas-strategies",[534,609,382,63]],["w20",[937,609,382,63]],["pin",[1280,624,33,33]],["woke-lab-gems",[937,672,382,63]],["row-grip",[1192,1325,22,40]]],"words":[["la"
   8.12    app: overlay where {"areas":[["popup",[107,151,2040,677]],["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["box Find a tool or an item, or paste an item (Ctrl V)",[183,187,1924,36]],["price-0",[131,293,1992,48]],["price-1",[131,341,1992,48]],["price-2",[131,389,1992,48]],["price-3",[131,437,1992,48]],["price-4",[131,485,1992,48]],["woke-atlas-strategies",[534,609,382,63]],["w20",[937,609,382,63]],["pin",[1280,624,33,33]],["woke-lab-gems",[937,672,382,63]],["row-grip",[1192,1325,22,40]]],"words":[["la"
   8.15    app: overlay where {"areas":[["popup",[107,151,2040,677]],["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["box Find a tool or an item, or paste an item (Ctrl V)",[183,187,1924,36]],["w20",[937,304,382,63]],["pin",[1280,319,33,33]],["woke-lab-gems",[937,367,382,63]],["row-grip",[1192,1325,22,40]]],"words":[["lab",[183,187,1924,36]],["Labyrinth",[1002,313,116,44]],["Lab gems",[1002,376,113,44]]]}
   8.15    app: overlay where {"areas":[["popup",[107,151,2040,372]],["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["box Find a tool or an item, or paste an item (Ctrl V)",[183,187,1924,36]],["w20",[937,304,382,63]],["pin",[1280,319,33,33]],["woke-lab-gems",[937,367,382,63]],["row-grip",[1192,1325,22,40]]],"words":[["lab",[183,187,1924,36]],["Labyrinth",[1002,313,116,44]],["Lab gems",[1002,376,113,44]]]}
   8.18    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvT2lscy9CbGFja09pbCIsInNjYWxlIjoxfV0/ce6830b309/BlackOil.png
   8.18    app: asked: web.poecdn.com/gen/image/WzI4LDE0LHsiZiI6IjJESXRlbXMvTWFwcy9VYmVyQm9zc0tleVNlYXJpbmdFeGFyY2giLCJzY2FsZSI6MX1d/cc2f3bce1b/UberBossKeySearingExarch.png
   8.18    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQXJtb3Vycy9HbG92ZXMvTWFsYWNoYWlzTWFyayIsInciOjIsImgiOjIsInNjYWxlIjoxfV0/2f2a8c0dff/MalachaisMark.png
   8.18    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvQmVzdGlhcnlPcmJGdWxsIiwidyI6MSwiaCI6MSwic2NhbGUiOjF9XQ/3214b44360/BestiaryOrbFull.png
   8.18    app: overlay where {"areas":[["popup",[107,151,2040,372]],["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["box Find a tool or an item, or paste an item (Ctrl V)",[183,187,1924,36]],["w20",[937,304,382,63]],["pin",[1280,319,33,33]],["woke-lab-gems",[937,367,382,63]],["row-grip",[1192,1325,22,40]]],"words":[["lab ",[183,187,1924,36]],["Labyrinth",[1002,313,116,44]],["Lab gems",[1002,376,113,44]]]}
   8.21    app: overlay where {"areas":[["popup",[107,151,2040,372]],["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["box Find a tool or an item, or paste an item (Ctrl V)",[183,187,1924,36]],["clear",[1038,367,177,42]],["row-grip",[1192,1325,22,40]]],"words":[["lab l",[183,187,1924,36]]]}
   8.21    app: overlay where {"areas":[["popup",[107,151,2040,318]],["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["box Find a tool or an item, or paste an item (Ctrl V)",[183,187,1924,36]],["clear",[1038,367,177,42]],["row-grip",[1192,1325,22,40]]],"words":[["lab l",[183,187,1924,36]]]}
   8.24    app: overlay where {"areas":[["popup",[107,151,2040,318]],["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["box Find a tool or an item, or paste an item (Ctrl V)",[183,187,1924,36]],["clear",[1038,367,177,42]],["row-grip",[1192,1325,22,40]]],"words":[["lab la",[183,187,1924,36]]]}
   8.27    app: overlay where {"areas":[["popup",[107,151,2040,318]],["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["box Find a tool or an item, or paste an item (Ctrl V)",[183,187,1924,36]],["clear",[1038,367,177,42]],["row-grip",[1192,1325,22,40]]],"words":[["lab lay",[183,187,1924,36]]]}
   8.30    app: overlay where {"areas":[["popup",[107,151,2040,318]],["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["box Find a tool or an item, or paste an item (Ctrl V)",[183,187,1924,36]],["clear",[1038,367,177,42]],["row-grip",[1192,1325,22,40]]],"words":[["lab layo",[183,187,1924,36]]]}
   8.33    app: overlay where {"areas":[["popup",[107,151,2040,318]],["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["box Find a tool or an item, or paste an item (Ctrl V)",[183,187,1924,36]],["clear",[1038,367,177,42]],["row-grip",[1192,1325,22,40]]],"words":[["lab layou",[183,187,1924,36]]]}
   8.36    app: overlay where {"areas":[["popup",[107,151,2040,318]],["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["box Find a tool or an item, or paste an item (Ctrl V)",[183,187,1924,36]],["clear",[1038,367,177,42]],["row-grip",[1192,1325,22,40]]],"words":[["lab layout",[183,187,1924,36]]]}
   8.39    app: overlay where {"areas":[["popup",[107,151,2040,318]],["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["box Find a tool or an item, or paste an item (Ctrl V)",[183,187,1924,36]],["clear",[1038,367,177,42]],["row-grip",[1192,1325,22,40]]],"words":[["lab layouts",[183,187,1924,36]]]}
   8.42  did type 
   8.83  did key 
```

## campaign-off-and-on, PoE 1: not reached

```
  12.91    app: window kept up by: the open overlay, dock
  12.91    app: window kept up by: the open overlay
  12.91    app: dock over the game: put away
  12.91    app: tools: the browser window comes back
  12.91    app: hotkey Shift + Space
  12.91    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]]],"words":[]}
  12.92    app: dock where {"areas":[],"words":[]}
  12.94  did key 
  12.94  did front false
  12.96    app: the overlay is open, the mouse is on it
  13.16    app: the overlay is shut by overlay.rs:2066
  13.16    app: window kept up by: dock
  13.16    app: dock over the game: whats-new, run-timer, wickerman
  13.17    app: overlay where {"areas":[["row-grip",[1280,1325,22,40]]],"words":[]}
  13.17    app: tools: the browser window goes, the overlay is away or a check is up
  13.17    app: overlay where {"areas":[["row-grip",[1192,1325,22,40]]],"words":[]}
  13.17    app: dock where {"areas":[["icon whats-new",[1222,1325,43,43]],["icon run-timer",[1273,1325,43,43]],["icon wickerman",[1324,1325,43,43]]],"words":[]}
  13.18    app: another one in front: in front is the game (0x4dc09e4), the overlay is shut
  13.18    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\campaign-page-poe1-10-16\user\Documents\My Games\Path of Exile
  13.21  did click 
```

## campaign-off-and-on, PoE 2: not reached

```
  12.84  did front true
  12.85    app: window kept up by: the open overlay, dock
  12.85    app: window kept up by: the open overlay
  12.85    app: dock over the game: put away
  12.85    app: tools: the browser window comes back
  12.85    app: hotkey Shift + Space
  12.86    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]]],"words":[]}
  12.86    app: dock where {"areas":[],"words":[]}
  12.88  did key 
  12.88  did front false
  13.11    app: the overlay is shut by overlay.rs:2066
  13.11    app: window kept up by: dock
  13.11    app: dock over the game: whats-new, run-timer
  13.11    app: overlay where {"areas":[["row-grip",[1280,1325,22,40]]],"words":[]}
  13.11    app: tools: the browser window goes, the overlay is away or a check is up
  13.11    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  13.11    app: dock where {"areas":[["icon whats-new",[1248,1325,43,43]],["icon run-timer",[1299,1325,43,43]]],"words":[]}
  13.12    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\campaign-page-poe2-20-26\user\Documents\My Games\Path of Exile 2
  13.13    app: another one in front: in front is the game (0x61f0a6e), the overlay is shut
  13.15  did click 
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- campaign-guide: That each step is right for its zone: the pictures, and the tests of the route.
- campaign-pinned: Moving, fading and the click that goes through: that is in pins, the same for every card.
- campaign-step-keys: With the card held by its own key: that is in tool-hotkeys.
- run-timer-window: That the times are right: the tests hold them against today's app. The runs in it are made up.
- lab: The layout itself: that is in lab-picture, with --live.
- campaign-wrong-log: Finding the log by itself with no path set: that needs the real game.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
