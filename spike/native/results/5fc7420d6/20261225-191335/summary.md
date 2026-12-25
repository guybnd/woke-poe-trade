# Test of the native app, 2026-12-25 08:13 UTC

Build fb34b65c09be, screen 2560x1440 at 150 %. 5 PASS, 4 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14.6 | 21 of 21 |  |
| site-over | PoE 1 | PASS | 20.4 | 8 of 8 |  |
| trade-searches-window | PoE 1 | PASS | 12.5 | 17 of 17 |  |
| site-without-the-page | PoE 1 | FAIL | 55.1 | 13 of 14 | some time after, the browser ends |
| overlay-on-the-game | PoE 1 | FAIL | 30 | 29 of 32 | minimised: no window is left on the screen (and 2 more) |
| site-over | PoE 2 | PASS | 20.2 | 8 of 8 |  |
| trade-searches-window | PoE 2 | PASS | 12.4 | 17 of 17 |  |
| site-without-the-page | PoE 2 | FAIL | 55.1 | 13 of 14 | some time after, the browser ends |
| overlay-on-the-game | PoE 2 | FAIL | 29.7 | 29 of 32 | minimised: no window is left on the screen (and 2 more) |

## site-without-the-page, PoE 1

- some time after, the browser ends:   app: tools: none open, the browser window rests /   app: tools: the page doesn't end yet, this one holds a site in another window

![](pictures/site-without-the-page-poe1-1.webp)

```
  54.12  did front true
  54.12    app: hotkey Shift + Space
  54.13    app: window kept up by: the open overlay
  54.13    app: dock over the game: put away
  54.13    app: a browser window lay under the overlay, and goes over it
  54.13    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-20",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
  54.16  did key 
  54.16  did front false
  54.18    app: the overlay is open, the mouse is on it
  54.46  did front false
  54.47    app: the overlay is shut by overlay.rs:1038
  54.47    app: window kept up by: dock
  54.47    app: dock over the game: whats-new, net-worth
  54.47    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  54.48    app: another one in front: in front is the game (0x6870a4c), the overlay is shut
  54.51  did key 
  54.51  did front true
  54.57  did move 
  54.57  did got 
  54.57  did front true
```

## overlay-on-the-game, PoE 1

- minimised: no window is left on the screen: layout, all-tools, tool-2, tool-3, tool-18, tool-19, tool-20, tool-33, tool-6, grip, row-grip, woke-regex-library, filter, box Filter by name, tag, category…, new, list, saved-rows, folder-Dump sorting, saved-5, name, add-key, edit, remove, copy, saved-6, saved-7, folder-Maps, saved-1, saved-2, saved-3, saved-4, generate, title, window-keys, sort, settings, small, close
- another program in front: no window is left on the screen: layout, all-tools, tool-2, tool-3, tool-18, tool-19, tool-20, tool-33, tool-6, grip, row-grip, woke-regex-library, filter, box Filter by name, tag, category…, new, list, saved-rows, folder-Dump sorting, saved-5, name, add-key, edit, remove, copy, saved-6, saved-7, folder-Maps, saved-1, saved-2, saved-3, saved-4, generate, title, window-keys, sort, settings, small, close
- another program in front: the overlay's key does nothing there: layout, all-tools, tool-2, tool-3, tool-18, tool-19, tool-20, tool-33, tool-6, grip, row-grip, woke-regex-library, filter, box Filter by name, tag, category…, new, list, saved-rows, folder-Dump sorting, saved-5, name, add-key, edit, remove, copy, saved-6, saved-7, folder-Maps, saved-1, saved-2, saved-3, saved-4, generate, title, window-keys, sort, settings, small, close

![](pictures/overlay-on-the-game-poe1-1.webp)

![](pictures/overlay-on-the-game-poe1-2.webp)

```
  28.68  did move 
  28.74  did move 
  28.74  did up 
  28.74  did up 
  28.74  did up 
  28.74  did front false
  28.87  did front false
  29.18  did front false
  29.18    app: the overlay is shut by overlay.rs:1038
  29.18    app: window kept up by: dock
  29.18    app: dock over the game: whats-new, net-worth
  29.18    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  29.18    app: tools: none open, the browser window rests
  29.19    app: a browser window lay under the overlay, and goes over it
  29.19    app: another one in front: in front is the game (0x4f509fc), the overlay is shut
  29.22  did key 
  29.22  did front true
  29.28  did move 
  29.28  did got 
  29.28  did front true
```

