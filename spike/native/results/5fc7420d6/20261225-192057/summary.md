# Test of the native app, 2026-12-25 08:20 UTC

Build fb34b65c09be, screen 2560x1440 at 150 %. 3 PASS, 2 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14.6 | 21 of 21 |  |
| worth-tabs | PoE 1 | FAIL | 14.6 | 5 of 6 | it has its tabs (none in PoE 2 with stash sync off) |
| worth-run-at-the-icon | PoE 1 | FAIL | 4.6 | 0 of 1 | the card offers Start run |
| worth-tabs | PoE 2 | PASS | 6.4 | 3 of 3 |  |
| worth-run-at-the-icon | PoE 2 | PASS | 4.6 | 1 of 1 |  |

## worth-tabs, PoE 1

- it has its tabs (none in PoE 2 with stash sync off): tab-Holdings, tab-Sales, tab-Listed, tab-Runs, tab-all

![](pictures/worth-tabs-poe1-1.webp)

```
   5.24  did shot 0 0
   5.32  ## picture taken
   5.43  did click 
   6.39  did move 
   6.77  did shot 0 0
   6.88  did click 
   6.88    app: filters where …\data\worth-hand-poe1-2-8\user\Documents\My Games\Path of Exile
   6.88    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-18",[11,694,79,79]],["grip",[11,780,79,33]],["row-grip",[1218,1325,22,40]],["woke-net-worth",[769,217,948,361]],["net-worth-tabs",[795,282,896,42]],["tab-Holdings",[806,282,83,42]],["tab-Sales",[919,282,47,42]],["tab-Listed",[996,282,55,42]],["tab-Runs",[1081,282,48,42]],["sign-in",[1186,514,114,38]],["title",[769,217,948,54]],["window-keys",[1395,232,18,18]],["refresh",[1422,222,139,38]],["sections",[1569,227,27,27
   7.85  did move 
   8.21  did shot 0 0
   8.32  did click 
   8.32    app: filters where …\data\worth-hand-poe1-2-8\user\Documents\My Games\Path of Exile
   8.32    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-18",[11,694,79,79]],["grip",[11,780,79,33]],["row-grip",[1218,1325,22,40]],["woke-net-worth",[769,217,948,389]],["net-worth-tabs",[795,282,896,42]],["tab-Holdings",[806,282,83,42]],["tab-Sales",[919,282,47,42]],["tab-Listed",[996,282,55,42]],["tab-Runs",[1081,282,48,42]],["sign-in",[1186,542,114,38]],["title",[769,217,948,54]],["window-keys",[1395,232,18,18]],["refresh",[1422,222,139,38]],["sections",[1569,227,27,27
   9.28  did move 
   9.64  did shot 0 0
   9.74  did click 
   9.74    app: filters where …\data\worth-hand-poe1-2-8\user\Documents\My Games\Path of Exile
   9.75    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-18",[11,694,79,79]],["grip",[11,780,79,33]],["row-grip",[1218,1325,22,40]],["woke-net-worth",[769,217,948,228]],["net-worth-tabs",[795,282,896,42]],["tab-Holdings",[806,282,83,42]],["tab-Sales",[919,282,47,42]],["tab-Listed",[996,282,55,42]],["tab-Runs",[1081,282,48,42]],["box Start a run: name it, e.g. Nightmare maps",[810,346,652,28]],["run-craft",[1484,348,91,24]],["run-start",[1587,341,99,38]],["run-from",[1668,
  10.71  did move 
  11.08  did shot 0 0
```

## worth-run-at-the-icon, PoE 1

- the card offers Start run: icon whats-new, icon net-worth, card net-worth, layout, all-tools, tool-2, tool-3, tool-19, grip, row-grip, pin, sign-in, open

![](pictures/worth-run-at-the-icon-poe1-1.webp)

```
   3.40  ## picture taken
   3.46  did move 
   3.46  did up 
   3.46  did up 
   3.46  did up 
   3.46  did front false
   3.59  did front false
   3.67    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
   3.67    app: dock where {"areas":[["icon whats-new",[1248,1325,43,43]],["icon net-worth",[1299,1325,43,43]]],"words":[]}
   3.90  did front false
   3.91    app: the overlay is shut by overlay.rs:1038
   3.91    app: window kept up by: dock
   3.91    app: dock over the game: whats-new, net-worth
   3.91    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   3.92    app: another one in front: in front is the game (0x5450376), the overlay is shut
   3.95  did key 
   3.95  did front true
   4.01  did move 
   4.01  did got 
   4.01  did front true
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- worth-tabs: real stash data
- worth-run-at-the-icon: a real stash read

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
