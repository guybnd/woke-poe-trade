# Test of the native app, 2026-12-25 09:38 UTC

Build c19c0df21900, screen 2560x1440 at 150 %. 21 PASS, 2 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14.7 | 21 of 21 |  |
| hung-open | PoE 1 | PASS | 38.6 | 26 of 26 |  |
| hung-alone | PoE 1 | PASS | 42.4 | 19 of 19 |  |
| hung-play | PoE 1 | FAIL | 36.1 | 20 of 21 | the app is busy for 0.3 s |
| hung-game | PoE 1 | PASS | 49 | 12 of 12 |  |
| site-without-the-page | PoE 1 | PASS | 39.8 | 18 of 18 |  |
| site-ends-overlay-up | PoE 1 | PASS | 76.6 | 8 of 8 |  |
| site-keeps-crashing | PoE 1 | PASS | 13.5 | 5 of 5 |  |
| trade-site-alone | PoE 1 | PASS | 16.8 | 10 of 10 |  |
| overlay-on-the-game | PoE 1 | PASS | 24.7 | 44 of 44 |  |
| overlay-key-changed | PoE 1 | PASS | 22.8 | 20 of 20 |  |
| hung-open | PoE 2 | PASS | 38.8 | 26 of 26 |  |
| hung-alone | PoE 2 | PASS | 42.4 | 19 of 19 |  |
| hung-play | PoE 2 | FAIL | 36.1 | 20 of 21 | the app is busy for 0.3 s |
| hung-game | PoE 2 | PASS | 49 | 12 of 12 |  |
| undo-after-exclude | PoE 2 | PASS | 29.4 | 5 of 5 |  |
| site-without-the-page | PoE 2 | PASS | 39.5 | 18 of 18 |  |
| site-ends-overlay-up | PoE 2 | PASS | 76.6 | 8 of 8 |  |
| site-keeps-crashing | PoE 2 | PASS | 13.4 | 5 of 5 |  |
| trade-site-alone | PoE 2 | PASS | 16.9 | 10 of 10 |  |
| overlay-on-the-game | PoE 2 | PASS | 24.7 | 44 of 44 |  |
| filter-in-ctrl-space/item-step | PoE 2 | PASS | 58.6 | 12 of 12 |  |
| overlay-key-changed | PoE 2 | PASS | 22.7 | 20 of 20 |  |

## hung-play, PoE 1

