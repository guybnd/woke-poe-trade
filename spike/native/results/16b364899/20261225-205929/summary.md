# Test of the native app, 2026-12-25 09:59 UTC

Build c19c0df21900, screen 2560x1440 at 150 %. 8 PASS, 4 FAIL, 6 UNPROVEN, 1 NOT REACHED.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14.5 | 21 of 21 |  |
| own-window-title | PoE 1 | FAIL | 17.5 | 0 of 1 | "Woke renamed window" is typed and saved |
| ready-note | PoE 1 | UNPROVEN | 16.7 | 2 of 2 | the note came and went; that it names the overlay key is for a person to see in the picture ready, and a start behind another window is not played |
| second-start | PoE 1 | PASS | 6.4 | 3 of 3 |  |
| fullscreen-warning | PoE 1 | FAIL | 23.6 | 1 of 3 | it is said once (and 1 more) |
| crash-reports | PoE 1 | PASS | 25.3 | 9 of 9 |  |
| app-notices | PoE 1 | UNPROVEN | 16 | 10 of 10 | both notices work; one of an update that waits can't be made in a copy built from source |
| reminders | PoE 1 | UNPROVEN | 8.3 | 5 of 5 | the reminder works; the note of Reset overlay key needs a click in the tray's menu |
| steps-without-the-window | PoE 1 | PASS | 13.5 | 9 of 9 |  |
| reload-key-after-start | PoE 1 | PASS | 16.7 | 2 of 2 |  |
| own-window-title | PoE 2 | FAIL | 17.4 | 0 of 1 | "Woke renamed window" is typed and saved |
| ready-note | PoE 2 | UNPROVEN | 16.6 | 2 of 2 | the note came and went; that it names the overlay key is for a person to see in the picture ready, and a start behind another window is not played |
| second-start | PoE 2 | PASS | 6.7 | 3 of 3 |  |
| fullscreen-warning | PoE 2 | FAIL | 23.4 | 1 of 3 | it is said once (and 1 more) |
| crash-reports | PoE 2 | PASS | 24.5 | 9 of 9 |  |
| app-notices | PoE 2 | UNPROVEN | 16.1 | 10 of 10 | both notices work; one of an update that waits can't be made in a copy built from source |
| reminders | PoE 2 | UNPROVEN | 8.3 | 5 of 5 | the reminder works; the note of Reset overlay key needs a click in the tray's menu |
| steps-without-the-window | PoE 2 | PASS | 13.5 | 9 of 9 |  |
| reload-key-after-start | PoE 2 | NOT REACHED | 32.6 | 0 of 0 | the filter wasn't read in 20 s: no icon of it |

## own-window-title, PoE 1

- "Woke renamed window" is typed and saved: "W"

![](pictures/own-window-title-poe1-1.webp)

```
  15.90  did front false
  15.97  did front false
  16.03  did front false
  16.09  did front false
  16.15  did front false
  16.22  did front false
  16.28  did front false
  16.34  did front false
  16.41  did front false
  16.47  did front false
  16.53  did front false
  16.59  did front false
  16.66  did front false
  16.71  did front false
  16.78  did front false
  16.84  did front false
  16.90  did front false
  16.96  did move 
  16.96  did got 
  16.96  did front false
```

## fullscreen-warning, PoE 1

- it is said once: 0 times
- and not again in the same run: 0 times

![](pictures/fullscreen-warning-poe1-1.webp)

![](pictures/fullscreen-warning-poe1-2.webp)

```
   6.85  did front true
   6.85    app: hotkey Shift + Space
   6.87    app: window kept up by: the open overlay
   6.87    app: dock over the game: put away
   6.87    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
   6.89  did key 
   6.89  did front false
   6.92    app: the overlay is open, the mouse is on it
   7.21  did front false
   7.22    app: the overlay is shut by overlay.rs:1039
   7.22    app: window kept up by: dock
   7.22    app: dock over the game: whats-new, net-worth
   7.22    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   7.22    app: another one in front: in front is the game (0x7c20a32), the overlay is shut
   7.26  did key 
   7.26  did front true
   7.32  did move 
   7.32  did got 
   7.32  did front true
```

## own-window-title, PoE 2

