# Test of the native app, 2026-12-25 04:31 UTC

Build 45901bef9a7f, screen 2560x1440 at 150 %. 3 PASS, 4 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 13.8 | 21 of 21 |  |
| game-typing | PoE 1 | PASS | 29.3 | 11 of 11 |  |
| hung-open | PoE 1 | FAIL | 25.2 | 7 of 12 | the overlay hangs while it is open (and 4 more) |
| hung-game | PoE 1 | FAIL | 30 | 6 of 7 | a program that promised a text hangs |
| game-typing | PoE 2 | PASS | 29.6 | 11 of 11 |  |
| hung-open | PoE 2 | FAIL | 25.2 | 7 of 12 | the overlay hangs while it is open (and 4 more) |
| hung-game | PoE 2 | FAIL | 30 | 6 of 7 | a program that promised a text hangs |

## hung-open, PoE 1

- the overlay hangs while it is open: the rescue key gives the game its front back: open before: false, after Some(0) ms, in front WokeActsGame 0x44b00cc of process 24108
- and a chat key still types in it: []
- and a click is the game's: [], in front Zed::Window 0x52f0a0c of process 7284
- and a chat key still types in it: []
- and a click is the game's: [], in front Zed::Window 0x52f0a0c of process 7284

![](pictures/hung-open-poe1-1.png)

![](pictures/hung-open-poe1-2.png)

![](pictures/hung-open-poe1-3.png)

```
   9.54    app: rig did open: open=false active=false pinned=false hidden=false
   9.54    app: overlay where {"areas":[],"words":[]}
   9.55    app: Windows refused to change who is in front: in front is the game (0x44b00cc), the overlay is open
   9.55    app: rig focus game=false overlay=true
   9.55    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1280,1325,22,40]]],"words":[]}
   9.56    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1269,1325,22,40]]],"words":[]}
  10.19    app: rig did state: open=false active=true pinned=false hidden=false
  10.34    app: rig hangs
  10.53  FAIL the overlay hangs while it is open: the rescue key gives the game its front back: open before: false, after Some(0) ms, in front WokeActsGame 0x44b00cc of process 24108
  10.59  ## picture taken
  11.18  PASS and the check key still copies from the game: ["-Space", "-Alt", "-Shift", "-Ctrl", "+Ctrl", "-D", "-Ctrl", "-D", "+Ctrl", "+C", "-C", "-Ctrl"]
  15.35    app: the overlay is shut by overlay.rs:2066
  15.36    app: overlay where {"areas":[],"words":[]}
  15.37    app: another one in front: in front is the game (0x44b00cc), the overlay is shut
  15.37    app: rig focus game=true overlay=false
  16.56  PASS no key stuck after a hung overlay: the game thinks [], Windows says []
  16.56    app: rig did state: open=false active=false pinned=false hidden=false
  16.71  PASS once it answers it isn't open over the game: open: false, in front WokeActsGame 0x44b00cc of process 24108
  16.83    app: rig did open: open=false active=false pinned=false hidden=false
  16.84    app: rig focus game=false overlay=true
  16.85    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1280,1325,22,40]]],"words":[]}
  16.85    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1269,1325,22,40]]],"words":[]}
  16.87    app: steps: render 4599.0, painted 4600.6, window shown 4603.9, frame 4607.6, painted 4607.7, frame 4610.4, painted 4610.5, frame 6082.0, window shown 6082.6, painted 6083.0, frame 6096.1, painted 6096.6, frame 6100.5, painted 6100.8, frame 6104.4, frame 6108.7, frame 6112.6, frame 6116.6
  16.89    app: the overlay is open, the mouse is on it
  17.48    app: rig did state: open=false active=true pinned=false hidden=false
  17.63    app: rig hangs
  17.93  PASS the overlay hangs while the key goes down: the rescue key gives the game its front back: open before: true, after Some(228) ms, in front WokeActsGame 0x44b00cc of process 24108
  18.58  PASS and the check key still copies from the game: ["+Ctrl", "-D", "+C", "-C", "-Ctrl"]
  19.12  FAIL and a chat key still types in it: []
  19.46  FAIL and a click is the game's: [], in front Zed::Window 0x52f0a0c of process 7284
  22.63    app: rig did hang 5000: open=false active=true pinned=false hidden=false
  22.64    app: rescue hotkey: clicks go back to the game
```

