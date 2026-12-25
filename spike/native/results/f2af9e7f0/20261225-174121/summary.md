# Test of the native app, 2026-12-25 06:41 UTC

Build cfa234ab0865, screen 2560x1440 at 150 %. 3 PASS, 6 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 15.7 | 21 of 21 |  |
| undo-with-nothing-open | PoE 1 | FAIL | 12.2 | 2 of 3 | the note with Undo shows |
| notes-over-the-game | PoE 1 | FAIL | 13 | 2 of 3 | the note with Undo shows over the game |
| old-settings/older-version | PoE 1 | PASS | 20 | 11 of 11 |  |
| sessions-record | PoE 1 | FAIL | 27.8 | 8 of 9 | the card has this session, with two maps |
| undo-with-nothing-open | PoE 2 | FAIL | 12.5 | 2 of 3 | the note with Undo shows |
| notes-over-the-game | PoE 2 | FAIL | 13.4 | 2 of 3 | the note with Undo shows over the game |
| old-settings/older-version | PoE 2 | PASS | 19.5 | 11 of 11 |  |
| sessions-record | PoE 2 | FAIL | 27.5 | 8 of 9 | the card has this session, with two maps |

## undo-with-nothing-open, PoE 1

- the note with Undo shows: the words there: []

![](pictures/undo-with-nothing-open-poe1-1.webp)

```
  10.96  did shot 0 0
  11.02  ## picture taken
  11.08  did move 
  11.08  did up 
  11.08  did up 
  11.08  did up 
  11.08  did front false
  11.21  did front false
  11.53  did front false
  11.53    app: the overlay is shut by overlay.rs:2111
  11.53    app: window kept up by: dock
  11.53    app: dock over the game: whats-new
  11.54    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
  11.54    app: tools: none open, the browser window rests
  11.55    app: another one in front: in front is the game (0x598099c), the overlay is shut
  11.57  did key 
  11.57  did front true
  11.63  did move 
  11.63  did got 
  11.63  did front true
```

## notes-over-the-game, PoE 1

- the note with Undo shows over the game: the words there: []

![](pictures/notes-over-the-game-poe1-1.webp)

```
  11.51    app: filters where …\data\windows-poe1-3-9\user\Documents\My Games\Path of Exile
  11.82  did move 
  11.88  did move 
  11.88  did up 
  11.88  did up 
  11.88  did up 
  11.88  did front false
  12.01  did front false
  12.33  did front false
  12.33    app: the overlay is shut by overlay.rs:2111
  12.33    app: window kept up by: dock
  12.33    app: dock over the game: whats-new
  12.34    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
  12.34    app: tools: none open, the browser window rests
  12.36    app: another one in front: in front is the game (0x7b102ae), the overlay is shut
  12.37  did key 
  12.37  did front true
  12.43  did move 
  12.43  did got 
  12.43  did front true
```

## sessions-record, PoE 1

- the card has this session, with two maps

![](pictures/sessions-record-poe1-1.webp)

```
   7.99  did front true
   8.01    app: window kept up by: the open overlay
   8.01    app: dock over the game: put away
   8.01    app: hotkey Shift + Space
   8.02    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1167,1325,22,40]]],"words":[]}
   8.03  did key 
   8.04  did front false
   8.06    app: the overlay is open, the mouse is on it
   8.35  did front false
   8.35    app: the overlay is shut by overlay.rs:2111
   8.35    app: window kept up by: dock
   8.35    app: dock over the game: whats-new, session-analytics, essence-scan, wickerman
   8.35    app: overlay where {"areas":[["row-grip",[1167,1325,22,40]]],"words":[]}
   8.35    app: tools: none open, the browser window rests
   8.37    app: another one in front: in front is the game (0x261030e), the overlay is shut
   8.39  did key 
   8.39  did front true
   8.45  did move 
   8.45  did got 
   8.45  did front true
```

## undo-with-nothing-open, PoE 2

- the note with Undo shows: the words there: []

![](pictures/undo-with-nothing-open-poe2-1.webp)

```
  10.83  did shot 0 0
  10.90  ## picture taken
  10.96  did move 
  10.96  did up 
  10.96  did up 
  10.96  did up 
  10.96  did front false
  11.09  did front false
  11.41  did front false
  11.41    app: the overlay is shut by overlay.rs:2111
  11.41    app: window kept up by: dock
  11.41    app: dock over the game: whats-new
  11.41    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
  11.41    app: tools: none open, the browser window rests
  11.43    app: another one in front: in front is the game (0x3ab0988), the overlay is shut
  11.45  did key 
  11.45  did front true
  11.51  did move 
  11.51  did got 
  11.51  did front true
```

## notes-over-the-game, PoE 2

- the note with Undo shows over the game: the words there: []

![](pictures/notes-over-the-game-poe2-1.webp)

```
  11.56    app: filters where …\data\windows-poe2-7-14\user\Documents\My Games\Path of Exile 2
  11.87  did move 
  11.93  did move 
  11.93  did up 
  11.93  did up 
  11.93  did up 
  11.93  did front false
  12.06  did front false
  12.37  did front false
  12.37    app: the overlay is shut by overlay.rs:2111
  12.38    app: window kept up by: dock
  12.38    app: dock over the game: whats-new
  12.38    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
  12.38    app: tools: none open, the browser window rests
  12.40    app: another one in front: in front is the game (0x73b0a0a), the overlay is shut
  12.41  did key 
  12.41  did front true
  12.47  did move 
  12.47  did got 
  12.48  did front true
```

## sessions-record, PoE 2

- the card has this session, with two maps

![](pictures/sessions-record-poe2-1.webp)

```
   8.01  did front true
   8.03    app: window kept up by: the open overlay
   8.03    app: dock over the game: put away
   8.03    app: hotkey Shift + Space
   8.03    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
   8.05  did key 
   8.05  did front false
   8.07    app: the overlay is open, the mouse is on it
   8.35  did front false
   8.35    app: the overlay is shut by overlay.rs:2111
   8.36    app: window kept up by: dock
   8.36    app: dock over the game: whats-new, session-analytics
   8.36    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   8.36    app: tools: none open, the browser window rests
   8.38    app: another one in front: in front is the game (0x7bf02ae), the overlay is shut
   8.39  did key 
   8.39  did front true
   8.46  did move 
   8.46  did got 
   8.46  did front true
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- old-settings/older-version: That every tool shows what it had: only the settings file is looked at.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
