# Test of the native app, 2026-12-25 08:40 UTC

Build 7b727016caeb, screen 2560x1440 at 150 %. 1 PASS, 2 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14.3 | 21 of 21 |  |
| overlay-key-changed | PoE 1 | FAIL | 24.7 | 15 of 16 | Home opens the overlay |
| overlay-key-changed | PoE 2 | FAIL | 24.5 | 15 of 16 | Home opens the overlay |

## overlay-key-changed, PoE 1

- Home opens the overlay: did front true | did front true | did front true | did front true | did front true

![](pictures/overlay-key-changed-poe1-1.webp)

```
   3.92  did front true
   3.92    app: hotkey Shift + Space
   3.93    app: keys that nobody held any more counted as down, put right: 0x20
   3.93    app: window kept up by: the open overlay
   3.93    app: dock over the game: put away
   3.93    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
   3.96  did key 
   3.96  did front false
   3.98    app: the overlay is open, the mouse is on it
   4.27  did front false
   4.27    app: the overlay is shut by overlay.rs:1038
   4.27    app: window kept up by: dock
   4.27    app: dock over the game: whats-new, net-worth
   4.27    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   4.28    app: another one in front: in front is the game (0x20c002e), the overlay is shut
   4.31  did key 
   4.31  did front true
   4.37  did move 
   4.37  did got 
   4.37  did front true
```

## overlay-key-changed, PoE 2

- Home opens the overlay: did front true | did front true | did front true | did front true | did front true

![](pictures/overlay-key-changed-poe2-1.webp)

```
   3.92  did front true
   3.92    app: hotkey Shift + Space
   3.93    app: keys that nobody held any more counted as down, put right: 0x20
   3.93    app: window kept up by: the open overlay
   3.93    app: dock over the game: put away
   3.93    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
   3.96  did key 
   3.96  did front false
   3.98    app: the overlay is open, the mouse is on it
   4.28  did front false
   4.28    app: the overlay is shut by overlay.rs:1038
   4.28    app: window kept up by: dock
   4.28    app: dock over the game: whats-new, net-worth
   4.28    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   4.29    app: another one in front: in front is the game (0x220002e), the overlay is shut
   4.32  did key 
   4.32  did front true
   4.38  did move 
   4.38  did got 
   4.38  did front true
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- overlay-key-changed: Changing it in Settings: here it is in the settings at the start.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
