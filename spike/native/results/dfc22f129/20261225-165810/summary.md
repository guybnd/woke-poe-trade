# Test of the native app, 2026-12-25 05:58 UTC

Build 2307990d8323, screen 2560x1440 at 150 %. 16 PASS, 5 FAIL, 2 NOT REACHED.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14.1 | 21 of 21 |  |
| path-of-building-files | PoE 1 | PASS | 7.3 | 8 of 8 |  |
| builds-window | PoE 1 | FAIL | 30.9 | 7 of 10 | Trades has its contents (and 2 more) |
| builds-tree | PoE 1 | FAIL | 16.2 | 3 of 5 | something is drawn (and 1 more) |
| builds-icon | PoE 1 | PASS | 11.7 | 11 of 11 |  |
| ctrl-space-search | PoE 1 | PASS | 5.1 | 10 of 10 |  |
| ctrl-space-search/keys | PoE 1 | FAIL | 7.8 | 8 of 9 | and the keyboard is still in the box |
| ctrl-space-search/answers | PoE 1 | PASS | 4.8 | 2 of 2 |  |
| ctrl-space-search/over | PoE 1 | PASS | 5.4 | 5 of 5 |  |
| ctrl-space-search/recent | PoE 1 | NOT REACHED | 9.6 | 3 of 3 | a click put "Headhunter" in the box |
| ctrl-space-search/quick | PoE 1 | PASS | 10.5 | 1 of 1 |  |
| ctrl-space-search/setting | PoE 1 | PASS | 4.3 | 3 of 3 |  |
| path-of-building-files | PoE 2 | PASS | 7.3 | 8 of 8 |  |
| builds-window | PoE 2 | FAIL | 30.7 | 7 of 10 | Trades has its contents (and 2 more) |
| builds-tree | PoE 2 | PASS | 12.2 | 5 of 5 |  |
| builds-icon | PoE 2 | PASS | 8.2 | 9 of 9 |  |
| ctrl-space-search | PoE 2 | PASS | 5.1 | 10 of 10 |  |
| ctrl-space-search/keys | PoE 2 | FAIL | 7.8 | 8 of 9 | and the keyboard is still in the box |
| ctrl-space-search/answers | PoE 2 | PASS | 4.7 | 2 of 2 |  |
| ctrl-space-search/over | PoE 2 | PASS | 5.3 | 5 of 5 |  |
| ctrl-space-search/recent | PoE 2 | NOT REACHED | 9.6 | 3 of 3 | a click put "Andvarius" in the box |
| ctrl-space-search/quick | PoE 2 | PASS | 10.5 | 1 of 1 |  |
| ctrl-space-search/setting | PoE 2 | PASS | 4.2 | 3 of 3 |  |

## builds-window, PoE 1

- Trades has its contents: icon whats-new, icon pob-builds, layout, all-tools, tool-2, tool-3, tool-18, grip, row-grip, woke-pob-builds, box Filter by name, class, skill, folder…, list, saved-rows, saved-1, name, pin, rename, remove, use, saved-2, used, beside, detail, build-name, detail-close, use-build, open-pob, open-tree, more, build-tabs, tab-Leveling, tab-Gear, tab-Filter, tab-Notes, tab-Trades, detail-body, title, window-keys, import, sort, reload, settings, small, close
- your note is saved
- and the note is still saved

![](pictures/builds-window-poe1-1.webp)

![](pictures/builds-window-poe1-2.webp)

![](pictures/builds-window-poe1-3.webp)

```
   4.89  did front true
   4.90    app: window kept up by: the open overlay
   4.90    app: dock over the game: put away
   4.90    app: hotkey Shift + Space
   4.90    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
   4.93  did key 
   4.93  did front false
   4.94    app: the overlay is open, the mouse is on it
   5.24  did front false
   5.24    app: the overlay is shut by overlay.rs:2111
   5.24    app: window kept up by: dock
   5.24    app: dock over the game: whats-new, pob-builds
   5.25    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   5.25    app: tools: none open, the browser window rests
   5.25    app: another one in front: in front is the game (0x680086a), the overlay is shut
   5.28  did key 
   5.28  did front true
   5.34  did move 
   5.34  did got 
   5.34  did front true
```