## hung-game, PoE 1

- a program that promised a text hangs: the check key copies from the game, and the item arrives: ["what was copied last can't be kept: its program doesn't answer", "hotkey Ctrl + D", "no item text for price-check"], ["+Ctrl", "-D", "-D", "-Ctrl", "+Ctrl", "+C", "-C", "-Ctrl"]

![](pictures/hung-game-poe1-1.png)

```
   9.90    app: rig focus game=true overlay=false
   9.90    app: tools: none open, the browser window rests
  10.30    app: hotkey F5
  10.34  PASS the game hangs: the overlay's key and the one after it are heard at once: the overlay's 276 ms, F5 0 ms, in front WokeActsGame 0x6870316 of process 7700
  14.34  PASS no key stuck after a hung game: the game thinks [], Windows says []
  14.34    app: rig did restore on: open=false active=false pinned=false hidden=false
  14.87    app: what was copied last can't be kept: its program doesn't answer
  14.87    app: hotkey Ctrl + D
  15.03  NOTE the clipboard was busy
  15.23    app: no item text for price-check
  15.65  FAIL a program that promised a text hangs: the check key copies from the game, and the item arrives: ["what was copied last can't be kept: its program doesn't answer", "hotkey Ctrl + D", "no item text for price-check"], ["+Ctrl", "-D", "-D", "-Ctrl", "+Ctrl", "+C", "-C", "-Ctrl"]
  15.70  ## picture taken
  19.65  PASS no key stuck after a hung program: the game thinks [], Windows says []
  20.03    app: what was copied last can't be kept: its program doesn't answer
  20.03    app: hotkey Ctrl + D
  20.19  NOTE the clipboard was busy
  20.33    app: hotkey F5
  20.37  PASS a program that promised a text hangs: the keys after one another are heard at once: the check key 115 ms, F5 0 ms
  20.54    app: what was copied last can't be kept: its program doesn't answer
  20.54    app: no item text for price-check
```

## hung-open, PoE 2

- the overlay hangs while it is open: the rescue key gives the game its front back: open before: false, after Some(0) ms, in front WokeActsGame 0x3bb09d0 of process 28844
- and a chat key still types in it: []
- and a click is the game's: [], in front Zed::Window 0x40c0836 of process 22824
- and a chat key still types in it: []
- and a click is the game's: [], in front Zed::Window 0x40c0836 of process 22824

![](pictures/hung-open-poe2-1.png)

![](pictures/hung-open-poe2-2.png)

![](pictures/hung-open-poe2-3.png)

