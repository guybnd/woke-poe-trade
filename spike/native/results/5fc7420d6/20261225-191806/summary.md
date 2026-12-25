# Test of the native app, 2026-12-25 08:18 UTC

Build fb34b65c09be, screen 2560x1440 at 150 %. 1 PASS, 2 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14.6 | 21 of 21 |  |
| trade-site-alone | PoE 1 | FAIL | 65.4 | 27 of 30 | 2 of 5 passed; try 1: a click in it reaches it |
| trade-site-alone | PoE 2 | FAIL | 67.2 | 26 of 30 | 1 of 5 passed; try 2: a click in it reaches it |

## trade-site-alone, PoE 1

- try 1: a click in it reaches it: ["up"]
- try 3: a click in it reaches it: ["up"]
- try 4: a click in it reaches it: ["up"]

![](pictures/trade-site-alone-poe1-try-1-1.webp)

![](pictures/trade-site-alone-poe1-try-3-1.webp)

![](pictures/trade-site-alone-poe1-try-4-1.webp)

```
  12.28  did front false
  12.41  did front false
  12.79    app: a browser window lay under the overlay, and goes over it
  12.83  did click 
  12.83    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-20",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
  12.89  did move 
  13.15  did front false
  13.27  did front false
  13.27  did front false
  13.27    app: the overlay is shut by overlay.rs:1038
  13.27    app: window kept up by: dock
  13.27    app: dock over the game: whats-new, net-worth
  13.28    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  13.28    app: tools: none open, the browser window rests
  13.28    app: another one in front: in front is the game (0x69d09ce), the overlay is shut
  13.31  did key 
  13.31  did front true
  13.37  did move 
  13.37  did got 
  13.37  did front true
```

## trade-site-alone, PoE 2

- try 2: a click in it reaches it: ["up"]
- try 3: a click in it reaches it: ["up"]
- try 4: a click in it reaches it: ["up"]
- try 5: a click in it reaches it: ["up"]

![](pictures/trade-site-alone-poe2-try-2-1.webp)

![](pictures/trade-site-alone-poe2-try-3-1.webp)

![](pictures/trade-site-alone-poe2-try-4-1.webp)

![](pictures/trade-site-alone-poe2-try-5-1.webp)

```
  12.19  did front false
  12.32  did front false
  12.70    app: a browser window lay under the overlay, and goes over it
  12.74  did click 
  12.74    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-20",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
  12.80  did move 
  13.06  did front false
  13.18  did front false
  13.18  did front false
  13.19    app: the overlay is shut by overlay.rs:1038
  13.19    app: window kept up by: dock
  13.19    app: dock over the game: whats-new, net-worth
  13.19    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  13.19    app: tools: none open, the browser window rests
  13.20    app: another one in front: in front is the game (0x7ce0a0a), the overlay is shut
  13.22  did key 
  13.22  did front true
  13.29  did move 
  13.29  did got 
  13.29  did front true
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- trade-site-alone: The trade site itself: a page of this PC has its place, without a login.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
