# Test of the native app, 2026-12-24 17:58 UTC

**Left behind: price-check-poe1-8: keys=[164] clipboard=put back**

**Left behind: price-check-poe2-57: keys=[164] clipboard=put back**

Build a7fe19634f0d, screen 2560x1440 at 150 %. 69 PASS, 26 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14 | 21 of 21 |  |
| price-check-window/speed | PoE 1 | PASS | 40 | 16 of 16 |  |
| price-check-window | PoE 1 | FAIL | 10.3 | 8 of 14 | the game got only the copy (and 5 more) |
| price-check-window/corners | PoE 1 | PASS | 8 | 10 of 10 |  |
| league-list | PoE 1 | PASS | 5.3 | 6 of 6 |  |
| listing-texts | PoE 1 | PASS | 15.6 | 26 of 26 |  |
| kept-tooltips | PoE 1 | FAIL | 8.3 | 0 of 2 | with Alt it can be taken by its name (and 1 more) |
| kept-tooltips/over-game | PoE 1 | FAIL | 7.3 | 1 of 2 | object null is not iterable (cannot read property Symbol(Symbol.iterator)) |
| price-check-size | PoE 1 | PASS | 12.5 | 3 of 3 |  |
| league-choice | PoE 1 | FAIL | 9.4 | 4 of 5 | ENOENT: no such file or directory, open 'C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-poe1-10-16\poe1\leagues.json' |
| private-league | PoE 1 | PASS | 13.6 | 4 of 4 |  |
| tooltips-by-name | PoE 1 | PASS | 13.2 | 35 of 35 |  |
| gem-tooltips | PoE 1 | PASS | 5.2 | 5 of 5 |  |
| unidentified-chip | PoE 1 | PASS | 6.9 | 2 of 2 |  |
| number-tiles | PoE 1 | PASS | 11.8 | 12 of 12 |  |
| mod-tiers | PoE 1 | PASS | 8.9 | 4 of 4 |  |
| poe-ninja-card | PoE 1 | PASS | 5.8 | 5 of 5 |  |
| map-and-item-strips | PoE 1 | PASS | 11.6 | 9 of 9 |  |
| jewel-and-ring-pickers | PoE 1 | PASS | 7.9 | 5 of 5 |  |
| cluster-jewels | PoE 1 | PASS | 7.8 | 9 of 9 |  |
| keys-in-price-boxes | PoE 1 | PASS | 9.5 | 6 of 6 |  |
| exchange-and-bulk-stay | PoE 1 | PASS | 6.7 | 3 of 3 |  |
| kept-tooltips/keyword | PoE 1 | PASS | 6 | 6 of 6 |  |
| tooltips-by-name/extras | PoE 1 | PASS | 9.5 | 9 of 9 |  |
| magic-item-bases | PoE 1 | PASS | 14.4 | 3 of 3 |  |
| filter-chip-menu | PoE 1 | PASS | 8.7 | 6 of 6 |  |
| small-price-check-bits/kept-currency | PoE 1 | PASS | 13.1 | 3 of 3 |  |
| item-menu-on-every-name | PoE 1 | PASS | 11.6 | 20 of 20 |  |
| prices-in-on-poe-ninja-prices | PoE 1 | PASS | 7.3 | 4 of 4 |  |
| uniques-by-name | PoE 1 | PASS | 5.8 | 3 of 3 |  |
| tooltips-by-name/you-have | PoE 1 | PASS | 5.2 | 4 of 4 |  |
| 24-h-prices | PoE 1 | PASS | 5.7 | 6 of 6 |  |
| your-listed-price | PoE 1 | FAIL | 7.9 | 0 of 1 | your listing is shown |
| disenchant-verdict | PoE 1 | PASS | 9.6 | 2 of 2 |  |
| nightmare-by-your-numbers | PoE 1 | PASS | 9.6 | 2 of 2 |  |
| your-own-stacked-deck-results | PoE 1 | PASS | 5.2 | 4 of 4 |  |
| your-prices-as-a-check | PoE 1 | PASS | 4.4 | 2 of 2 |  |
| trade-allowance | PoE 1 | PASS | 26 | 5 of 5 |  |
| small-price-check-bits | PoE 1 | PASS | 23.3 | 3 of 3 |  |
| trade-site-down | PoE 1 | PASS | 19.9 | 6 of 6 |  |
| search-errors | PoE 1 | PASS | 10.7 | 5 of 5 |  |
| craft-button | PoE 1 | FAIL | 8.3 | 4 of 5 | the browser window is shown |
| save-search | PoE 1 | FAIL | 7.5 | 1 of 2 | the bookmark is there |
| shared-trade-limit | PoE 1 | FAIL | 37.5 | 2 of 3 | Net worth shows the allowance |
| wiki-in-item-info | PoE 1 | PASS | 11.3 | 4 of 4 |  |
| ctrl-w | PoE 1 | FAIL | 10.3 | 8 of 9 | and leaves the other |
| uniques-by-name/search | PoE 1 | FAIL | 17.5 | 3 of 4 | Price check opens the check |
| travel-and-whispers/whisper | PoE 1 | FAIL | 12.6 | 1 of 3 | the game got Enter, the whisper, Enter (and 1 more) |
| filter-step-on-uniques | PoE 1 | FAIL | 14.1 | 1 of 2 | the step is there |
| small-price-check-bits/watch | PoE 1 | FAIL | 10.9 | 2 of 3 | its menu has Watch |
| price-check-window/speed | PoE 2 | PASS | 39.9 | 16 of 16 |  |
| price-check-window | PoE 2 | FAIL | 10.4 | 8 of 14 | the game got only the copy (and 5 more) |
| price-check-window/corners | PoE 2 | PASS | 8.1 | 10 of 10 |  |
| league-list | PoE 2 | PASS | 5.2 | 6 of 6 |  |
| listing-texts | PoE 2 | PASS | 15.6 | 26 of 26 |  |
| kept-tooltips | PoE 2 | FAIL | 8.2 | 0 of 2 | with Alt it can be taken by its name (and 1 more) |
| kept-tooltips/over-game | PoE 2 | FAIL | 7.2 | 1 of 2 | object null is not iterable (cannot read property Symbol(Symbol.iterator)) |
| price-check-size | PoE 2 | PASS | 12.4 | 3 of 3 |  |
| league-choice | PoE 2 | FAIL | 9.8 | 4 of 5 | ENOENT: no such file or directory, open 'C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-poe2-59-65\poe2\leagues.json' |
| private-league | PoE 2 | PASS | 13.6 | 4 of 4 |  |
| tooltips-by-name | PoE 2 | PASS | 9 | 21 of 21 |  |
| gem-tooltips | PoE 2 | PASS | 9.5 | 15 of 15 |  |
| unidentified-chip | PoE 2 | PASS | 6.9 | 2 of 2 |  |
| number-tiles | PoE 2 | PASS | 11.9 | 12 of 12 |  |
| mod-tiers | PoE 2 | PASS | 13.6 | 4 of 4 |  |
| poe-ninja-card | PoE 2 | PASS | 5.8 | 5 of 5 |  |
| map-and-item-strips | PoE 2 | PASS | 9.4 | 6 of 6 |  |
| jewel-and-ring-pickers | PoE 2 | PASS | 7.8 | 5 of 5 |  |
| mageblood | PoE 2 | PASS | 6.2 | 4 of 4 |  |
| keys-in-price-boxes | PoE 2 | PASS | 9.4 | 6 of 6 |  |
| exchange-and-bulk-stay | PoE 2 | PASS | 6.7 | 3 of 3 |  |
| kept-tooltips/keyword | PoE 2 | PASS | 6 | 6 of 6 |  |
| tooltips-by-name/gem-level | PoE 2 | PASS | 6 | 6 of 6 |  |
| magic-item-bases | PoE 2 | PASS | 14.3 | 3 of 3 |  |
| filter-chip-menu | PoE 2 | PASS | 8.8 | 6 of 6 |  |
| small-price-check-bits/kept-currency | PoE 2 | PASS | 13.1 | 3 of 3 |  |
| item-menu-on-every-name | PoE 2 | PASS | 9.7 | 15 of 15 |  |
| prices-in-on-poe-ninja-prices | PoE 2 | PASS | 7.3 | 4 of 4 |  |
| uniques-by-name | PoE 2 | PASS | 5.7 | 3 of 3 |  |
| tooltips-by-name/you-have | PoE 2 | FAIL | 5.3 | 3 of 4 | the orb: its tooltip says what it should |
| 24-h-prices | PoE 2 | PASS | 5.6 | 6 of 6 |  |
| your-listed-price | PoE 2 | FAIL | 8 | 0 of 1 | your listing is shown |
| trade-allowance | PoE 2 | PASS | 22.2 | 5 of 5 |  |
| small-price-check-bits | PoE 2 | PASS | 23.3 | 3 of 3 |  |
| trade-site-down | PoE 2 | PASS | 20 | 6 of 6 |  |
| search-errors | PoE 2 | PASS | 10.8 | 5 of 5 |  |
| undo-after-exclude | PoE 2 | FAIL | 51.4 | 0 of 1 | the card has the sync, with Exclude |
| craft-button | PoE 2 | FAIL | 8.4 | 4 of 5 | the browser window is shown |
| save-search | PoE 2 | FAIL | 7.5 | 1 of 2 | the bookmark is there |
| shared-trade-limit | PoE 2 | FAIL | 27.4 | 3 of 4 | and counts the price check's searches |
| wiki-in-item-info | PoE 2 | PASS | 11.3 | 4 of 4 |  |
| ctrl-w | PoE 2 | FAIL | 10.2 | 8 of 9 | and leaves the other |
| uniques-by-name/search | PoE 2 | PASS | 7.7 | 6 of 6 |  |
| travel-and-whispers/whisper | PoE 2 | FAIL | 12.6 | 1 of 3 | the game got Enter, the whisper, Enter (and 1 more) |
| small-price-check-bits/watch | PoE 2 | FAIL | 11 | 2 of 3 | its menu has Watch |