## builds-tree, PoE 1

- something is drawn: the map is dark
- Totals lists what it gives: icon whats-new, layout, all-tools, tool-2, tool-3, tool-18, grip, row-grip, woke-pob-builds, box Filter by name, class, skill, folder…, list, saved-rows, saved-1, name, pin, rename, remove, use, saved-2, beside, detail, build-name, preview, detail-close, use-build, open-pob, open-tree, more, build-tabs, tab-Leveling, tab-Gear, tab-Filter, tab-Notes, tab-Trades, detail-body, your-level, gem-view, 0, 1, links, on-item, skill-0, support-0, support-1, skill-1, tree, tree-fit, tree-web, tree-close, tree-pick-0, tree-points, totals, tree-tip, tree-tip-close, tree-map, tree-side, box Find a stat or passive, tree-totals, title, window-keys

![](pictures/builds-tree-poe1-1.webp)

![](pictures/builds-tree-poe1-2.webp)

```
  15.24  did front true
  15.25    app: window kept up by: the open overlay
  15.25    app: dock over the game: put away
  15.25    app: hotkey Shift + Space
  15.25    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
  15.28  did key 
  15.28  did front false
  15.29    app: the overlay is open, the mouse is on it
  15.59  did front false
  15.59    app: the overlay is shut by overlay.rs:2111
  15.59    app: window kept up by: dock
  15.59    app: dock over the game: whats-new
  15.59    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
  15.59    app: tools: none open, the browser window rests
  15.60    app: another one in front: in front is the game (0x4e8090e), the overlay is shut
  15.63  did key 
  15.63  did front true
  15.69  did move 
  15.69  did got 
  15.69  did front true
```

## ctrl-space-search/keys, PoE 1

- and the keyboard is still in the box: sorb

![](pictures/ctrl-space-search/keys-poe1-1.webp)

```
   6.86    app: window kept up by: the open overlay
   6.86    app: dock over the game: put away
   6.86    app: hotkey Shift + Space
   6.86    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
   6.89  did key 
   6.89  did front false
   6.91    app: the overlay is open, the mouse is on it
   7.20  did front false
   7.20    app: the overlay is shut by overlay.rs:2111
   7.20    app: window kept up by: dock
   7.20    app: dock over the game: whats-new
   7.21    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   7.21    app: tools: none open, the browser window rests
   7.22    app: another one in front: in front is the game (0x6da085c), the overlay is shut
   7.24  did key 
   7.24  did front true
   7.30  did move 
   7.30  did got 
   7.30  did front true
```

## builds-window, PoE 2

- Trades has its contents: icon whats-new, icon pob-builds, layout, all-tools, tool-2, tool-3, tool-18, grip, row-grip, woke-pob-builds, box Filter by name, class, skill, folder…, list, saved-rows, saved-3, name, pin, rename, remove, use, saved-4, used, saved-1, saved-2, beside, detail, build-name, detail-close, use-build, open-pob, open-tree, more, build-tabs, tab-Leveling, tab-Gear, tab-Filter, tab-Notes, tab-Trades, tab-Character, detail-body, old-tree, stats, title, window-keys, import, sort, reload, settings, small, close
- your note is saved
- and the note is still saved

![](pictures/builds-window-poe2-1.webp)

![](pictures/builds-window-poe2-2.webp)

![](pictures/builds-window-poe2-3.webp)

```
   4.90  did front true
   4.91    app: window kept up by: the open overlay
   4.91    app: dock over the game: put away
   4.91    app: hotkey Shift + Space
   4.92    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
   4.94  did key 
   4.94  did front false
   4.96    app: the overlay is open, the mouse is on it
   5.25  did front false
   5.25    app: the overlay is shut by overlay.rs:2111
   5.25    app: window kept up by: dock
   5.25    app: dock over the game: whats-new, pob-builds
   5.25    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   5.25    app: tools: none open, the browser window rests
   5.26    app: another one in front: in front is the game (0x6ec03a8), the overlay is shut
   5.29  did key 
   5.29  did front true
   5.35  did move 
   5.35  did got 
   5.35  did front true
```

