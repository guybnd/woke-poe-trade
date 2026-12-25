# Test of the native app, 2026-12-25 06:45 UTC

**It was still going, or stopped half way.**

Build 753d958a05aa, screen 2560x1440 at 150 %. 12 PASS, 3 FAIL, 1 UNPROVEN, 22 NOT REACHED.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 16.1 | 21 of 21 |  |
| app-log | PoE 1 | FAIL | 14 | 12 of 13 | the game still gets those keys |
| performance-page | PoE 1 | PASS | 19.8 | 7 of 7 |  |
| essence-scan/settings-words | PoE 1 | PASS | 9 | 2 of 2 |  |
| picking-a-new-hotkey | PoE 1 | PASS | 20.9 | 11 of 11 |  |
| price-check-settings | PoE 1 | PASS | 24.1 | 17 of 17 |  |
| price-check-pinned | PoE 1 | PASS | 9.7 | 12 of 12 |  |
| price-check-switches | PoE 1 | UNPROVEN | 40.4 | 17 of 17 | each switch did its part; that the rest of the panel is unchanged is for a person to see in the pictures |
| tool-hotkeys/switched-off | PoE 1 | PASS | 49.2 | 16 of 16 |  |
| map-and-item-strips/one-set | PoE 1 | PASS | 35 | 9 of 9 |  |
| look-settings | PoE 1 | FAIL | 69.8 | 13 of 14 | the price check is see-through |
| look-settings/motion | PoE 1 | FAIL | 24.6 | 4 of 5 | Panel size goes to 160 %, and is kept |
| tips-and-tours | PoE 1 | NOT REACHED | 40.2 | 8 of 8 | the price check before this one stays open |
| tips-and-tours/map | PoE 1 | PASS | 17.2 | 7 of 7 |  |
| settings-file | PoE 1 | PASS | 48.3 | 12 of 12 |  |
| settings-in-a-hurry | PoE 1 | PASS | 77.5 | 20 of 20 |  |
| taking-over-your-settings/both-sides-shown | PoE 1 | NOT REACHED | 12.4 | 3 of 3 | Settings has no page Campaign & run timer |
| first-setup | PoE 1 | PASS | 20.9 | 10 of 10 |  |
| stacked-decks | PoE 1 | NOT REACHED |  | 0 of 0 | the run was stopped before it |
| notes-with-no-item | PoE 1 | NOT REACHED |  | 0 of 0 | the run was stopped before it |
| toolkit-no-files | PoE 2 | NOT REACHED |  | 0 of 0 | the run was stopped before it |
| app-log | PoE 2 | NOT REACHED |  | 0 of 0 | the run was stopped before it |
| performance-page | PoE 2 | NOT REACHED |  | 0 of 0 | the run was stopped before it |
| picking-a-new-hotkey | PoE 2 | NOT REACHED |  | 0 of 0 | the run was stopped before it |
| price-check-settings | PoE 2 | NOT REACHED |  | 0 of 0 | the run was stopped before it |
| price-check-pinned | PoE 2 | NOT REACHED |  | 0 of 0 | the run was stopped before it |
| price-check-switches | PoE 2 | NOT REACHED |  | 0 of 0 | the run was stopped before it |
| tool-hotkeys/switched-off | PoE 2 | NOT REACHED |  | 0 of 0 | the run was stopped before it |
| map-and-item-strips/one-set | PoE 2 | NOT REACHED |  | 0 of 0 | the run was stopped before it |
| look-settings | PoE 2 | NOT REACHED |  | 0 of 0 | the run was stopped before it |
| look-settings/motion | PoE 2 | NOT REACHED |  | 0 of 0 | the run was stopped before it |
| tips-and-tours | PoE 2 | NOT REACHED |  | 0 of 0 | the run was stopped before it |
| tips-and-tours/map | PoE 2 | NOT REACHED |  | 0 of 0 | the run was stopped before it |
| settings-file | PoE 2 | NOT REACHED |  | 0 of 0 | the run was stopped before it |
| settings-in-a-hurry | PoE 2 | NOT REACHED |  | 0 of 0 | the run was stopped before it |
| taking-over-your-settings/both-sides-shown | PoE 2 | NOT REACHED |  | 0 of 0 | the run was stopped before it |
| first-setup | PoE 2 | NOT REACHED |  | 0 of 0 | the run was stopped before it |
| notes-with-no-item | PoE 2 | NOT REACHED |  | 0 of 0 | the run was stopped before it |

