# Test of the native app, 2026-12-25 04:50 UTC

Build 45901bef9a7f, screen 2560x1440 at 150 %. 11 PASS, 4 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14 | 21 of 21 |  |
| dock-cards | PoE 1 | PASS | 13.4 | 9 of 9 |  |
| kept-tooltips/toolbar | PoE 1 | FAIL | 16.4 | 5 of 6 | the second stays too |
| boss-runs-window | PoE 1 | PASS | 10.5 | 9 of 9 |  |
| boss-runs-numbers | PoE 1 | PASS | 13.4 | 9 of 9 |  |
| boss-runs-price-unit | PoE 1 | FAIL | 11.4 | 0 of 1 | on a row's price: its units under the row's own lines |
| boss-runs-kills | PoE 1 | PASS | 17.2 | 7 of 7 |  |
| boss-runs-arena | PoE 1 | PASS | 10.6 | 12 of 12 |  |
| dock-cards | PoE 2 | PASS | 13 | 9 of 9 |  |
| kept-tooltips/toolbar | PoE 2 | FAIL | 16.4 | 5 of 6 | the second stays too |
| boss-runs-window | PoE 2 | PASS | 10.5 | 9 of 9 |  |
| boss-runs-numbers | PoE 2 | PASS | 13.4 | 9 of 9 |  |
| boss-runs-price-unit | PoE 2 | FAIL | 11.4 | 0 of 1 | on a row's price: its units under the row's own lines |
| boss-runs-kills | PoE 2 | PASS | 17.3 | 7 of 7 |  |
| boss-runs-arena | PoE 2 | PASS | 10.5 | 12 of 12 |  |

## kept-tooltips/toolbar, PoE 1

- the second stays too: ["kept-1",[466,268,643,274]]

![](pictures/kept-tooltips/toolbar-poe1-1.png)

```
  15.39  did move 
  15.39  did up 
  15.39  did up 
  15.39  did up 
  15.39  did front false
  15.51  did front false
  15.83  did front false
  15.83    app: the overlay is shut by overlay.rs:2027
  15.83    app: window kept up by: dock
  15.83    app: dock over the game: whats-new, challenges, boss-runs, session-analytics, wickerman
  15.83    app: overlay where {"areas":[["row-grip",[1116,1325,22,40]]],"words":[]}
  15.83    app: tools: none open, the browser window rests
  15.84    app: overlay where {"areas":[["row-grip",[1141,1325,22,40]]],"words":[]}
  15.84    app: dock where {"areas":[["icon whats-new",[1171,1325,43,43]],["icon challenges",[1222,1325,43,43]],["icon boss-runs",[1273,1325,43,43]],["icon session-analytics",[1324,1325,43,43]],["icon wickerman",[1375,1325,43,43]]],"words":[]}
  15.84    app: another one in front: in front is the game (0x446096e), the overlay is shut
  15.87  did key 
  15.87  did front true
  15.93  did move 
  15.93  did got 
  15.93  did front true
```

## boss-runs-price-unit, PoE 1

- on a row's price: its units under the row's own lines: icon whats-new, layout, all-tools, tool-2, tool-3, tool-18, grip, row-grip, woke-boss-runs, tier, 0, 1, 2, 3, sort, skip-thin, search-trade, bosses, boss-nightmare-abomination, value, estimate, boss-nightmare-fortress, boss-nightmare-citadel, boss-nightmare-sanctuary, boss-atziri, varies, boss-nightmare-ziggurat, boss-uber-incarnation-of-fear, boss-uber-incarnation-of-neglect, boss-uber-eater, boss-uber-exarch, boss-uber-shaper, boss-uber-cortex, boss-uber-uber-elder, boss-uber-sirus, mine, entry, loot, profit, run-time, per-hour, boss-tabs, tab-Drops, tab-My kills, tab-Rates & sources, page-uber-exarch-Drops, drop-The Celestial Brace, leave, more, chance, price-0, cost, per-run, drop-Forbidden Flame, mode-1, price-1, drop-Archive Reliquary Key, price-2, drop-Exceptional Eldritch Ember, price-3

![](pictures/boss-runs-price-unit-poe1-1.png)

