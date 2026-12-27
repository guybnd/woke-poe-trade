# Test of the native app, 2026-12-24 15:24 UTC

Build f3badcd9c9af, screen 2560x1440 at 150 %. 12 PASS, 2 FAIL.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 8.1 | 12 of 12 |  |
| essence-scan | PoE 1 | PASS | 145.6 | 50 of 50 |  |
| build-on-the-tree | PoE 1 | PASS | 25.5 | 7 of 7 |  |
| atlas-tree | PoE 1 | PASS | 30.1 | 14 of 14 |  |
| quick-rescans | PoE 1 | PASS | 11.1 | 6 of 6 |  |
| scan-tooltips | PoE 1 | FAIL | 7.2 | 1 of 3 | a pin says why it is worth opening or corrupting (and 1 more) |
| unidentified-uniques | PoE 1 | PASS | 4.3 | 5 of 5 |  |
| map-mods-off-the-screen | PoE 1 | PASS | 14.2 | 3 of 3 |  |
| app-in-a-browser-tab | PoE 1 | PASS | 9.6 | 8 of 8 |  |
| expedition-solver | PoE 2 | PASS | 55.9 | 49 of 49 |  |
| quick-rescans | PoE 2 | PASS | 12 | 6 of 6 |  |
| scan-tooltips | PoE 2 | FAIL | 15.3 | 2 of 6 | a rune says what it is and why it is marked (and 3 more) |
| unidentified-uniques | PoE 2 | PASS | 4.4 | 5 of 5 |  |
| app-in-a-browser-tab | PoE 2 | PASS | 9.8 | 8 of 8 |  |

## scan-tooltips, PoE 1

- a pin says why it is worth opening or corrupting: null at [1679,95,171,-8]
- an essence on the card has its item's tooltip: [] at [1679,95,171,-8]

![](pictures/scan-tooltips-poe1-1.png)

![](pictures/scan-tooltips-poe1-2.png)

```
   6.18  did up 
   6.18  did up 
   6.18  did up 
   6.18  did front true
   6.19    app: window kept up by: the open overlay, marks
   6.19    app: dock over the game: put away
   6.19    app: tools: the browser window comes back
   6.19    app: hotkey Shift + Space
   6.23  did key 
   6.23  did front false
   6.53  did front false
   6.53    app: window kept up by: marks, dock
   6.53    app: dock over the game: whats-new, pob-builds
   6.54    app: tools: the browser window goes, the overlay is away or a check is up
   6.54    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\looks-poe1-6-11\user\Documents\My Games\Path of Exile
   6.57  did key 
   6.57  did front true
   6.63  did move 
   6.64  did got 
   6.64  did front true
```

## scan-tooltips, PoE 2

- a rune says what it is and why it is marked: null, it is "Unknown rune (new, weight 1)\nNot named yet: name it in the Expedition Solver panel"
- a price has its item's own tooltip: null, it is for Divine Orb at 140.5 chaos
- a right-click takes the rune along: new
- another takes it off the list: carried

![](pictures/scan-tooltips-poe2-1.png)

![](pictures/scan-tooltips-poe2-2.png)

![](pictures/scan-tooltips-poe2-3.png)

```
  14.29  did up 
  14.29  did up 
  14.29  did front true
  14.30    app: window kept up by: the open overlay
  14.30    app: dock over the game: put away
  14.30    app: tools: the browser window comes back
  14.30    app: hotkey Shift + Space
  14.34  did key 
  14.34  did front false
  14.65  did front false
  14.65    app: window kept up by: dock
  14.65    app: dock over the game: toolkit, whats-new, runeshape-scan
  14.65    app: tools: the browser window goes, the overlay is away or a check is up
  14.66    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\looks-poe2-12-22\user\Documents\My Games\Path of Exile 2
  14.67    app: hotkeys taken: Alt + G
  14.69  did key 
  14.69  did front true
  14.75  did move 
  14.75  did got 
  14.75  did front true
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- essence-scan: Colours and looks of the marks: their pictures are in files/, for a person to look at. How long each read took is in read-times.md.
- build-on-the-tree: Colours and looks of the marks: their pictures are in files/, for a person to look at. How long each read took is in read-times.md.
- atlas-tree: Colours and looks of the marks: their pictures are in files/, for a person to look at. How long each read took is in read-times.md.
- quick-rescans: The game is a still picture that is swapped, not a game that moves.
- scan-tooltips: What a tooltip looks like: tooltip-... in files/.
- unidentified-uniques: The ring is one of six (PoE 1) or four (PoE 2) on its base, over a rebuilt inventory slot.
- map-mods-off-the-screen: A map's tooltip isn't read, in today's app neither: its mods come from the copied item. The read waits 3 seconds by design, so it isn't timed.
- app-in-a-browser-tab: The link at the icon by the clock isn't pressed: it would open the player's own browser. The change is saved as the page does it, not by a click.
- expedition-solver: Colours and looks of the marks: their pictures are in files/, for a person to look at. How long each read took is in read-times.md.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
