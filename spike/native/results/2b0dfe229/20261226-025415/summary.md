# Test of the native app, 2026-12-25 15:54 UTC

Build 78d209f6cd08, screen 2560x1440 at 150 %. 13 PASS, 27 FAIL, 1 NOT REACHED.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 16.5 | 21 of 21 |  |
| dock-lines | PoE 1 | FAIL | 35.5 | 9 of 10 | nobody in front |
| overlay-keys | PoE 1 | FAIL | 18.3 | 0 of 1 | it ended with 1, not at its end |
| site-keys | PoE 1 | FAIL | 23.6 | 3 of 6 | Ctrl+W on a site goes back to the game (and 2 more) |
| listing-texts/scrolled | PoE 1 | FAIL | 19.4 | 3 of 4 | line undefined, brought there by the wheel, has its own |
| league-choice | PoE 1 | FAIL | 14.8 | 5 of 6 | it is the one searched |
| poe-ninja-card | PoE 1 | FAIL | 9.6 | 4 of 5 | a click on it opens the graph |
| shared-trade-limit | PoE 1 | PASS | 27.9 | 4 of 4 |  |
| price-check-window/pinned-beside | PoE 1 | FAIL | 10.7 | 19 of 20 | and lies over the check |
| filter-dock-icon | PoE 1 | FAIL | 4.8 | 2 of 3 | object null is not iterable (cannot read property Symbol(Symbol.iterator)) |
| dock-size-and-theme | PoE 1 | FAIL | 31.1 | 4 of 5 | the page's look follows |
| app-log | PoE 1 | FAIL | 16.7 | 11 of 12 | the game still gets those keys |
| taking-over-your-settings/your-own-checks | PoE 1 | FAIL | 22.1 | 5 of 6 | which opens |
| sites-in-two-windows | PoE 1 | FAIL | 21.8 | 1 of 2 | and so it does each time the overlay was shut and opened, three times |
| alert-live-search | PoE 1 | FAIL | 35.4 | 11 of 12 | one at the trade site, whose browser can't start: it says that it stopped |
| craft-scratch | PoE 1 | PASS | 13 | 8 of 8 |  |
| craft-item | PoE 1 | PASS | 15 | 19 of 19 |  |
| forbidden-pairs | PoE 1 | FAIL | 16.1 | 2 of 3 | the jewel's tooltip has its name |
| poe-1-tool-windows | PoE 1 | FAIL | 28.8 | 11 of 12 | its line has a tooltip |
| market | PoE 1 | PASS | 30.9 | 17 of 17 |  |
| unidentified-uniques | PoE 1 | PASS | 5.3 | 5 of 5 |  |
| lab | PoE 1 | PASS | 14.5 | 10 of 10 |  |
| dock-lines | PoE 2 | FAIL | 37.2 | 9 of 10 | nobody in front |
| overlay-keys | PoE 2 | FAIL | 18.2 | 0 of 1 | it ended with 1, not at its end |
| site-keys | PoE 2 | FAIL | 22.9 | 3 of 6 | Ctrl+W on a site goes back to the game (and 2 more) |
| listing-texts/scrolled | PoE 2 | NOT REACHED | 34.8 | 0 of 0 | the wheel moves no line with letters of 45: 10 fit |
| league-choice | PoE 2 | FAIL | 15 | 5 of 6 | it is the one searched |
| poe-ninja-card | PoE 2 | FAIL | 10 | 4 of 5 | a click on it opens the graph |
| undo-after-exclude | PoE 2 | PASS | 30.8 | 5 of 5 |  |
| shared-trade-limit | PoE 2 | PASS | 28 | 4 of 4 |  |
| price-check-window/pinned-beside | PoE 2 | FAIL | 10.7 | 19 of 20 | and lies over the check |
| filter-dock-icon | PoE 2 | FAIL | 4.8 | 2 of 3 | object null is not iterable (cannot read property Symbol(Symbol.iterator)) |
| dock-size-and-theme | PoE 2 | FAIL | 31.3 | 4 of 5 | the page's look follows |
| app-log | PoE 2 | FAIL | 16.4 | 11 of 12 | the game still gets those keys |
| taking-over-your-settings/your-own-checks | PoE 2 | FAIL | 22.1 | 5 of 6 | which opens |
| sites-in-two-windows | PoE 2 | FAIL | 21.9 | 1 of 2 | and so it does each time the overlay was shut and opened, three times |
| alert-live-search | PoE 2 | FAIL | 35.4 | 11 of 12 | one at the trade site, whose browser can't start: it says that it stopped |
| craft-scratch | PoE 2 | PASS | 13 | 8 of 8 |  |
| craft-item | PoE 2 | PASS | 15.1 | 19 of 19 |  |
| market | PoE 2 | PASS | 29.9 | 17 of 17 |  |
| unidentified-uniques | PoE 2 | PASS | 5.3 | 5 of 5 |  |

## dock-lines, PoE 1

- nobody in front: a line with no key or click behind it is dropped and told, and not typed later: app ["rig did chat hello: open=false active=false pinned=false hidden=false"], game ["press", "let go"], in front WokeActsGame 0x1a7094a of process 29496

![](pictures/dock-lines-poe1-1.webp)

```
  19.60    app: rig why away
  19.60    app: a note was shown
  19.60    app: note: Not sent: "hello". The game wasn't in front, try again.
  19.60    app: window kept up by: rig, dock
  19.60    app: dock over the game: a note
  19.63    app: overlay where {"areas":[],"words":[["Not sent: \"hello\". The game wasn't in front, try again.",[1096,1338,373,27]]]}
  21.15  FAIL nobody in front: a line with no key or click behind it is dropped and told, and not typed later: app ["rig did chat hello: open=false active=false pinned=false hidden=false"], game ["press", "let go"], in front WokeActsGame 0x1a7094a of process 29496
  21.23  ## picture taken
  22.40    app: rig did chat hello: open=false active=false pinned=false hidden=false
  22.65    app: nobody had the front, so the game was asked back: SetForegroundWindow returned false
  22.65    app: dropped a chat command: the game didn't take the keyboard
  22.65    app: rig dropped hello
  22.65    app: rig why away
  22.65    app: a note was shown
  22.65    app: note: Not sent: "hello". The game wasn't in front, try again.
  22.65    app: nobody had the front, so the game was asked back: SetForegroundWindow returned true
  22.65    app: hotkey F5
  23.79  PASS nobody in front: F5 still works after such a line, and types only its own: app ["rig did chat hello: open=false active=false pinned=false hidden=false", "nobody had the front, so the game was asked back: SetForegroundWindow returned false", "dropped a chat command: the game didn't take the keyboard", "rig dropped hello", "rig why away", "a note was shown", "note: Not sent: \"hello\". The game wasn't in front, try again.", "nobody had the front, so the game was asked back: SetForegroundWindow returned true", "hotkey F5"], game ["-F5", "+Enter", "-Enter", "+Ctrl", "+V", "paste[/hid
  23.79  PASS no key stuck after F5 after a refused line: the game thinks [], Windows says []
  24.58    app: another one in front: in front is another window (0xaae03a8), the overlay is shut
```

