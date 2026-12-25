# Test of the native app, 2026-12-25 05:55 UTC

Build 2307990d8323, screen 2560x1440 at 150 %. 1 PASS, 1 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 15.1 | 21 of 21 |  |
| lab-picture | PoE 1 | FAIL | 5.8 | 0 of 1 | the picture comes |

## lab-picture, PoE 1

- the picture comes: poelab gave none: 

![](pictures/lab-picture-poe1-1.webp)

```
   4.39    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-20",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]],["woke-lab",[769,217,1456,713]],["normal",[784,271,264,44]],["browser",[1013,279,27,27]],["cruel",[784,316,264,44]],["browser",[1013,324,27,27]],["merciless",[784,361,264,44]],["browser",[1013,369,27,27]],["uber",[784,406,264,44]],["browser",[1013,414,27,27]],["again",[2046,280,109,28]],["page",[2167,280,27,27]],["title",[769,217,1456,54]],["window-keys",[1992,232,18,1
   4.68  ## picture taken
   4.74  did move 
   4.74  did up 
   4.74  did up 
   4.74  did up 
   4.74  did front false
   4.87  did front false
   5.18  did front false
   5.19    app: the overlay is shut by overlay.rs:2111
   5.19    app: window kept up by: dock
   5.19    app: dock over the game: whats-new, lab
   5.19    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   5.19    app: tools: none open, the browser window rests
   5.20    app: another one in front: in front is the game (0x1b309f4), the overlay is shut
   5.23  did key 
   5.23  did front true
   5.29  did move 
   5.29  did got 
   5.29  did front true
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- lab-picture: That it is the right one for today: the pictures. Early in the day poelab may still have the one of yesterday, and the app says so.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