## price-check-window, PoE 1

- the game got only the copy
- its title drags it: 951,1,721,60 went to 951,1,721,60
- a dragged one has a button back to the side
- and the window stays
- a click beside it leaves it too
- the pin key again, in the game, closes it

![](pictures/price-check-window-poe1-1.png)

![](pictures/price-check-window-poe1-2.png)

![](pictures/price-check-window-poe1-3.png)

```
   9.38  did up 
   9.38  did up 
   9.38  did up 
   9.38  did front true
   9.39    app: window kept up by: the open overlay
   9.39    app: dock over the game: put away
   9.39    app: hotkey Shift + Space
   9.39    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
   9.42  did key 
   9.42  did front false
   9.72  did front false
   9.72    app: window kept up by: dock
   9.72    app: dock over the game: whats-new
   9.72    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   9.72    app: tools: none open, the browser window rests
   9.76  did key 
   9.76  did front true
   9.82  did move 
   9.82  did got click Esc
   9.82  did front true
```

## kept-tooltips, PoE 1

- with Alt it can be taken by its name
- dropped, it stays with Alt up: null

![](pictures/kept-tooltips-poe1-1.png)

![](pictures/kept-tooltips-poe1-2.png)

```
   7.28  did up 
   7.28  did up 
   7.28  did up 
   7.28  did front true
   7.29    app: window kept up by: the open overlay
   7.29    app: dock over the game: put away
   7.29    app: hotkey Shift + Space
   7.29    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
   7.32  did key 
   7.32  did front false
   7.63  did front false
   7.63    app: window kept up by: dock
   7.63    app: dock over the game: whats-new
   7.64    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   7.64    app: tools: none open, the browser window rests
   7.67  did key 
   7.67  did front true
   7.74  did move 
   7.74  did got 
   7.74  did front true
```

## kept-tooltips/over-game, PoE 1

- object null is not iterable (cannot read property Symbol(Symbol.iterator))

![](pictures/kept-tooltips/over-game-poe1-1.png)

