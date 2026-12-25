# Test of the native app, 2026-12-25 07:34 UTC

Build 3ac03e2eba96, screen 2560x1440 at 150 %. 13 PASS, 4 FAIL, 2 UNPROVEN.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14.1 | 21 of 21 |  |
| hung-open | PoE 1 | PASS | 38.4 | 26 of 26 |  |
| hung-check | PoE 1 | PASS | 31.1 | 17 of 17 |  |
| hung-alone | PoE 1 | FAIL | 41.5 | 14 of 16 | no key stuck after the overlay hangs and nobody presses the rescue key (and 1 more) |
| hung-item | PoE 1 | PASS | 40.9 | 26 of 26 |  |
| hung-play | PoE 1 | FAIL | 36.1 | 20 of 21 | the app is busy for 0.3 s |
| hung-game | PoE 1 | UNPROVEN | 48.4 | 9 of 9 | a program that promised a text hangs: a chat key types in the game, once: another program had the clipboard open, ["a program Windows won't name"] |
| hung-page | PoE 1 | PASS | 17.3 | 7 of 7 |  |
| undo-with-nothing-open | PoE 1 | PASS | 7.8 | 4 of 4 |  |
| notes-over-the-game | PoE 1 | PASS | 8.3 | 4 of 4 |  |
| hung-open | PoE 2 | PASS | 38.7 | 26 of 26 |  |
| hung-check | PoE 2 | PASS | 31.1 | 17 of 17 |  |
| hung-alone | PoE 2 | FAIL | 41.5 | 14 of 16 | no key stuck after the overlay hangs and nobody presses the rescue key (and 1 more) |
| hung-item | PoE 2 | PASS | 40.8 | 26 of 26 |  |
| hung-play | PoE 2 | FAIL | 36.1 | 20 of 21 | the app is busy for 0.3 s |
| hung-game | PoE 2 | UNPROVEN | 48.5 | 9 of 9 | a program that promised a text hangs: a chat key types in the game, once: another program had the clipboard open, ["a program Windows won't name"] |
| hung-page | PoE 2 | PASS | 17.3 | 7 of 7 |  |
| undo-with-nothing-open | PoE 2 | PASS | 7.8 | 4 of 4 |  |
| notes-over-the-game | PoE 2 | PASS | 8.3 | 4 of 4 |  |

## hung-alone, PoE 1

- no key stuck after the overlay hangs and nobody presses the rescue key: the game thinks ["Shift"], Windows says []
- the overlay hangs with the mouse on the dock: once it answers the place is on screen and works again: app ["rig over [1]", "rig told 1 left"], game ["press", "let go"], on screen: true

![](pictures/hung-alone-poe1-1.webp)

![](pictures/hung-alone-poe1-2.webp)

```
  12.45    app: rig hangs
  13.64  PASS the overlay hangs and nobody presses the rescue key: the game has the front within 2 s: Some(1188) ms, in front WokeActsGame 0x1800362 of process 28984
  13.98  PASS the overlay hangs and nobody presses the rescue key: a click is the game's: ["press", "let go"], in front WokeActsGame 0x1800362 of process 28984
  14.53  PASS the overlay hangs and nobody presses the rescue key: a chat key types in the game, once: ["-F5", "+Enter", "-Enter", "+Ctrl", "+V", "paste[/hideout]", "-V", "-Ctrl", "+Enter", "-Enter", "+Enter", "-Enter", "+Up", "-Up", "+Up", "-Up", "+Esc", "-Esc", "-F5"]
  18.45    app: rig did hang 6000: open=false active=true pinned=false hidden=false
  18.45    app: rig did state: open=false active=true pinned=false hidden=false
  18.45    app: the overlay hasn't answered for a second: clicks and keys go back to the game
  18.45    app: another one in front: in front is the game (0x1800362), the overlay is shut
  18.45    app: rig focus game=true overlay=false
  18.45    app: window kept up by: dock
  18.45    app: dock over the game: net-worth
  18.45    app: 1 of our windows taken off the screen in 0.3 ms: 1 hang
  18.45    app: hotkey F5
  18.45    app: the overlay's window answered after 4820 ms
  18.45    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
  19.95    app: rig did state: open=false active=false pinned=false hidden=false
  20.11  PASS the overlay hangs and nobody presses the rescue key: once it answers nothing opens, and the game keeps the front: rig did state: open=false active=false pinned=false hidden=false, in front meanwhile {}
  20.11  FAIL no key stuck after the overlay hangs and nobody presses the rescue key: the game thinks ["Shift"], Windows says []
  20.16  ## picture taken
  20.45  PASS the overlay hangs and nobody presses the rescue key, once it answers: a click is the game's: ["press", "let go"], in front WokeActsGame 0x1800362 of process 28984
  21.92    app: rig over [1]
  21.93    app: rig hover 1 true
  22.04    app: rig hangs
  24.27  PASS the overlay hangs with the mouse on the dock: after two seconds a click there is the game's: ["press", "let go"], in front WokeActsGame 0x1800362 of process 28984
  24.73  PASS the overlay hangs with the mouse on the dock: also when the mouse comes back: ["press", "let go"]
  27.04    app: rig did hang 5000: open=false active=false pinned=false hidden=false
  27.04    app: rig hover 1 false
  27.04    app: the overlay hasn't answered for a second: clicks and keys go back to the game
  27.04    app: 1 of our windows taken off the screen in 0.2 ms: 1 hang
  27.04    app: rig over []
  29.35    app: rig over [1]
  29.78    app: rig told 1 left
  30.00  FAIL the overlay hangs with the mouse on the dock: once it answers the place is on screen and works again: app ["rig over [1]", "rig told 1 left"], game ["press", "let go"], on screen: true
  30.00    app: window kept up by: dock
  30.00    app: rig did areas off: open=false active=false pinned=false hidden=false
  30.00    app: rig over []
  30.05  ## picture taken
  30.27  PASS no key stuck after the overlay hangs with the mouse on the dock: the game thinks [], Windows says []
  30.27    app: rig did areas off: open=false active=false pinned=false hidden=false
  30.42    app: rig did restore on: open=false active=false pinned=false hidden=false
```

