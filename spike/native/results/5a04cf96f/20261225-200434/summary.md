# Test of the native app, 2026-12-25 09:04 UTC

Build 7b727016caeb, screen 2560x1440 at 150 %. 3 PASS, 2 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14.4 | 21 of 21 |  |
| shared-trade-limit | PoE 1 | PASS | 26.8 | 4 of 4 |  |
| league-choice/settings | PoE 1 | FAIL | 47.7 | 29 of 30 | brought back: the Trade button's link is of Standard |
| shared-trade-limit | PoE 2 | PASS | 26.7 | 4 of 4 |  |
| league-choice/settings | PoE 2 | FAIL | 47.6 | 29 of 30 | brought back: the Trade button's link is of Standard |

## league-choice/settings, PoE 1

- brought back: the Trade button's link is of Standard: no link

![](pictures/league-choice/settings-poe1-1.webp)

```
   4.24    app: dock over the game: put away
   4.24    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1167,1325,22,40]]],"words":[]}
   4.24    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1141,1325,22,40]]],"words":[]}
   4.24    app: dock where {"areas":[["icon whats-new",[1171,1325,43,43]],["icon session-analytics",[1222,1325,43,43]],["icon essence-scan",[1273,1325,43,43]],["icon loot-filter",[1324,1325,43,43]],["icon net-worth",[1375,1325,43,43]]],"words":[]}
   4.27  did key 
   4.27  did front false
   4.29    app: the overlay is open, the mouse is on it
   4.57  did front false
   4.57    app: the overlay is shut by overlay.rs:1038
   4.57    app: window kept up by: dock
   4.57    app: dock over the game: whats-new, session-analytics, essence-scan, net-worth
   4.57    app: overlay where {"areas":[["row-grip",[1141,1325,22,40]]],"words":[]}
   4.58    app: overlay where {"areas":[["row-grip",[1167,1325,22,40]]],"words":[]}
   4.58    app: dock where {"areas":[["icon whats-new",[1197,1325,43,43]],["icon session-analytics",[1248,1325,43,43]],["icon essence-scan",[1299,1325,43,43]],["icon net-worth",[1350,1325,43,43]]],"words":[]}
   4.58    app: another one in front: in front is the game (0x88b0316), the overlay is shut
   4.61  did key 
   4.61  did front true
   4.67  did move 
   4.67  did got Ctrl+C
   4.67  did front true
```

## league-choice/settings, PoE 2

- brought back: the Trade button's link is of Standard: no link

![](pictures/league-choice/settings-poe2-1.webp)

```
   4.25    app: dock over the game: put away
   4.25    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1192,1325,22,40]]],"words":[]}
   4.26    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1167,1325,22,40]]],"words":[]}
   4.26    app: dock where {"areas":[["icon whats-new",[1197,1325,43,43]],["icon session-analytics",[1248,1325,43,43]],["icon loot-filter",[1299,1325,43,43]],["icon net-worth",[1350,1325,43,43]]],"words":[]}
   4.28  did key 
   4.28  did front false
   4.29    app: the overlay is open, the mouse is on it
   4.59  did front false
   4.59    app: the overlay is shut by overlay.rs:1038
   4.59    app: window kept up by: dock
   4.59    app: dock over the game: whats-new, session-analytics, net-worth
   4.59    app: overlay where {"areas":[["row-grip",[1167,1325,22,40]]],"words":[]}
   4.59    app: overlay where {"areas":[["row-grip",[1192,1325,22,40]]],"words":[]}
   4.59    app: dock where {"areas":[["icon whats-new",[1222,1325,43,43]],["icon session-analytics",[1273,1325,43,43]],["icon net-worth",[1324,1325,43,43]]],"words":[]}
   4.60    app: another one in front: in front is the game (0xb30346), the overlay is shut
   4.63  did key 
   4.63  did front true
   4.69  did move 
   4.69  did got Ctrl+C
   4.69  did front true
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- shared-trade-limit: That nothing goes past the limit is in small-price-check-bits.
- league-choice/settings: The trade site itself: the answers are saved ones, and a link is only written down.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