```
   2.38    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-poe1-8-14\user\Documents\My Games\Path of Exile
   2.39    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[967,61,689,805]],["filters",[991,79,641,712]],["name",[991,79,87,36]],["corrupted",[992,141,106,34]],["rarity",[1109,141,134,34]],["uncatalysed",[1254,141,153,34]],["num-6",[1466,80,165,34]],["word",[1478,81,56,32]],["swap",[1535,90,20,13]],["less",[1557,81,18,32]],["box ",[1576,81,33,31]],["more",[1610,81,18,32]],["Pseudo",[993,200,100,33]],["Base item",[1094,200,120,33]],["all",[1227,200,53,31]],["fold",[1292,198,81,36]],["details",[1385,200,137,31]],["Base",[1046,242,75,33]],["Any",[1121,242,71,33]],["Near",[1
   2.40  did key 
   2.40    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-poe1-8-14\user\Documents\My Games\Path of Exile
   2.40    app: window kept up by: a price check, the open overlay
   2.40    app: dock over the game: put away
   2.44    app: steps: frame 17.7, render 17.7, painted 24.2, render 31.4, painted 35.6, render 49.8, painted 51.9, frame 52.9, render 52.9, painted 54.5, frame 55.1, render 55.2, painted 56.5, frame 58.1, render 58.1, painted 59.5, frame 63.5, render 63.5, painted 64.9, frame 65.7, render 65.8, painted 67.1, frame 70.2, render 70.2, painted 71.6, frame 76.5, frame 78.5
   2.45    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvUmluZ3MvQmVyZWtzR3JpcCIsInciOjEsImgiOjEsInNjYWxlIjoxfV0/7abb06d839/BereksGrip.png
   2.45    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvUmluZ3MvQ29tYmluZWRSZWRCbHVlUmluZyIsInciOjEsImgiOjEsInNjYWxlIjoxfV0/6f6c0766b4/CombinedRedBlueRing.png
   2.45    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvUmluZ3MvQnJvdGhlcmhvb2QiLCJ3IjoxLCJoIjoxLCJzY2FsZSI6MX1d/956d645be0/Brotherhood.png
   2.45    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvUmluZ3MvQmVyZWtzUGFzcyIsInciOjEsImgiOjEsInNjYWxlIjoxfV0/efb7743eeb/BereksPass.png
   2.45    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvUmluZ3MvUmlnd2FsZHNDcmVzdCIsInciOjEsImgiOjEsInNjYWxlIjoxfV0/ba5e5c58a3/RigwaldsCrest.png
   2.45    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvUmluZ3MvQmVyZWtzUmVzcGl0ZSIsInciOjEsImgiOjEsInNjYWxlIjoxfV0/82b228798a/BereksRespite.png
   2.69    app: tools: none open, the browser window rests
   2.70    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-poe1-8-14\user\Documents\My Games\Path of Exile
   2.82  did move 
   2.98  did move 
   3.44    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[967,61,689,805]],["filters",[991,79,641,712]],["name",[991,79,87,36]],["corrupted",[992,141,106,34]],["rarity",[1109,141,134,34]],["uncatalysed",[1254,141,153,34]],["num-6",[1466,80,165,34]],["word",[1478,81,56,32]],["swap",[1535,90,20,13]],["less",[1557,81,18,32]],["box ",[1576,81,33,31]],["more",[1610,81,18,32]],["Pseudo",[993,200,100,33]],["Base item",[1094,200,120,33]],["all",[1227,200,53,31]],["fold",[1292,198,81,36]],["details",[1385,200,137,31]],["Base",[1046,242,75,33]],["Any",[1121,242,71,33]],["Near",[1
   3.73  did down 
   6.80  ## picture taken
```

## league-choice, PoE 1

- ENOENT: no such file or directory, open 'C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-poe1-10-16\poe1\leagues.json'

![](pictures/league-choice-poe1-1.png)

```
   0.71    app: game: Woke check 1
   0.71    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-poe1-10-16\user\Documents\My Games\Path of Exile
   0.72    app: league: Standard
   0.72    app: window kept up by: dock
   0.72    app: dock over the game: whats-new
   0.72    app: info [personal] stash reader on.
   0.72    app: overlay where {"areas":[["row-grip",[949,907,22,40]]],"words":[]}
   0.73    app: data: read in 12.2 ms
   0.75    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[904,61,689,838]],["filters",[928,79,641,745]],["name",[928,79,172,36]],["num-12",[1113,85,91,23]],["word",[1125,82,15,29]],["less",[1142,81,18,32]],["box ",[1161,81,21,31]],["more",[1183,81,18,32]],["num-13",[1206,85,91,23]],["word",[1218,82,15,29]],["less",[1235,81,18,32]],["box ",[1254,81,21,31]],["more",[1276,81,18,32]],["num-14",[1299,85,90,23]],["word",[1311,82,14,29]],["less",[1327,81,18,32]],["box ",[1346,81,21,31]],["more",[1368,81,18,32]],["corrupted",[929,141,106,34]],["influence-0",[1046,141,135,34]],[
   0.75    app: dock where {"areas":[["icon whats-new",[1273,1325,43,43]]],"words":[]}
   0.75    app: ready
   0.75    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   0.78    app: asked: www.pathofexile.com/api/leagues?type=main&realm=pc
   0.78    app: asked: poe.ninja/poe1/api/economy/current/dense/overviews?league=Standard&language=en
   0.78    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvVmFsZG9zUHV6emxlQm94Iiwic2NhbGUiOjF9XQ/bed9b1b28b/ValdosPuzzleBox.png
   0.79    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvQ3VycmVuY3lWYWFsIiwic2NhbGUiOjF9XQ/593fe2e22e/CurrencyVaal.png
   0.79    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvQ3VycmVuY3lSZXJvbGxSYXJlIiwic2NhbGUiOjF9XQ/46a2347805/CurrencyRerollRare.png
   1.21    app: asked: www.pathofexile.com/api/leagues?type=main&realm=pc
   1.58  did front true
   2.33  ## picture taken
```

## your-listed-price, PoE 1

- your listing is shown

![](pictures/your-listed-price-poe1-1.png)

