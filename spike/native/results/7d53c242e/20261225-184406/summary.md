# Test of the native app, 2026-12-25 07:44 UTC

Build 3ac03e2eba96, screen 2560x1440 at 150 %. 4 PASS, 6 FAIL, 2 NOT REACHED.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14 | 21 of 21 |  |
| shared-trade-limit | PoE 1 | FAIL | 42.5 | 1 of 3 | eight checks searched (and 1 more) |
| site-without-the-page | PoE 1 | FAIL | 60.3 | 9 of 12 | the overlay opened again, it is there and takes clicks (and 2 more) |
| page-only-when-needed | PoE 1 | FAIL | 68.2 | 3 of 4 | and none starts it |
| overlay-on-the-game | PoE 1 | NOT REACHED | 10 | 4 of 4 | no picture moved to measure |
| tool-data | PoE 1 | PASS | 153.7 | 2 of 2 |  |
| undo-after-exclude | PoE 2 | FAIL | 47 | 0 of 1 | the stash sync searches |
| shared-trade-limit | PoE 2 | FAIL | 36.5 | 2 of 3 | Net worth shows the allowance |
| site-without-the-page | PoE 2 | FAIL | 60.2 | 9 of 12 | the overlay opened again, it is there and takes clicks (and 2 more) |
| page-only-when-needed | PoE 2 | PASS | 49.1 | 8 of 8 |  |
| overlay-on-the-game | PoE 2 | NOT REACHED | 10 | 4 of 4 | no picture moved to measure |
| tool-data | PoE 2 | PASS | 95.9 | 2 of 2 |  |

## shared-trade-limit, PoE 1

- eight checks searched: 7
- Net worth shows the allowance: Holdings Sales Listed Runs 34.0 All tabs Currency  Divine Orb 1 tabs 2m · ninja just now

![](pictures/shared-trade-limit-poe1-1.webp)

![](pictures/shared-trade-limit-poe1-2.webp)

```
  40.98  did key 
  40.98  did front false
  41.00    app: the overlay is open, the mouse is on it
  41.39  did click 
  41.39    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-93",[11,578,79,79]],["tool-90",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
  41.39    app: filters where …\data\price-check-tools-poe1-2-8\user\Documents\My Games\Path of Exile
  41.45  did move 
  41.70  did front false
  41.83  did front false
  41.83  did front false
  41.83    app: the overlay is shut by overlay.rs:1035
  41.83    app: window kept up by: dock
  41.83    app: dock over the game: whats-new, net-worth
  41.83    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  41.84    app: another one in front: in front is the game (0x86803a8), the overlay is shut
  41.87  did key 
  41.87  did front true
  41.93  did move 
  41.93  did got Ctrl+C Ctrl+C Ctrl+C Ctrl+C Ctrl+C Ctrl+C Ctrl+C Ctrl+C
  41.93  did front true
```

## site-without-the-page, PoE 1

- the overlay opened again, it is there and takes clicks: []
- and it is there once more: []
- some time after, the browser ends:   app: tools: none open, the browser window rests /   app: tools: the page doesn't end yet, this one holds a site in another window

![](pictures/site-without-the-page-poe1-1.webp)

![](pictures/site-without-the-page-poe1-2.webp)

![](pictures/site-without-the-page-poe1-3.webp)

```
  58.67  did key 
  58.67  did front false
  58.69    app: the overlay is open, the mouse is on it
  59.09  did click 
  59.09    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-20",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
  59.13    app: filters where …\data\site-without-the-page-poe1-3-9\user\Documents\My Games\Path of Exile
  59.15  did move 
  59.40  did front false
  59.53  did front false
  59.53  did front false
  59.53    app: the overlay is shut by overlay.rs:1035
  59.53    app: window kept up by: dock
  59.53    app: dock over the game: whats-new, net-worth
  59.53    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  59.55    app: another one in front: in front is the game (0x7250a6e), the overlay is shut
  59.57  did key 
  59.57  did front true
  59.63  did move 
  59.63  did got 
  59.63  did front true
```

## page-only-when-needed, PoE 1

- and none starts it: challenges

![](pictures/page-only-when-needed-poe1-1.webp)

```
  66.59    app: asked: www.pathofexile.com/api/leagues?type=main&realm=pc
  66.72  did front false
  67.14  did click 
  67.14    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["tool-19",[11,664,79,79]],["tool-20",[11,750,79,79]],["tool-33",[11,836,79,79]],["grip",[11,922,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
  67.15    app: filters where …\data\page-only-when-needed-poe1-4-10\user\Documents\My Games\Path of Exile
  67.20  did move 
  67.45  did front false
  67.58  did front false
  67.58  did front false
  67.58    app: the overlay is shut by overlay.rs:1035
  67.58    app: window kept up by: dock
  67.58    app: dock over the game: whats-new, net-worth
  67.59    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  67.59    app: tools: none open, the browser window rests
  67.60    app: another one in front: in front is the game (0x4eb09d0), the overlay is shut
  67.62  did key 
  67.62  did front true
  67.69  did move 
  67.69  did got 
  67.69  did front true
```

