# Test of the native app, 2026-12-25 09:07 UTC

Build 7b727016caeb, screen 2560x1440 at 150 %. 1 PASS, 1 FAIL, 4 UNPROVEN.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 15.8 | 21 of 21 |  |
| look-settings | PoE 1 | UNPROVEN | 66.2 | 13 of 13 | a person has to see in the pictures that no text is cut off, and that the dense rows, the colours and the unit look right |
| look-settings/motion | PoE 1 | UNPROVEN | 23.3 | 4 of 4 | the icons' colours and a note's size at 160 % are for a person to see |
| undo-after-exclude | PoE 2 | FAIL | 33.3 | 4 of 5 | Undo brings it back |
| look-settings | PoE 2 | UNPROVEN | 66.2 | 13 of 13 | a person has to see in the pictures that no text is cut off, and that the dense rows, the colours and the unit look right |
| look-settings/motion | PoE 2 | UNPROVEN | 23.2 | 4 of 4 | the icons' colours and a note's size at 160 % are for a person to see |

## undo-after-exclude, PoE 2

- Undo brings it back: ["currency"]

![](pictures/undo-after-exclude-poe2-1.webp)

```
  31.75    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-18",[11,694,79,79]],["grip",[11,780,79,33]],["row-grip",[1218,1325,22,40]],["woke-net-worth",[769,217,862,455]],["net-worth-tabs",[795,282,810,42]],["tab-Holdings",[806,282,83,42]],["tab-Sales",[919,282,47,42]],["tab-Listed",[996,282,55,42]],["total",[800,333,45,44]],["sales-unit",[1508,340,91,30]],["0",[1508,340,49,30]],["1",[1558,340,41,30]],["reading",[784,386,832,66]],["trade-allowance",[784,452,832,56]],["allow
  31.78  did key 
  31.78  did front false
  31.80    app: the overlay is open, the mouse is on it
  32.19  did click 
  32.19    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
  32.25  did move 
  32.50  did front false
  32.63  did front false
  32.63  did front false
  32.63    app: the overlay is shut by overlay.rs:1038
  32.63    app: window kept up by: dock
  32.63    app: dock over the game: whats-new, net-worth
  32.63    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  32.64    app: another one in front: in front is the game (0x8e106e4), the overlay is shut
  32.67  did key 
  32.67  did front true
  32.73  did move 
  32.73  did got Ctrl+C Ctrl+C Ctrl+C
  32.73  did front true
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- look-settings/motion: Windows' own Animation effects aren't switched off: that is a setting of this PC. The colours on the icons over the game, and a note's size, are for a person to see.
- undo-after-exclude: The account and what it lists are made up.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