## overlay-keys, PoE 1

- it ended with 1, not at its end

```
  17.39              ^
  17.39  
  17.39  TypeError: fetch failed
  17.39      at node:internal/deps/undici/undici:15503:13
  17.39      at process.processTicksAndRejections (node:internal/process/task_queues:103:5)
  17.39      at async Object.look (file:///C:/GitHub/woke/wt/native-app/spike/native/tools/drive/drive.mjs:23:23)
  17.39      at async file:///C:/GitHub/woke/wt/native-app/spike/native/tools/drive/keys.mjs:10:1 {
  17.39    [cause]: Error: connect ECONNREFUSED 127.0.0.1:9555
  17.39        at TCPConnectWrap.afterConnect [as oncomplete] (node:net:1638:16) {
  17.39      errno: -4078,
  17.39      code: 'ECONNREFUSED',
  17.39      syscall: 'connect',
  17.39      address: '127.0.0.1',
  17.39      port: 9555
  17.39    }
  17.39  }
  17.39  
  17.39  Node.js v22.24.0
  17.71  ## left keys=[] clipboard=untouched
no picture overlay-keys-poe1-1.png: the test program had ended
```

## site-keys, PoE 1

- Ctrl+W on a site goes back to the game
- the site has the keyboard before Shift+Space: ["key KeyA","key Ctrl+ControlLeft"]
- the site has the keyboard before Ctrl+Space: ["key KeyA","key Ctrl+ControlLeft"]

![](pictures/site-keys-poe1-1.webp)

![](pictures/site-keys-poe1-2.webp)

![](pictures/site-keys-poe1-3.webp)

```
  21.76  did front false
  21.88  did front false
  22.19  did front false
  22.19  did front false
  22.25  did front false
  22.32  did front false
  22.38  did front false
  22.44  did front false
  22.50  did front false
  22.51    app: the overlay is shut by overlay.rs:1064
  22.51    app: window kept up by: dock
  22.51    app: dock over the game: whats-new, net-worth
  22.51    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  22.51    app: tools: none open, the browser window rests
  22.52    app: another one in front: in front is the game (0x145080a), the overlay is shut
  22.55  did key 
  22.55  did front true
  22.61  did move 
  22.61  did got 
  22.61  did front true
```

## listing-texts/scrolled, PoE 1

- line undefined, brought there by the wheel, has its own: wanted undefined, there is seller2#1234 | seller3#1234 | seller4#1234 | seller0#1234 | seller1#1234 | seller5#1234 | Sold by seller5
2 listings from 1 seller
Every listing here is over a week old, so it may be gone | wiki, trade, copy, price check

![](pictures/listing-texts/scrolled-poe1-1.webp)

```
   2.75  did front false
   2.77    app: the overlay is open, the mouse is on it
   3.05  did front false
   3.05  did front false
   3.11  did front false
   3.17  did front false
   3.23  did front false
   3.30  did front false
   3.36  did front false
   3.37    app: the overlay is shut by overlay.rs:1064
   3.37    app: window kept up by: dock
   3.37    app: dock over the game: whats-new, net-worth
   3.37    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   3.38    app: another one in front: in front is the game (0xc4038a), the overlay is shut
   3.41  did key 
   3.41  did front true
   3.47  did move 
   3.47  did got 
   3.47  did front true
```

## league-choice, PoE 1

- it is the one searched

![](pictures/league-choice-poe1-1.webp)

```
   6.58  did front false
   6.60    app: the overlay is open, the mouse is on it
   6.88  did front false
   6.88  did front false
   6.95  did front false
   7.01  did front false
   7.07  did front false
   7.13  did front false
   7.20  did front false
   7.20    app: the overlay is shut by overlay.rs:1064
   7.20    app: window kept up by: dock
   7.20    app: dock over the game: whats-new, net-worth
   7.20    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   7.21    app: another one in front: in front is the game (0x6ed0074), the overlay is shut
   7.24  did key 
   7.24  did front true
   7.30  did move 
   7.30  did got Ctrl+C Ctrl+C
   7.30  did front true
```

## poe-ninja-card, PoE 1

- a click on it opens the graph

![](pictures/poe-ninja-card-poe1-1.webp)

```
   8.39  did front false
   8.42    app: the overlay is open, the mouse is on it
   8.70  did front false
   8.70  did front false
   8.76  did front false
   8.82  did front false
   8.88  did front false
   8.95  did front false
   9.01  did front false
   9.01    app: the overlay is shut by overlay.rs:1064
   9.01    app: window kept up by: dock
   9.01    app: dock over the game: whats-new, net-worth
   9.01    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   9.02    app: another one in front: in front is the game (0x6f30074), the overlay is shut
   9.05  did key 
   9.05  did front true
   9.11  did move 
   9.11  did got Ctrl+C
   9.11  did front true
```

## price-check-window/pinned-beside, PoE 1

- and lies over the check: 27 % of 951,151,721,730 changed

![](pictures/price-check-window/pinned-beside-poe1-1.webp)

```
   9.46  did front false
   9.49    app: the overlay is open, the mouse is on it
   9.78  did front false
   9.78  did front false
   9.84  did front false
   9.90  did front false
   9.97  did front false
  10.03  did front false
  10.09  did front false
  10.09    app: the overlay is shut by overlay.rs:1064
  10.09    app: window kept up by: dock
  10.09    app: dock over the game: whats-new, net-worth
  10.10    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  10.10    app: tools: none open, the browser window rests
  10.10    app: another one in front: in front is the game (0xe307e6), the overlay is shut
  10.13  did key 
  10.13  did front true
  10.19  did move 
  10.19  did got 
  10.19  did front true
```