## hung-play, PoE 1

- the app is busy for 0.3 s: the check key opens the check all the same: ["rig did restore on: open=false active=false pinned=false hidden=false", "rig hangs", "rig did hang 300: open=false active=false pinned=false hidden=false", "hotkey Ctrl + D", "check: copied 270.0 ms, built 270.7 ms", "overlay where {\"areas\":[[\"row-grip\",[1243,1325,22,40]],[\"scroll\",[904,61,689,160]],[\"filters\",[928,79,641,67]],[\"name\",[928,79,216,36]],[\"search\",[929,159,118,37]],[\"bulk\",[1055,159,134,37]],[\"trade\",[1481,160,87,34]],[\"bar\",[888,1,721,60]],[\"league\",[1189,1,119,60]],[\"pin\",[975,10,36,36]],[\"look\",[1459,10,36,36]],[\"close\",[1561,11,33,33]],[\"edge-right\",[1602,13,7,212]],[\"edge-bottom\",[900,230,697,7]],[\"corner\",[1591,219,18,18]]],\"words\":[[\"Black Mórrigan\",[928,79,216,36]],[\"league Standard\",[1189,1,119,60]]]}", "the overlay's window answered after 270 ms", "Windows refused to change who is 

![](pictures/hung-play-poe1-1.webp)

```
   9.44    app: rig did restore on: open=false active=false pinned=false hidden=false
   9.59    app: rig hangs
   9.89    app: rig did hang 300: open=false active=false pinned=false hidden=false
   9.89    app: hotkey Ctrl + D
   9.89    app: check: copied 270.0 ms, built 270.7 ms
   9.90    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[904,61,689,160]],["filters",[928,79,641,67]],["name",[928,79,216,36]],["search",[929,159,118,37]],["bulk",[1055,159,134,37]],["trade",[1481,160,87,34]],["bar",[888,1,721,60]],["league",[1189,1,119,60]],["pin",[975,10,36,36]],["look",[1459,10,36,36]],["close",[1561,11,33,33]],["edge-right",[1602,13,7,212]],["edge-bottom",[900,230,697,7]],["corner",[1591,219,18,18]]],"words":[["Black Mórrigan",[928,79,216,36]],["league Standard",[1189,1,119,60]]]}
   9.90    app: the overlay's window answered after 270 ms
   9.91    app: Windows refused to change who is in front: in front is the game (0x3f80988), the overlay is open
   9.91    app: rig focus game=false overlay=true
   9.91    app: window kept up by: a price check, the open overlay
   9.91    app: dock over the game: put away
   9.94    app: steps: frame 270.9, render 270.9, painted 272.3, render 275.6, painted 275.9, frame 283.4, render 284.1, painted 284.9, frame 287.2, render 287.3, painted 287.8, frame 291.3, render 291.3, painted 291.6, frame 295.5, render 295.6, painted 295.9, frame 299.6, render 299.6, painted 299.9, frame 303.7, render 303.8, painted 304.1, frame 308.2, render 308.2, painted 308.6, frame 312.4
  11.18  FAIL the app is busy for 0.3 s: the check key opens the check all the same: ["rig did restore on: open=false active=false pinned=false hidden=false", "rig hangs", "rig did hang 300: open=false active=false pinned=false hidden=false", "hotkey Ctrl + D", "check: copied 270.0 ms, built 270.7 ms", "overlay where {\"areas\":[[\"row-grip\",[1243,1325,22,40]],[\"scroll\",[904,61,689,160]],[\"filters\",[928,79,641,67]],[\"name\",[928,79,216,36]],[\"search\",[929,159,118,37]],[\"bulk\",[1055,159,134,37]],[\"trade\",[1481,160,87,34]],[\"bar\",[888,1,721,60]],[\"league\",[1189,1,119,60]],[\"pin\
  11.18    app: rescue hotkey: clicks go back to the game
  11.18    app: another one in front: in front is the game (0x3f80988), the overlay is shut
```

## hung-alone, PoE 2

- no key stuck after the overlay hangs and nobody presses the rescue key: the game thinks ["Shift"], Windows says []
- the overlay hangs with the mouse on the dock: once it answers the place is on screen and works again: app ["rig over [1]", "rig told 1 left"], game ["press", "let go"], on screen: true

![](pictures/hung-alone-poe2-1.webp)

![](pictures/hung-alone-poe2-2.webp)

```
  12.46    app: rig hangs
  13.68  PASS the overlay hangs and nobody presses the rescue key: the game has the front within 2 s: Some(1223) ms, in front WokeActsGame 0x77d0a0a of process 27080
  14.03  PASS the overlay hangs and nobody presses the rescue key: a click is the game's: ["press", "let go"], in front WokeActsGame 0x77d0a0a of process 27080
  14.57  PASS the overlay hangs and nobody presses the rescue key: a chat key types in the game, once: ["-F5", "+Enter", "-Enter", "+Ctrl", "+V", "paste[/hideout]", "-V", "-Ctrl", "+Enter", "-Enter", "+Enter", "-Enter", "+Up", "-Up", "+Up", "-Up", "+Esc", "-Esc", "-F5"]
  18.46    app: rig did hang 6000: open=false active=true pinned=false hidden=false
  18.46    app: rig did state: open=false active=true pinned=false hidden=false
  18.46    app: the overlay hasn't answered for a second: clicks and keys go back to the game
  18.46    app: another one in front: in front is the game (0x77d0a0a), the overlay is shut
  18.46    app: rig focus game=true overlay=false
  18.46    app: window kept up by: dock
  18.46    app: dock over the game: net-worth
  18.46    app: 1 of our windows taken off the screen in 0.2 ms: 1 hang
  18.46    app: hotkey F5
  18.46    app: the overlay's window answered after 4785 ms
  18.46    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
  19.96    app: rig did state: open=false active=false pinned=false hidden=false
  20.11  PASS the overlay hangs and nobody presses the rescue key: once it answers nothing opens, and the game keeps the front: rig did state: open=false active=false pinned=false hidden=false, in front meanwhile {}
  20.11  FAIL no key stuck after the overlay hangs and nobody presses the rescue key: the game thinks ["Shift"], Windows says []
  20.16  ## picture taken
  20.46  PASS the overlay hangs and nobody presses the rescue key, once it answers: a click is the game's: ["press", "let go"], in front WokeActsGame 0x77d0a0a of process 27080
  21.93    app: rig over [1]
  21.93    app: rig hover 1 true
  22.05    app: rig hangs
  24.27  PASS the overlay hangs with the mouse on the dock: after two seconds a click there is the game's: ["press", "let go"], in front WokeActsGame 0x77d0a0a of process 27080
  24.74  PASS the overlay hangs with the mouse on the dock: also when the mouse comes back: ["press", "let go"]
  27.05    app: rig did hang 5000: open=false active=false pinned=false hidden=false
  27.05    app: rig hover 1 false
  27.05    app: the overlay hasn't answered for a second: clicks and keys go back to the game
  27.05    app: 1 of our windows taken off the screen in 0.4 ms: 1 hang
  27.05    app: rig over []
  29.36    app: rig over [1]
  29.78    app: rig told 1 left
  30.00  FAIL the overlay hangs with the mouse on the dock: once it answers the place is on screen and works again: app ["rig over [1]", "rig told 1 left"], game ["press", "let go"], on screen: true
  30.00    app: window kept up by: dock
  30.00    app: rig did areas off: open=false active=false pinned=false hidden=false
  30.00    app: rig over []
  30.05  ## picture taken
  30.27  PASS no key stuck after the overlay hangs with the mouse on the dock: the game thinks [], Windows says []
  30.27    app: rig did areas off: open=false active=false pinned=false hidden=false
  30.43    app: rig did restore on: open=false active=false pinned=false hidden=false
```

## hung-play, PoE 2

- the app is busy for 0.3 s: the check key opens the check all the same: ["rig did restore on: open=false active=false pinned=false hidden=false", "rig hangs", "rig did hang 300: open=false active=false pinned=false hidden=false", "hotkey Ctrl + D", "check: copied 270.2 ms, built 271.4 ms", "overlay where {\"areas\":[[\"row-grip\",[1243,1325,22,40]],[\"scroll\",[904,61,689,523]],[\"filters\",[928,79,641,430]],[\"name\",[928,79,231,36]],[\"corrupted\",[929,141,106,34]],[\"rarity\",[1046,141,134,34]],[\"uncatalysed\",[1191,141,153,34]],[\"num-6\",[1442,80,126,34]],[\"word\",[1454,81,38,32]],[\"less\",[1494,81,18,32]],[\"box \",[1513,81,33,31]],[\"more\",[1547,81,18,32]],[\"all\",[928,203,53,31]],[\"fold\",[993,200,144,36]],[\"row-1\",[930,263,637,49]],[\"tier-1\",[936,276,30,27]],[\"text\",[1082,272,326,29]],[\"row-2\",[930,320,637,49]],[\"tier-2\",[936,333,30,27]],[\"text\",[1093,329,305,29]],[\"row-3\",[930,396,637,

![](pictures/hung-play-poe2-1.webp)

```
   9.43    app: rig did restore on: open=false active=false pinned=false hidden=false
   9.59    app: rig hangs
   9.88    app: rig did hang 300: open=false active=false pinned=false hidden=false
   9.89    app: hotkey Ctrl + D
   9.89    app: check: copied 270.2 ms, built 271.4 ms
   9.89    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[904,61,689,523]],["filters",[928,79,641,430]],["name",[928,79,231,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["uncatalysed",[1191,141,153,34]],["num-6",[1442,80,126,34]],["word",[1454,81,38,32]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["all",[928,203,53,31]],["fold",[993,200,144,36]],["row-1",[930,263,637,49]],["tier-1",[936,276,30,27]],["text",[1082,272,326,29]],["row-2",[930,320,637,49]],["tier-2",[936,333,30,27]],["text",[1093,329,305,29]],["row-3",[930,
   9.89    app: the overlay's window answered after 268 ms
   9.89    app: Windows refused to change who is in front: in front is the game (0x6cc0a32), the overlay is open
   9.89    app: rig focus game=false overlay=true
   9.89    app: window kept up by: a price check, the open overlay
   9.89    app: dock over the game: put away
   9.93    app: steps: frame 271.9, render 272.0, painted 275.4, render 279.1, painted 280.3, frame 287.4, render 287.5, painted 288.4, frame 289.6, render 289.6, painted 290.4, frame 292.7, render 292.7, painted 293.6, frame 297.1, render 297.2, painted 298.4, frame 301.1, render 301.2, painted 302.0, frame 306.2, render 306.3, painted 307.4, frame 309.5, render 309.5, painted 310.3, frame 314.0
  11.16  FAIL the app is busy for 0.3 s: the check key opens the check all the same: ["rig did restore on: open=false active=false pinned=false hidden=false", "rig hangs", "rig did hang 300: open=false active=false pinned=false hidden=false", "hotkey Ctrl + D", "check: copied 270.2 ms, built 271.4 ms", "overlay where {\"areas\":[[\"row-grip\",[1243,1325,22,40]],[\"scroll\",[904,61,689,523]],[\"filters\",[928,79,641,430]],[\"name\",[928,79,231,36]],[\"corrupted\",[929,141,106,34]],[\"rarity\",[1046,141,134,34]],[\"uncatalysed\",[1191,141,153,34]],[\"num-6\",[1442,80,126,34]],[\"word\",[1454,81,
  11.16    app: rescue hotkey: clicks go back to the game
  11.16    app: another one in front: in front is the game (0x6cc0a32), the overlay is shut
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- hung-open: The overlay is stopped on purpose, by the test.
- hung-check: The overlay is stopped on purpose, by the test.
- hung-alone: The overlay is stopped on purpose, by the test.
- hung-item: The overlay is stopped on purpose, by the test.
- hung-play: The overlay is stopped on purpose, by the test.
- hung-game: Where another program holds the clipboard meanwhile this is UNPROVEN, with its name.
- hung-page: With the keyboard in the stuck site the overlay's own key may come to nothing, for the site is asked about it: the rescue key isn't. The site is a made-up page at its own address.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
