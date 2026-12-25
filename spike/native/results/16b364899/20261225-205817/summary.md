# Test of the native app, 2026-12-25 09:58 UTC

Build c19c0df21900, screen 2560x1440 at 150 %. 3 PASS, 2 NOT REACHED.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14.3 | 21 of 21 |  |
| hand-check-beside-site | PoE 1 | NOT REACHED | 10 | 1 of 1 | no "all-tools" in "overlay where": row-grip, scroll, filters, name, corrupted, rarity, uncatalysed, num-6, word, swap, less, box , more, Pseudo, Base item, all, fold, details, Base, Any, Near, Top, By value, hidden, empty-7, row-5, tier-5, text, worth-5, min-5, box min, max-5, box max, any-value-5,  |
| hand-quick-keys | PoE 1 | PASS | 11.6 | 6 of 6 |  |
| hand-check-beside-site | PoE 2 | NOT REACHED | 10 | 1 of 1 | no "all-tools" in "overlay where": row-grip, scroll, filters, name, corrupted, rarity, num-6, word, swap, less, box , more, num-11, word, less, box , more, all, fold, details, hidden, row-7, tier-7, words-7, empty-8, row-5, tier-5, text, min-5, box min, max-5, box max, any-value-5, slider-5, Any, Ne |
| hand-quick-keys | PoE 2 | PASS | 11.6 | 6 of 6 |  |

## hand-check-beside-site, PoE 1: not reached

```
   4.19    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]],["scroll",[904,61,689,805]],["filters",[928,79,641,712]],["name",[928,79,87,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["uncatalysed",[1191,141,153,34]],["num-6",[1403,80,165,34]],["word",[1415,81,56,32]],["swap",[1472,90,20,13]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["Pseudo",[930,200,100,33]],["Base item",[1031,200,120,33]],["all",[1164,200,53,31]],["fold",[1229,198,81,36]],["details",[1322,200,137,31]],["Base",[983,242,75,33]],["Any",[1058,242,71,33]],["Near",[11
   4.29    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]],["scroll",[904,61,689,805]],["filters",[928,79,641,712]],["name",[928,79,87,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["uncatalysed",[1191,141,153,34]],["num-6",[1403,80,165,34]],["word",[1415,81,56,32]],["swap",[1472,90,20,13]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["Pseudo",[930,200,100,33]],["Base item",[1031,200,120,33]],["all",[1164,200,53,31]],["fold",[1229,198,81,36]],["details",[1322,200,137,31]],["Base",[983,242,75,33]],["Any",[1058,242,71,33]],["Near",[11
   4.29    app: the overlay is left by overlay.rs:1469
   4.30    app: another one in front: in front is the game (0x9160462), the overlay is shut
   4.30    app: window kept up by: a price check, dock
   4.30    app: dock over the game: whats-new, net-worth
   4.33  did key 
   4.33    app: overlay where {"areas":[["scroll",[904,61,689,805]],["filters",[928,79,641,712]],["name",[928,79,87,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["uncatalysed",[1191,141,153,34]],["num-6",[1403,80,165,34]],["word",[1415,81,56,32]],["swap",[1472,90,20,13]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["Pseudo",[930,200,100,33]],["Base item",[1031,200,120,33]],["all",[1164,200,53,31]],["fold",[1229,198,81,36]],["details",[1322,200,137,31]],["Base",[983,242,75,33]],["Any",[1058,242,71,33]],["Near",[1130,242,81,33]],["Top",[1212,242
   5.04  did front true
   5.04    app: hotkey Shift + Space
   5.05    app: keys that nobody held any more counted as down, put right: 0x1b
   5.05    app: window kept up by: a price check, the open overlay
   5.05    app: dock over the game: put away
   5.05    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]],["scroll",[904,61,689,805]],["filters",[928,79,641,712]],["name",[928,79,87,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["uncatalysed",[1191,141,153,34]],["num-6",[1403,80,165,34]],["word",[1415,81,56,32]],["swap",[1472,90,20,13]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["Pseudo",[930,200,100,33]],["Base item",[1031,200,120,33]],["all",[1164,200,53,31]],["fold",[1229,198,81,36]],["details",[1322,200,137,31]],["Base",[983,242,75,33]],["Any",[1058,242,71,33]],["Near",[11
   5.08  did key 
   5.08  did front false
   5.10    app: the overlay is open, the mouse is on it
   5.57    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]],["scroll",[904,61,689,805]],["filters",[928,79,641,712]],["name",[928,79,87,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["uncatalysed",[1191,141,153,34]],["num-6",[1403,80,165,34]],["word",[1415,81,56,32]],["swap",[1472,90,20,13]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["Pseudo",[930,200,100,33]],["Base item",[1031,200,120,33]],["all",[1164,200,53,31]],["fold",[1229,198,81,36]],["details",[1322,200,137,31]],["Base",[983,242,75,33]],["Any",[1058,242,71,33]],["Near",[11
   5.58  did front false
   5.71  did front false
```