- the app is busy for 0.3 s: the check key opens the check all the same: ["rig did restore on: open=false active=false pinned=false hidden=false", "rig hangs", "rig did hang 300: open=false active=false pinned=false hidden=false", "hotkey Ctrl + D", "check: copied 270.1 ms, built 270.9 ms", "shown 271 ms after the key", "overlay where {\"areas\":[[\"scroll\",[904,61,689,160]],[\"filters\",[928,79,641,67]],[\"name\",[928,79,216,36]],[\"search\",[929,159,118,37]],[\"bulk\",[1055,159,134,37]],[\"trade\",[1481,160,87,34]],[\"bar\",[888,1,721,60]],[\"league\",[1189,1,119,60]],[\"pin\",[975,10,36,36]],[\"look\",[1459,10,36,36]],[\"close\",[1561,11,33,33]],[\"edge-right\",[1602,13,7,212]],[\"edge-bottom\",[900,230,697,7]],[\"corner\",[1591,219,18,18]],[\"row-grip\",[1243,1325,22,40]]],\"words\":[[\"Black Mórrigan\",[928,79,216,36]],[\"league Standard\",[1189,1,119,60]]]}", "the overlay's window answered after 267 ms", "Win

![](pictures/hung-play-poe1-1.webp)

```
   9.43    app: rig did restore on: open=false active=false pinned=false hidden=false
   9.59    app: rig hangs
   9.89    app: rig did hang 300: open=false active=false pinned=false hidden=false
   9.89    app: hotkey Ctrl + D
   9.89    app: check: copied 270.1 ms, built 270.9 ms
   9.89    app: shown 271 ms after the key
   9.89    app: overlay where {"areas":[["scroll",[904,61,689,160]],["filters",[928,79,641,67]],["name",[928,79,216,36]],["search",[929,159,118,37]],["bulk",[1055,159,134,37]],["trade",[1481,160,87,34]],["bar",[888,1,721,60]],["league",[1189,1,119,60]],["pin",[975,10,36,36]],["look",[1459,10,36,36]],["close",[1561,11,33,33]],["edge-right",[1602,13,7,212]],["edge-bottom",[900,230,697,7]],["corner",[1591,219,18,18]],["row-grip",[1243,1325,22,40]]],"words":[["Black Mórrigan",[928,79,216,36]],["league Standard",[1189,1,119,60]]]}
   9.89    app: the overlay's window answered after 267 ms
   9.90    app: Windows refused to change who is in front: in front is the game (0x60d09e4), the overlay is open
   9.90    app: rig focus game=false overlay=true
   9.90    app: window kept up by: a price check, the open overlay
   9.90    app: dock over the game: put away
   9.90    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[904,61,689,160]],["filters",[928,79,641,67]],["name",[928,79,216,36]],["search",[929,159,118,37]],["bulk",[1055,159,134,37]],["trade",[1481,160,87,34]],["bar",[888,1,721,60]],["league",[1189,1,119,60]],["pin",[975,10,36,36]],["look",[1459,10,36,36]],["close",[1561,11,33,33]],["edge-right",[1602,13,7,212]],["edge-bottom",[900,230,697,7]],["corner",[1591,219,18,18]]],"words":[["Black Mórrigan",[928,79,216,36]],["league Standard",[1189,1,119,60]]]}
   9.93    app: steps: frame 271.3, render 271.3, painted 272.8, render 275.3, painted 275.7, frame 283.5, render 284.2, painted 285.1, frame 287.3, render 287.3, painted 287.7, frame 291.9, render 291.9, painted 292.2, frame 296.3, render 296.3, painted 296.7, frame 300.2, render 300.2, painted 300.8, frame 304.4, render 304.4, painted 304.7, frame 308.2, render 308.2, painted 308.7, frame 312.6
  11.16  FAIL the app is busy for 0.3 s: the check key opens the check all the same: ["rig did restore on: open=false active=false pinned=false hidden=false", "rig hangs", "rig did hang 300: open=false active=false pinned=false hidden=false", "hotkey Ctrl + D", "check: copied 270.1 ms, built 270.9 ms", "shown 271 ms after the key", "overlay where {\"areas\":[[\"scroll\",[904,61,689,160]],[\"filters\",[928,79,641,67]],[\"name\",[928,79,216,36]],[\"search\",[929,159,118,37]],[\"bulk\",[1055,159,134,37]],[\"trade\",[1481,160,87,34]],[\"bar\",[888,1,721,60]],[\"league\",[1189,1,119,60]],[\"pin\",[
  11.17    app: rescue hotkey: clicks go back to the game
  11.17    app: another one in front: in front is the game (0x60d09e4), the overlay is shut
```

## hung-play, PoE 2

- the app is busy for 0.3 s: the check key opens the check all the same: ["rig did restore on: open=false active=false pinned=false hidden=false", "rig hangs", "rig did hang 300: open=false active=false pinned=false hidden=false", "hotkey Ctrl + D", "check: copied 270.3 ms, built 271.6 ms", "shown 272 ms after the key", "overlay where {\"areas\":[[\"scroll\",[904,61,689,523]],[\"filters\",[928,79,641,430]],[\"name\",[928,79,231,36]],[\"corrupted\",[929,141,106,34]],[\"rarity\",[1046,141,134,34]],[\"uncatalysed\",[1191,141,153,34]],[\"num-6\",[1442,80,126,34]],[\"word\",[1454,81,38,32]],[\"less\",[1494,81,18,32]],[\"box \",[1513,81,33,31]],[\"more\",[1547,81,18,32]],[\"all\",[928,203,53,31]],[\"fold\",[993,200,144,36]],[\"row-1\",[930,263,637,49]],[\"tier-1\",[936,276,30,27]],[\"text\",[1082,272,326,29]],[\"row-2\",[930,320,637,49]],[\"tier-2\",[936,333,30,27]],[\"text\",[1093,329,305,29]],[\"row-3\",[930,396,637,54]

![](pictures/hung-play-poe2-1.webp)

```
   9.44    app: rig did restore on: open=false active=false pinned=false hidden=false
   9.60    app: rig hangs
   9.90    app: rig did hang 300: open=false active=false pinned=false hidden=false
   9.90    app: hotkey Ctrl + D
   9.90    app: check: copied 270.3 ms, built 271.6 ms
   9.90    app: shown 272 ms after the key
   9.90    app: overlay where {"areas":[["scroll",[904,61,689,523]],["filters",[928,79,641,430]],["name",[928,79,231,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["uncatalysed",[1191,141,153,34]],["num-6",[1442,80,126,34]],["word",[1454,81,38,32]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["all",[928,203,53,31]],["fold",[993,200,144,36]],["row-1",[930,263,637,49]],["tier-1",[936,276,30,27]],["text",[1082,272,326,29]],["row-2",[930,320,637,49]],["tier-2",[936,333,30,27]],["text",[1093,329,305,29]],["row-3",[930,396,637,54]],["tier-3",[936,409
   9.90    app: the overlay's window answered after 271 ms
   9.91    app: Windows refused to change who is in front: in front is the game (0x1000346), the overlay is open
   9.91    app: rig focus game=false overlay=true
   9.91    app: window kept up by: a price check, the open overlay
   9.91    app: dock over the game: put away
   9.92    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[904,61,689,523]],["filters",[928,79,641,430]],["name",[928,79,231,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["uncatalysed",[1191,141,153,34]],["num-6",[1442,80,126,34]],["word",[1454,81,38,32]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["all",[928,203,53,31]],["fold",[993,200,144,36]],["row-1",[930,263,637,49]],["tier-1",[936,276,30,27]],["text",[1082,272,326,29]],["row-2",[930,320,637,49]],["tier-2",[936,333,30,27]],["text",[1093,329,305,29]],["row-3",[930,
   9.94    app: steps: frame 271.9, render 272.0, painted 275.0, render 277.7, painted 278.4, frame 286.9, render 287.6, painted 288.7, frame 291.1, render 291.1, painted 291.8, frame 295.5, render 295.5, painted 296.4, frame 299.5, render 299.6, painted 300.2, frame 304.0, render 304.0, painted 304.6, frame 307.9, render 308.0, painted 308.9, frame 312.9, render 313.0, painted 313.6, frame 316.3
  11.17  FAIL the app is busy for 0.3 s: the check key opens the check all the same: ["rig did restore on: open=false active=false pinned=false hidden=false", "rig hangs", "rig did hang 300: open=false active=false pinned=false hidden=false", "hotkey Ctrl + D", "check: copied 270.3 ms, built 271.6 ms", "shown 272 ms after the key", "overlay where {\"areas\":[[\"scroll\",[904,61,689,523]],[\"filters\",[928,79,641,430]],[\"name\",[928,79,231,36]],[\"corrupted\",[929,141,106,34]],[\"rarity\",[1046,141,134,34]],[\"uncatalysed\",[1191,141,153,34]],[\"num-6\",[1442,80,126,34]],[\"word\",[1454,81,38,
  11.18    app: rescue hotkey: clicks go back to the game
  11.18    app: another one in front: in front is the game (0x1000346), the overlay is shut
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- hung-open: The overlay is stopped on purpose, by the test.
- hung-alone: The overlay is stopped on purpose, by the test.
- hung-play: The overlay is stopped on purpose, by the test.
- hung-game: Where another program holds the clipboard meanwhile this is UNPROVEN, with its name.
- site-without-the-page: The trade site itself: the page is one of this PC. That the browser stays 5 minutes for a player: here 20 s.
- site-ends-overlay-up: That a sign-in, a live search or a page with unsaved work holds it. For a player it is 5 minutes: here 20 s.
- site-keeps-crashing: A crash by the page itself: here the browser is told to end it.
- trade-site-alone: The trade site itself: a page of this PC has its place, without a login.
- overlay-on-the-game: A second screen and a screen of another scale: the script has one screen. The site is a made-up page at its own address.
- overlay-key-changed: Changing it in Settings: here it is in the settings at the start.
- undo-after-exclude: The account and what it lists are made up.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
