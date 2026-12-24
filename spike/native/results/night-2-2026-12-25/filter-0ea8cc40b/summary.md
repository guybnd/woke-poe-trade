# Test of the native app, 2026-12-24 16:56 UTC

Build 067230982170, screen 2560x1440 at 150 %. 12 PASS, 9 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 15.5 | 21 of 21 |  |
| filter-first-save | PoE 1 | PASS | 16.6 | 6 of 6 |  |
| auto-strictness | PoE 1 | PASS | 28.9 | 7 of 7 |  |
| area-level | PoE 1 | PASS | 10.5 | 8 of 8 |  |
| filter-level-keys | PoE 1 | FAIL | 106.4 | 2 of 11 | stricter in a map: one step, in the file too (and 8 more) |
| alt-f-card | PoE 1 | FAIL | 29.7 | 0 of 1 | it opens on Chaos Orb |
| filter-place | PoE 1 | PASS | 17.6 | 14 of 14 |  |
| filter-window | PoE 1 | PASS | 20.3 | 5 of 5 |  |
| filter-in-the-game-folder | PoE 1 | FAIL | 25.8 | 6 of 7 | the key that loads it types the line once |
| filter-no-copy-no-write | PoE 1 | FAIL | 23.3 | 6 of 7 | nothing is there of a save half made |
| filter-price-refresh | PoE 1 | PASS | 53.6 | 10 of 10 |  |
| filter-first-save | PoE 2 | PASS | 16.3 | 6 of 6 |  |
| auto-strictness | PoE 2 | PASS | 28.6 | 7 of 7 |  |
| area-level | PoE 2 | PASS | 10.4 | 8 of 8 |  |
| filter-level-keys | PoE 2 | FAIL | 122.8 | 2 of 12 | stricter in a map: one step, in the file too (and 7 more) |
| alt-f-card | PoE 2 | FAIL | 29.7 | 0 of 1 | it opens on Sanguar Thread |
| filter-place | PoE 2 | PASS | 17.6 | 14 of 14 |  |
| filter-window | PoE 2 | PASS | 20.4 | 5 of 5 |  |
| filter-in-the-game-folder | PoE 2 | FAIL | 25.8 | 6 of 7 | the key that loads it types the line once |
| filter-no-copy-no-write | PoE 2 | FAIL | 23.4 | 6 of 7 | nothing is there of a save half made |
| filter-price-refresh | PoE 2 | FAIL | 106.2 | 0 of 1 | the dearer orb goes up in the file |

## filter-level-keys, PoE 1

- stricter in a map: one step, in the file too: Regular, then Regular, the file Regular
- stricter in a map: it says so
- stricter in town: one step, in the file too: Regular, then Semi-strict, the file Semi-strict
- stricter in town: it says so
- in town the line is typed once
- looser: it says so
- and once for looser
- looser again: one step, in the file too: Regular, then Semi-strict, the file Semi-strict
- looser again: it says so

![](pictures/filter-level-keys-poe1-1.png)

![](pictures/filter-level-keys-poe1-2.png)

![](pictures/filter-level-keys-poe1-3.png)

![](pictures/filter-level-keys-poe1-4.png)

```
 104.77  did front false
 104.83  did front false
 104.89  did front false
 104.95  did front false
 105.02  did front false
 105.08  did front false
 105.14  did front false
 105.21  did front false
 105.27  did front false
 105.33  did front false
 105.39  did front false
 105.46  did front false
 105.52  did front false
 105.58  did front false
 105.65  did front false
 105.71  did front false
 105.77  did front false
 105.83  did move 
 105.83  did got 
 105.83  did front false
```

## alt-f-card, PoE 1

- it opens on Chaos Orb: no card

![](pictures/alt-f-card-poe1-1.png)

```
  28.09  did front false
  28.15  did front false
  28.21  did front false
  28.28  did front false
  28.34  did front false
  28.40  did front false
  28.47  did front false
  28.53  did front false
  28.59  did front false
  28.65  did front false
  28.72  did front false
  28.78  did front false
  28.84  did front false
  28.90  did front false
  28.97  did front false
  29.03  did front false
  29.09  did front false
  29.15  did move 
  29.15  did got 
  29.15  did front false
```

## filter-in-the-game-folder, PoE 1

- the key that loads it types the line once

![](pictures/filter-in-the-game-folder-poe1-1.png)

```
  14.38  did got 
  14.54  did got 
  14.70  did got 
  14.85  did got 
  15.01  did got 
  15.17  did got 
  15.33  did got 
  15.49  did got 
  15.64  did got 
  15.80  did got 
  15.96  did got 
  16.11  did got 
  16.27  did got 
  16.43  did got 
  16.59  did got 
  16.74  did got 
  16.90  did got 
  17.05  did got 
  17.25  did key 
  17.26  ## picture taken
```