```
   3.63    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQXJtb3Vycy9HbG92ZXMvVWJlclNlYXJpbmdFeGFyY2hHbG92ZXMiLCJ3IjoyLCJoIjoyLCJzY2FsZSI6MX1d/47d365fea7/UberSearingExarchGloves.png
   3.63    app: asked: web.poecdn.com/gen/image/WzI4LDE0LHsiZiI6IjJESXRlbXMvTWFwcy9Cb3NzS2V5QnJlcXVlbCIsInNjYWxlIjoxfV0/69f4dc2d20/BossKeyBrequel.png
   3.63    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvUXVlc3RJdGVtcy9Cb3NzRW50cmFuY2VLZXlNdXJkZXJvdXMiLCJzY2FsZSI6MX1d/8c71224880/BossEntranceKeyMurderous.png
   3.63    app: asked: web.poecdn.com/gen/image/WzI4LDE0LHsiZiI6IjJESXRlbXMvTWFwcy9TZWFyaW5nRXhhcmNoRm9pbCIsInNjYWxlIjoxfV0/76bce43f6c/SearingExarchFoil.png
   3.63    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvSmV3ZWxzL1B1enpsZVBpZWNlSmV3ZWxfQ2xlYW5zaW5nRmlyZSIsInciOjEsImgiOjEsInNjYWxlIjoxfV0/ddfe57ac90/PuzzlePieceJewel_CleansingFire.png
   3.63    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvQ2xlYW5zaW5nRmlyZU9yYlJhbms0Iiwic2NhbGUiOjF9XQ/c2c828fa16/CleansingFireOrbRank4.png
   3.63    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvRWxkcml0Y2hBbm51bG1lbnRPcmIiLCJzY2FsZSI6MX1d/b58add03eb/EldritchAnnulmentOrb.png
   3.63    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvRWxkcml0Y2hDaGFvc09yYiIsInNjYWxlIjoxfV0/98091fc653/EldritchChaosOrb.png
   3.63    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQW11bGV0cy9QaW5uYWNsZUZyYWdtZW50RXhhcmNoIiwidyI6MSwiaCI6MSwic2NhbGUiOjF9XQ/0da90fe2d1/PinnacleFragmentExarch.png
   3.63    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQXJtb3Vycy9Cb290cy9VYmVyU2VhcmluZ0V4YXJjaEJvb3QiLCJ3IjoyLCJoIjoyLCJzY2FsZSI6MX1d/705e9f657f/UberSearingExarchBoot.png
   3.63    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvV2VhcG9ucy9Ud29IYW5kV2VhcG9ucy9TdGF2ZXMvSW50cmVwaWR1c0RvbG9yZW0iLCJ3IjoyLCJoIjo0LCJzY2FsZSI6MX1d/8244c5f079/IntrepidusDolorem.png
   3.63    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvRWxkcml0Y2hFeGFsdGVkT3JiIiwic2NhbGUiOjF9XQ/2da131e652/EldritchExaltedOrb.png
   3.63    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvRGl2aW5hdGlvbi9JbnZlbnRvcnlJY29uIiwidyI6MSwiaCI6MSwic2NhbGUiOjF9XQ/f34bf8cbb5/InventoryIcon.png
   3.63    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQW11bGV0cy9Bc2NlbmRhbmNlQW11bGV0IiwidyI6MSwiaCI6MSwic2NhbGUiOjF9XQ/60368620d5/AscendanceAmulet.png
   3.63    app: asked: web.poecdn.com/gen/image/WzMwLDE0LHsiZiI6IjJESXRlbXMvR2Vtcy9TdXBwb3J0L092ZXJoZWF0U3VwcG9ydCIsInciOjEsImgiOjEsInNjYWxlIjoxLCJnZSI6dHJ1ZX1d/b74bfe9994/OverheatSupport.png
   4.41  did click 
   4.78    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-boss-runs",[769,217,1467,1150]],["tier",[796,283,305,30]],["0",[796,283,49,30]],["1",[846,283,62,30]],["2",[909,283,85,30]],["3",[995,283,106,30]],["sort",[1111,283,250,30]],["0",[1111,283,93,30]],["1",[1205,283,85,30]],["2",[1291,283,70,30]],["skip-thin",[1371,286,206,24]],["search-trade",[1587,286,145,24]],["bosses",[784,326,345,1026]],["boss-nightmare-abomina
   4.81  did right 
   7.89  ## picture taken
   7.90  did shot 0 0
```

