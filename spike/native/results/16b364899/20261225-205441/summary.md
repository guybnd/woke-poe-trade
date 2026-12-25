# Test of the native app, 2026-12-25 09:54 UTC

Build c19c0df21900, screen 2560x1440 at 150 %. 3 PASS, 2 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 15.2 | 21 of 21 |  |
| hand-check-beside-site | PoE 1 | FAIL | 12.2 | 5 of 6 | the price check is still up |
| hand-quick-keys | PoE 1 | PASS | 11.7 | 6 of 6 |  |
| hand-check-beside-site | PoE 2 | FAIL | 12.1 | 5 of 6 | the price check is still up |
| hand-quick-keys | PoE 2 | PASS | 11.6 | 6 of 6 |  |

## hand-check-beside-site, PoE 1

- the price check is still up: icon whats-new, icon net-worth, layout, all-tools, tool-2, tool-3, tool-20, tool-19, grip, row-grip, woke-trade-searches, filter, box Filter every folder by name, tag…, all, pinned, recent, live, new-folder, list, saved-rows, saved-1, name, pin, rename, remove, open-outside, saved-3, saved-2, beside, site-back, site-forward, site-reload, site-out, site-close, title, window-keys, sort, settings, small, close

![](pictures/hand-check-beside-site-poe1-1.webp)

```
  11.01  did got Ctrl+C
  11.07  did move 
  11.08  did up 
  11.08  did up 
  11.08  did up 
  11.08  did front false
  11.21  did front false
  11.52  did front false
  11.52    app: the overlay is shut by overlay.rs:1039
  11.52    app: window kept up by: dock
  11.52    app: dock over the game: whats-new, net-worth
  11.52    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  11.52    app: tools: none open, the browser window rests
  11.53    app: a browser window lay under the overlay, and goes over it
  11.53    app: another one in front: in front is the game (0x49d0914), the overlay is shut
  11.56  did key 
  11.56  did front true
  11.62  did move 
  11.62  did got 
  11.62  did front true
```

## hand-check-beside-site, PoE 2

- the price check is still up: icon whats-new, icon net-worth, layout, all-tools, tool-2, tool-3, tool-20, tool-19, grip, row-grip, woke-trade-searches, filter, box Filter every folder by name, tag…, all, pinned, recent, live, new-folder, list, saved-rows, saved-1, name, pin, rename, remove, open-outside, saved-3, saved-2, beside, site-back, site-forward, site-reload, site-out, site-close, title, window-keys, sort, settings, small, close

![](pictures/hand-check-beside-site-poe2-1.webp)

```
  10.94  did got Ctrl+C
  11.00  did move 
  11.00  did up 
  11.00  did up 
  11.00  did up 
  11.00  did front false
  11.13  did front false
  11.44  did front false
  11.45    app: the overlay is shut by overlay.rs:1039
  11.45    app: window kept up by: dock
  11.45    app: dock over the game: whats-new, net-worth
  11.45    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  11.45    app: tools: none open, the browser window rests
  11.45    app: a browser window lay under the overlay, and goes over it
  11.46    app: another one in front: in front is the game (0x319001e), the overlay is shut
  11.48  did key 
  11.48  did front true
  11.54  did move 
  11.54  did got 
  11.54  did front true
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