## filter-dock-icon, PoE 1

- object null is not iterable (cannot read property Symbol(Symbol.iterator))

![](pictures/filter-dock-icon-poe1-1.webp)

```
   2.60    app: hotkey Shift + Space
   2.61    app: window kept up by: the open overlay
   2.61    app: dock over the game: put away
   2.62    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-90",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1116,1325,22,40]]],"words":[]}
   2.64  did key 
   2.64  did front false
   2.64    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-90",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1090,1325,22,40]]],"words":[]}
   2.64    app: dock where {"areas":[["icon whats-new",[1120,1325,43,43]],["icon challenges",[1171,1325,43,43]],["icon session-analytics",[1222,1325,43,43]],["icon essence-scan",[1273,1325,43,43]],["icon loot-filter",[1324,1325,43,43]],["icon wickerman",[1375,1325,43,43]],["icon net-worth",[1426,1325,43,43]]],"words":[]}
   2.66    app: the overlay is open, the mouse is on it
   3.17  did move 
   3.26    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-90",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1090,1325,22,40]],["pin",[1797,1075,29,21]],["filter-keys",[1786,1114,32,32]],["level-0",[1348,1155,65,41]],["level-1",[1416,1155,64,41]],["level-2",[1483,1155,65,41]],["level-3",[1551,1155,64,41]],["level-4",[1618,1155,65,41]],["level-5",[1686,1155,64,41]],["level-6",[1753,1155,65,41]],["open",[1332,1272,502,37]]],"words":[["Loot filter",[1549,1072,103,27]],[
   3.26    app: dock where {"areas":[["icon whats-new",[1120,1325,43,43]],["icon challenges",[1171,1325,43,43]],["icon session-analytics",[1222,1325,43,43]],["icon essence-scan",[1273,1325,43,43]],["icon loot-filter",[1324,1325,43,43]],["icon wickerman",[1375,1325,43,43]],["icon net-worth",[1426,1325,43,43]],["card loot-filter",[1324,1059,518,258]]],"words":[]}
   3.84  did click 
   3.86    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-90",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1090,1325,22,40]],["shelf-icon-1",[1125,1284,27,27]],["shelf-close-1",[1431,1283,30,30]],["pin",[1797,1075,29,21]],["auto",[1650,1115,125,30]],["filter-keys",[1786,1114,32,32]],["level-0",[1348,1155,65,41]],["level-1",[1416,1155,64,41]],["level-2",[1483,1155,65,41]],["level-3",[1551,1155,64,41]],["level-4",[1618,1155,65,41]],["level-5",[1686,1155,64,41]],["lev
   3.86    app: dock where {"areas":[["icon whats-new",[1120,1325,43,43]],["icon challenges",[1171,1325,43,43]],["icon session-analytics",[1222,1325,43,43]],["icon essence-scan",[1273,1325,43,43]],["icon loot-filter",[1324,1325,43,43]],["icon wickerman",[1375,1325,43,43]],["icon net-worth",[1426,1325,43,43]],["button 1",[1125,1284,27,27]],["button 2",[1431,1283,30,30]],["card loot-filter",[1324,1059,518,258]]],"words":[]}
   4.02    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-90",[11,664,79,79]],["grip",[11,750,79,33]],["new-file",[1011,260,538,395]],["later",[1301,602,64,28]],["done",[1377,601,156,38]],["row-grip",[1090,1325,22,40]],["shelf-icon-1",[1125,1284,27,27]],["shelf-close-1",[1431,1283,30,30]],["pin",[1797,922,29,21]],["auto",[1650,962,125,30]],["filter-keys",[1786,961,32,32]],["level-0",[1348,1002,65,41]],["level-1",[1416,1002,64,41]],["level-2",[1483,1002,65,41]],["level-3",[
   4.02    app: dock where {"areas":[["icon whats-new",[1120,1325,43,43]],["icon challenges",[1171,1325,43,43]],["icon session-analytics",[1222,1325,43,43]],["icon essence-scan",[1273,1325,43,43]],["icon loot-filter",[1324,1325,121,43]],["icon wickerman",[1453,1325,43,43]],["icon net-worth",[1503,1325,44,43]],["button 1",[1125,1284,27,27]],["button 2",[1431,1283,30,30]],["card loot-filter",[1324,906,518,411]]],"words":[]}
   4.16  did shot 0 0
   4.22  ## picture taken
```

## dock-size-and-theme, PoE 1

- the page's look follows: undefined, then undefined

![](pictures/dock-size-and-theme-poe1-1.webp)

```
   6.33  did front false
   6.64  did front false
   6.64  did front false
   6.71  did front false
   6.77  did front false
   6.83  did front false
   6.89  did front false
   6.96  did front false
   6.96    app: the overlay is shut by overlay.rs:1064
   6.96    app: window kept up by: dock
   6.96    app: dock over the game: whats-new, challenges, net-worth
   6.96    app: overlay where {"areas":[["row-grip",[1167,1325,22,40]]],"words":[]}
   6.97    app: overlay where {"areas":[["row-grip",[1192,1325,22,40]]],"words":[]}
   6.97    app: dock where {"areas":[["icon whats-new",[1222,1325,43,43]],["icon challenges",[1273,1325,43,43]],["icon net-worth",[1324,1325,43,43]]],"words":[]}
   6.97    app: another one in front: in front is the game (0x7010074), the overlay is shut
   7.00  did key 
   7.00  did front true
   7.07  did move 
   7.07  did got 
   7.07  did front true
```

## app-log, PoE 1

- the game still gets those keys: w Home End

![](pictures/app-log-poe1-1.webp)

```
  15.66  did front false
  15.66  did front false
  15.66  did front false
  15.68    app: the overlay is open, the mouse is on it
  15.71  did front false
  15.77  did front false
  15.83  did front false
  15.89  did front false
  15.96  did front false
  16.02  did front false
  16.02    app: the overlay is shut by overlay.rs:1064
  16.02    app: window kept up by: dock
  16.02    app: dock over the game: whats-new, net-worth
  16.02    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  16.02    app: another one in front: in front is the game (0x95051a), the overlay is shut
  16.06  did key 
  16.06  did front true
  16.12  did move 
  16.12  did got 
  16.12  did front true
```

## taking-over-your-settings/your-own-checks, PoE 1

