# Test of the native app, 2026-12-25 06:02 UTC

Build 2307990d8323, screen 2560x1440 at 150 %. 12 PASS, 3 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14 | 21 of 21 |  |
| lab-gems-card | PoE 1 | FAIL | 12.7 | 5 of 6 | with the dearest gem of a colour |
| lab-gems | PoE 1 | FAIL | 14.5 | 0 of 1 | each colour has its gems |
| stacked-decks | PoE 1 | PASS | 26.8 | 11 of 11 |  |
| flips-and-disenchant | PoE 1 | FAIL | 10.4 | 0 of 1 | Flips has its families |
| flips-weights | PoE 1 | PASS | 7.2 | 3 of 3 |  |
| stacked-decks-price | PoE 1 | PASS | 14.3 | 10 of 10 |  |
| big-card-sound | PoE 1 | PASS | 15.6 | 6 of 6 |  |
| build-on-the-tree | PoE 1 | PASS | 25.6 | 7 of 7 |  |
| soul-cores-window | PoE 1 | PASS | 15.2 | 6 of 6 |  |
| wickerman-window | PoE 1 | PASS | 8.4 | 4 of 4 |  |
| mechanics-betrayal | PoE 1 | PASS | 10 | 5 of 5 |  |
| challenges-window | PoE 1 | PASS | 25.4 | 14 of 14 |  |
| challenge-ticks | PoE 1 | PASS | 7.7 | 5 of 5 |  |
| scrying-window | PoE 1 | PASS | 18 | 12 of 12 |  |

## lab-gems-card, PoE 1

- with the dearest gem of a colour: row-grip, pin, again, page, lab-ev-Red, lab-ev-Green, lab-ev-Blue, open

![](pictures/lab-gems-card-poe1-1.webp)

```
  11.72  did up 
  11.72  did front true
  11.73    app: window kept up by: the open overlay
  11.73    app: dock over the game: put away
  11.73    app: hotkey Shift + Space
  11.74    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1192,1325,22,40]]],"words":[]}
  11.76  did key 
  11.76  did front false
  11.78    app: the overlay is open, the mouse is on it
  12.08  did front false
  12.08    app: the overlay is shut by overlay.rs:2111
  12.08    app: window kept up by: dock
  12.08    app: dock over the game: whats-new, regex-library, scarab-flip
  12.09    app: overlay where {"areas":[["row-grip",[1192,1325,22,40]]],"words":[]}
  12.10    app: another one in front: in front is the game (0x73906e4), the overlay is shut
  12.12  did key 
  12.12  did front true
  12.19  did move 
  12.19  did got 
  12.19  did front true
```

## lab-gems, PoE 1

- each colour has its gems: woke-lab-gems, title, settings, small, close, window-keys, lab-gems-tabs, tab-Colour roll, tab-Specific gem, skip-thin, runner, gem-state, about-ev, gems, states, state-1, state-1/20, state-20, state-20/20, pool-Red, ev-Red, pool-Green, ev-Green, pool-Blue, ev-Blue

![](pictures/lab-gems-poe1-1.webp)

```
   3.91  did key 
  13.38  ## picture taken
  13.44  did move 
  13.44  did up 
  13.44  did up 
  13.44  did up 
  13.44  did front false
  13.58  did front false
  13.89  did front false
  13.89    app: the overlay is shut by overlay.rs:2111
  13.89    app: window kept up by: dock
  13.89    app: dock over the game: whats-new
  13.90    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
  13.90    app: tools: none open, the browser window rests
  13.91    app: another one in front: in front is the game (0x1290362), the overlay is shut
  13.93  did key 
  13.93  did front true
  13.99  did move 
  13.99  did got 
  13.99  did front true
```

## flips-and-disenchant, PoE 1

- Flips has its families: woke-scarab-flip, title, settings, small, close, window-keys, families, tab-Fossils, tab-Essences, tab-Oils, view-0, view-1, view-2, verdict, art-Pristine Fossil, art-Wild Crystallised Lifeforce, note-0, worth, die, sort-item, sort-price, sort-profit, flips, row-0, price, weights, source

![](pictures/flips-and-disenchant-poe1-1.webp)

```
   9.30  ## picture taken
   9.36  did move 
   9.36  did up 
   9.36  did up 
   9.36  did up 
   9.36  did front false
   9.49  did front false
   9.81  did front false
   9.81    app: the overlay is shut by overlay.rs:2111
   9.81    app: window kept up by: dock
   9.81    app: dock over the game: whats-new
   9.81    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   9.81    app: tools: none open, the browser window rests
   9.82    app: another one in front: in front is the game (0x70103a8), the overlay is shut
   9.85  did key 
   9.85  did front true
   9.91  did move 
   9.91  did got 
   9.91  did front true
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- lab-gems: What the numbers say: the same sums are compared with today's in the unit tests.
- stacked-decks: The past sessions.
- flips-and-disenchant: What the numbers say: the same sums are compared with today's in the unit tests.
- flips-weights: That a changed weight changes the odds: that is in the unit tests.
- big-card-sound: What the popup says: that is in the picture. What the app gives to Windows, not the speakers.
- build-on-the-tree: Colours and looks of the marks: their pictures are in files/, for a person to look at. How long each read took is in read-times.md.
- soul-cores-window: That the numbers are right: the tests hold them against today's app.
- wickerman-window: Its icon in a map: wickerman-icon.
- mechanics-betrayal: Whether its advice is right: the tests hold it against today's app.
- challenges-window: The guide is a made-up page at its own address: the real one is in challenge-ticks-real. The sync with a profile needs the real site.
- challenge-ticks: The guide is a made-up page at its own address: whether the real one keeps its ticks the same way is in challenge-ticks-real.
- scrying-window: What the numbers say: the tests hold them against today's app. The orbs' real prices: the trade site is never asked.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
