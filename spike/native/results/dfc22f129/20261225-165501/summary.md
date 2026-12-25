# Test of the native app, 2026-12-25 05:55 UTC

Build 2307990d8323, screen 2560x1440 at 150 %. 1 PASS, 1 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14.8 | 21 of 21 |  |
| lab | PoE 1 | FAIL | 15.3 | 9 of 10 | the button beside it asks for poelab's page in the browser |

## lab, PoE 1

- the button beside it asks for poelab's page in the browser: no word of it in the log

![](pictures/lab-poe1-1.webp)

```
  14.26  did front true
  14.27    app: window kept up by: the open overlay
  14.27    app: dock over the game: put away
  14.27    app: hotkey Shift + Space
  14.27    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1192,1325,22,40]]],"words":[]}
  14.30  did key 
  14.30  did front false
  14.31    app: the overlay is open, the mouse is on it
  14.61  did front false
  14.61    app: the overlay is shut by overlay.rs:2111
  14.61    app: window kept up by: dock
  14.61    app: dock over the game: whats-new, regex-library, scarab-flip
  14.62    app: overlay where {"areas":[["row-grip",[1192,1325,22,40]]],"words":[]}
  14.62    app: tools: none open, the browser window rests
  14.62    app: another one in front: in front is the game (0x3260988), the overlay is shut
  14.65  did key 
  14.65  did front true
  14.71  did move 
  14.71  did got 
  14.71  did front true
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- lab: The layout itself: that is in lab-picture, with --live.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