- which opens: row-grip, scroll, filters, name, rarity, corrupted, uncatalysed, filter-chip, num-6, word, swap, less, box , more, empty-7, row-5, unfold-5, tier-5, text, worth-5, min-5, box min, max-5, box max, any-value-5, slider-5, Any, Near, Top, row-6, tier-6, worth-6, min-6, max-6, any-value-6, slider-6, full-suffix, row-1, unfold-1, worth-1, min-1, max-1, any-value-1, slider-1, add-0, box Add a mod to search for…, new-group, all, fold, hidden, all-Base, all-Any, all-Near, all-Top, all-By value, tip-gone, count, who, bulk-only, coins

![](pictures/taking-over-your-settings/your-own-checks-poe1-1.webp)

```
  11.32    app: the overlay is open, the mouse is on it
  11.62  did front false
  11.62  did front false
  11.68  did front false
  11.74  did front false
  11.81  did front false
  11.87  did front false
  11.93  did front false
  11.93    app: the overlay is shut by overlay.rs:1064
  11.93    app: window kept up by: dock
  11.93    app: dock over the game: whats-new
  11.93    app: overlay where {"areas":[["row-grip",[1233,1325,16,31]]],"words":[]}
  11.93    app: overlay where {"areas":[["row-grip",[1252,1325,16,31]]],"words":[]}
  11.93    app: dock where {"areas":[["icon whats-new",[1274,1325,33,33]]],"words":[]}
  11.94    app: another one in front: in front is the game (0x70d0074), the overlay is shut
  11.97  did key 
  11.97  did front true
  12.03  did move 
  12.03  did got Ctrl+C
  12.03  did front true
```

## sites-in-two-windows, PoE 1

- and so it does each time the overlay was shut and opened, three times: 0 times, then they heard [] and []

![](pictures/sites-in-two-windows-poe1-1.webp)

```
  20.94    app: a window's pictures: read ahead in 0.7 ms
  20.97  did front true
  20.98    app: hotkey Shift + Space
  20.98    app: window kept up by: the open overlay
  20.98    app: dock over the game: put away
  20.99    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-20",[11,578,79,79]],["tool-6",[11,694,79,79]],["tool-19",[11,780,79,79]],["grip",[11,866,79,33]],["row-grip",[1218,1325,22,40]],["woke-trade-searches",[154,86,1587,792]],["filter",[169,140,788,51]],["box Filter every folder by name, tag…",[213,153,723,28]],["all",[174,196,237,38]],["pinned",[174,235,237,38]],["recent",[174,274,237,38]],["live",[174,313,237,38]],["new-folder",[174,352,237,38]],["list",[417,224,540,639]],["saved-rows",[417,224,
  21.02  did key 
  21.02  did front false
  21.14  did click 
  21.23    app: a site has the keyboard: 3
  21.27  did click 
  21.27    app: the overlay's key in a site
  21.27    app: the overlay is shut by overlay.rs:540
  21.27    app: window kept up by: dock
  21.27    app: dock over the game: whats-new, net-worth
  21.27    app: another one in front: in front is the game (0xa7a094e), the overlay is shut
  21.27    app: tools: none open, the browser window rests
  21.28    app: a site lost the keyboard: 3
  21.31  did key 
  21.31  did front true
```

## alert-live-search, PoE 1

- one at the trade site, whose browser can't start: it says that it stopped: , All, At the trade site, Pinned, Live one, Recently opened, Live searches

![](pictures/alert-live-search-poe1-1.webp)

```
  34.16  did key 
  34.16  did front false
  34.18    app: the overlay is open, the mouse is on it
  34.46  did front false
  34.46  did front false
  34.52  did front false
  34.59  did front false
  34.65  did front false
  34.71  did front false
  34.77  did front false
  34.77    app: the overlay is shut by overlay.rs:1064
  34.77    app: window kept up by: dock
  34.77    app: dock over the game: whats-new, net-worth
  34.77    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  34.78    app: another one in front: in front is the game (0x16e09a0), the overlay is shut
  34.81  did key 
  34.81  did front true
  34.87  did move 
  34.87  did got 
  34.87  did front true
```

## forbidden-pairs, PoE 1

- the jewel's tooltip has its name: 0, then 0

![](pictures/forbidden-pairs-poe1-1.webp)

```
  14.73  did move 
  14.98  did front false
  15.11  did front false
  15.11  did front false
  15.11  did front false
  15.17  did front false
  15.23  did front false
  15.30  did front false
  15.36  did front false
  15.42  did front false
  15.42    app: the overlay is shut by overlay.rs:1064
  15.42    app: window kept up by: dock
  15.42    app: dock over the game: whats-new, net-worth
  15.43    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  15.43    app: another one in front: in front is the game (0x14203dc), the overlay is shut
  15.46  did key 
  15.46  did front true
  15.52  did move 
  15.52  did got 
  15.52  did front true
```

## poe-1-tool-windows, PoE 1

- its line has a tooltip: 17 words, then 17

![](pictures/poe-1-tool-windows-poe1-1.webp)

```
   5.52  did up 
   5.52  did front false
   5.64  did front false
   5.96  did front false
   5.96  did front false
   6.02  did front false
   6.08  did front false
   6.14  did front false
   6.21  did front false
   6.27  did front false
   6.27    app: the overlay is shut by overlay.rs:1064
   6.27    app: window kept up by: dock
   6.27    app: dock over the game: whats-new, net-worth
   6.27    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   6.28    app: another one in front: in front is the game (0x3a90072), the overlay is shut
   6.31  did key 
   6.31  did front true
   6.37  did move 
   6.37  did got 
   6.37  did front true
```

## dock-lines, PoE 2

- nobody in front: a line with no key or click behind it is dropped and told, and not typed later: app ["rig did chat hello: open=false active=false pinned=false hidden=false"], game ["press", "let go"], in front WokeActsGame 0xa0c08f0 of process 20932

![](pictures/dock-lines-poe2-1.webp)