## app-log, PoE 1

- the game still gets those keys

![](pictures/app-log-poe1-1.webp)

```
  12.86  did move 
  12.86  did up 
  12.86  did up 
  12.86  did up 
  12.86  did front false
  12.99  did front false
  13.31  did front false
  13.31    app: the overlay is shut by overlay.rs:2143
  13.31    app: window kept up by: dock
  13.31    app: dock over the game: whats-new, net-worth
  13.31    app: overlay where {"areas":[["row-grip",[1280,1325,22,40]]],"words":[]}
  13.31    app: tools: none open, the browser window rests
  13.32    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  13.32    app: dock where {"areas":[["icon whats-new",[1248,1325,43,43]],["icon net-worth",[1299,1325,43,43]]],"words":[]}
  13.33    app: another one in front: in front is the game (0x7b30316), the overlay is shut
  13.35  did key 
  13.35  did front true
  13.41  did move 
  13.41  did got 
  13.41  did front true
```

## look-settings, PoE 1

- the price check is see-through: 1 % of it changed

![](pictures/look-settings-poe1-1.webp)

```
   7.46  did shot 0 0
   7.53  did move 
   7.53  did up 
   7.53  did up 
   7.53  did up 
   7.53  did front false
   7.66  did front false
   7.98  did front false
   7.98    app: the overlay is shut by overlay.rs:2143
   7.98    app: window kept up by: dock
   7.98    app: dock over the game: whats-new, net-worth
   7.98    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   7.98    app: tools: none open, the browser window rests
   8.00    app: another one in front: in front is the game (0x7b903a8), the overlay is shut
   8.02  did key 
   8.02  did front true
   8.08  did move 
   8.08  did got Ctrl+C
   8.08  did front true
```

## look-settings/motion, PoE 1

- Panel size goes to 160 %, and is kept: 85, {"woke.appColors":"{\"accent\":\"#d4a64a\",\"panel\":\"#13110f\",\"fg\":\"#e8e2d6\"}","woke.sizeFineTune":"1","woke.uiScale":"85"}

![](pictures/look-settings/motion-poe1-1.webp)

```
  23.54  did up 
  23.54  did up 
  23.54  did up 
  23.54  did front false
  23.66  did front false
  23.97  did front false
  23.98    app: the overlay is shut by overlay.rs:2143
  23.98    app: window kept up by: settings left open
  23.98    app: window kept up by: settings left open, dock
  23.98    app: dock over the game: whats-new, net-worth
  23.98    app: overlay where {"areas":[["row-grip",[1280,1325,20,38]],["settings-left-open",[920,36,720,111]]],"words":[]}
  23.98    app: tools: none open, the browser window rests
  23.99    app: overlay where {"areas":[["row-grip",[1221,1325,20,38]],["settings-left-open",[920,36,720,111]]],"words":[]}
  23.99    app: dock where {"areas":[["icon whats-new",[1249,1325,41,41]],["icon net-worth",[1298,1325,41,41]]],"words":[]}
  23.99    app: another one in front: in front is the game (0x69806b6), the overlay is shut
  24.02  did key 
  24.02  did front true
  24.08  did move 
  24.08  did got Ctrl+C
  24.08  did front true
```

## tips-and-tours, PoE 1: not reached

```
  17.91  did front false
  17.98  did front false
  18.04  did front false
  18.10  did front false
  18.16  did front false
  18.23  did front false
  18.29  did front false
  18.35  did front false
  18.42  did front false
  18.48  did front false
  18.54  did front false
  18.60  did front false
  18.67  did front false
  18.73  did front false
  18.79  did front false
  18.85  did front false
  18.92  did front false
  18.98  did front false
  19.04  did front false
  19.10  did move 
```