- "Woke renamed window" is typed and saved: "W"

![](pictures/own-window-title-poe2-1.webp)

```
  15.79  did front false
  15.85  did front false
  15.91  did front false
  15.97  did front false
  16.04  did front false
  16.10  did front false
  16.16  did front false
  16.23  did front false
  16.29  did front false
  16.35  did front false
  16.41  did front false
  16.48  did front false
  16.54  did front false
  16.60  did front false
  16.67  did front false
  16.73  did front false
  16.79  did front false
  16.85  did move 
  16.85  did got 
  16.85  did front false
```

## fullscreen-warning, PoE 2

- it is said once: 0 times
- and not again in the same run: 0 times

![](pictures/fullscreen-warning-poe2-1.webp)

![](pictures/fullscreen-warning-poe2-2.webp)

```
   6.65  did up 
   6.65  did front true
   6.65    app: hotkey Shift + Space
   6.66    app: window kept up by: the open overlay
   6.66    app: dock over the game: put away
   6.66    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
   6.69  did key 
   6.69  did front false
   6.71    app: the overlay is open, the mouse is on it
   7.00  did front false
   7.00    app: the overlay is shut by overlay.rs:1039
   7.00    app: window kept up by: dock
   7.00    app: dock over the game: whats-new, net-worth
   7.00    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   7.01    app: another one in front: in front is the game (0x7a200cc), the overlay is shut
   7.04  did key 
   7.04  did front true
   7.10  did move 
   7.10  did got 
   7.10  did front true
```

## reload-key-after-start, PoE 2: not reached

```
   0.80    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Forbidden%20Rites&type=UncutGems
   0.80    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Forbidden%20Rites&type=Ritual
   0.80    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Forbidden%20Rites&type=Delirium
   0.80    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Forbidden%20Rites&type=Expedition
   0.80    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Forbidden%20Rites&type=LineageSupportGems
   0.86    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Forbidden%20Rites&type=Idols
   0.86    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Forbidden%20Rites&type=Verisium
   0.86    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Forbidden%20Rites&type=Forgemarks
   0.86    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Forbidden%20Rites&type=Vaal
   0.86    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Forbidden%20Rites&type=Waystones
   0.86    app: asked: poe.ninja/poe2/api/economy/stash/current/item/overview?league=Forbidden%20Rites&type=UniqueWeapons
   0.92    app: asked: poe.ninja/poe2/api/economy/stash/current/item/overview?league=Forbidden%20Rites&type=UniqueAccessories
   0.92    app: asked: poe.ninja/poe2/api/economy/stash/current/item/overview?league=Forbidden%20Rites&type=UniqueArmours
   0.92    app: asked: poe.ninja/poe2/api/economy/stash/current/item/overview?league=Forbidden%20Rites&type=UniqueJewels
   0.92    app: asked: poe.ninja/poe2/api/economy/stash/current/item/overview?league=Forbidden%20Rites&type=UniqueFlasks
   0.92    app: asked: poe.ninja/poe2/api/economy/stash/current/item/overview?league=Forbidden%20Rites&type=UniqueCharms
   0.93    app: asked: poe.ninja/poe2/api/economy/stash/current/item/overview?league=Forbidden%20Rites&type=UniqueTablets
   0.98    app: asked: poe.ninja/poe2/api/economy/stash/current/item/overview?league=Forbidden%20Rites&type=UniqueSanctumRelics
   1.58  did front true
  21.60    app: memory: spare parts given back in 1.9 ms, with 0 answers the page had read (0.0 MB)
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- own-window-title: The game stays the one played last: a title of your own says nothing of it.
- ready-note: That it has the overlay key in words: see the picture. A start with the game behind another window.
- second-start: Windows' own drawing of that note: its title is in the app's log.
- fullscreen-warning: Windows' own drawing of that note: its title is in the app's log. The stand-in isn't in true fullscreen itself.
- crash-reports: Report… isn't pressed: it would open GitHub.
- app-notices: An update that waits: a copy built from source never has one. Try again's work is in taking-over-your-settings.
- reminders: Reset overlay key is only in the menu of the icon by the clock, which nothing here may press.
- steps-without-the-window: What the real game makes of the file.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