```
  20.34    app: rig why away
  20.34    app: a note was shown
  20.34    app: note: Not sent: "hello". The game wasn't in front, try again.
  20.34    app: window kept up by: rig, dock
  20.34    app: dock over the game: a note
  20.37    app: overlay where {"areas":[],"words":[["Not sent: \"hello\". The game wasn't in front, try again.",[1096,1338,373,27]]]}
  21.89  FAIL nobody in front: a line with no key or click behind it is dropped and told, and not typed later: app ["rig did chat hello: open=false active=false pinned=false hidden=false"], game ["press", "let go"], in front WokeActsGame 0xa0c08f0 of process 20932
  22.46  ## picture taken
  24.04    app: rig did chat hello: open=false active=false pinned=false hidden=false
  24.04    app: nobody had the front, so the game was asked back: SetForegroundWindow returned false
  24.04    app: dropped a chat command: the game didn't take the keyboard
  24.04    app: rig dropped hello
  24.04    app: rig why away
  24.04    app: a note was shown
  24.04    app: note: Not sent: "hello". The game wasn't in front, try again.
  24.39    app: nobody had the front, so the game was asked back: SetForegroundWindow returned true
  24.39    app: hotkey F5
  25.43  PASS nobody in front: F5 still works after such a line, and types only its own: app ["rig did chat hello: open=false active=false pinned=false hidden=false", "nobody had the front, so the game was asked back: SetForegroundWindow returned false", "dropped a chat command: the game didn't take the keyboard", "rig dropped hello", "rig why away", "a note was shown", "note: Not sent: \"hello\". The game wasn't in front, try again.", "nobody had the front, so the game was asked back: SetForegroundWindow returned true", "hotkey F5"], game ["-F5", "+Enter", "-Enter", "+Ctrl", "+V", "paste[/hid
  25.43  PASS no key stuck after F5 after a refused line: the game thinks [], Windows says []
  26.44    app: no event told who is in front: Other, the app had Seen { game: true, open: false, kept: false, typing: false }
```

## overlay-keys, PoE 2

- it ended with 1, not at its end

```
  16.84              ^
  16.84  
  16.84  TypeError: fetch failed
  16.84      at node:internal/deps/undici/undici:15503:13
  16.84      at process.processTicksAndRejections (node:internal/process/task_queues:103:5)
  16.84      at async Object.look (file:///C:/GitHub/woke/wt/native-app/spike/native/tools/drive/drive.mjs:23:23)
  16.84      at async file:///C:/GitHub/woke/wt/native-app/spike/native/tools/drive/keys.mjs:10:1 {
  16.84    [cause]: Error: connect ECONNREFUSED 127.0.0.1:9555
  16.84        at TCPConnectWrap.afterConnect [as oncomplete] (node:net:1638:16) {
  16.84      errno: -4078,
  16.84      code: 'ECONNREFUSED',
  16.84      syscall: 'connect',
  16.84      address: '127.0.0.1',
  16.84      port: 9555
  16.84    }
  16.84  }
  16.84  
  16.84  Node.js v22.24.0
  17.14  ## left keys=[] clipboard=untouched
no picture overlay-keys-poe2-1.png: the test program had ended
```

## site-keys, PoE 2

- Ctrl+W on a site goes back to the game
- the site has the keyboard before Shift+Space: ["key KeyA","key Ctrl+ControlLeft"]
- the site has the keyboard before Ctrl+Space: ["key KeyA","key Ctrl+ControlLeft"]

![](pictures/site-keys-poe2-1.webp)

![](pictures/site-keys-poe2-2.webp)

![](pictures/site-keys-poe2-3.webp)

```
  21.64  did front false
  21.95  did front false
  21.95  did front false
  22.01  did front false
  22.07  did front false
  22.14  did front false
  22.20  did front false
  22.26  did front false
  22.26    app: the overlay is shut by overlay.rs:1064
  22.26    app: window kept up by: dock
  22.26    app: dock over the game: whats-new, net-worth
  22.27    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  22.27    app: tools: none open, the browser window rests
  22.27    app: a browser window lay under the overlay, and goes over it
  22.27    app: another one in front: in front is the game (0x29406c8), the overlay is shut
  22.30  did key 
  22.30  did front true
  22.36  did move 
  22.36  did got 
  22.36  did front true
```

## league-choice, PoE 2

- it is the one searched

![](pictures/league-choice-poe2-1.webp)

```
   7.11  did key 
   7.11  did front false
   7.13    app: the overlay is open, the mouse is on it
   7.41  did front false
   7.41  did front false
   7.47  did front false
   7.54  did front false
   7.60  did front false
   7.66  did front false
   7.72  did front false
   7.73    app: the overlay is shut by overlay.rs:1064
   7.73    app: window kept up by: dock
   7.73    app: dock over the game: whats-new, net-worth
   7.73    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   7.74    app: another one in front: in front is the game (0x91e0374), the overlay is shut
   7.77  did key 
   7.77  did front true
   7.83  did move 
   7.83  did got Ctrl+C Ctrl+C
   7.83  did front true
```

## poe-ninja-card, PoE 2

- a click on it opens the graph

![](pictures/poe-ninja-card-poe2-1.webp)

```
   8.75  did key 
   8.75  did front false
   8.77    app: the overlay is open, the mouse is on it
   9.05  did front false
   9.05  did front false
   9.12  did front false
   9.18  did front false
   9.24  did front false
   9.30  did front false
   9.36  did front false
   9.37    app: the overlay is shut by overlay.rs:1064
   9.37    app: window kept up by: dock
   9.37    app: dock over the game: whats-new, net-worth
   9.37    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   9.37    app: another one in front: in front is the game (0x9240374), the overlay is shut
   9.40  did key 
   9.41  did front true
   9.47  did move 
   9.47  did got Ctrl+C
   9.47  did front true
```

## price-check-window/pinned-beside, PoE 2

- and lies over the check: 23 % of 951,151,721,563 changed

![](pictures/price-check-window/pinned-beside-poe2-1.webp)

```
   9.45  did front false
   9.47    app: the overlay is open, the mouse is on it
   9.75  did front false
   9.75  did front false
   9.81  did front false
   9.87  did front false
   9.94  did front false
  10.00  did front false
  10.06  did front false
  10.06    app: the overlay is shut by overlay.rs:1064
  10.06    app: window kept up by: dock
  10.06    app: dock over the game: whats-new, net-worth
  10.06    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  10.06    app: tools: none open, the browser window rests
  10.07    app: another one in front: in front is the game (0x4b07d2), the overlay is shut
  10.10  did key 
  10.10  did front true
  10.16  did move 
  10.16  did got 
  10.16  did front true
```

## filter-dock-icon, PoE 2

- object null is not iterable (cannot read property Symbol(Symbol.iterator))

![](pictures/filter-dock-icon-poe2-1.webp)