## undo-after-exclude, PoE 2

- the stash sync searches: 1 searches: Holdings Sales Listed 0 div ex 0 public tabs

![](pictures/undo-after-exclude-poe2-1.webp)

```
  45.53    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-18",[11,694,79,79]],["grip",[11,780,79,33]],["row-grip",[1218,1325,22,40]],["woke-net-worth",[769,217,862,401]],["net-worth-tabs",[795,282,810,42]],["tab-Holdings",[806,282,83,42]],["tab-Sales",[919,282,47,42]],["tab-Listed",[996,282,55,42]],["total",[800,333,45,44]],["sales-unit",[1508,340,91,30]],["0",[1508,340,49,30]],["1",[1558,340,41,30]],["reading",[784,386,832,95]],["cue-tabs",[800,490,110,24]],["title",[769,
  45.56  did key 
  45.56  did front false
  45.58    app: the overlay is open, the mouse is on it
  45.97  did click 
  45.97    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
  46.03  did move 
  46.28  did front false
  46.41  did front false
  46.41  did front false
  46.41    app: the overlay is shut by overlay.rs:1035
  46.41    app: window kept up by: dock
  46.41    app: dock over the game: whats-new, net-worth
  46.41    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  46.42    app: another one in front: in front is the game (0x8370462), the overlay is shut
  46.45  did key 
  46.45  did front true
  46.51  did move 
  46.51  did got 
  46.51  did front true
```

## shared-trade-limit, PoE 2

- Net worth shows the allowance: Holdings Sales Listed 0 div ex 0.22 0 public tabs

![](pictures/shared-trade-limit-poe2-1.webp)

```
  35.00  did key 
  35.00  did front false
  35.02    app: the overlay is open, the mouse is on it
  35.40  did click 
  35.40    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-93",[11,578,79,79]],["tool-90",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
  35.41    app: filters where …\data\price-check-tools-poe2-8-14\user\Documents\My Games\Path of Exile 2
  35.46  did move 
  35.72  did front false
  35.84  did front false
  35.84  did front false
  35.84    app: the overlay is shut by overlay.rs:1035
  35.84    app: window kept up by: dock
  35.84    app: dock over the game: whats-new, net-worth
  35.85    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  35.86    app: another one in front: in front is the game (0x83c0462), the overlay is shut
  35.88  did key 
  35.88  did front true
  35.94  did move 
  35.94  did got Ctrl+C Ctrl+C Ctrl+C Ctrl+C Ctrl+C Ctrl+C Ctrl+C Ctrl+C
  35.94  did front true
```

## site-without-the-page, PoE 2

- the overlay opened again, it is there and takes clicks: []
- and it is there once more: []
- some time after, the browser ends:   app: tools: none open, the browser window rests /   app: tools: the page doesn't end yet, this one holds a site in another window

![](pictures/site-without-the-page-poe2-1.webp)

![](pictures/site-without-the-page-poe2-2.webp)

![](pictures/site-without-the-page-poe2-3.webp)

```
  58.63  did key 
  58.63  did front false
  58.65    app: the overlay is open, the mouse is on it
  59.05  did click 
  59.05    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-20",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
  59.08    app: filters where …\data\site-without-the-page-poe2-9-15\user\Documents\My Games\Path of Exile 2
  59.11  did move 
  59.37  did front false
  59.49  did front false
  59.49  did front false
  59.49    app: the overlay is shut by overlay.rs:1035
  59.49    app: window kept up by: dock
  59.49    app: dock over the game: whats-new, net-worth
  59.49    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  59.51    app: another one in front: in front is the game (0x63709ba), the overlay is shut
  59.53  did key 
  59.53  did front true
  59.59  did move 
  59.59  did got 
  59.59  did front true
```

## overlay-on-the-game, PoE 1: not reached

