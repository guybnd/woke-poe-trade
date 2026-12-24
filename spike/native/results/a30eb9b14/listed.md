# Test of the native app, 2026-12-24 23:37 UTC

Build d7419ae9cf99, screen 2560x1440 at 150 %. 18 PASS, 3 FAIL, 2 UNPROVEN.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 13.7 | 21 of 21 |  |
| refused-by-windows | PoE 1 | FAIL | 16 | 4 of 5 | the overlay key is heard too, and shuts it |
| price-check-window/speed | PoE 1 | PASS | 39.9 | 16 of 16 |  |
| ctrl-w | PoE 1 | PASS | 10.3 | 10 of 10 |  |
| travel-and-whispers/whisper | PoE 1 | PASS | 11.5 | 7 of 7 |  |
| dock-while-playing | PoE 1 | PASS | 14.8 | 28 of 28 |  |
| dock-cards | PoE 1 | PASS | 13.6 | 9 of 9 |  |
| price-check-settings | PoE 1 | PASS | 23.6 | 17 of 17 |  |
| price-check-pinned | PoE 1 | FAIL | 14.7 | 11 of 12 | and goes with it |
| price-check-switches | PoE 1 | UNPROVEN | 28.6 | 17 of 17 | each switch did its part; that the rest of the panel is unchanged is for a person to see in the pictures |
| taking-over-your-settings/your-loot-filter | PoE 1 | PASS | 10.7 | 11 of 11 |  |
| first-setup | PoE 1 | PASS | 19.4 | 10 of 10 |  |
| refused-by-windows | PoE 2 | FAIL | 16.3 | 4 of 5 | the overlay key is heard too, and shuts it |
| price-check-window/speed | PoE 2 | PASS | 39.8 | 16 of 16 |  |
| ctrl-w | PoE 2 | PASS | 10.3 | 10 of 10 |  |
| travel-and-whispers/whisper | PoE 2 | PASS | 11.4 | 7 of 7 |  |
| dock-while-playing | PoE 2 | PASS | 12.8 | 22 of 22 |  |
| dock-cards | PoE 2 | PASS | 13.2 | 9 of 9 |  |
| price-check-settings | PoE 2 | PASS | 23.6 | 17 of 17 |  |
| price-check-pinned | PoE 2 | PASS | 9.5 | 12 of 12 |  |
| price-check-switches | PoE 2 | UNPROVEN | 28.6 | 17 of 17 | each switch did its part; that the rest of the panel is unchanged is for a person to see in the pictures |
| taking-over-your-settings/your-loot-filter | PoE 2 | PASS | 10.5 | 11 of 11 |  |
| first-setup | PoE 2 | PASS | 19.4 | 10 of 10 |  |

## refused-by-windows, PoE 1

- the overlay key is heard too, and shuts it: open: false, app ["overlay where {\"areas\":[],\"words\":[]}", "another one in front: in front is the game (0x5500a0a), the overlay is shut", "rig focus game=true overlay=false"], in front WokeActsGame 0x5500a0a of process 3732

![](pictures/refused-by-windows-poe1-1.png)