```
   6.92  did up 
   6.92  did up 
   6.92  did up 
   6.92  did front true
   6.93    app: window kept up by: the open overlay
   6.93    app: dock over the game: put away
   6.93    app: hotkey Shift + Space
   6.93    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-91",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
   6.96  did key 
   6.96  did front false
   7.27  did front false
   7.27    app: window kept up by: dock
   7.27    app: dock over the game: whats-new
   7.27    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   7.27    app: tools: none open, the browser window rests
   7.31  did key 
   7.31  did front true
   7.37  did move 
   7.37  did got 
   7.37  did front true
```

## craft-button, PoE 1

- the browser window is shown

![](pictures/craft-button-poe1-1.png)

```
   7.36    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-tools-poe1-42-48\user\Documents\My Games\Path of Exile
   7.37    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-tools-poe1-42-48\user\Documents\My Games\Path of Exile
   7.37    app: tools: none open, the browser window rests
   7.60  did front true
   7.61    app: window kept up by: the open overlay
   7.61    app: dock over the game: put away
   7.61    app: hotkey Shift + Space
   7.61    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
   7.64  did key 
   7.64  did front false
   7.64  did front false
   7.64    app: window kept up by: dock
   7.64    app: dock over the game: whats-new
   7.65    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   7.65    app: tools: none open, the browser window rests
   7.68  did key 
   7.68  did front true
   7.74  did move 
   7.74  did got 
   7.75  did front true
```

## save-search, PoE 1

- the bookmark is there

![](pictures/save-search-poe1-1.png)

```
   6.50  did up 
   6.50  did up 
   6.50  did front true
   6.50    app: window kept up by: the open overlay
   6.50    app: dock over the game: put away
   6.50    app: hotkey Shift + Space
   6.51    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
   6.54  did key 
   6.54  did front false
   6.57    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvQ3VycmVuY3lDb252ZXJ0VG9Ob3JtYWwiLCJzY2FsZSI6MX1d/a0981d67fe/CurrencyConvertToNormal.png
   6.84  did front false
   6.85    app: window kept up by: dock
   6.85    app: dock over the game: whats-new
   6.85    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   6.85    app: tools: none open, the browser window rests
   6.89  did key 
   6.89  did front true
   6.95  did move 
   6.95  did got 
   6.95  did front true
```

## shared-trade-limit, PoE 1

- Net worth shows the allowance: Net worth
?
Refresh
Holdings
Sales
Listed
Runs
Sign in to pathofexile.com to see what your stash is worth.
It uses a pathofexile.com page GGG doesn't support for tools. Their terms don't allow it. No bans are known, but it can stop working any time. Your login stays in the app and is never shared.
S

![](pictures/shared-trade-limit-poe1-1.png)

```
  36.22  did move 
  36.22  did up 
  36.22  did up 
  36.22  did up 
  36.22  did front false
  36.67    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-tools-poe1-44-50\user\Documents\My Games\Path of Exile
  36.67    app: tools: none open, the browser window waits
  36.67    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
  36.80  did front false
  36.80  did front false
  36.80    app: window kept up by: dock
  36.80    app: dock over the game: whats-new, net-worth
  36.80    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  36.80    app: tools: none open, the browser window rests
  36.82    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-tools-poe1-44-50\user\Documents\My Games\Path of Exile
  36.84  did key 
  36.84  did front true
  36.90  did move 
  36.90  did got 
  36.90  did front true
```

## ctrl-w, PoE 1

- and leaves the other

![](pictures/ctrl-w-poe1-1.png)

```
   9.09  did key 
   9.09  did front false
   9.10    app: dock where {"areas":[["icon whats-new",[1248,1325,43,43]],["icon loot-filter",[1299,1325,43,43]]],"words":[]}
   9.21    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-tools-poe1-46-52\user\Documents\My Games\Path of Exile
   9.56    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-tools-poe1-46-52\user\Documents\My Games\Path of Exile
   9.56    app: tools: none open, the browser window waits
   9.56    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]],["loot-filter",[547,140,1467,1159]],["Your rules",[573,194,70,44]],["Gear",[646,194,68,44]],["Style",[717,194,71,44]],["Price updates",[791,194,140,44]],["Preview",[934,194,95,44]],["Legend",[1032,194,89,44]],["History",[1124,194,93,44]],["find",[578,250,410,32]],["box Find any item, or paste one",[611,252,367,28]],["all",[584,315,82,28]],["ladder",[765,306,514,46]],["
   9.67  did front false
   9.67  did front false
   9.68    app: window kept up by: dock
   9.68    app: dock over the game: whats-new
   9.68    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   9.68    app: tools: none open, the browser window rests
   9.69    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   9.69    app: dock where {"areas":[["icon whats-new",[1273,1325,43,43]]],"words":[]}
   9.71  did key 
   9.71  did front true
   9.78  did move 
   9.78  did got 
   9.78  did front true
```

## uniques-by-name/search, PoE 1

- Price check opens the check

![](pictures/uniques-by-name/search-poe1-1.png)

```
  16.80    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-tools-poe1-47-53\user\Documents\My Games\Path of Exile
  16.80    app: tools: none open, the browser window rests
  16.81  did key 
  16.81  did front true
  16.82    app: window kept up by: the open overlay
  16.82    app: dock over the game: put away
  16.82    app: hotkey Shift + Space
  16.82    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
  16.86  did key 
  16.86  did front false
  16.86  did front false
  16.86    app: window kept up by: dock
  16.86    app: dock over the game: whats-new
  16.86    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
  16.86    app: tools: none open, the browser window rests
  16.90  did key 
  16.90  did front true
  16.96  did move 
  16.96  did got 
  16.96  did front true
```

## travel-and-whispers/whisper, PoE 1

- the game got Enter, the whisper, Enter:   Enter paste[@SellerChar Hi, I want to buy your 1 divine for my 178 chaos, a made-up whisper] Enter Enter Up Up Esc
- it says so

![](pictures/travel-and-whispers/whisper-poe1-1.png)

![](pictures/travel-and-whispers/whisper-poe1-2.png)