```
   2.65  did front true
   2.66    app: hotkey Shift + Space
   2.67    app: window kept up by: the open overlay
   2.67    app: dock over the game: put away
   2.67    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-90",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1192,1325,22,40]]],"words":[]}
   2.70  did key 
   2.70  did front false
   2.70    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-90",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1167,1325,22,40]]],"words":[]}
   2.70    app: dock where {"areas":[["icon whats-new",[1197,1325,43,43]],["icon session-analytics",[1248,1325,43,43]],["icon loot-filter",[1299,1325,43,43]],["icon net-worth",[1350,1325,43,43]]],"words":[]}
   2.71    app: the overlay is open, the mouse is on it
   3.23  did move 
   3.32    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-90",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1167,1325,22,40]],["pin",[1772,1075,29,21]],["filter-keys",[1761,1114,32,32]],["level-0",[1323,1155,65,41]],["level-1",[1391,1155,64,41]],["level-2",[1458,1155,65,41]],["level-3",[1526,1155,64,41]],["level-4",[1593,1155,65,41]],["level-5",[1661,1155,64,41]],["level-6",[1728,1155,65,41]],["open",[1307,1272,502,37]]],"words":[["Loot filter",[1524,1072,103,27]],[
   3.32    app: dock where {"areas":[["icon whats-new",[1197,1325,43,43]],["icon session-analytics",[1248,1325,43,43]],["icon loot-filter",[1299,1325,43,43]],["icon net-worth",[1350,1325,43,43]],["card loot-filter",[1299,1059,518,258]]],"words":[]}
   3.87  did click 
   3.90    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-90",[11,664,79,79]],["grip",[11,750,79,33]],["row-grip",[1167,1325,22,40]],["shelf-icon-1",[1202,1284,27,27]],["shelf-close-1",[1508,1283,30,30]],["pin",[1772,1075,29,21]],["filter-keys",[1761,1114,32,32]],["level-0",[1323,1155,65,41]],["level-1",[1391,1155,64,41]],["level-2",[1458,1155,65,41]],["level-3",[1526,1155,64,41]],["level-4",[1593,1155,65,41]],["level-5",[1661,1155,64,41]],["level-6",[1728,1155,65,41]],["o
   3.90    app: dock where {"areas":[["icon whats-new",[1197,1325,43,43]],["icon session-analytics",[1248,1325,43,43]],["icon loot-filter",[1299,1325,43,43]],["icon net-worth",[1350,1325,43,43]],["button 1",[1202,1284,27,27]],["button 2",[1508,1283,30,30]],["card loot-filter",[1299,1059,518,258]]],"words":[]}
   4.01    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-19",[11,578,79,79]],["tool-90",[11,664,79,79]],["grip",[11,750,79,33]],["new-file",[1011,260,538,395]],["later",[1291,602,64,28]],["done",[1367,601,166,38]],["row-grip",[1167,1325,22,40]],["shelf-icon-1",[1202,1284,27,27]],["shelf-close-1",[1508,1283,30,30]],["pin",[1772,922,29,21]],["filter-keys",[1761,961,32,32]],["level-0",[1323,1002,65,41]],["level-1",[1391,1002,64,41]],["level-2",[1458,1002,65,41]],["level-3",[1526,1002,64,41]],["level-4
   4.01    app: dock where {"areas":[["icon whats-new",[1197,1325,43,43]],["icon session-analytics",[1248,1325,43,43]],["icon loot-filter",[1299,1325,121,43]],["icon net-worth",[1428,1325,43,43]],["button 1",[1202,1284,27,27]],["button 2",[1508,1283,30,30]],["card loot-filter",[1299,906,518,411]]],"words":[]}
   4.20  did shot 0 0
   4.27  ## picture taken
```

## dock-size-and-theme, PoE 2

- the page's look follows: undefined, then undefined

![](pictures/dock-size-and-theme-poe2-1.webp)

```
   5.96  did front false
   6.27  did front false
   6.27  did front false
   6.33  did front false
   6.39  did front false
   6.46  did front false
   6.52  did front false
   6.58  did front false
   6.59    app: the overlay is shut by overlay.rs:1064
   6.59    app: window kept up by: dock
   6.59    app: dock over the game: whats-new, net-worth
   6.59    app: overlay where {"areas":[["row-grip",[1192,1325,22,40]]],"words":[]}
   6.59    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   6.59    app: dock where {"areas":[["icon whats-new",[1248,1325,43,43]],["icon net-worth",[1299,1325,43,43]]],"words":[]}
   6.60    app: another one in front: in front is the game (0x9340374), the overlay is shut
   6.63  did key 
   6.63  did front true
   6.69  did move 
   6.69  did got 
   6.69  did front true
```

## app-log, PoE 2

- the game still gets those keys: w Home End

![](pictures/app-log-poe2-1.webp)

```
  15.36  did front false
  15.36  did front false
  15.36  did front false
  15.38    app: the overlay is open, the mouse is on it
  15.41  did front false
  15.48  did front false
  15.54  did front false
  15.60  did front false
  15.66  did front false
  15.72  did front false
  15.73    app: the overlay is shut by overlay.rs:1064
  15.73    app: window kept up by: dock
  15.73    app: dock over the game: whats-new, net-worth
  15.73    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  15.73    app: another one in front: in front is the game (0x1040510), the overlay is shut
  15.77  did key 
  15.77  did front true
  15.83  did move 
  15.83  did got 
  15.83  did front true
```

## taking-over-your-settings/your-own-checks, PoE 2

- which opens: row-grip, scroll, filters, name, rarity, corrupted, num-6, word, swap, less, box , more, num-11, row-7, words-7, empty-8, row-5, unfold-5, tier-5, text, min-5, box min, max-5, box max, any-value-5, slider-5, Any, Near, Top, row-6, unfold-6, tier-6, words-6, full-suffix, row-1, unfold-1, min-1, max-1, any-value-1, slider-1, add-0, box Add a mod to search for…, new-group, all, fold, hidden, all-Base, all-Any, all-Near, all-Top, all-By value, tip-gone, count, who, bulk-only, coins, again, trade, save-search, bar

![](pictures/taking-over-your-settings/your-own-checks-poe2-1.webp)

