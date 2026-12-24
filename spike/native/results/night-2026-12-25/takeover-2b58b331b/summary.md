# Test of the native app, 2026-12-24 16:32 UTC

Build 13c1e0126820, screen 2560x1440 at 150 %. 5 PASS, 4 FAIL, 6 NOT REACHED.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14 | 21 of 21 |  |
| taking-over-your-settings | PoE 1 | PASS | 21.1 | 25 of 25 |  |
| taking-over-your-settings/your-own-checks | PoE 1 | NOT REACHED | 10.3 | 0 of 0 | no listings came: row-grip, scroll, filters, name, corrupted, rarity, uncatalysed, num-6, word, swap, less, box , more, Pseudo, Base item, all, fold, details, Base, Any, Near, Top, By value, hidden, empty-7, row-5, tier-5, text, worth-5, min-5, box min, max-5, box max, any-value-5, row-6, tier-6, wo |
| taking-over-your-settings/added-later | PoE 1 | NOT REACHED | 10.3 | 0 of 0 | no listings came: row-grip, scroll, filters, name, corrupted, rarity, uncatalysed, num-6, word, swap, less, box , more, Pseudo, Base item, all, fold, details, Base, Any, Near, Top, By value, hidden, empty-7, row-5, tier-5, text, worth-5, min-5, box min, max-5, box max, any-value-5, row-6, tier-6, wo |
| taking-over-your-settings/settings-on-both-sides | PoE 1 | PASS | 12.4 | 21 of 21 |  |
| taking-over-your-settings/both-sides-shown | PoE 1 | NOT REACHED | 17.2 | 0 of 0 | trade searches didn't open |
| old-settings-files | PoE 1 | PASS | 11.9 | 4 of 4 |  |
| first-setup | PoE 1 | FAIL | 31.7 | 8 of 10 | it is written down that setup was done, and for which game (and 1 more) |
| taking-over-your-settings | PoE 2 | FAIL | 26.8 | 26 of 27 | a price check works with them |
| taking-over-your-settings/your-own-checks | PoE 2 | NOT REACHED | 10.2 | 0 of 0 | no price check window for the ring: row-grip, leagues-retry, leagues-browser, bar, league, pin, look, close, edge-right, edge-bottom, corner |
| taking-over-your-settings/added-later | PoE 2 | NOT REACHED | 10.2 | 0 of 0 | no price check window for the ring: row-grip, leagues-retry, leagues-browser, bar, league, pin, look, close, edge-right, edge-bottom, corner |
| taking-over-your-settings/settings-on-both-sides | PoE 2 | FAIL | 12.5 | 18 of 21 | builds1: both.xml, today.xml (and 2 more) |
| taking-over-your-settings/both-sides-shown | PoE 2 | NOT REACHED | 17.1 | 0 of 0 | trade searches didn't open |
| old-settings-files | PoE 2 | PASS | 11.9 | 4 of 4 |  |
| first-setup | PoE 2 | FAIL | 31.7 | 8 of 10 | it is written down that setup was done, and for which game (and 1 more) |

## first-setup, PoE 1

- it is written down that setup was done, and for which game: {"wizardShown":true,"autoUpdate":true,"updateWhilePlaying":false,"crashPrompt":true,"experimental":false,"stashReader":true,"stashReaderChosen":false,"stashSignedIn":false,"poe2StashSync":false,"poe2StashExclude":["nonunique"],"poe2StashExcludeChosen":false,"gpuDrawing":false,"gpuDrawingChosen":false,"alwaysAdmin":false,"game":"poe1","gameChosen":true,"lastGame":"poe1"}
- its window goes

```
  30.68  did key 
  30.68  did front true
  30.74  did move 
  30.74  did up 
  30.74  did up 
  30.74  did up 
  30.74  did front true
  30.75    app: hotkey Shift + Space
  30.75    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1280,1325,22,40]]],"words":[]}
  30.76    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1269,1325,22,40]]],"words":[]}
  30.78  did key 
  30.78  did front false
  31.09  did front false
  31.09    app: overlay where {"areas":[],"words":[]}
  31.09    app: tools: none open, the browser window rests
  31.13  did key 
  31.13  did front true
  31.19  did move 
  31.19  did got click
  31.19  did front true
```

## taking-over-your-settings, PoE 2

- a price check works with them: row-grip, leagues-retry, leagues-browser, bar, league, pin, look, close, edge-right, edge-bottom, corner

![](pictures/taking-over-your-settings-poe2-1.png)