## taking-over-your-settings/both-sides-shown, PoE 1: not reached

```
  10.62    app: dock where {"areas":[["icon whats-new",[1273,1325,43,43]]],"words":[]}
  10.63    app: another one in front: in front is the game (0x5e2079c), the overlay is shut
  10.65  did key 
  10.65  did front true
  10.71  did move 
  10.71  did got 
  10.71  did front true
  10.71  did front true
  10.71    app: hotkey Shift + Space
  10.72    app: window kept up by: the open overlay
  10.72    app: dock over the game: put away
  10.73    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-324",[11,578,79,79]],["tool-323",[11,694,79,79]],["grip",[11,780,79,33]],["row-grip",[1243,1325,22,40]],["woke-pob-builds",[513,289,430,260]],["box Filter by name, class, skill, folder…",[572,356,335,28]],["list",[528,394,400,140]],["saved-rows",[528,394,400,140]],["saved-1",[528,394,400,69]],["name",[544,402,37,28]],["pin",[802,415,27,27]],["rename",[832,415,27,27]],["remove",[862,415,27,27]],["use",[893,415,27,27]],["saved-2",[528,464,400,6
  10.73    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-324",[11,578,79,79]],["tool-323",[11,694,79,79]],["grip",[11,780,79,33]],["row-grip",[1218,1325,22,40]],["woke-pob-builds",[513,289,430,260]],["box Filter by name, class, skill, folder…",[572,356,335,28]],["list",[528,394,400,140]],["saved-rows",[528,394,400,140]],["saved-1",[528,394,400,69]],["name",[544,402,37,28]],["pin",[802,415,27,27]],["rename",[832,415,27,27]],["remove",[862,415,27,27]],["use",[893,415,27,27]],["saved-2",[528,464,400,6
  10.73    app: dock where {"areas":[["icon whats-new",[1248,1325,43,43]],["icon loot-filter",[1299,1325,43,43]]],"words":[]}
  10.76  did key 
  10.76  did front false
  10.82  did move 
  10.82  did wheel 
  11.36  did move 
  11.36  did wheel 
```

## Pictures not taken

A picture holds only the stand-in game, so there is none while something else is in front or over it.

- first-setup, PoE 1: import-setup-poe1-18-setup.png: a window of explorer.exe lies over the stand-in
- first-setup, PoE 1: import-setup-poe1-18-setup-end.png: a window of explorer.exe lies over the stand-in

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- app-log: Keys that type are only ever called "a key", in both: their names are never written.
- performance-page: Whether they are right.
- essence-scan/settings-words: What it really uses.
- price-check-settings: That the trade site is asked in that currency: the answers are saved ones. How the columns look is in the pictures.
- price-check-switches: What the extra wait for the trade site does: only that it is saved. No search on the real site.
- look-settings/motion: Windows' own Animation effects aren't switched off: that is a setting of this PC. The colours on the icons over the game, and a note's size, are for a person to see.
- tips-and-tours: The short lines at the foot of a window, and those of the tools' own pages, are for the pictures. A button's own tooltip isn't one of the Tips and always shows.
- tips-and-tours/map: The area is a line in the game's log, not a real one. The short tips at the foot of a window are in the pictures.
- settings-file: A PC that loses its power.
- settings-in-a-hurry: A window that this build draws itself: these are the page's. Two changes at the very same moment: that is tried in every order by crates/pages/tests and renderer/test/woke/native-unsaved.test.ts.
- taking-over-your-settings/both-sides-shown: It opens no search.
- first-setup: The league list and the log of the game: there is no internet, and no game installed.
- stacked-decks: The past sessions.
- notes-with-no-item: How the notes look beside today's: the pictures are for a person.
- toolkit-no-files: That it looks right: something is drawn where the icons go. See toolkit-*.png in files/no-files-....

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