```
   9.13    app: overlay where {"areas":[],"words":[]}
   9.14    app: Windows refused to change who is in front: in front is the game (0x5500a0a), the overlay is open
   9.14    app: rig focus game=false overlay=true
   9.14    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1280,1325,22,40]]],"words":[]}
   9.14    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1269,1325,22,40]]],"words":[]}
   9.88    app: rig did state: open=false active=true pinned=false hidden=false
  10.03  PASS Windows refuses the overlay the front: it is open over the game, which keeps the keyboard: open: true, in front WokeActsGame 0x5500a0a of process 3732
  10.03    app: hotkey Ctrl + D
  10.03    app: check: copied 4.2 ms, built 4.9 ms
  10.04    app: overlay where {"areas":[["row-grip",[1269,1325,22,40]],["scroll",[904,61,689,160]],["filters",[928,79,641,67]],["name",[928,79,216,36]],["search",[929,159,118,37]],["bulk",[1055,159,134,37]],["trade",[1481,160,87,34]],["bar",[888,1,721,60]],["league",[1189,1,119,60]],["pin",[975,10,36,36]],["look",[1459,10,36,36]],["close",[1561,11,33,33]],["edge-right",[1602,13,7,212]],["edge-bottom",[900,230,697,7]],["corner",[1591,219,18,18]]],"words":[["Black Mórrigan",[928,79,216,36]],["league Standard",[1189,1,119,60]]]}
  10.04    app: tools: none open, the browser window rests
  10.07    app: steps: frame 7.7, render 8.0, painted 9.7, frame 13.8, render 13.8, painted 14.3, frame 19.1, render 19.2, painted 19.6, frame 20.9, render 20.9, painted 21.2, frame 24.8, render 24.8, painted 25.1, frame 29.3, render 29.3, painted 29.7, frame 33.1, render 33.1, painted 33.5, frame 37.1, render 37.1, painted 37.5, frame 41.2
  10.97  PASS the check key works there: one press, one copy: app ["hotkey Ctrl + D", "check: copied 4.2 ms, built 4.9 ms", "overlay where {\"areas\":[[\"row-grip\",[1269,1325,22,40]],[\"scroll\",[904,61,689,160]],[\"filters\",[928,79,641,67]],[\"name\",[928,79,216,36]],[\"search\",[929,159,118,37]],[\"bulk\",[1055,159,134,37]],[\"trade\",[1481,160,87,34]],[\"bar\",[888,1,721,60]],[\"league\",[1189,1,119,60]],[\"pin\",[975,10,36,36]],[\"look\",[1459,10,36,36]],[\"close\",[1561,11,33,33]],[\"edge-right\",[1602,13,7,212]],[\"edge-bottom\",[900,230,697,7]],[\"corner\",[1591,219,18,18]]],\"words\"
  10.97    app: overlay where {"areas":[],"words":[]}
  10.98    app: another one in front: in front is the game (0x5500a0a), the overlay is shut
  10.98    app: rig focus game=true overlay=false
  11.71    app: rig did state: open=false active=false pinned=false hidden=false
  11.86  FAIL the overlay key is heard too, and shuts it: open: false, app ["overlay where {\"areas\":[],\"words\":[]}", "another one in front: in front is the game (0x5500a0a), the overlay is shut", "rig focus game=true overlay=false"], in front WokeActsGame 0x5500a0a of process 3732
  11.86  PASS no key stuck after an overlay Windows refused: the game thinks [], Windows says []
  11.91  ## picture taken
```

## price-check-pinned, PoE 1

- and goes with it: row-grip, scroll, filters, name, corrupted, rarity, uncatalysed, num-6, word, swap, less, box , more, Pseudo, Base item, all, fold, details, Base, Any, Near, Top, By value, hidden, empty-7, row-5, tier-5, text, worth-5, min-5, box min, max-5, box max, any-value-5, slider-5, row-6, tier-6, worth-6, min-6, max-6, any-value-6, slider-6, row-1, tier-1, worth-1, min-1, max-1, any-value-1, slider-1, add-0, box Add a mod to search for…, new-group, tip-gone, search, bulk, trade, bar, league, pin, divine-rate

![](pictures/price-check-pinned-poe1-1.png)

```
  12.89  did front true
  12.95  did front true
  13.02  did front true
  13.08  did front true
  13.14  did front true
  13.20  did front true
  13.26  did front true
  13.33  did front true
  13.39  did front true
  13.45  did front true
  13.51  did front true
  13.57  did front true
  13.64  did front true
  13.70  did front true
  13.76  did front true
  13.82  did front true
  14.14  did front true
  14.20  did move 
  14.20  did got click  
  14.20  did front true
```

## refused-by-windows, PoE 2

- the overlay key is heard too, and shuts it: open: false, app ["overlay where {\"areas\":[],\"words\":[]}", "another one in front: in front is the game (0x5480256), the overlay is shut", "rig focus game=true overlay=false"], in front WokeActsGame 0x5480256 of process 29460

![](pictures/refused-by-windows-poe2-1.png)

