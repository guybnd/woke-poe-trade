# Test of the native app, 2026-12-25 09:20 UTC

Build 7b727016caeb, screen 2560x1440 at 150 %. 7 PASS, 2 FAIL, 2 NOT REACHED.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14.7 | 21 of 21 |  |
| hand-reopen | PoE 1 | PASS | 20.5 | 8 of 8 |  |
| hand-card-over-site | PoE 1 | PASS | 10.7 | 5 of 5 |  |
| hand-check-beside-site | PoE 1 | NOT REACHED | 8.6 | 1 of 1 | no "all-tools" in "overlay where": row-grip, scroll, filters, name, corrupted, rarity, uncatalysed, num-6, word, swap, less, box , more, Pseudo, Base item, all, fold, details, Base, Any, Near, Top, By value, hidden, empty-7, row-5, tier-5, text, worth-5, min-5, box min, max-5, box max, any-value-5,  |
| hand-quick-keys | PoE 1 | FAIL | 9.7 | 4 of 5 | both presses are heard |
| hand-words | PoE 1 | PASS | 13.2 | 3 of 3 |  |
| hand-reopen | PoE 2 | PASS | 20.5 | 8 of 8 |  |
| hand-card-over-site | PoE 2 | PASS | 10.7 | 5 of 5 |  |
| hand-check-beside-site | PoE 2 | NOT REACHED | 8.7 | 1 of 1 | no "all-tools" in "overlay where": row-grip, scroll, filters, name, corrupted, rarity, num-6, word, swap, less, box , more, num-11, word, less, box , more, all, fold, details, hidden, row-7, tier-7, words-7, empty-8, row-5, tier-5, text, min-5, box min, max-5, box max, any-value-5, slider-5, Any, Ne |
| hand-quick-keys | PoE 2 | FAIL | 9.8 | 4 of 5 | both presses are heard |
| hand-words | PoE 2 | PASS | 13.4 | 3 of 3 |  |

## hand-quick-keys, PoE 1

- both presses are heard: 1 heard

![](pictures/hand-quick-keys-poe1-1.webp)

```
   8.74  did front true
   8.74    app: hotkey Shift + Space
   8.75    app: keys that nobody held any more counted as down, put right: 0x1b
   8.75    app: window kept up by: the open overlay
   8.75    app: dock over the game: put away
   8.75    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-20",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
   8.78  did key 
   8.78  did front false
   8.80    app: the overlay is open, the mouse is on it
   9.08  did front false
   9.08    app: the overlay is shut by overlay.rs:1038
   9.08    app: window kept up by: dock
   9.08    app: dock over the game: whats-new, net-worth
   9.09    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   9.09    app: another one in front: in front is the game (0x94f02ae), the overlay is shut
   9.12  did key 
   9.12  did front true
   9.18  did move 
   9.19  did got Ctrl+C
   9.19  did front true
```

## hand-quick-keys, PoE 2

- both presses are heard: 1 heard

![](pictures/hand-quick-keys-poe2-1.webp)

```
   8.79  did front true
   8.79    app: hotkey Shift + Space
   8.80    app: keys that nobody held any more counted as down, put right: 0x1b
   8.80    app: window kept up by: the open overlay
   8.80    app: dock over the game: put away
   8.80    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-20",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
   8.83  did key 
   8.83  did front false
   8.85    app: the overlay is open, the mouse is on it
   9.13  did front false
   9.14    app: the overlay is shut by overlay.rs:1038
   9.14    app: window kept up by: dock
   9.14    app: dock over the game: whats-new, net-worth
   9.14    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   9.15    app: another one in front: in front is the game (0x71f0300), the overlay is shut
   9.18  did key 
   9.18  did front true
   9.24  did move 
   9.24  did got Ctrl+C
   9.24  did front true
```

## hand-check-beside-site, PoE 1: not reached