## ctrl-space-search/keys, PoE 2

- and the keyboard is still in the box: sorb

![](pictures/ctrl-space-search/keys-poe2-1.webp)

```
   6.82  did front true
   6.83    app: window kept up by: the open overlay
   6.83    app: dock over the game: put away
   6.83    app: hotkey Shift + Space
   6.83    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
   6.86  did key 
   6.86  did front false
   6.87    app: the overlay is open, the mouse is on it
   7.17  did front false
   7.17    app: the overlay is shut by overlay.rs:2111
   7.17    app: window kept up by: dock
   7.17    app: dock over the game: whats-new
   7.17    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   7.17    app: tools: none open, the browser window rests
   7.19    app: another one in front: in front is the game (0x64906d2), the overlay is shut
   7.21  did key 
   7.21  did front true
   7.27  did move 
   7.27  did got 
   7.27  did front true
```

## ctrl-space-search/recent, PoE 1: not reached

```
   1.14    app: asked: www.pathofexile.com/api/leagues?type=main&realm=pc
   1.58  did front true
   2.29  did front true
   2.42  did front true
   2.42    app: search: first drawn after 0.9 ms
   2.43    app: window kept up by: the open overlay
   2.43    app: dock over the game: put away
   2.43    app: hotkey Ctrl + Space
   2.44    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["search-box",[568,231,1424,1035]],["find",[583,232,1394,61]],["words",[628,247,1206,30]],["box Item, tool or setting. Try: 2 div + 30c",[628,247,1206,30]],["help",[1845,249,27,27]],["groups",[1883,249,27,27]],["corrupted",[1922,247,38,30]],["row q:Headhunter",[583,334,474,48]],["save Headhunter",[990,350,15,15]],["remove Headhunter",[1016,350,15,15]],["row p:UniqueArmour\u0000Headhunter",[583,388,474,48]],["save Headhunter",[990,404,15,15]],["remove Headhunter",[1016,404,15,15]],["row l:example:mageblood",[583,482,474,48]]
   2.46  did key 
   2.56  did click 
   2.56    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["search-box",[568,231,1424,1035]],["find",[583,232,1394,61]],["words",[628,247,1206,30]],["box Item, tool or setting. Try: 2 div + 30c",[628,247,1206,30]],["help",[1845,249,27,27]],["groups",[1883,249,27,27]],["corrupted",[1922,247,38,30]],["row q:Headhunter",[583,334,474,48]],["save Headhunter",[990,350,15,15]],["remove Headhunter",[1016,350,15,15]],["row p:UniqueArmour\u0000Headhunter",[583,388,474,48]],["save Headhunter",[990,404,15,15]],["remove Headhunter",[1016,404,15,15]],["row l:example:mageblood",[583,482,474,48]]
   2.63    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["search-box",[568,231,1424,1035]],["find",[583,232,1394,61]],["words",[628,247,1206,30]],["box Item, tool or setting. Try: 2 div + 30c",[628,247,1206,30]],["help",[1845,249,27,27]],["groups",[1883,249,27,27]],["corrupted",[1922,247,38,30]],["chip All",[600,300,61,26]],["chip Prices",[668,300,83,26]],["chip Items",[758,300,78,26]],["chip Facts",[843,300,76,26]],["chip Web",[926,300,68,26]],["count-0",[1019,347,22,22]],["row p:UniqueArmour\u0000Headhunter",[583,373,474,48]],["count-1",[1019,441,22,22]],["row i:UNIQUE:Replica
   2.64    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["search-box",[568,231,1424,1035]],["find",[583,232,1394,61]],["words",[628,247,1206,30]],["box Item, tool or setting. Try: 2 div + 30c",[628,247,1206,30]],["help",[1845,249,27,27]],["groups",[1883,249,27,27]],["corrupted",[1922,247,38,30]],["chip All",[600,300,61,26]],["chip Prices",[668,300,83,26]],["chip Items",[758,300,78,26]],["chip Facts",[843,300,76,26]],["chip Web",[926,300,68,26]],["count-0",[1019,347,22,22]],["row p:UniqueArmour\u0000Headhunter",[583,373,474,48]],["count-1",[1019,441,22,22]],["row i:UNIQUE:Replica
   2.64    app: tools: none open, the browser window rests
   2.65    app: filters where …\data\ctrl-space-poe1-10-16\user\Documents\My Games\Path of Exile
```