```
  11.28  did key 
  11.28  did front false
  11.30    app: the overlay is open, the mouse is on it
  11.58  did front false
  11.58  did front false
  11.64  did front false
  11.71  did front false
  11.77  did front false
  11.83  did front false
  11.89  did front false
  11.90    app: the overlay is shut by overlay.rs:1064
  11.90    app: window kept up by: dock
  11.90    app: dock over the game: whats-new
  11.90    app: overlay where {"areas":[["row-grip",[1217,1325,37,70]]],"words":[]}
  11.91    app: another one in front: in front is the game (0x9400374), the overlay is shut
  11.94  did key 
  11.94  did front true
  12.00  did move 
  12.00  did got Ctrl+C
  12.00  did front true
```

## sites-in-two-windows, PoE 2

- and so it does each time the overlay was shut and opened, three times: 0 times, then they heard [] and []

![](pictures/sites-in-two-windows-poe2-1.webp)

```
  21.10    app: dock over the game: put away
  21.10    app: a browser window lay under the overlay, and goes over it
  21.11    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-20",[11,578,79,79]],["tool-6",[11,694,79,79]],["tool-19",[11,780,79,79]],["grip",[11,866,79,33]],["row-grip",[1218,1325,22,40]],["woke-trade-searches",[154,86,1588,792]],["filter",[169,140,788,51]],["box Filter every folder by name, tag…",[213,153,723,28]],["all",[174,196,237,38]],["pinned",[174,235,237,38]],["recent",[174,274,237,38]],["live",[174,313,237,38]],["new-folder",[174,352,237,38]],["list",[417,224,540,639]],["saved-rows",[417,224,
  21.13  did key 
  21.13  did front false
  21.14    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-20",[11,578,79,79]],["tool-6",[11,694,79,79]],["tool-19",[11,780,79,79]],["grip",[11,866,79,33]],["row-grip",[1218,1325,22,40]],["woke-trade-searches",[154,86,1588,792]],["filter",[169,140,788,51]],["box Filter every folder by name, tag…",[213,153,723,28]],["all",[174,196,237,38]],["pinned",[174,235,237,38]],["recent",[174,274,237,38]],["live",[174,313,237,38]],["new-folder",[174,352,237,38]],["list",[417,224,540,639]],["saved-rows",[417,224,
  21.20    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-20",[11,578,79,79]],["tool-6",[11,694,79,79]],["tool-19",[11,780,79,79]],["grip",[11,866,79,33]],["row-grip",[1218,1325,22,40]],["woke-regex-library",[768,490,1587,792]],["filter",[783,544,443,57]],["box Filter by name, tag, category…",[832,560,235,28]],["new",[1085,555,125,38]],["list",[783,601,424,611]],["saved-rows",[783,601,424,611]],["folder-PoE 2",[783,601,424,38]],["folder-PoE 2/Rares",[783,639,424,38]],["saved-6",[783,677,424,69]],["n
  21.24  did click 
  21.33    app: a site has the keyboard: 3
  21.36    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-20",[11,578,79,79]],["tool-6",[11,694,79,79]],["tool-19",[11,780,79,79]],["grip",[11,866,79,33]],["row-grip",[1218,1325,22,40]],["woke-trade-searches",[154,86,1588,792]],["filter",[169,140,788,51]],["box Filter every folder by name, tag…",[213,153,723,28]],["all",[174,196,237,38]],["pinned",[174,235,237,38]],["recent",[174,274,237,38]],["live",[174,313,237,38]],["new-folder",[174,352,237,38]],["list",[417,224,540,639]],["saved-rows",[417,224,
  21.37  did click 
  21.37    app: the overlay's key in a site
  21.37    app: the overlay is shut by overlay.rs:540
  21.37    app: window kept up by: dock
  21.37    app: dock over the game: whats-new, net-worth
  21.37    app: another one in front: in front is the game (0x1a40958), the overlay is shut
  21.37    app: tools: none open, the browser window rests
  21.38    app: a site lost the keyboard: 3
  21.41  did key 
  21.41  did front true
```

## alert-live-search, PoE 2

- one at the trade site, whose browser can't start: it says that it stopped: , All, At the trade site, Pinned, Live one, Recently opened, Live searches

![](pictures/alert-live-search-poe2-1.webp)

```
  34.13  did key 
  34.13  did front false
  34.15    app: the overlay is open, the mouse is on it
  34.44  did front false
  34.44  did front false
  34.51  did front false
  34.57  did front false
  34.63  did front false
  34.69  did front false
  34.75  did front false
  34.76    app: the overlay is shut by overlay.rs:1064
  34.76    app: window kept up by: dock
  34.76    app: dock over the game: whats-new, net-worth
  34.76    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
  34.77    app: another one in front: in front is the game (0x15a03dc), the overlay is shut
  34.80  did key 
  34.80  did front true
  34.86  did move 
  34.86  did got 
  34.86  did front true
```

## listing-texts/scrolled, PoE 2: not reached