```
   9.45    app: rig did open: open=false active=false pinned=false hidden=false
   9.45    app: overlay where {"areas":[],"words":[]}
   9.46    app: Windows refused to change who is in front: in front is the game (0x3bb09d0), the overlay is open
   9.46    app: rig focus game=false overlay=true
   9.46    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1280,1325,22,40]]],"words":[]}
   9.46    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1269,1325,22,40]]],"words":[]}
  10.10    app: rig did state: open=false active=true pinned=false hidden=false
  10.25    app: rig hangs
  10.44  FAIL the overlay hangs while it is open: the rescue key gives the game its front back: open before: false, after Some(0) ms, in front WokeActsGame 0x3bb09d0 of process 28844
  10.49  ## picture taken
  11.08  PASS and the check key still copies from the game: ["-Space", "-Alt", "-Shift", "-Ctrl", "+Ctrl", "-D", "-Ctrl", "-D", "+Ctrl", "+C", "-C", "-Ctrl"]
  15.26    app: the overlay is shut by overlay.rs:2066
  15.27    app: overlay where {"areas":[],"words":[]}
  15.27    app: another one in front: in front is the game (0x3bb09d0), the overlay is shut
  15.27    app: rig focus game=true overlay=false
  16.47  PASS no key stuck after a hung overlay: the game thinks [], Windows says []
  16.47    app: rig did state: open=false active=false pinned=false hidden=false
  16.62  PASS once it answers it isn't open over the game: open: false, in front WokeActsGame 0x3bb09d0 of process 28844
  16.74    app: rig did open: open=false active=false pinned=false hidden=false
  16.75    app: rig focus game=false overlay=true
  16.75    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1280,1325,22,40]]],"words":[]}
  16.76    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1269,1325,22,40]]],"words":[]}
  16.77    app: steps: render 4592.6, painted 4596.5, window shown 4599.9, frame 4603.3, painted 4603.4, frame 4604.2, painted 4604.3, frame 6076.1, painted 6076.3, window shown 6076.6, frame 6089.9, painted 6090.6, frame 6094.8, painted 6095.2, frame 6098.4, frame 6102.6, frame 6106.7, frame 6111.0
  16.80    app: the overlay is open, the mouse is on it
  17.39    app: rig did state: open=false active=true pinned=false hidden=false
  17.54    app: rig hangs
  17.84  PASS the overlay hangs while the key goes down: the rescue key gives the game its front back: open before: true, after Some(227) ms, in front WokeActsGame 0x3bb09d0 of process 28844
  18.48  PASS and the check key still copies from the game: ["+Ctrl", "-D", "+C", "-C", "-Ctrl"]
  19.02  FAIL and a chat key still types in it: []
  19.37  FAIL and a click is the game's: [], in front Zed::Window 0x40c0836 of process 22824
  22.54    app: rig did hang 5000: open=false active=true pinned=false hidden=false
  22.54    app: rescue hotkey: clicks go back to the game
```

## hung-game, PoE 2

- a program that promised a text hangs: the check key copies from the game, and the item arrives: ["what was copied last can't be kept: its program doesn't answer", "hotkey Ctrl + D", "no item text for price-check"], ["+Ctrl", "-D", "-D", "-Ctrl", "+Ctrl", "+C", "-C", "-Ctrl"]

![](pictures/hung-game-poe2-1.png)

```
  10.03    app: tools: none open, the browser window rests
  10.03    app: overlay where {"areas":[],"words":[]}
  10.31    app: hotkey F5
  10.35  PASS the game hangs: the overlay's key and the one after it are heard at once: the overlay's 282 ms, F5 0 ms, in front WokeActsGame 0x75c094e of process 15844
  14.35  PASS no key stuck after a hung game: the game thinks [], Windows says []
  14.35    app: rig did restore on: open=false active=false pinned=false hidden=false
  14.88    app: what was copied last can't be kept: its program doesn't answer
  14.88    app: hotkey Ctrl + D
  15.04  NOTE the clipboard was busy
  15.23    app: no item text for price-check
  15.66  FAIL a program that promised a text hangs: the check key copies from the game, and the item arrives: ["what was copied last can't be kept: its program doesn't answer", "hotkey Ctrl + D", "no item text for price-check"], ["+Ctrl", "-D", "-D", "-Ctrl", "+Ctrl", "+C", "-C", "-Ctrl"]
  15.71  ## picture taken
  19.66  PASS no key stuck after a hung program: the game thinks [], Windows says []
  20.05    app: what was copied last can't be kept: its program doesn't answer
  20.05    app: hotkey Ctrl + D
  20.21  NOTE the clipboard was busy
  20.35    app: hotkey F5
  20.39  PASS a program that promised a text hangs: the keys after one another are heard at once: the check key 124 ms, F5 0 ms
  20.55    app: what was copied last can't be kept: its program doesn't answer
  20.55    app: no item text for price-check
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- game-typing: What the real game does with the keys.
- hung-open: The overlay is stopped on purpose, by the test.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