## hand-check-beside-site, PoE 2: not reached

```
   4.17    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]],["scroll",[904,61,689,721]],["filters",[928,79,641,628]],["name",[928,79,87,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["num-6",[1403,80,165,34]],["word",[1415,81,56,32]],["swap",[1472,90,20,13]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["num-11",[1403,125,165,34]],["word",[1415,126,71,32]],["less",[1494,126,18,32]],["box ",[1513,126,33,31]],["more",[1547,126,18,32]],["all",[928,203,53,31]],["fold",[993,200,144,36]],["details",[1149,203,137,31]],["hidden",[1480,203,89,
   4.29    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]],["scroll",[904,61,689,721]],["filters",[928,79,641,628]],["name",[928,79,87,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["num-6",[1403,80,165,34]],["word",[1415,81,56,32]],["swap",[1472,90,20,13]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["num-11",[1403,125,165,34]],["word",[1415,126,71,32]],["less",[1494,126,18,32]],["box ",[1513,126,33,31]],["more",[1547,126,18,32]],["all",[928,203,53,31]],["fold",[993,200,144,36]],["details",[1149,203,137,31]],["hidden",[1480,203,89,
   4.29    app: the overlay is left by overlay.rs:1469
   4.30    app: another one in front: in front is the game (0x77400cc), the overlay is shut
   4.30    app: window kept up by: a price check, dock
   4.30    app: dock over the game: whats-new, net-worth
   4.32    app: overlay where {"areas":[["scroll",[904,61,689,721]],["filters",[928,79,641,628]],["name",[928,79,87,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["num-6",[1403,80,165,34]],["word",[1415,81,56,32]],["swap",[1472,90,20,13]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["num-11",[1403,125,165,34]],["word",[1415,126,71,32]],["less",[1494,126,18,32]],["box ",[1513,126,33,31]],["more",[1547,126,18,32]],["all",[928,203,53,31]],["fold",[993,200,144,36]],["details",[1149,203,137,31]],["hidden",[1480,203,89,31]],["row-7",[929,259,639,38]]
   4.33  did key 
   5.03  did front true
   5.03    app: hotkey Shift + Space
   5.04    app: keys that nobody held any more counted as down, put right: 0x1b
   5.04    app: window kept up by: a price check, the open overlay
   5.04    app: dock over the game: put away
   5.04    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]],["scroll",[904,61,689,721]],["filters",[928,79,641,628]],["name",[928,79,87,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["num-6",[1403,80,165,34]],["word",[1415,81,56,32]],["swap",[1472,90,20,13]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["num-11",[1403,125,165,34]],["word",[1415,126,71,32]],["less",[1494,126,18,32]],["box ",[1513,126,33,31]],["more",[1547,126,18,32]],["all",[928,203,53,31]],["fold",[993,200,144,36]],["details",[1149,203,137,31]],["hidden",[1480,203,89,
   5.07  did key 
   5.07  did front false
   5.09    app: the overlay is open, the mouse is on it
   5.55    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]],["scroll",[904,61,689,721]],["filters",[928,79,641,628]],["name",[928,79,87,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["num-6",[1403,80,165,34]],["word",[1415,81,56,32]],["swap",[1472,90,20,13]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["num-11",[1403,125,165,34]],["word",[1415,126,71,32]],["less",[1494,126,18,32]],["box ",[1513,126,33,31]],["more",[1547,126,18,32]],["all",[928,203,53,31]],["fold",[993,200,144,36]],["details",[1149,203,137,31]],["hidden",[1480,203,89,
   5.58  did front false
   5.70  did front false
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