```
   9.44    app: overlay where {"areas":[],"words":[]}
   9.45    app: Windows refused to change who is in front: in front is the game (0x5480256), the overlay is open
   9.45    app: rig focus game=false overlay=true
   9.46    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1280,1325,22,40]]],"words":[]}
   9.46    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1269,1325,22,40]]],"words":[]}
  10.19    app: rig did state: open=false active=true pinned=false hidden=false
  10.34  PASS Windows refuses the overlay the front: it is open over the game, which keeps the keyboard: open: true, in front WokeActsGame 0x5480256 of process 29460
  10.34    app: hotkey Ctrl + D
  10.35    app: check: copied 5.8 ms, built 7.0 ms
  10.36    app: overlay where {"areas":[["row-grip",[1269,1325,22,40]],["scroll",[904,61,689,523]],["filters",[928,79,641,430]],["name",[928,79,231,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["uncatalysed",[1191,141,153,34]],["num-6",[1442,80,126,34]],["word",[1454,81,38,32]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["all",[928,203,53,31]],["fold",[993,200,144,36]],["row-1",[930,263,637,49]],["tier-1",[936,276,30,27]],["text",[1082,272,326,29]],["row-2",[930,320,637,49]],["tier-2",[936,333,30,27]],["text",[1093,329,305,29]],["row-3",[930,
  10.36    app: tools: none open, the browser window rests
  10.39    app: steps: frame 9.8, render 10.2, painted 14.0, frame 17.2, render 17.2, painted 18.2, frame 20.3, render 20.3, painted 21.3, frame 23.0, render 23.0, painted 23.8, frame 25.3, render 25.3, painted 25.9, frame 29.0, render 29.0, painted 29.6, frame 33.0, render 33.0, painted 33.8, frame 37.8, render 37.8, painted 38.4, frame 43.3
  11.28  PASS the check key works there: one press, one copy: app ["hotkey Ctrl + D", "check: copied 5.8 ms, built 7.0 ms", "overlay where {\"areas\":[[\"row-grip\",[1269,1325,22,40]],[\"scroll\",[904,61,689,523]],[\"filters\",[928,79,641,430]],[\"name\",[928,79,231,36]],[\"corrupted\",[929,141,106,34]],[\"rarity\",[1046,141,134,34]],[\"uncatalysed\",[1191,141,153,34]],[\"num-6\",[1442,80,126,34]],[\"word\",[1454,81,38,32]],[\"less\",[1494,81,18,32]],[\"box \",[1513,81,33,31]],[\"more\",[1547,81,18,32]],[\"all\",[928,203,53,31]],[\"fold\",[993,200,144,36]],[\"row-1\",[930,263,637,49]],[\"tier-
  11.29    app: overlay where {"areas":[],"words":[]}
  11.29    app: another one in front: in front is the game (0x5480256), the overlay is shut
  11.29    app: rig focus game=true overlay=false
  12.03    app: rig did state: open=false active=false pinned=false hidden=false
  12.18  FAIL the overlay key is heard too, and shuts it: open: false, app ["overlay where {\"areas\":[],\"words\":[]}", "another one in front: in front is the game (0x5480256), the overlay is shut", "rig focus game=true overlay=false"], in front WokeActsGame 0x5480256 of process 29460
  12.18  PASS no key stuck after an overlay Windows refused: the game thinks [], Windows says []
  12.22  ## picture taken
```

## Pictures not taken

A picture holds only the stand-in game, so there is none while something else is in front or over it.

- first-setup, PoE 1: import-setup-poe1-12-setup.png: a window of explorer.exe lies over the stand-in
- first-setup, PoE 1: import-setup-poe1-12-setup-end.png: a window of explorer.exe lies over the stand-in
- first-setup, PoE 2: import-setup-poe2-23-setup.png: a window of explorer.exe lies over the stand-in
- first-setup, PoE 2: import-setup-poe2-23-setup-end.png: a window of explorer.exe lies over the stand-in

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- refused-by-windows: Where Windows lets it through all the same this is UNPROVEN.
- price-check-window/speed: Today's app beside it: tools/compare.
- dock-while-playing: What the cards say: that is in the pictures. The real game's own reaction to the keys.
- dock-cards: Step done, the character switch and the gems are only looked for and in the picture: they aren't pressed.
- price-check-settings: That the trade site is asked in that currency: the answers are saved ones. How the columns look is in the pictures.
- price-check-switches: What the extra wait for the trade site does: only that it is saved. No search on the real site.
- taking-over-your-settings/your-loot-filter: The filter's window isn't opened, and nothing is saved.
- first-setup: The league list and the log of the game: there is no internet, and no game installed.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
