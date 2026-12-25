# Test of the native app, 2026-12-25 04:53 UTC

Build 45901bef9a7f, screen 2560x1440 at 150 %. 11 PASS, 2 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 13.8 | 21 of 21 |  |
| map-and-item-strips/one-set | PoE 1 | PASS | 35 | 9 of 9 |  |
| map-mods-window | PoE 1 | PASS | 23.8 | 9 of 9 |  |
| map-mods-tabs | PoE 1 | PASS | 11.4 | 8 of 8 |  |
| map-mods-saved | PoE 1 | PASS | 14.9 | 3 of 3 |  |
| map-check-card | PoE 1 | FAIL | 12.1 | 10 of 11 | Map mods opens from it |
| map-check-place | PoE 1 | PASS | 13.6 | 5 of 5 |  |
| map-and-item-strips/one-set | PoE 2 | PASS | 34.6 | 9 of 9 |  |
| map-mods-window | PoE 2 | PASS | 23.6 | 9 of 9 |  |
| map-mods-tabs | PoE 2 | PASS | 13.5 | 10 of 10 |  |
| map-mods-saved | PoE 2 | PASS | 14.8 | 3 of 3 |  |
| map-check-card | PoE 2 | FAIL | 12.1 | 10 of 11 | Map mods opens from it |
| map-check-place | PoE 2 | PASS | 13.6 | 5 of 5 |  |

## map-check-card, PoE 1

- Map mods opens from it: row-grip

![](pictures/map-check-card-poe1-1.png)

```
  11.16    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-map-mods",[769,217,1294,1216]],["map-mods-tabs",[795,282,1242,42]],["tab-Maps",[806,282,64,42]],["tab-Heist",[900,282,64,42]],["tab-Charts",[994,282,79,42]],["tab-Planner",[1103,282,75,42]],["find",[800,336,464,32]],["box Filter 310 map mods",[833,338,421,28]],["filter",[1276,337,301,30]],["0",[1276,337,49,30]],["1",[1326,337,80,30]],["2",[1407,337,80,30]],["3",
  11.18  did key 
  11.18  did front false
  11.21    app: the overlay is open, the mouse is on it
  11.21    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvU2NhcmFicy9Ob3JtYWxTY2FyYWJCZWFzdHMiLCJzY2FsZSI6MX1d/0d5c9d2d30/NormalScarabBeasts.png
  11.21    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvQ3VycmVuY3lVcGdyYWRlVG9SYXJlIiwic2NhbGUiOjF9XQ/0c72cd1d44/CurrencyUpgradeToRare.png
  11.21    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvU2NhcmFicy9MZXNzZXJTY2FyYWJTdHJvbmdib3hlcyIsInNjYWxlIjoxfV0/137917584a/LesserScarabStrongboxes.png
  11.21    app: asked: web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvRGl2aW5hdGlvbi9EZWNrIiwic2NhbGUiOjF9XQ/8e83aea79a/Deck.png
  11.48  did front false
  11.48    app: the overlay is shut by overlay.rs:2027
  11.48    app: window kept up by: dock
  11.48    app: dock over the game: whats-new
  11.49    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
  11.49    app: tools: none open, the browser window rests
  11.50    app: another one in front: in front is the game (0x75106cc), the overlay is shut
  11.52  did key 
  11.52  did front true
  11.58  did move 
  11.58  did got Ctrl+C Ctrl+C
  11.58  did front true
```

## map-check-card, PoE 2

- Map mods opens from it: row-grip

![](pictures/map-check-card-poe2-1.png)

```
  11.18  did front true
  11.19    app: window kept up by: the open overlay
  11.19    app: dock over the game: put away
  11.19    app: hotkey Shift + Space
  11.20    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1243,1325,22,40]],["woke-map-mods",[769,217,1294,1216]],["map-mods-tabs",[795,282,1242,42]],["tab-Waystones",[806,282,109,42]],["tab-Tablets",[945,282,65,42]],["tab-Planner",[1040,282,75,42]],["tab-Juice",[1145,282,46,42]],["tab-Trials",[1221,282,55,42]],["tab-Expedition",[1306,282,93,42]],["find",[800,336,635,32]],["box Find a waystone mod",[833,338,592,28]],["filter",[1447,337,130,30]
  11.22  did key 
  11.22  did front false
  11.24    app: the overlay is open, the mouse is on it
  11.52  did front false
  11.53    app: the overlay is shut by overlay.rs:2027
  11.53    app: window kept up by: dock
  11.53    app: dock over the game: whats-new
  11.53    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
  11.53    app: tools: none open, the browser window rests
  11.54    app: another one in front: in front is the game (0x6510a6e), the overlay is shut
  11.56  did key 
  11.56  did front true
  11.63  did move 
  11.63  did got Ctrl+C Ctrl+C
  11.63  did front true
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- map-mods-window: That the search finds the right maps in the real stash: the tests hold it against today's app.
- map-mods-tabs: How they look: the pictures.
- map-mods-saved: The Regex library itself.
- map-check-card: What a map of every kind says: the tests hold the verdicts against today's app.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