```
   3.10    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-390",[11,578,79,79]],["tool-392",[11,694,79,79]],["grip",[11,780,79,33]],["row-grip",[1217,1325,37,70]]],"words":[]}
   3.10    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-390",[11,578,79,79]],["tool-392",[11,694,79,79]],["grip",[11,780,79,33]],["row-grip",[1172,1325,37,70]]],"words":[]}
   3.10    app: dock where {"areas":[["icon whats-new",[1223,1325,75,75]],["icon loot-filter",[1312,1325,75,75]]],"words":[]}
   3.10    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\import-first-poe2-9-user-23\Documents\My Games\Path of Exile 2
   3.11  did key 
   3.11  did front false
   3.42  did front false
   3.42    app: window kept up by: the ready note, dock
   3.42    app: window kept up by: dock
   3.42    app: dock over the game: whats-new
   3.43    app: overlay where {"areas":[["row-grip",[1172,1325,37,70]]],"words":[]}
   3.43    app: tools: the browser window goes, the overlay is away or a check is up
   3.44    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\import-first-poe2-9-user-23\Documents\My Games\Path of Exile 2
   3.46    app: overlay where {"areas":[["row-grip",[1217,1325,37,70]]],"words":[]}
   3.46    app: dock where {"areas":[["icon whats-new",[1268,1325,75,75]]],"words":[]}
   3.46  did key 
   3.46  did front true
   3.53  did move 
   3.53  did got 
   3.53  did front true
```

## taking-over-your-settings/settings-on-both-sides, PoE 2

- builds1: both.xml, today.xml: ["two.xml","today2.xml"]
- builds2: two.xml, today2.xml
- the notes of the newer builds too

![](pictures/taking-over-your-settings/settings-on-both-sides-poe2-1.png)

![](pictures/taking-over-your-settings/settings-on-both-sides-poe2-2.png)

![](pictures/taking-over-your-settings/settings-on-both-sides-poe2-3.png)

```
   4.49  did up 
   4.49  did up 
   4.49  did up 
   4.49  did front true
   4.50    app: window kept up by: the open overlay
   4.50    app: dock over the game: put away
   4.50    app: hotkey Shift + Space
   4.50    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
   4.53  did key 
   4.53  did front false
   4.84  did front false
   4.84    app: window kept up by: dock
   4.84    app: dock over the game: whats-new
   4.84    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   4.84    app: tools: none open, the browser window rests
   4.88  did key 
   4.88  did front true
   4.95  did move 
   4.95  did got 
   4.95  did front true
```

## first-setup, PoE 2

- it is written down that setup was done, and for which game: {"wizardShown":true,"autoUpdate":true,"updateWhilePlaying":false,"crashPrompt":true,"experimental":false,"stashReader":true,"stashReaderChosen":false,"stashSignedIn":false,"poe2StashSync":false,"poe2StashExclude":["nonunique"],"poe2StashExcludeChosen":false,"gpuDrawing":false,"gpuDrawingChosen":false,"alwaysAdmin":false,"game":"poe2","gameChosen":true,"lastGame":"poe2"}
- its window goes

```
  30.67  did key 
  30.67  did front true
  30.73  did move 
  30.73  did up 
  30.73  did up 
  30.73  did up 
  30.73  did front true
  30.74    app: hotkey Shift + Space
  30.74    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1280,1325,22,40]]],"words":[]}
  30.75    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1269,1325,22,40]]],"words":[]}
  30.77  did key 
  30.77  did front false
  31.08  did front false
  31.08    app: overlay where {"areas":[],"words":[]}
  31.09    app: tools: none open, the browser window rests
  31.12  did key 
  31.12  did front true
  31.18  did move 
  31.18  did got click
  31.18  did front true
```

## Pictures not taken

A picture holds only the stand-in game, so there is none while something else is in front or over it.

- old-settings-files, PoE 1: import-old-poe1-7-too-old.png: a window of explorer.exe lies over the stand-in
- first-setup, PoE 1: import-setup-poe1-8-setup.png: a window of explorer.exe lies over the stand-in
- first-setup, PoE 1: import-setup-poe1-8-setup-end.png: a window of explorer.exe lies over the stand-in
- first-setup, PoE 1: first-setup-poe1-1.png: a window of explorer.exe lies over the stand-in
- first-setup, PoE 1: first-setup-poe1-1.png: a window of explorer.exe lies over the stand-in
- old-settings-files, PoE 2: import-old-poe2-14-too-old.png: a window of explorer.exe lies over the stand-in
- first-setup, PoE 2: import-setup-poe2-15-setup.png: a window of explorer.exe lies over the stand-in
- first-setup, PoE 2: import-setup-poe2-15-setup-end.png: a window of explorer.exe lies over the stand-in
- first-setup, PoE 2: first-setup-poe2-1.png: a window of explorer.exe lies over the stand-in
- first-setup, PoE 2: first-setup-poe2-1.png: a window of explorer.exe lies over the stand-in

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- taking-over-your-settings: That a login isn't lost: none comes along, on purpose. The folders are made up.
- taking-over-your-settings/your-own-checks: That today's app names the search the same: the made-up list has the name native gives it, which goldens compare. What the graph says is in the picture.
- taking-over-your-settings/settings-on-both-sides: The login's files are made up: that a real one still counts is seen at the real start. The folder that Old settings opens isn't opened.
- taking-over-your-settings/both-sides-shown: It opens no search.
- first-setup: The league list and the log of the game: there is no internet, and no game installed.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