## filter-no-copy-no-write, PoE 1

- nothing is there of a save half made: 7chancing.mp3, Loot filter (woke).filter

![](pictures/filter-no-copy-no-write-poe1-1.png)

```
  21.74  did front false
  21.80  did front false
  21.87  did front false
  21.93  did front false
  21.99  did front false
  22.05  did front false
  22.12  did front false
  22.18  did front false
  22.24  did front false
  22.31  did front false
  22.37  did front false
  22.43  did front false
  22.50  did front false
  22.56  did front false
  22.62  did front false
  22.68  did front false
  22.74  did front false
  22.80  did move 
  22.80  did got 
  22.80  did front false
```

## filter-level-keys, PoE 2

- stricter in a map: one step, in the file too: Regular, then Regular, the file Regular
- stricter in a map: it says so
- stricter in town: one step, in the file too: Regular, then Strict, the file undefined
- in town the line is typed once
- looser: one step, in the file too: Regular, then Strict, the file undefined
- looser: it says so
- and once for looser
- it took longer than 120 s
- looser again: one step, in the file too: Regular, then undefined, the file undefined
- looser again: it says so

![](pictures/filter-level-keys-poe2-1.png)

![](pictures/filter-level-keys-poe2-2.png)

![](pictures/filter-level-keys-poe2-3.png)

```
  95.84  did got 
  95.99  did got 
  96.15  did got 
  96.30  did got 
  96.46  did got 
  96.62  did got 
  96.78  did got 
  96.93  did got 
  97.09  did got 
  97.25  did got 
  97.40  did got 
  97.56  did got 
  97.72  did got 
  97.87  did got 
  98.03  did got 
  98.19  did got 
  98.34  did got 
  98.50  did got 
  98.66  did got 
  98.70  did key 
```

## alt-f-card, PoE 2

- it opens on Sanguar Thread: no card

![](pictures/alt-f-card-poe2-1.png)

```
  28.10  did front false
  28.16  did front false
  28.22  did front false
  28.29  did front false
  28.35  did front false
  28.41  did front false
  28.47  did front false
  28.54  did front false
  28.60  did front false
  28.66  did front false
  28.72  did front false
  28.79  did front false
  28.85  did front false
  28.91  did front false
  28.97  did front false
  29.03  did front false
  29.10  did front false
  29.16  did move 
  29.16  did got 
  29.16  did front false
```

## filter-in-the-game-folder, PoE 2

- the key that loads it types the line once

![](pictures/filter-in-the-game-folder-poe2-1.png)

```
  14.37  did got 
  14.53  did got 
  14.68  did got 
  14.84  did got 
  15.00  did got 
  15.16  did got 
  15.31  did got 
  15.47  did got 
  15.63  did got 
  15.78  did got 
  15.94  did got 
  16.09  did got 
  16.25  did got 
  16.41  did got 
  16.56  did got 
  16.72  did got 
  16.87  did got 
  17.03  did got 
  17.23  did key 
  17.24  ## picture taken
```

## filter-no-copy-no-write, PoE 2

- nothing is there of a save half made: 7chancing.mp3, Loot filter (woke).filter

![](pictures/filter-no-copy-no-write-poe2-1.png)

```
  21.80  did front false
  21.86  did front false
  21.93  did front false
  21.99  did front false
  22.05  did front false
  22.11  did front false
  22.18  did front false
  22.24  did front false
  22.30  did front false
  22.36  did front false
  22.43  did front false
  22.49  did front false
  22.55  did front false
  22.61  did front false
  22.68  did front false
  22.74  did front false
  22.80  did front false
  22.86  did move 
  22.86  did got 
  22.86  did front false
```

## filter-price-refresh, PoE 2

- the dearer orb goes up in the file: s4, then s4

![](pictures/filter-price-refresh-poe2-1.png)

```
  92.63  did move 
  92.63  did up 
  92.63  did up 
  92.63  did up 
  92.63  did front true
  92.64    app: window kept up by: the open overlay
  92.64    app: dock over the game: put away
  92.64    app: hotkey Shift + Space
  92.65    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
  92.67  did key 
  92.67  did front false
  92.97  did front false
  92.98    app: window kept up by: dock
  92.98    app: dock over the game: whats-new, loot-filter
  92.98    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  93.02  did key 
  93.02  did front true
  93.08  did move 
  93.08  did got 
  93.08  did front true
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- filter-first-save: What the real game makes of the file.
- area-level: The rules themselves: they're compared with today's elsewhere.
- filter-in-the-game-folder: What the real game makes of the file.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
