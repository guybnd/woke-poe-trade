# Test of the native app, 2026-12-25 09:13 UTC

Build 7b727016caeb, screen 2560x1440 at 150 %. 2 PASS, 3 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 15.1 | 21 of 21 |  |
| worth-tabs | PoE 1 | FAIL | 18.5 | 9 of 10 | drag-middle follows the mouse |
| worth-run-at-the-icon | PoE 1 | FAIL | 4.7 | 0 of 1 | the card offers Start run |
| worth-tabs | PoE 2 | FAIL | 11.7 | 5 of 6 | there are edges to drag |
| worth-run-at-the-icon | PoE 2 | PASS | 4.5 | 1 of 1 |  |

## worth-tabs, PoE 1

- drag-middle follows the mouse: moved null

![](pictures/worth-tabs-poe1-1.webp)

```
  17.44  did front true
  17.44    app: hotkey Shift + Space
  17.45    app: keys that nobody held any more counted as down, put right: 0x20
  17.45    app: window kept up by: the open overlay
  17.45    app: dock over the game: put away
  17.45    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
  17.48  did key 
  17.48  did front false
  17.49    app: the overlay is open, the mouse is on it
  17.79  did front false
  17.79    app: the overlay is shut by overlay.rs:1038
  17.79    app: window kept up by: dock
  17.79    app: dock over the game: whats-new, net-worth
  17.79    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  17.80    app: another one in front: in front is the game (0x83b0a0a), the overlay is shut
  17.83  did key 
  17.83  did front true
  17.89  did move 
  17.89  did got 
  17.89  did front true
```

## worth-run-at-the-icon, PoE 1

- the card offers Start run: icon whats-new, icon net-worth, card net-worth, layout, all-tools, tool-2, tool-3, tool-19, grip, row-grip, pin, strip, card-total, card-rate, card-window, 0, 1, 2, 3, card-spark, card-start, card-refresh, open

![](pictures/worth-run-at-the-icon-poe1-1.webp)

```
   3.42  ## picture taken
   3.48  did move 
   3.48  did up 
   3.48  did up 
   3.48  did up 
   3.48  did front false
   3.60  did front false
   3.68    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
   3.68    app: dock where {"areas":[["icon whats-new",[1248,1325,43,43]],["icon net-worth",[1299,1325,43,43]]],"words":[]}
   3.92  did front false
   3.92    app: the overlay is shut by overlay.rs:1038
   3.92    app: window kept up by: dock
   3.92    app: dock over the game: whats-new, net-worth
   3.92    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   3.93    app: another one in front: in front is the game (0x93702ae), the overlay is shut
   3.96  did key 
   3.96  did front true
   4.03  did move 
   4.03  did got 
   4.03  did front true
```

## worth-tabs, PoE 2

- there are edges to drag: icon whats-new, icon net-worth, layout, all-tools, tool-2, tool-3, tool-19, tool-18, grip, row-grip, woke-net-worth, net-worth-tabs, tab-Holdings, tab-Sales, tab-Listed, total, sales-unit, 0, 1, sync-tabs, trade-allowance, allowance-search, allowance-fetch, cue-tabs, read-age, title, window-keys, refresh, settings, small, close

![](pictures/worth-tabs-poe2-1.webp)

```
  10.65  did front true
  10.65    app: hotkey Shift + Space
  10.66    app: keys that nobody held any more counted as down, put right: 0x20
  10.66    app: window kept up by: the open overlay
  10.66    app: dock over the game: put away
  10.66    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
  10.69  did key 
  10.69  did front false
  10.70    app: the overlay is open, the mouse is on it
  11.00  did front false
  11.00    app: the overlay is shut by overlay.rs:1038
  11.00    app: window kept up by: dock
  11.00    app: dock over the game: whats-new, net-worth
  11.00    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  11.01    app: another one in front: in front is the game (0x6440256), the overlay is shut
  11.04  did key 
  11.04  did front true
  11.10  did move 
  11.10  did got 
  11.10  did front true
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- worth-tabs: real stash data
- worth-run-at-the-icon: a real stash read

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