```
   2.41  did item 
   2.42    app: hotkey Ctrl + D
   2.43    app: check: copied 12.8 ms, built 18.7 ms
   2.43    app: shown 19 ms after the key
   2.44    app: overlay where {"areas":[["scroll",[904,61,689,805]],["filters",[928,79,641,712]],["name",[928,79,87,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["uncatalysed",[1191,141,153,34]],["num-6",[1403,80,165,34]],["word",[1415,81,56,32]],["swap",[1472,90,20,13]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["Pseudo",[930,200,100,33]],["Base item",[1031,200,120,33]],["all",[1164,200,53,31]],["fold",[1229,198,81,36]],["details",[1322,200,137,31]],["Base",[983,242,75,33]],["Any",[1058,242,71,33]],["Near",[1130,242,81,33]],["Top",[1212,242
   2.45    app: overlay where {"areas":[["scroll",[904,61,689,805]],["filters",[928,79,641,712]],["name",[928,79,87,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["uncatalysed",[1191,141,153,34]],["num-6",[1403,80,165,34]],["word",[1415,81,56,32]],["swap",[1472,90,20,13]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["Pseudo",[930,200,100,33]],["Base item",[1031,200,120,33]],["all",[1164,200,53,31]],["fold",[1229,198,81,36]],["details",[1322,200,137,31]],["Base",[983,242,75,33]],["Any",[1058,242,71,33]],["Near",[1130,242,81,33]],["Top",[1212,242
   2.46  did key 
   2.46    app: window kept up by: a price check, the open overlay
   2.46    app: dock over the game: put away
   2.46    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]],["scroll",[904,61,689,805]],["filters",[928,79,641,712]],["name",[928,79,87,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["uncatalysed",[1191,141,153,34]],["num-6",[1403,80,165,34]],["word",[1415,81,56,32]],["swap",[1472,90,20,13]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["Pseudo",[930,200,100,33]],["Base item",[1031,200,120,33]],["all",[1164,200,53,31]],["fold",[1229,198,81,36]],["details",[1322,200,137,31]],["Base",[983,242,75,33]],["Any",[1058,242,71,33]],["Near",[11
   2.50    app: steps: frame 19.7, render 19.7, painted 26.7, render 33.1, painted 36.6, render 47.9, painted 50.1, render 51.0, painted 52.5, frame 52.7, render 52.8, painted 54.1, frame 55.8, render 55.8, painted 57.0, frame 59.5, render 59.5, painted 60.8, frame 64.0, render 64.1, painted 65.5, frame 68.3, render 68.3, painted 69.7, frame 72.4, render 72.4, painted 73.7, frame 77.8, frame 80.7
   2.51    app: the overlay is open, the mouse is on it
   4.23  did front false
   4.35  did front false
```

## hand-check-beside-site, PoE 2: not reached

```
   2.30  did front true
   2.42  did front true
   2.42  did item 
   2.42    app: hotkey Ctrl + D
   2.44    app: check: copied 11.7 ms, built 17.0 ms
   2.44    app: shown 17 ms after the key
   2.45    app: overlay where {"areas":[["scroll",[904,61,689,721]],["filters",[928,79,641,628]],["name",[928,79,87,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["num-6",[1403,80,165,34]],["word",[1415,81,56,32]],["swap",[1472,90,20,13]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["num-11",[1403,125,165,34]],["word",[1415,126,71,32]],["less",[1494,126,18,32]],["box ",[1513,126,33,31]],["more",[1547,126,18,32]],["all",[928,203,53,31]],["fold",[993,200,144,36]],["details",[1149,203,137,31]],["hidden",[1480,203,89,31]],["row-7",[929,259,639,38]]
   2.46  did key 
   2.46    app: window kept up by: a price check, the open overlay
   2.46    app: dock over the game: put away
   2.47    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]],["scroll",[904,61,689,721]],["filters",[928,79,641,628]],["name",[928,79,87,36]],["corrupted",[929,141,106,34]],["rarity",[1046,141,134,34]],["num-6",[1403,80,165,34]],["word",[1415,81,56,32]],["swap",[1472,90,20,13]],["less",[1494,81,18,32]],["box ",[1513,81,33,31]],["more",[1547,81,18,32]],["num-11",[1403,125,165,34]],["word",[1415,126,71,32]],["less",[1494,126,18,32]],["box ",[1513,126,33,31]],["more",[1547,126,18,32]],["all",[928,203,53,31]],["fold",[993,200,144,36]],["details",[1149,203,137,31]],["hidden",[1480,203,89,
   2.51    app: steps: frame 17.8, render 17.8, painted 25.1, render 31.7, painted 33.5, render 43.2, painted 45.0, render 45.9, painted 47.1, frame 47.3, render 47.3, painted 48.3, frame 50.3, render 50.3, painted 51.3, frame 54.4, render 54.4, painted 55.7, frame 58.4, render 58.4, painted 59.6, frame 62.6, render 62.6, painted 63.8, frame 66.9, render 66.9, painted 68.0, frame 74.1, render 74.2, painted 75.5, frame 82.9
   2.52    app: the overlay is open, the mouse is on it
   4.23  did front false
   4.35  did front false
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
