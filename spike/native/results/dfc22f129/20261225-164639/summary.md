# Test of the native app, 2026-12-25 05:46 UTC

Build 2307990d8323, screen 2560x1440 at 150 %. 17 PASS, 2 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14.3 | 21 of 21 |  |
| kept-tooltips/toolbar | PoE 1 | PASS | 14.6 | 7 of 7 |  |
| trade-searches-window | PoE 1 | FAIL | 14.4 | 6 of 9 | a click in the page reaches it (and 2 more) |
| alert-live-search | PoE 1 | PASS | 28 | 12 of 12 |  |
| campaign-step-keys | PoE 1 | PASS | 14.2 | 5 of 5 |  |
| run-timer-window | PoE 1 | PASS | 17.1 | 15 of 15 |  |
| campaign-off-and-on | PoE 1 | PASS | 17.6 | 8 of 8 |  |
| campaign-added | PoE 1 | PASS | 19.5 | 7 of 7 |  |
| campaign-wrong-log | PoE 1 | PASS | 92.5 | 5 of 5 |  |
| map-check-card | PoE 1 | PASS | 6.5 | 12 of 12 |  |
| kept-tooltips/toolbar | PoE 2 | PASS | 14.4 | 7 of 7 |  |
| trade-searches-window | PoE 2 | FAIL | 14.4 | 6 of 9 | a click in the page reaches it (and 2 more) |
| alert-live-search | PoE 2 | PASS | 27.9 | 12 of 12 |  |
| campaign-step-keys | PoE 2 | PASS | 14.3 | 5 of 5 |  |
| run-timer-window | PoE 2 | PASS | 17.1 | 15 of 15 |  |
| campaign-off-and-on | PoE 2 | PASS | 17.6 | 8 of 8 |  |
| campaign-added | PoE 2 | PASS | 19.5 | 7 of 7 |  |
| campaign-wrong-log | PoE 2 | PASS | 92.6 | 5 of 5 |  |
| map-check-card | PoE 2 | PASS | 6.5 | 12 of 12 |  |

## trade-searches-window, PoE 1

- a click in the page reaches it: ["up"]
- typing there reaches the page: []
- and not the filter: nothing

![](pictures/trade-searches-window-poe1-1.webp)

![](pictures/trade-searches-window-poe1-2.webp)

![](pictures/trade-searches-window-poe1-3.webp)