```
   6.78  did shot 0 0
   8.29  did up 
   8.29  did up 
   8.29  did up 
   8.29  did front true
   8.29  did item 
   8.35  did move 
   8.35    app: hotkey Ctrl + D
   8.36    app: check: copied 12.8 ms, built 13.1 ms
   8.37    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["instant-name",[2269,783,183,38]],["instant-price",[2110,830,450,125]],["instant-graph",[2110,970,450,212]],["24h",[2279,979,59,37]],["3d",[2344,979,46,37]],["7d",[2396,979,46,37]],["instant-change",[2334,1092,53,39]],["instant-badge",[2257,1135,207,37]],["head/cards",[2124,776,437,73]],["list/cards",[2124,849,437,303]],["cards/card:Brother's Gift",[2124,849,437,75]],["cards/card:The Sephirot",[2124,925,437,75]],["cards/card:Divine Beauty",[2124,1001,437,75]],["cards/card:The Fortunate",[2124,1077,437,75]]],"words":[["pric
   8.37    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["instant-name",[1681,783,183,38]],["instant-price",[1522,830,502,125]],["instant-graph",[1522,970,502,212]],["24h",[1691,979,59,37]],["3d",[1756,979,46,37]],["7d",[1808,979,46,37]],["instant-change",[1746,1092,53,39]],["instant-badge",[1669,1135,207,37]],["head/cards",[922,776,585,73]],["list/cards",[922,849,585,304]],["cards/card:Brother's Gift",[922,849,585,75]],["price/cards/card:Brother's Gift",[1467,866,15,41]],["none/cards/card:Brother's Gift",[1467,866,15,41]],["cards/card:The Sephirot",[922,925,585,75]],["price/car
   8.38    app: window kept up by: a price card, the open overlay
   8.38    app: dock over the game: put away
   8.39  did key 
   8.41    app: steps: frame 14.9, render 15.0, painted 16.8, render 22.0, painted 22.6, frame 27.7, render 27.7, painted 28.5, frame 31.4, render 31.4, painted 32.0, frame 35.5, render 35.5, painted 35.9, frame 39.5, render 39.5, painted 40.0, frame 43.7, render 43.7, painted 44.1, frame 48.0, render 48.0, painted 48.5, frame 53.2, render 53.2, painted 53.7, frame 56.5
   8.70    app: check: copied 0.0 ms, built 0.9 ms
   8.70    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[967,61,689,511]],["filters",[991,79,641,67]],["name",[991,79,143,36]],["num-8",[1499,80,132,34]],["word",[1511,81,56,32]],["less",[1569,81,18,32]],["box ",[1588,81,21,31]],["more",[1610,81,18,32]],["Chaos",[1005,201,116,29]],["Divine",[1122,201,119,29]],["bulk-online",[1249,201,88,28]],["trade",[1544,200,87,31]],["bulk-seller",[1180,240,368,32]],["listed",[1563,240,57,32]],["bulk-each-0",[991,274,108,32]],["bulk-name-0",[1192,274,110,32]],["bulk-amount-0",[1375,276,69,27]],["box ",[1380,277,59,25]],["bulk-whisper
   8.70    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-tools-poe1-48-54\user\Documents\My Games\Path of Exile
   8.73    app: steps: frame 1.4, render 1.4, painted 4.5, frame 7.2, render 7.2, painted 8.8, frame 11.7, render 11.8, painted 13.1, frame 15.5, render 15.5, painted 16.6, frame 19.7, render 19.7, painted 20.8, frame 23.7, render 23.7, painted 25.1, frame 28.6, render 28.6, painted 29.5, frame 31.9, render 31.9, painted 33.3, frame 36.5
   8.73  did key 
```

## filter-step-on-uniques, PoE 1

- the step is there: tier-4 tier-6 tier-7 tier-8

![](pictures/filter-step-on-uniques-poe1-1.png)

```
  13.09  did up 
  13.09  did up 
  13.09  did front true
  13.10    app: window kept up by: the open overlay
  13.10    app: dock over the game: put away
  13.10    app: hotkey Shift + Space
  13.10    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
  13.13  did key 
  13.13  did front false
  13.16    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvQ3VycmVuY3lDb252ZXJ0VG9Ob3JtYWwiLCJzY2FsZSI6MX1d/a0981d67fe/CurrencyConvertToNormal.png
  13.43  did front false
  13.43    app: window kept up by: dock
  13.43    app: dock over the game: whats-new
  13.44    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
  13.44    app: tools: none open, the browser window rests
  13.47  did key 
  13.47  did front true
  13.53  did move 
  13.53  did got 
  13.53  did front true
```

## small-price-check-bits/watch, PoE 1

- its menu has Watch

![](pictures/small-price-check-bits/watch-poe1-1.png)

```
  10.24    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-tools-poe1-50-56\user\Documents\My Games\Path of Exile
  10.24    app: tools: none open, the browser window rests
  10.27  did key 
  10.27  did front true
  10.28    app: window kept up by: the open overlay
  10.28    app: dock over the game: put away
  10.28    app: hotkey Shift + Space
  10.28    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
  10.31  did key 
  10.31  did front false
  10.31  did front false
  10.32    app: window kept up by: dock
  10.32    app: dock over the game: whats-new
  10.32    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
  10.32    app: tools: none open, the browser window rests
  10.36  did key 
  10.36  did front true
  10.42  did move 
  10.42  did got 
  10.42  did front true
```

## price-check-window, PoE 2

- the game got only the copy
- its title drags it: 951,1,721,60 went to 951,1,721,60
- a dragged one has a button back to the side
- and the window stays
- a click beside it leaves it too
- the pin key again, in the game, closes it

![](pictures/price-check-window-poe2-1.png)

![](pictures/price-check-window-poe2-2.png)

![](pictures/price-check-window-poe2-3.png)

```
   9.40  did up 
   9.40  did up 
   9.40  did up 
   9.40  did front true
   9.42    app: window kept up by: the open overlay
   9.42    app: dock over the game: put away
   9.42    app: hotkey Shift + Space
   9.42    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
   9.44  did key 
   9.44  did front false
   9.76  did front false
   9.76    app: window kept up by: dock
   9.76    app: dock over the game: whats-new
   9.76    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   9.76    app: tools: none open, the browser window rests
   9.80  did key 
   9.80  did front true
   9.86  did move 
   9.86  did got click Esc
   9.86  did front true
```

