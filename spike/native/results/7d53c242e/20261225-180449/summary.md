# Test of the native app, 2026-12-25 07:04 UTC

Build 3ac03e2eba96, screen 2560x1440 at 150 %. 1 PASS, 2 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14.7 | 21 of 21 |  |
| trade-searches-window | PoE 1 | FAIL | 15.3 | 16 of 17 | Escape in the page goes back to the game |
| trade-searches-window | PoE 2 | FAIL | 14.9 | 16 of 17 | Escape in the page goes back to the game |

## trade-searches-window, PoE 1

- Escape in the page goes back to the game

![](pictures/trade-searches-window-poe1-1.webp)

```
  13.67    app: filters where …\data\trade-searches-poe1-2-8\user\Documents\My Games\Path of Exile
  13.98  did move 
  14.04  did move 
  14.04  did up 
  14.04  did up 
  14.04  did up 
  14.04  did front false
  14.17  did front false
  14.48  did front false
  14.48    app: the overlay is shut by overlay.rs:1035
  14.48    app: window kept up by: dock
  14.48    app: dock over the game: whats-new, net-worth
  14.49    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  14.49    app: tools: none open, the browser window rests
  14.50    app: another one in front: in front is the game (0x56b0a2c), the overlay is shut
  14.52  did key 
  14.52  did front true
  14.58  did move 
  14.58  did got 
  14.59  did front true
```

## trade-searches-window, PoE 2

- Escape in the page goes back to the game

![](pictures/trade-searches-window-poe2-1.webp)

```
  13.42    app: filters where …\data\trade-searches-poe2-3-9\user\Documents\My Games\Path of Exile 2
  13.74  did move 
  13.80  did move 
  13.80  did up 
  13.80  did up 
  13.80  did up 
  13.80  did front false
  13.93  did front false
  14.24  did front false
  14.24    app: the overlay is shut by overlay.rs:1035
  14.24    app: window kept up by: dock
  14.24    app: dock over the game: whats-new, net-worth
  14.24    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  14.24    app: tools: none open, the browser window rests
  14.25    app: another one in front: in front is the game (0x82c09da), the overlay is shut
  14.28  did key 
  14.28  did front true
  14.34  did move 
  14.34  did got 
  14.34  did front true
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- trade-searches-window: The trade site itself: the page is one of this PC. A real search stays for a player's own session.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