```
   8.85    app: overlay where {"areas":[["row-grip",[975,1060,17,31]]],"words":[]}
   8.85    app: dock where {"areas":[["icon whats-new",[998,1060,34,34]],["icon net-worth",[1038,1060,34,34]]],"words":[]}
   8.85    app: keys that nobody held any more counted as down, put right: 0x20
   8.85    app: window kept up by: the open overlay
   8.85    app: dock over the game: put away
   8.86  did key 
   8.86  did front false
   8.86    app: overlay where {"areas":[["layout",[11,137,79,56]],["all-tools",[11,230,79,79]],["tool-2",[11,346,79,79]],["tool-3",[11,432,79,79]],["tool-18",[11,548,79,79]],["tool-19",[11,634,79,79]],["tool-20",[11,720,79,79]],["tool-33",[11,806,79,79]],["tool-6",[11,922,79,79]],["grip",[11,1008,79,33]],["row-grip",[975,1060,17,31]],["woke-regex-library",[208,72,368,575]],["filter",[220,114,344,43]],["box Filter by name, tag, category…",[259,125,190,22]],["new",[463,122,88,29]],["list",[220,157,344,436]],["saved-rows",[220,157,344,436]],["folder-Dump sorting",[220,157,344,29]],["saved-5",[220
   8.87    app: overlay where {"areas":[["layout",[11,137,79,56]],["all-tools",[11,230,79,79]],["tool-2",[11,346,79,79]],["tool-3",[11,432,79,79]],["tool-18",[11,548,79,79]],["tool-19",[11,634,79,79]],["tool-20",[11,720,79,79]],["tool-33",[11,806,79,79]],["tool-6",[11,922,79,79]],["grip",[11,1008,79,33]],["row-grip",[975,1060,17,31]],["woke-regex-library",[208,72,368,582]],["filter",[220,114,344,43]],["box Filter by name, tag, category…",[259,125,190,22]],["new",[463,122,88,29]],["list",[220,157,344,443]],["saved-rows",[220,157,344,443]],["folder-Dump sorting",[220,157,344,29]],["saved-5",[220
   8.90    app: the overlay is open, the mouse is on another window
   9.17    app: the overlay is open, the mouse is on another window
   9.45  no picture undefined-over-moved.png: a window of explorer.exe lies over the stand-in
   9.45  did shot none
   9.45  did restore true
   9.46    app: the overlay lost the front unasked, to the game
   9.46    app: another one in front: in front is the game (0x6d60a32), the overlay is shut
   9.46    app: window kept up by: dock
   9.46    app: dock over the game: whats-new, net-worth
   9.46  did game true
   9.47  did place true
```

## overlay-on-the-game, PoE 2: not reached

```
   8.87    app: overlay where {"areas":[["row-grip",[975,1060,17,31]]],"words":[]}
   8.87    app: dock where {"areas":[["icon whats-new",[998,1060,34,34]],["icon net-worth",[1038,1060,34,34]]],"words":[]}
   8.87    app: keys that nobody held any more counted as down, put right: 0x20
   8.87    app: window kept up by: the open overlay
   8.87    app: dock over the game: put away
   8.88  did key 
   8.88  did front false
   8.88    app: overlay where {"areas":[["layout",[11,137,79,56]],["all-tools",[11,230,79,79]],["tool-2",[11,346,79,79]],["tool-3",[11,432,79,79]],["tool-18",[11,548,79,79]],["tool-19",[11,634,79,79]],["tool-20",[11,720,79,79]],["tool-26",[11,806,79,79]],["tool-6",[11,922,79,79]],["grip",[11,1008,79,33]],["row-grip",[975,1060,17,31]],["woke-regex-library",[208,72,368,804]],["filter",[220,114,344,43]],["box Filter by name, tag, category…",[259,125,182,22]],["new",[455,122,96,29]],["list",[220,157,344,665]],["saved-rows",[220,157,344,665]],["folder-PoE 2",[220,157,344,29]],["folder-PoE 2/Rares",
   8.89    app: overlay where {"areas":[["layout",[11,137,79,56]],["all-tools",[11,230,79,79]],["tool-2",[11,346,79,79]],["tool-3",[11,432,79,79]],["tool-18",[11,548,79,79]],["tool-19",[11,634,79,79]],["tool-20",[11,720,79,79]],["tool-26",[11,806,79,79]],["tool-6",[11,922,79,79]],["grip",[11,1008,79,33]],["row-grip",[975,1060,17,31]],["woke-regex-library",[208,72,368,804]],["filter",[220,114,344,43]],["box Filter by name, tag, category…",[259,125,182,22]],["new",[455,122,96,29]],["list",[220,157,344,665]],["saved-rows",[220,157,344,665]],["folder-PoE 2",[220,157,344,29]],["folder-PoE 2/Rares",
   8.93    app: the overlay is open, the mouse is on another window
   9.19    app: the overlay is open, the mouse is on another window
   9.46  no picture undefined-over-moved.png: a window of explorer.exe lies over the stand-in
   9.46  did shot none
   9.46  did restore true
   9.47    app: the overlay lost the front unasked, to the game
   9.47    app: another one in front: in front is the game (0x8ed094e), the overlay is shut
   9.47    app: window kept up by: dock
   9.47    app: dock over the game: whats-new, net-worth
   9.47  did game true
   9.48  did place true
```

## Pictures not taken

A picture holds only the stand-in game, so there is none while something else is in front or over it.

- overlay-on-the-game, PoE 1: undefined-over-moved.png: a window of explorer.exe lies over the stand-in
- overlay-on-the-game, PoE 2: undefined-over-moved.png: a window of explorer.exe lies over the stand-in

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- shared-trade-limit: That nothing goes past the limit is in small-price-check-bits.
- site-without-the-page: The trade site itself: the page is one of this PC. That the browser stays 5 minutes for a player: here 20 s.
- page-only-when-needed: A site in a window needs the browser: site-without-the-page.
- overlay-on-the-game: A second screen and a screen of another scale: the script has one screen. The site is a made-up page at its own address.
- tool-data: What is in them: each has parts of its own.
- undo-after-exclude: The account and what it lists are made up.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
