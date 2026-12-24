# Test of the native app, 2026-12-24 17:44 UTC

Build a7fe19634f0d, screen 2560x1440 at 150 %. 4 PASS, 2 FAIL, 2 NOT REACHED.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14.5 | 21 of 21 |  |
| tool-sounds | PoE 1 | PASS | 82.9 | 25 of 25 | 5 of 5 passed |
| alert-sounds | PoE 1 | NOT REACHED | 172.3 | 20 of 20 | 0 of 5 passed; try 1: the tools' page never went to rest |
| alert-while-loading | PoE 1 | FAIL | 73.8 | 18 of 25 | 0 of 5 passed; try 1: the page loaded anew |
| big-card-sound | PoE 1 | PASS | 91.3 | 30 of 30 | 5 of 5 passed |
| tool-sounds | PoE 2 | PASS | 82.8 | 25 of 25 | 5 of 5 passed |
| alert-sounds | PoE 2 | NOT REACHED | 172.3 | 20 of 20 | 0 of 5 passed; try 1: the tools' page never went to rest |
| alert-while-loading | PoE 2 | FAIL | 73.8 | 18 of 25 | 0 of 5 passed; try 1: the page loaded anew |

## alert-while-loading, PoE 1

- try 1: the page loaded anew
- try 2: the page loaded anew
- try 3: the page loaded anew
- try 4: the page loaded anew
- try 4: it is heard: null ms, 0 of 1000
- try 4: and no second time: null ms, 0 of 1000
- try 5: the page loaded anew

![](pictures/alert-while-loading-poe1-try-1-1.png)

![](pictures/alert-while-loading-poe1-try-2-1.png)

![](pictures/alert-while-loading-poe1-try-3-1.png)

![](pictures/alert-while-loading-poe1-try-4-1.png)

![](pictures/alert-while-loading-poe1-try-4-2.png)

![](pictures/alert-while-loading-poe1-try-4-3.png)

![](pictures/alert-while-loading-poe1-try-5-1.png)

```
  11.14  did up 
  11.14  did up 
  11.14  did up 
  11.14  did front true
  11.15    app: window kept up by: the open overlay
  11.15    app: dock over the game: put away
  11.16    app: hotkey Shift + Space
  11.16    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1218,1325,22,40]],["shelf-icon-1",[1253,1284,27,27]],["shelf-close-1",[1674,1283,30,30]]],"words":[["Woke_test_P16: Headhunter Leather Belt · 5 div",[1288,1284,341,27]]]}
  11.18  did key 
  11.18  did front false
  11.49  did front false
  11.49    app: window kept up by: dock
  11.49    app: dock over the game: whats-new, trade
  11.49    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]],["shelf-icon-1",[1253,1284,27,27]],["shelf-close-1",[1674,1283,30,30]]],"words":[["Woke_test_P16: Headhunter Leather Belt · 5 div",[1288,1284,341,27]]]}
  11.49    app: tools: none open, the browser window rests
  11.53  did key 
  11.53  did front true
  11.59  did move 
  11.59  did got 
  11.59  did front true
```

## alert-while-loading, PoE 2

- try 1: the page loaded anew
- try 2: the page loaded anew
- try 3: the page loaded anew
- try 4: the page loaded anew
- try 4: it is heard: null ms, 0 of 1000
- try 4: and no second time: null ms, 0 of 1000
- try 5: the page loaded anew

![](pictures/alert-while-loading-poe2-try-1-1.png)

![](pictures/alert-while-loading-poe2-try-2-1.png)

![](pictures/alert-while-loading-poe2-try-3-1.png)

![](pictures/alert-while-loading-poe2-try-4-1.png)

![](pictures/alert-while-loading-poe2-try-4-2.png)

![](pictures/alert-while-loading-poe2-try-4-3.png)

![](pictures/alert-while-loading-poe2-try-5-1.png)

```
  11.13  did up 
  11.13  did up 
  11.13  did up 
  11.13  did front true
  11.15    app: window kept up by: the open overlay
  11.15    app: dock over the game: put away
  11.15    app: hotkey Shift + Space
  11.15    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["grip",[11,548,79,33]],["row-grip",[1218,1325,22,40]],["shelf-icon-1",[1253,1284,27,27]],["shelf-close-1",[1672,1283,30,30]]],"words":[["Woke_test_J36: Headhunter Leather Belt · 5 div",[1288,1284,339,27]]]}
  11.17  did key 
  11.17  did front false
  11.47  did front false
  11.48    app: window kept up by: dock
  11.48    app: dock over the game: whats-new, trade
  11.48    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]],["shelf-icon-1",[1253,1284,27,27]],["shelf-close-1",[1672,1283,30,30]]],"words":[["Woke_test_J36: Headhunter Leather Belt · 5 div",[1288,1284,339,27]]]}
  11.48    app: tools: none open, the browser window rests
  11.52  did key 
  11.52  did front true
  11.58  did move 
  11.58  did got 
  11.58  did front true
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- tool-sounds: Measured as what the app's processes give to Windows, not at the speakers. The site is a page of this PC. The tools' own sounds: alert-sounds.
- alert-sounds: What the app gives to Windows, not the speakers. A live search needs the real site, so its sound is on no script; it is played by the same code.
- big-card-sound: What the popup says: that is in the picture.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