## kept-tooltips, PoE 2

- with Alt it can be taken by its name
- dropped, it stays with Alt up: null

![](pictures/kept-tooltips-poe2-1.png)

![](pictures/kept-tooltips-poe2-2.png)

```
   7.26  did up 
   7.26  did up 
   7.26  did up 
   7.26  did front true
   7.27    app: window kept up by: the open overlay
   7.27    app: dock over the game: put away
   7.27    app: hotkey Shift + Space
   7.27    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
   7.30  did key 
   7.30  did front false
   7.61  did front false
   7.61    app: window kept up by: dock
   7.61    app: dock over the game: whats-new
   7.61    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   7.61    app: tools: none open, the browser window rests
   7.65  did key 
   7.65  did front true
   7.71  did move 
   7.71  did got 
   7.71  did front true
```

## kept-tooltips/over-game, PoE 2

- object null is not iterable (cannot read property Symbol(Symbol.iterator))

![](pictures/kept-tooltips/over-game-poe2-1.png)

```
   2.35  did move 
   2.35    app: hotkey Ctrl + D
   2.37    app: check: copied 12.9 ms, built 17.6 ms
   2.38    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[967,61,689,721]],["filters",[991,79,641,628]],["name",[991,79,87,36]],["corrupted",[992,141,106,34]],["rarity",[1109,141,134,34]],["num-6",[1466,80,165,34]],["word",[1478,81,56,32]],["swap",[1535,90,20,13]],["less",[1557,81,18,32]],["box ",[1576,81,33,31]],["more",[1610,81,18,32]],["num-11",[1466,125,165,34]],["word",[1478,126,71,32]],["less",[1557,126,18,32]],["box ",[1576,126,33,31]],["more",[1610,126,18,32]],["all",[991,203,53,31]],["fold",[1056,200,144,36]],["details",[1212,203,137,31]],["hidden",[1543,203,89
   2.38    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-poe2-57-63\user\Documents\My Games\Path of Exile 2
   2.39  did key 
   2.40    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-poe2-57-63\user\Documents\My Games\Path of Exile 2
   2.40    app: window kept up by: a price check, the open overlay
   2.40    app: dock over the game: put away
   2.43    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvUmluZ3MvVW5pcXVlcy9WZW50b3JzR2FtYmxlIiwidyI6MSwiaCI6MSwic2NhbGUiOjEsInJlYWxtIjoicG9lMiJ9XQ/bc113c96d9/VentorsGamble.png
   2.43    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvUmluZ3MvVW5pcXVlcy9QZXJhbmR1c1NlYWwiLCJ3IjoxLCJoIjoxLCJzY2FsZSI6MSwicmVhbG0iOiJwb2UyIn1d/72cf86d082/PerandusSeal.png
   2.43    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvUmluZ3MvVW5pcXVlcy9BbmR2YXJpdXMiLCJ3IjoxLCJoIjoxLCJzY2FsZSI6MSwicmVhbG0iOiJwb2UyIn1d/62ed73e3a0/Andvarius.png
   2.44    app: steps: frame 18.5, render 18.5, painted 27.3, render 35.6, painted 37.6, render 51.3, painted 53.1, frame 54.3, render 54.3, painted 55.6, frame 58.1, render 58.2, painted 59.3, frame 62.7, render 62.8, painted 64.0, frame 66.4, render 66.4, painted 67.5, frame 70.4, render 70.4, painted 71.8, frame 74.8, frame 78.6, frame 83.3
   2.69    app: tools: none open, the browser window rests
   2.70    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-poe2-57-63\user\Documents\My Games\Path of Exile 2
   2.75  did move 
   2.90  did move 
   3.34    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[967,61,689,721]],["filters",[991,79,641,628]],["name",[991,79,87,36]],["corrupted",[992,141,106,34]],["rarity",[1109,141,134,34]],["num-6",[1466,80,165,34]],["word",[1478,81,56,32]],["swap",[1535,90,20,13]],["less",[1557,81,18,32]],["box ",[1576,81,33,31]],["more",[1610,81,18,32]],["num-11",[1466,125,165,34]],["word",[1478,126,71,32]],["less",[1557,126,18,32]],["box ",[1576,126,33,31]],["more",[1610,126,18,32]],["all",[991,203,53,31]],["fold",[1056,200,144,36]],["details",[1212,203,137,31]],["hidden",[1543,203,89
   3.65  did down 
   6.72  ## picture taken
```

## league-choice, PoE 2

- ENOENT: no such file or directory, open 'C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-poe2-59-65\poe2\leagues.json'

![](pictures/league-choice-poe2-1.png)

```
   1.34    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Standard&type=Fragments
   1.34    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Standard&type=Essences
   1.34    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Standard&type=SoulCores
   1.34    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Standard&type=UncutGems
   1.34    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Standard&type=Abyss
   1.35    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Standard&type=Delirium
   1.41    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Standard&type=Ritual
   1.41    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Standard&type=Expedition
   1.41    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Standard&type=Breach
   1.41    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Standard&type=Idols
   1.41    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Standard&type=LineageSupportGems
   1.41    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Standard&type=Verisium
   1.47    app: asked: poe.ninja/poe2/api/economy/stash/current/item/overview?league=Standard&type=UniqueArmours
   1.47    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Standard&type=Waystones
   1.47    app: asked: poe.ninja/poe2/api/economy/exchange/current/overview?league=Standard&type=Vaal
   1.47    app: asked: poe.ninja/poe2/api/economy/stash/current/item/overview?league=Standard&type=UniqueCharms
   1.47    app: asked: poe.ninja/poe2/api/economy/stash/current/item/overview?league=Standard&type=UniqueTablets
   1.47    app: asked: poe.ninja/poe2/api/economy/stash/current/item/overview?league=Standard&type=UniqueJewels
   1.58  did front true
   2.34  ## picture taken
```

## tooltips-by-name/you-have, PoE 2

