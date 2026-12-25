# Test of the native app, 2026-12-25 09:52 UTC

Build c19c0df21900, screen 2560x1440 at 150 %. 1 PASS, 1 NOT REACHED.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 2 | PASS | 14.9 | 21 of 21 |  |
| sites-in-two-windows | PoE 2 | NOT REACHED | 11.5 | 1 of 1 | one window covers the other: [907,170,1536,1009], [103,116,2355,1078] |

## sites-in-two-windows, PoE 2: not reached

```
  10.61  did click 
  10.68    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-20",[11,578,79,79]],["tool-6",[11,694,79,79]],["tool-19",[11,780,79,79]],["grip",[11,866,79,33]],["row-grip",[1218,1325,22,40]],["woke-trade-searches",[103,116,2355,1078]],["filter",[118,170,788,51]],["box Filter every folder by name, tag…",[162,183,723,28]],["all",[123,226,237,38]],["pinned",[123,265,237,38]],["recent",[123,304,237,38]],["live",[123,343,237,38]],["new-folder",[123,382,237,38]],["list",[366,254,540,925]],["saved-rows",[366,25
  10.72  did click 
  10.72  did front false
  10.72    app: the overlay is shut by overlay.rs:533
  10.72    app: window kept up by: dock
  10.72    app: dock over the game: whats-new, net-worth
  10.72    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  10.74    app: another one in front: in front is the game (0x7830a20), the overlay is shut
  10.76  did key 
  10.76  did front true
  10.76  did front true
  10.76    app: hotkey Shift + Space
  10.77    app: window kept up by: the open overlay
  10.77    app: dock over the game: put away
  10.78    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-20",[11,578,79,79]],["tool-6",[11,694,79,79]],["tool-19",[11,780,79,79]],["grip",[11,866,79,33]],["row-grip",[1218,1325,22,40]],["woke-trade-searches",[103,116,2355,1078]],["filter",[118,170,788,51]],["box Filter every folder by name, tag…",[162,183,723,28]],["all",[123,226,237,38]],["pinned",[123,265,237,38]],["recent",[123,304,237,38]],["live",[123,343,237,38]],["new-folder",[123,382,237,38]],["list",[366,254,540,925]],["saved-rows",[366,25
  10.80  did key 
  10.80  did front false
  10.82    app: the overlay is open, the mouse is on another window
  10.91  did click 
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- sites-in-two-windows: Both pages are made up, and in the same browser: the trade site has its own (trade-site-alone).

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