```
   2.77    app: window kept up by: a price check, the open overlay
   2.77    app: dock over the game: put away
   2.77  did key 
   2.78    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]],["scroll",[967,61,689,597]],["filters",[991,68,641,515]],["name",[991,68,87,36]],["rarity",[1086,69,112,34]],["corrupted",[1208,69,192,34]],["num-6",[1464,69,165,34]],["word",[1476,70,56,32]],["swap",[1533,79,20,13]],["less",[1555,70,18,32]],["box ",[1574,70,33,31]],["more",[1608,70,18,32]],["num-11",[1464,114,165,34]],["word",[1476,115,71,32]],["less",[1555,115,18,32]],["box ",[1574,115,33,31]],["more",[1608,115,18,32]],["row-7",[992,175,639,38]],["words-7",[1120,179,383,30]],["empty-8",[1535,240,89,22]],["row-5",[993,270,
   2.98    app: steps: frame 19.6, render 19.6, painted 24.4, render 30.0, painted 33.4, render 42.4, painted 44.3, render 45.0, painted 46.7, frame 47.2, render 47.2, painted 48.4, frame 77.2, render 77.2, painted 78.7, frame 108.6, render 108.7, painted 110.5, frame 140.4, frame 171.8, frame 203.3, frame 233.0, frame 249.5
   3.26  did click 
   3.27    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]],["scroll",[967,61,689,1033]],["filters",[991,68,641,515]],["name",[991,68,87,36]],["rarity",[1086,69,112,34]],["corrupted",[1208,69,192,34]],["num-6",[1464,69,165,34]],["word",[1476,70,56,32]],["swap",[1533,79,20,13]],["less",[1555,70,18,32]],["box ",[1574,70,33,31]],["more",[1608,70,18,32]],["num-11",[1464,114,165,34]],["word",[1476,115,71,32]],["less",[1555,115,18,32]],["box ",[1574,115,33,31]],["more",[1608,115,18,32]],["row-7",[992,175,639,38]],["words-7",[1120,179,383,30]],["empty-8",[1535,240,89,22]],["row-5",[993,270
   3.32    app: asked: www.pathofexile.com/api/trade2/search/poe2/Forbidden Rites {"query":{"status":{"option":"securable"},"stats":[{"type":"and","filters":[{"id":"pseudo.pseudo_total_elemental_resistance","value":{"min":98},"disabled":false},{"id":"pseudo.pseudo_total_fire_resistance","value":{"min":36},"disabled":true},{"id":"pseudo.pseudo_total_life","value":{"min":85},"disabled":false},{"id":"pseudo.pseudo_total_mana","value":{"min":165},"disabled":true},{"id":"implicit.stat_3917489142","value":{"min":10},"disabled":true}]},{"type":"and","disabled":true,"filters":[{"id":"pseudo.pseudo_num
   3.33    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]],["scroll",[967,61,689,1033]],["filters",[991,68,641,515]],["name",[991,68,87,36]],["rarity",[1086,69,112,34]],["corrupted",[1208,69,192,34]],["num-6",[1464,69,165,34]],["word",[1476,70,56,32]],["swap",[1533,79,20,13]],["less",[1555,70,18,32]],["box ",[1574,70,33,31]],["more",[1608,70,18,32]],["num-11",[1464,114,165,34]],["word",[1476,115,71,32]],["less",[1555,115,18,32]],["box ",[1574,115,33,31]],["more",[1608,115,18,32]],["row-7",[992,175,639,38]],["words-7",[1120,179,383,30]],["empty-8",[1535,240,89,22]],["row-5",[993,270
   3.38    app: asked: www.pathofexile.com/api/trade2/fetch/0x0,0x1,0x2,0x3,0x4,0x5,0x6,0x7,0x8,0x9?query=s0
   3.39    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]],["scroll",[967,61,689,1033]],["filters",[991,68,641,515]],["name",[991,68,87,36]],["rarity",[1086,69,112,34]],["corrupted",[1208,69,192,34]],["num-6",[1464,69,165,34]],["word",[1476,70,56,32]],["swap",[1533,79,20,13]],["less",[1555,70,18,32]],["box ",[1574,70,33,31]],["more",[1608,70,18,32]],["num-11",[1464,114,165,34]],["word",[1476,115,71,32]],["less",[1555,115,18,32]],["box ",[1574,115,33,31]],["more",[1608,115,18,32]],["row-7",[992,175,639,38]],["words-7",[1120,179,383,30]],["empty-8",[1535,240,89,22]],["row-5",[993,270
   3.48    app: asked: www.pathofexile.com/api/trade2/fetch/0x10,0x11,0x12,0x13,0x14,0x15,0x16,0x17,0x18,0x19?query=s0
   3.50    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]],["scroll",[967,61,689,1114]],["filters",[991,68,641,515]],["name",[991,68,87,36]],["rarity",[1086,69,112,34]],["corrupted",[1208,69,192,34]],["num-6",[1464,69,165,34]],["word",[1476,70,56,32]],["swap",[1533,79,20,13]],["less",[1555,70,18,32]],["box ",[1574,70,33,31]],["more",[1608,70,18,32]],["num-11",[1464,114,165,34]],["word",[1476,115,71,32]],["less",[1555,115,18,32]],["box ",[1574,115,33,31]],["more",[1608,115,18,32]],["row-7",[992,175,639,38]],["words-7",[1120,179,383,30]],["empty-8",[1535,240,89,22]],["row-5",[993,270
   3.93  did move 
   3.93  did wheel 
   4.31  did move 
   4.31  did wheel 
```

## Pictures not taken

A picture holds only the stand-in game, so there is none while something else is in front or over it.

- overlay-keys, PoE 1: overlay-keys-poe1-1.png: the test program had ended
- overlay-keys, PoE 2: overlay-keys-poe2-1.png: the test program had ended

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- overlay-keys: What F5, Ctrl + wheel, Ctrl + D and Alt + [ or ] gave the game is only written to the log. All tools is clicked at a fixed place, scaled from the laptop's screen.
- site-keys: The site is a made-up page at its own address.
- poe-ninja-card: The prices are made-up answers.
- shared-trade-limit: That nothing goes past the limit is in small-price-check-bits.
- price-check-window/pinned-beside: The trade site itself: the page is one of this PC.
- filter-dock-icon: Rebuild is in filter-dock-icon/rebuild. That the icon is there at once after a start in a map is in dock-layout.
- dock-size-and-theme: How a tool and Settings look: pictures of both, and of the toolbar before, after and after the restart.
- app-log: Keys that type are only ever called "a key", in both: their names are never written.
- taking-over-your-settings/your-own-checks: That today's app names the search the same: the made-up list has the name native gives it, which goldens compare. What the graph says is in the picture.
- sites-in-two-windows: Both pages are made up, and in the same browser: the trade site has its own (trade-site-alone).
- alert-live-search: Its results are a page of this PC. The real trade site is never asked.
- craft-item: The odds: they are compared with today's in the unit tests.
- forbidden-pairs: The two trade searches for a price of both.
- poe-1-tool-windows: The search it makes: it is compared with today's in the unit tests.
- market: Only the first list of prices is read. How the map and the graphs look is in the pictures.
- unidentified-uniques: The ring is one of six (PoE 1) or four (PoE 2) on its base, over a rebuilt inventory slot.
- lab: The layout itself: that is in lab-picture, with --live.
- undo-after-exclude: The account and what it lists are made up.

## By hand, never by this script (37)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game, checkboxes-and-switches, age-of-prices-in-market, count-bubbles-on-the-toolbar, gold-outline-under-the-mouse, price-check-colours, settings-as-the-game-s-options, own-colours-in-settings, loot-filter-s-tabs-and-loading, when-and-where-tooltips-show, click-beside-an-open-menu, wheel-and-arrows-on-number-boxes, sweep-over-mods, menus-and-dropdowns-by-keyboard, selecting-text, cut-off-names, editing-in-text-boxes, keys-that-scroll, waiting-and-old-listings