- the orb: its tooltip says what it should: Divine Orb | Randomises the numeric values of modifiers on an item | Right click this item then left click an item to apply it. | sells for 1 div | wiki, trade, copy, price check

![](pictures/tooltips-by-name/you-have-poe2-1.png)

```
   4.29  did up 
   4.29  did up 
   4.29  did up 
   4.29  did front true
   4.30    app: window kept up by: the open overlay
   4.30    app: dock over the game: put away
   4.30    app: hotkey Shift + Space
   4.30    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
   4.33  did key 
   4.33  did front false
   4.64  did front false
   4.64    app: window kept up by: dock
   4.64    app: dock over the game: whats-new
   4.64    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   4.64    app: tools: none open, the browser window rests
   4.68  did key 
   4.68  did front true
   4.74  did move 
   4.74  did got 
   4.74  did front true
```

## your-listed-price, PoE 2

- your listing is shown

![](pictures/your-listed-price-poe2-1.png)

```
   6.97  did up 
   6.97  did up 
   6.97  did up 
   6.97  did front true
   6.98    app: window kept up by: the open overlay
   6.98    app: dock over the game: put away
   6.98    app: hotkey Shift + Space
   6.98    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
   7.01  did key 
   7.01  did front false
   7.32  did front false
   7.32    app: window kept up by: dock
   7.32    app: dock over the game: whats-new
   7.32    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   7.32    app: tools: none open, the browser window rests
   7.36  did key 
   7.36  did front true
   7.42  did move 
   7.42  did got 
   7.42  did front true
```

## undo-after-exclude, PoE 2

- the card has the sync, with Exclude

![](pictures/undo-after-exclude-poe2-1.png)

```
  50.42  did move 
  50.42  did up 
  50.42  did up 
  50.42  did up 
  50.42  did front true
  50.43    app: window kept up by: the open overlay
  50.43    app: dock over the game: put away
  50.43    app: hotkey Shift + Space
  50.44    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
  50.47  did key 
  50.47  did front false
  50.77  did front false
  50.77    app: window kept up by: dock
  50.77    app: dock over the game: whats-new
  50.77    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
  50.81  did key 
  50.81  did front true
  50.87  did move 
  50.87  did got 
  50.87  did front true
```

## craft-button, PoE 2

- the browser window is shown

![](pictures/craft-button-poe2-1.png)

```
   7.42    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-tools-poe2-88-94\user\Documents\My Games\Path of Exile 2
   7.43    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-tools-poe2-88-94\user\Documents\My Games\Path of Exile 2
   7.43    app: tools: none open, the browser window rests
   7.66  did front true
   7.66    app: window kept up by: the open overlay
   7.66    app: dock over the game: put away
   7.66    app: hotkey Shift + Space
   7.67    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
   7.70  did key 
   7.70  did front false
   7.70  did front false
   7.70    app: window kept up by: dock
   7.70    app: dock over the game: whats-new
   7.70    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   7.70    app: tools: none open, the browser window rests
   7.74  did key 
   7.74  did front true
   7.80  did move 
   7.80  did got 
   7.80  did front true
```

## save-search, PoE 2

- the bookmark is there

![](pictures/save-search-poe2-1.png)

```
   6.47  did up 
   6.47  did up 
   6.47  did up 
   6.47  did front true
   6.48    app: window kept up by: the open overlay
   6.48    app: dock over the game: put away
   6.48    app: hotkey Shift + Space
   6.48    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
   6.51  did key 
   6.51  did front false
   6.83  did front false
   6.83    app: window kept up by: dock
   6.83    app: dock over the game: whats-new
   6.83    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   6.83    app: tools: none open, the browser window rests
   6.87  did key 
   6.87  did front true
   6.93  did move 
   6.93  did got 
   6.93  did front true
```

## shared-trade-limit, PoE 2

- and counts the price check's searches: Searches
0/100 · 1 s

![](pictures/shared-trade-limit-poe2-1.png)

```
  26.14  did move 
  26.14  did up 
  26.14  did up 
  26.14  did up 
  26.14  did front false
  26.59    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-tools-poe2-90-96\user\Documents\My Games\Path of Exile 2
  26.59    app: tools: none open, the browser window waits
  26.60    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
  26.72  did front false
  26.72  did front false
  26.73    app: window kept up by: dock
  26.73    app: dock over the game: whats-new, net-worth
  26.73    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  26.73    app: tools: none open, the browser window rests
  26.75    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-tools-poe2-90-96\user\Documents\My Games\Path of Exile 2
  26.76  did key 
  26.76  did front true
  26.83  did move 
  26.83  did got 
  26.83  did front true
```

## ctrl-w, PoE 2

- and leaves the other

![](pictures/ctrl-w-poe2-1.png)

```
   8.98    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["tool-92",[11,694,79,79]],["grip",[11,780,79,33]],["row-grip",[1218,1325,22,40]],["loot-filter",[547,140,1467,1159]],["Your rules",[573,194,70,44]],["Gear",[646,194,68,44]],["Style",[717,194,71,44]],["Price updates",[791,194,140,44]],["Preview",[934,194,95,44]],["Legend",[1032,194,89,44]],["History",[1124,194,93,44]],["find",[578,250,410,32]],["box Find any item, or paste one",[611,252,367,28]],["all",[584,315,82,28]],["l
   8.98  did front false
   8.98    app: dock where {"areas":[["icon whats-new",[1248,1325,43,43]],["icon loot-filter",[1299,1325,43,43]]],"words":[]}
   9.10    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-tools-poe2-92-98\user\Documents\My Games\Path of Exile 2
   9.44    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-tools-poe2-92-98\user\Documents\My Games\Path of Exile 2
   9.44    app: tools: none open, the browser window waits
   9.44    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]],["loot-filter",[547,140,1467,1159]],["Your rules",[573,194,70,44]],["Gear",[646,194,68,44]],["Style",[717,194,71,44]],["Price updates",[791,194,140,44]],["Preview",[934,194,95,44]],["Legend",[1032,194,89,44]],["History",[1124,194,93,44]],["find",[578,250,410,32]],["box Find any item, or paste one",[611,252,367,28]],["all",[584,315,82,28]],["ladder",[765,306,514,46]],["
   9.56  did front false
   9.56  did front false
   9.56    app: window kept up by: dock
   9.57    app: dock over the game: whats-new
   9.57    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   9.57    app: tools: none open, the browser window rests
   9.60  did key 
   9.60  did front true
   9.61    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
   9.61    app: dock where {"areas":[["icon whats-new",[1273,1325,43,43]]],"words":[]}
   9.66  did move 
   9.66  did got 
   9.66  did front true
```