## site-without-the-page, PoE 2

- some time after, the browser ends:   app: tools: none open, the browser window rests /   app: tools: the page doesn't end yet, this one holds a site in another window

![](pictures/site-without-the-page-poe2-1.webp)

```
  54.11  did front true
  54.11    app: hotkey Shift + Space
  54.12    app: window kept up by: the open overlay
  54.12    app: dock over the game: put away
  54.12    app: a browser window lay under the overlay, and goes over it
  54.13    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-20",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
  54.15  did key 
  54.15  did front false
  54.17    app: the overlay is open, the mouse is on it
  54.46  did front false
  54.46    app: the overlay is shut by overlay.rs:1038
  54.46    app: window kept up by: dock
  54.46    app: dock over the game: whats-new, net-worth
  54.46    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  54.47    app: another one in front: in front is the game (0x7a60374), the overlay is shut
  54.50  did key 
  54.50  did front true
  54.56  did move 
  54.56  did got 
  54.56  did front true
```

## overlay-on-the-game, PoE 2

- minimised: no window is left on the screen: layout, all-tools, tool-2, tool-3, tool-18, tool-19, tool-20, tool-26, tool-6, grip, row-grip, woke-regex-library, filter, box Filter by name, tag, category…, new, list, saved-rows, folder-PoE 2, folder-PoE 2/Rares, saved-6, name, add-key, edit, remove, copy, saved-7, saved-8, saved-9, saved-10, folder-PoE 2/Runes, saved-11, saved-12, saved-13, folder-PoE 2/Waystones, saved-1, saved-2, generate, title, window-keys, sort, settings, small, close
- another program in front: no window is left on the screen: layout, all-tools, tool-2, tool-3, tool-18, tool-19, tool-20, tool-26, tool-6, grip, row-grip, woke-regex-library, filter, box Filter by name, tag, category…, new, list, saved-rows, folder-PoE 2, folder-PoE 2/Rares, saved-6, name, add-key, edit, remove, copy, saved-7, saved-8, saved-9, saved-10, folder-PoE 2/Runes, saved-11, saved-12, saved-13, folder-PoE 2/Waystones, saved-1, saved-2, generate, title, window-keys, sort, settings, small, close
- another program in front: the overlay's key does nothing there: layout, all-tools, tool-2, tool-3, tool-18, tool-19, tool-20, tool-26, tool-6, grip, row-grip, woke-regex-library, filter, box Filter by name, tag, category…, new, list, saved-rows, folder-PoE 2, folder-PoE 2/Rares, saved-6, name, add-key, edit, remove, copy, saved-7, saved-8, saved-9, saved-10, folder-PoE 2/Runes, saved-11, saved-12, saved-13, folder-PoE 2/Waystones, saved-1, saved-2, generate, title, window-keys, sort, settings, small, close

![](pictures/overlay-on-the-game-poe2-1.webp)

![](pictures/overlay-on-the-game-poe2-2.webp)

```
  28.54  did move 
  28.60  did move 
  28.60  did up 
  28.60  did up 
  28.60  did up 
  28.60  did front false
  28.72  did front false
  29.04  did front false
  29.04    app: the overlay is shut by overlay.rs:1038
  29.04    app: window kept up by: dock
  29.04    app: dock over the game: whats-new, net-worth
  29.04    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  29.04    app: tools: none open, the browser window rests
  29.05    app: a browser window lay under the overlay, and goes over it
  29.05    app: another one in front: in front is the game (0x6900a4c), the overlay is shut
  29.08  did key 
  29.08  did front true
  29.14  did move 
  29.14  did got 
  29.14  did front true
```

## Pictures not taken

A picture holds only the stand-in game, so there is none while something else is in front or over it.

- overlay-on-the-game, PoE 1: overlay-on-the-game-poe1-1.png: the stand-in's place can't be read
- overlay-on-the-game, PoE 2: overlay-on-the-game-poe2-1.png: the stand-in's place can't be read

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- site-over: The site is a made-up page at its own address. A trail in the middle of a drag isn't looked for, only what is left at the end.
- trade-searches-window: The trade site itself: the page is one of this PC. A real search stays for a player's own session.
- site-without-the-page: The trade site itself: the page is one of this PC. That the browser stays 5 minutes for a player: here 20 s.
- overlay-on-the-game: A second screen and a screen of another scale: the script has one screen. The site is a made-up page at its own address.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