## kept-tooltips/toolbar, PoE 2

- the second stays too: ["kept-1",[441,268,694,265]]

![](pictures/kept-tooltips/toolbar-poe2-1.png)

```
  15.38  did move 
  15.38  did up 
  15.38  did up 
  15.38  did up 
  15.38  did front false
  15.51  did front false
  15.82  did front false
  15.82    app: the overlay is shut by overlay.rs:2027
  15.82    app: window kept up by: dock
  15.82    app: dock over the game: whats-new, mechanics, boss-runs, session-analytics
  15.82    app: overlay where {"areas":[["row-grip",[1141,1325,22,40]]],"words":[]}
  15.82    app: tools: none open, the browser window rests
  15.83    app: overlay where {"areas":[["row-grip",[1167,1325,22,40]]],"words":[]}
  15.83    app: dock where {"areas":[["icon whats-new",[1197,1325,43,43]],["icon mechanics",[1248,1325,43,43]],["icon boss-runs",[1299,1325,43,43]],["icon session-analytics",[1350,1325,43,43]]],"words":[]}
  15.84    app: another one in front: in front is the game (0x6310780), the overlay is shut
  15.86  did key 
  15.86  did front true
  15.92  did move 
  15.92  did got 
  15.92  did front true
```

## boss-runs-price-unit, PoE 2

- on a row's price: its units under the row's own lines: icon whats-new, layout, all-tools, tool-2, tool-3, tool-18, grip, row-grip, woke-boss-runs, sort, 0, 1, 2, bosses, boss-poe2-arbiter-of-ash, value, boss-poe2-xesht, boss-poe2-king-in-the-mists, boss-poe2-kulemak, boss-poe2-arbiter-of-divinity, boss-poe2-aberration, boss-poe2-bodach, boss-poe2-sevira, boss-poe2-raven-trickster, boss-poe2-atziri, boss-poe2-trialmaster, boss-poe2-olroth, boss-poe2-zarokh, boss-poe2-geonor, boss-poe2-jamanra, boss-poe2-doryani, boss-poe2-manoki, boss-poe2-tasgul, boss-poe2-vandroth, mine, entry, loot, profit, run-time, per-hour, boss-tabs, tab-Drops, tab-My kills, tab-Rates & sources, page-poe2-xesht-Drops, drop-Beyond Reach, leave, more, chance, price-0, cost, per-run, drop-Choir of the Storm, price-1, drop-Controlled Metamorphosis, price-2, drop-Hand of Wisdom and Action, price-3, drop-Skin of the Loyal, price-4

![](pictures/boss-runs-price-unit-poe2-1.png)