## travel-and-whispers/whisper, PoE 2

- the game got Enter, the whisper, Enter:   Enter paste[@SellerChar Hi, I want to buy your 1 divine for my 178 chaos, a made-up whisper] Enter Enter Up Up Esc
- it says so

![](pictures/travel-and-whispers/whisper-poe2-1.png)

![](pictures/travel-and-whispers/whisper-poe2-2.png)

```
   6.84  did shot 0 0
   8.35  did up 
   8.35  did up 
   8.35  did up 
   8.35  did front true
   8.35  did item 
   8.41  did move 
   8.42    app: hotkey Ctrl + D
   8.43    app: check: copied 10.5 ms, built 10.7 ms
   8.43    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["instant-name",[2269,783,183,38]],["instant-price",[2110,830,450,185]],["instant-graph",[2110,1030,450,173]],["24h",[2279,1039,59,37]],["3d",[2344,1039,46,37]],["7d",[2396,1039,46,37]],["instant-badge",[2257,1156,207,37]]],"words":[["price 14.05",[2110,830,450,185]]]}
   8.44    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["instant-name",[1681,783,183,38]],["instant-price",[1522,830,502,185]],["instant-graph",[1522,1030,502,173]],["24h",[1691,1039,59,37]],["3d",[1756,1039,46,37]],["7d",[1808,1039,46,37]],["instant-badge",[1669,1156,207,37]]],"words":[["price 14.05",[1522,830,502,185]]]}
   8.44    app: window kept up by: a price card, the open overlay
   8.44    app: dock over the game: put away
   8.46  did key 
   8.47    app: steps: frame 12.0, render 12.0, painted 13.1, render 21.0, painted 21.5, frame 25.3, render 25.3, painted 25.8, frame 28.8, render 28.8, painted 29.1, frame 32.6, render 32.6, painted 32.9, frame 37.0, render 37.1, painted 37.5, frame 41.0, render 41.1, painted 41.4, frame 45.4, render 45.4, painted 45.6, frame 49.0, render 49.1, painted 49.4, frame 53.4
   8.76    app: check: copied 0.0 ms, built 0.7 ms
   8.76    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]],["scroll",[967,61,689,470]],["filters",[991,79,641,67]],["name",[991,79,143,36]],["num-8",[1499,80,132,34]],["word",[1511,81,56,32]],["less",[1569,81,18,32]],["box ",[1588,81,21,31]],["more",[1610,81,18,32]],["Exalted",[1005,160,126,29]],["Divine",[1132,160,119,29]],["Chaos",[1252,160,117,29]],["bulk-online",[1377,160,88,28]],["trade",[1544,159,87,31]],["bulk-seller",[1180,199,368,32]],["listed",[1563,199,57,32]],["bulk-each-0",[991,270,108,32]],["bulk-name-0",[1192,270,110,32]],["bulk-amount-0",[1375,272,69,27]],["box ",[1
   8.77    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-tools-poe2-94-100\user\Documents\My Games\Path of Exile 2
   8.79    app: steps: frame 2.6, render 2.7, painted 5.5, frame 8.3, render 8.4, painted 9.8, frame 11.2, render 11.2, painted 12.2, frame 15.7, render 15.7, painted 16.7, frame 20.0, render 20.0, painted 20.9, frame 23.5, render 23.6, painted 24.3, frame 27.7, render 27.8, painted 28.9, frame 32.2, render 32.2, painted 33.1, frame 36.6
   8.80  did key 
```

## small-price-check-bits/watch, PoE 2

- its menu has Watch

![](pictures/small-price-check-bits/watch-poe2-1.png)

```
  10.24    app: filters where C:\GitHub\woke\wt\native-app\spike\native\out\test\data\price-check-tools-poe2-95-101\user\Documents\My Games\Path of Exile 2
  10.24    app: tools: none open, the browser window rests
  10.27  did key 
  10.27  did front true
  10.28    app: window kept up by: the open overlay
  10.28    app: dock over the game: put away
  10.28    app: hotkey Shift + Space
  10.28    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-90",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
  10.31  did key 
  10.31  did front false
  10.31  did front false
  10.31    app: window kept up by: dock
  10.31    app: dock over the game: whats-new
  10.31    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
  10.31    app: tools: none open, the browser window rests
  10.35  did key 
  10.35  did front true
  10.41  did move 
  10.41  did got 
  10.41  did front true
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- price-check-window/speed: Today's app beside it: tools/compare.
- price-check-window: How fast it opens: see tools/compare.
- league-list: The leagues are made-up answers.
- listing-texts: Whether each says the right thing: the words are in the log.
- kept-tooltips: Which lines are lit in the comparison is only in the picture.
- private-league: The league is made up; its listings are the made-up answers.
- tooltips-by-name: The art and the look: see the pictures.
- mod-tiers: Which line is marked is only in the picture.
- poe-ninja-card: The prices are made-up answers.
- map-and-item-strips: Whether each warning is the right one.
- tooltips-by-name/you-have: The stash is made up.
- 24-h-prices: The saved prices are made up.
- your-listed-price: The listing is made up.
- your-own-stacked-deck-results: The 500 decks are made up.
- your-prices-as-a-check: The saved days are made up.
- trade-allowance: The limit is made up: 12 searches a minute.
- small-price-check-bits: The colour of the tick box is only in the pictures.
- shared-trade-limit: That nothing goes past the limit is in small-price-check-bits.
- wiki-in-item-info: What the wiki says: nothing of the internet is asked.
- undo-after-exclude: The account and what it lists are made up.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
