# Test of the native app, 2026-12-24 20:07 UTC

Build 51a64d993129, screen 2560x1440 at 150 %. 1 PASS, 2 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 13.9 | 21 of 21 |  |
| idle-cost | PoE 1 | FAIL | 302.2 | 7 of 9 | after the start: 78 ms or less in a minute, as today's app (and 1 more) |
| idle-cost | PoE 2 | FAIL | 302.1 | 8 of 9 | after the start: 78 ms or less in a minute, as today's app |

## idle-cost, PoE 1

- after the start: 78 ms or less in a minute, as today's app: 203 ms, by cycles 232.8 (app 94/108.8, browser 109/90.5, page 0/21.9, network 0/7.6, crash 0/1.5, storage 0/1.4, graphics 0/0.9). Woken by: log look 547, front look 479, refresh thread's look 60, performance reading 4, to the page: MAIN->CLIENT::log-entry 4, timer overlay/new_data.rs:70 2, from the page: CLIENT->MAIN::woke-request live-data-check 1, the page asks for /data/data-version.json 1, to the page: MAIN->CLIENT::woke-response 1
- after a tool and a price check: 78 ms or less in a minute, as today's app: 141 ms, by cycles 90 (app 125/77.4, browser 16/9.0, page 0/2.6, network 0/0.5, graphics 0/0.2, crash 0/0.2, storage 0/0.1). Woken by: log look 546, front look 478, refresh thread's look 60, performance reading 4, timer overlay/new_data.rs:70 2, to the page: MAIN->CLIENT::log-entry 1

![](pictures/idle-cost-poe1-1.png)

![](pictures/idle-cost-poe1-2.png)

```
 301.23  did move 
 301.24  did up 
 301.24  did up 
 301.24  did up 
 301.24  did front true
 301.25    app: window kept up by: the open overlay
 301.25    app: dock over the game: put away
 301.25    app: hotkey Shift + Space
 301.25    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
 301.28  did key 
 301.28  did front false
 301.58  did front false
 301.58    app: window kept up by: dock
 301.58    app: dock over the game: whats-new
 301.58    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
 301.62  did key 
 301.62  did front true
 301.68  did move 
 301.69  did got 
 301.69  did front true
```

## idle-cost, PoE 2

- after the start: 78 ms or less in a minute, as today's app: 406 ms, by cycles 333.4 (page 281/120.2, app 47/110.4, browser 78/90.6, network 0/8.1, crash 0/1.5, storage 0/1.4, graphics 0/1.2). Woken by: log look 547, front look 478, refresh thread's look 60, performance reading 4, to the page: MAIN->CLIENT::log-entry 4, timer overlay/new_data.rs:70 2, from the page: CLIENT->MAIN::woke-request live-data-check 1, the page asks for /data/data-version.json 1, to the page: MAIN->CLIENT::woke-response 1

![](pictures/idle-cost-poe2-1.png)

```
 301.11  did move 
 301.11  did up 
 301.11  did up 
 301.11  did up 
 301.11  did front true
 301.12    app: window kept up by: the open overlay
 301.12    app: dock over the game: put away
 301.12    app: hotkey Shift + Space
 301.12    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1243,1325,22,40]]],"words":[]}
 301.15  did key 
 301.15  did front false
 301.47  did front false
 301.47    app: window kept up by: dock
 301.47    app: dock over the game: whats-new
 301.47    app: overlay where {"areas":[["row-grip",[1243,1325,22,40]]],"words":[]}
 301.51  did key 
 301.51  did front true
 301.57  did move 
 301.57  did got 
 301.57  did front true
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- idle-cost: The game itself was a stand-in, without a log being written. The first process, that starts the app again after a crash, isn't there in a test: it only waits.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