```
   3.62    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvUHJlY3Vyc29yU2VlZEVnZ0NvbWJpbmVkIiwic2NhbGUiOjEsInJlYWxtIjoicG9lMiJ9XQ/789160e327/PrecursorSeedEggCombined.png
   3.62    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvUXVlc3RJdGVtcy9LYWxndXVyYW5Ucmlza2VsbGlvbiIsInciOjIsImgiOjIsInNjYWxlIjoxLCJyZWFsbSI6InBvZTIifV0/911e9a6178/KalguuranTriskellion.png
   3.62    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvUml0dWFsL1JpdHVhbEVmZmlneVBpZWNlcyIsInNjYWxlIjoxLCJyZWFsbSI6InBvZTIifV0/6fb287c8f4/RitualEffigyPieces.png
   3.62    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvQ29ucXVlcm9yc29mV3JhZWNsYXN0L1NldmlyYXNGaXJzdFNpZ25ldCIsInNjYWxlIjoxLCJyZWFsbSI6InBvZTIifV0/abb6616271/SevirasFirstSignet.png
   3.62    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvRXhwZWRpdGlvbjIvRXhwZWRpdGlvbkxvZ2Jvb2s1Iiwic2NhbGUiOjEsInJlYWxtIjoicG9lMiJ9XQ/841a5e9622/ExpeditionLogbook5.png
   3.62    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvUXVpdmVycy9VbmlxdWVzL0JyZWFjaFF1aXZlciIsInciOjIsImgiOjMsInNjYWxlIjoxLCJyZWFsbSI6InBvZTIifV0/32d8ded0e1/BreachQuiver.png
   3.62    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvTWFwcy9UYW5nYW1henVLZXkiLCJ3IjoxLCJoIjoxLCJzY2FsZSI6MSwicmVhbG0iOiJwb2UyIn1d/64ddcf20c8/TangamazuKey.png
   3.62    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQXJtb3Vycy9HbG92ZXMvVW5pcXVlcy9IYW5kT2ZXaXNkb21BbmRBY3Rpb24iLCJ3IjoyLCJoIjoyLCJzY2FsZSI6MSwicmVhbG0iOiJwb2UyIn1d/4445974994/HandOfWisdomAndAction.png
   3.62    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvSmV3ZWxzL0JyZWFjaEpld2VsIiwidyI6MSwiaCI6MSwic2NhbGUiOjEsInJlYWxtIjoicG9lMiJ9XQ/9c17747ff2/BreachJewel.png
   3.62    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQXJtb3Vycy9Cb2R5QXJtb3Vycy9VbmlxdWVzL1NraW5PZlRoZUxveWFsIiwidyI6MiwiaCI6Mywic2NhbGUiOjEsInJlYWxtIjoicG9lMiJ9XQ/710deb59df/SkinOfTheLoyal.png
   3.62    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQW11bGV0cy9VbmlxdWVzL0Nob2lyT2ZUaGVTdG9ybSIsInciOjEsImgiOjEsInNjYWxlIjoxLCJyZWFsbSI6InBvZTIifV0/59c9c7bfc8/ChoirOfTheStorm.png
   3.62    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQW11bGV0cy9VbmlxdWVzL1RoZVBhbmRlbW9uaXVzIiwidyI6MSwiaCI6MSwic2NhbGUiOjEsInJlYWxtIjoicG9lMiJ9XQ/5757408698/ThePandemonius.png
   3.62    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQW11bGV0cy9VbmlxdWVzL1hvcGhzQmxvb2QiLCJ3IjoxLCJoIjoxLCJzY2FsZSI6MSwicmVhbG0iOiJwb2UyIn1d/2e10b554f9/XophsBlood.png
   3.62    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvTWFwcy9Ud2lsaWdodE9yZGVyUmVsaXF1YXJ5S2V5QnJlYWNoIiwic2NhbGUiOjEsInJlYWxtIjoicG9lMiJ9XQ/866c9d5c45/TwilightOrderReliquaryKeyBreach.png
   4.40  did click 
   4.78    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-boss-runs",[769,217,1467,1120]],["sort",[796,283,250,30]],["0",[796,283,93,30]],["1",[890,283,85,30]],["2",[976,283,70,30]],["bosses",[784,326,345,996]],["boss-poe2-arbiter-of-ash",[784,456,333,44]],["value",[1094,466,15,24]],["boss-poe2-xesht",[784,501,333,44]],["value",[1094,511,15,24]],["boss-poe2-king-in-the-mists",[784,546,333,44]],["value",[1094,556,15,24]
   4.82  did right 
   5.30    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-boss-runs",[769,217,1467,1120]],["sort",[796,283,250,30]],["0",[796,283,93,30]],["1",[890,283,85,30]],["2",[976,283,70,30]],["bosses",[784,326,345,996]],["boss-poe2-arbiter-of-ash",[784,456,333,44]],["value",[1094,466,15,24]],["boss-poe2-xesht",[784,501,333,44]],["value",[1094,511,15,24]],["boss-poe2-king-in-the-mists",[784,546,333,44]],["value",[1094,556,15,24]
   7.88  ## picture taken
   7.90  did shot 0 0
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- dock-cards: Step done is pressed in campaign-guide. The character switch and the gems are only in the picture.
- kept-tooltips/toolbar: The word's own card (Alt + click): it's tried, and in the pictures, only where the drop has a word that has one.
- boss-runs-window: That the numbers are right: the tests hold them against today's app.
- boss-runs-price-unit: That every other window shows it too.
- boss-runs-arena: The item's own menu on the card: that is in dock-cards.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