```
   7.77    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["search-box",[568,231,1424,1035]],["find",[583,232,1394,61]],["words",[628,247,1206,30]],["box Item, tool or setting. Try: keys",[628,247,1206,30]],["help",[1845,249,27,27]],["groups",[1883,249,27,27]],["corrupted",[1922,247,38,30]],["chip All",[600,300,71,26]],["chip Prices",[678,300,83,26]],["chip Items",[768,300,78,26]],["chip Settings",[853,300,99,26]],["chip Web",[959,300,68,26]],["count-0",[1019,347,22,22]],["row p:Scarab\u0000Bestiary Scarab of the Herd",[583,373,474,48]],["row p:IncursionTemple\u0000Breach Containm
   7.77    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["search-box",[568,231,1424,1035]],["find",[583,232,1394,61]],["words",[628,247,1206,30]],["box Item, tool or setting. Try: keys",[628,247,1206,30]],["help",[1845,249,27,27]],["groups",[1883,249,27,27]],["corrupted",[1922,247,38,30]],["chip All",[600,300,71,26]],["chip Prices",[678,300,83,26]],["chip Items",[768,300,78,26]],["chip Settings",[853,300,99,26]],["chip Web",[959,300,68,26]],["count-0",[1019,347,22,22]],["row p:Scarab\u0000Bestiary Scarab of the Herd",[583,373,474,48]],["row p:IncursionTemple\u0000Breach Containm
   7.79    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["search-box",[568,231,1424,1035]],["find",[583,232,1394,61]],["words",[628,247,1206,30]],["box Item, tool or setting. Try: keys",[628,247,1206,30]],["help",[1845,249,27,27]],["groups",[1883,249,27,27]],["corrupted",[1922,247,38,30]],["chip All",[600,300,71,26]],["chip Items",[678,300,78,26]],["chip Facts",[763,300,76,26]],["chip Web",[846,300,68,26]],["count-0",[1019,347,22,22]],["row i:UNIQUE:Belly of the Beast",[583,373,474,48]],["row i:UNIQUE:Belt of the Deceiver",[583,427,474,48]],["row i:UNIQUE:Beltimber Blade",[583,4
   7.80    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["search-box",[568,231,1424,1035]],["find",[583,232,1394,61]],["words",[628,247,1206,30]],["box Item, tool or setting. Try: keys",[628,247,1206,30]],["help",[1845,249,27,27]],["groups",[1883,249,27,27]],["corrupted",[1922,247,38,30]],["chip All",[600,300,71,26]],["chip Items",[678,300,78,26]],["chip Facts",[763,300,76,26]],["chip Web",[846,300,68,26]],["count-0",[1019,347,22,22]],["row i:UNIQUE:Belly of the Beast",[583,373,474,48]],["row i:UNIQUE:Belt of the Deceiver",[583,427,474,48]],["row i:UNIQUE:Beltimber Blade",[583,4
   7.80    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["search-box",[568,231,1424,1035]],["find",[583,232,1394,61]],["words",[628,247,1206,30]],["box Item, tool or setting. Try: keys",[628,247,1206,30]],["help",[1845,249,27,27]],["groups",[1883,249,27,27]],["corrupted",[1922,247,38,30]],["chip All",[600,300,71,26]],["chip Items",[678,300,78,26]],["chip Facts",[763,300,76,26]],["chip Web",[846,300,68,26]],["count-0",[1019,347,22,22]],["row i:UNIQUE:Belly of the Beast",[583,373,474,48]],["row i:UNIQUE:Belt of the Deceiver",[583,427,474,48]],["row i:UNIQUE:Beltimber Blade",[583,4
   7.83  did type 
   7.84    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["search-box",[568,231,1424,1035]],["find",[583,232,1394,61]],["words",[628,247,1206,30]],["box Item, tool or setting. Try: keys",[628,247,1206,30]],["help",[1845,249,27,27]],["groups",[1883,249,27,27]],["corrupted",[1922,247,38,30]],["chip All",[600,300,71,26]],["chip Prices",[678,300,93,26]],["chip Items",[778,300,78,26]],["chip Facts",[863,300,76,26]],["chip Web",[946,300,68,26]],["count-0",[1009,372,32,22]],["row p:UniqueAccessory\u0000Mageblood",[583,398,474,48]],["row p:UniqueArmour\u0000Headhunter",[583,452,474,48]],
  10.91  ## picture taken
  10.97  ## picture taken
```

## trade-searches-window, PoE 2

- a click in the page reaches it: ["up"]
- typing there reaches the page: []
- and not the filter: nothing

![](pictures/trade-searches-window-poe2-1.webp)

![](pictures/trade-searches-window-poe2-2.webp)

![](pictures/trade-searches-window-poe2-3.webp)

```
  10.90  ## picture taken
  10.96  ## picture taken
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- kept-tooltips/toolbar: The word's own card (Alt + click): it's tried, and in the pictures, only where the drop has a word that has one.
- trade-searches-window: The trade site itself: the page is one of this PC. A real search stays for a player's own session.
- alert-live-search: Its results are a page of this PC. The real trade site is never asked.
- campaign-step-keys: With the card held by its own key: that is in tool-hotkeys.
- run-timer-window: That the times are right: the tests hold them against today's app. The runs in it are made up.
- campaign-wrong-log: Finding the log by itself with no path set: that needs the real game.
- map-check-card: What a map of every kind says: the tests hold the verdicts against today's app.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
