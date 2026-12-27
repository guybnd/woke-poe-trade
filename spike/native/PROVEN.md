# What is proven on Windows

On the test laptop: i9-12900H, 2560x1440 at 150 % scale and 240 Hz, over a stand-in game window, with a copy of real settings. Not over the real game yet.

"Opens" means: opened from All tools, contents on the page and the browser window visible, closed with ×, gone, opened again. Pictures were looked at for some windows only, marked "seen".

## Windows, build 8362ecc3d (24 December)

| Window | PoE 1 | PoE 2 |
|---|---|---|
| Market | opens | opens |
| Sessions | opens | opens |
| Boss runs | opens | opens, seen |
| Map mods | opens | opens, seen |
| League mechanics | opens, seen | opens |
| PoB builds | opens | opens |
| Trade searches | opens, the trade site inside it not tried | the same |
| Jewel searcher | opens | opens |
| Regex library | opens, poe.re inside it not tried | the same |
| Expedition Solver | not in this game | opens, seen; no scan tried |
| Essence scan | opens; no scan tried | not in this game |
| Flips, Disenchant, Soul cores, Wickerman, Scrying | opens | not in this game |
| Labyrinth, Lab gems, Watcher's Eye finder | opens | not in this game |
| Challenges | opens, seen; the guide inside it not tried | not in this game |
| Run timer | empty while Campaign is on the dock, as the page is written | strip shows, seen; no × on it, so closing not tried |
| Atlas strategies | FAILS: opens empty, nothing drawn. Cause not known | not in this game |
| Settings | FAILS: never opens from the dock. Being fixed | FAILS, the same |

Not tried: Stacked decks, Item lookup, Craft, Search, Map check, the loot filter's window moving and resizing.

## The rest

| What | Game | Result | Build |
|---|---|---|---|
| First start takes over today's settings | one start, for both | every field the same, today's folder unchanged | 278c1ad8a |
| Price check by hotkey, 42 presses, no fade, no search | both | window readable after 21.4 ms (PoE 1) and 21.5 ms (PoE 2) | dfa175190, its page not loaded |
| Sign-in window, login kept over restarts | shared | works | 97b5da5cf; `signed-in` again on 55adee3ba |
| Signed-in price check with live listings | both | works in both; two narrow PoE 1 searches gave 0 listings, not compared yet | 97b5da5cf |
| `start.cmd` with today's app open | shared | asks to quit it, Cancel ends native. Going on from there not tried | 55adee3ba |
| Screen reader's tests | both | all pass; reads the saved screens as today's | d0ecdfe50 |

Not tried yet: setup, changing a setting, builds and Path of Building, other sites inside a window, the game's log, coming back after a crash, scans, quitting by the icon, the overlay's own faults seen in today's app.