## ctrl-space-search/recent, PoE 2: not reached

```
   1.38    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Forbidden%20Rites&type=Waystones
   1.38    app: asked: poe.ninja/poe2/api/economy/stash/current/item/overview?league=Forbidden%20Rites&type=UniqueTablets
   1.38    app: asked: poe.ninja/poe2/api/economy/stash/current/item/overview?league=Forbidden%20Rites&type=UniqueCharms
   1.58  did front true
   2.29  did front true
   2.42  did front true
   2.42    app: search: first drawn after 0.8 ms
   2.44    app: window kept up by: the open overlay
   2.44    app: dock over the game: put away
   2.44    app: hotkey Ctrl + Space
   2.44    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["search-box",[568,231,1424,1035]],["find",[583,232,1394,61]],["words",[628,247,1257,30]],["box Item, tool or setting. Try: headhunter",[628,247,1257,30]],["help",[1896,249,27,27]],["groups",[1934,249,27,27]],["foot",[583,1210,1394,41]],["prices",[1684,1219,277,23]]],"words":[["",[628,247,1257,30]]]}
   2.46    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["search-box",[568,231,1424,1035]],["find",[583,232,1394,61]],["words",[628,247,1257,30]],["box Item, tool or setting. Try: headhunter",[628,247,1257,30]],["help",[1896,249,27,27]],["groups",[1934,249,27,27]],["row q:Andvarius",[583,334,474,48]],["save Andvarius",[990,350,15,15]],["remove Andvarius",[1016,350,15,15]],["row l:poe2:UNIQUE:Andvarius",[583,388,474,48]],["save Andvarius",[990,404,15,15]],["remove Andvarius",[1016,404,15,15]],["row l:example:headhunter",[583,482,474,48]],["row l:example:1 div in ex",[583,536,474,
   2.46  did key 
   2.57  did click 
   2.57    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["search-box",[568,231,1424,1035]],["find",[583,232,1394,61]],["words",[628,247,1257,30]],["box Item, tool or setting. Try: headhunter",[628,247,1257,30]],["help",[1896,249,27,27]],["groups",[1934,249,27,27]],["row q:Andvarius",[583,334,474,48]],["save Andvarius",[990,350,15,15]],["remove Andvarius",[1016,350,15,15]],["row l:poe2:UNIQUE:Andvarius",[583,388,474,48]],["save Andvarius",[990,404,15,15]],["remove Andvarius",[1016,404,15,15]],["row l:example:headhunter",[583,482,474,48]],["row l:example:1 div in ex",[583,536,474,
   2.62    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["search-box",[568,231,1424,1035]],["find",[583,232,1394,61]],["words",[628,247,1257,30]],["box Item, tool or setting. Try: headhunter",[628,247,1257,30]],["help",[1896,249,27,27]],["groups",[1934,249,27,27]],["chip All",[600,300,61,26]],["chip Items",[668,300,78,26]],["chip Web",[753,300,68,26]],["count-0",[1019,347,22,22]],["row l:poe2:UNIQUE:Andvarius",[583,373,474,48]],["count-1",[1019,441,22,22]],["row l:web:poe2wiki",[583,467,474,48]],["row l:web:poe2db",[583,521,474,48]],["title",[1080,349,875,32]],["line-0",[1080,39
   2.64    app: tools: none open, the browser window rests
   2.65    app: filters where …\data\ctrl-space-poe2-21-27\user\Documents\My Games\Path of Exile 2
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- path-of-building-files: Path of Building itself: opening a build in it is by hand.
- builds-window: That gear, gems and levels are right: the tests hold them against today's app.
- builds-tree: That every passive is in its place: the tests do, and the picture is for a person.
- builds-icon: The marks themselves: those are in build-on-the-tree.
- ctrl-space-search/answers: That every answer is right: the devbox compares those with today's.
- ctrl-space-search/quick: Today's app, for which there is no such line.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
