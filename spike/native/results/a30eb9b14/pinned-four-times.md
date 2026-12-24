# Test of the native app, 2026-12-24 23:46 UTC

Build d7419ae9cf99, screen 2560x1440 at 150 %. 2 PASS, 1 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 13.8 | 21 of 21 |  |
| price-check-pinned | PoE 1 | FAIL | 48.4 | 46 of 48 | 2 of 4 passed; try 1: and goes with it |
| price-check-pinned | PoE 2 | PASS | 38 | 48 of 48 | 4 of 4 passed |

## price-check-pinned, PoE 1

- try 1: and goes with it: row-grip, scroll, filters, name, corrupted, rarity, uncatalysed, num-6, word, swap, less, box , more, Pseudo, Base item, all, fold, details, Base, Any, Near, Top, By value, hidden, empty-7, row-5, tier-5, text, worth-5, min-5, box min, max-5, box max, any-value-5, slider-5, row-6, tier-6, worth-6, min-6, max-6, any-value-6, slider-6, row-1, tier-1, worth-1, min-1, max-1, any-value-1, slider-1, add-0, box Add a mod to search for…, new-group, tip-gone, search, bulk, trade, bar, league, pin, divine-rate
- try 2: and goes with it: row-grip, scroll, filters, name, corrupted, rarity, uncatalysed, num-6, word, swap, less, box , more, Pseudo, Base item, all, fold, details, Base, Any, Near, Top, By value, hidden, empty-7, row-5, tier-5, text, worth-5, min-5, box min, max-5, box max, any-value-5, slider-5, row-6, tier-6, worth-6, min-6, max-6, any-value-6, slider-6, row-1, tier-1, worth-1, min-1, max-1, any-value-1, slider-1, add-0, box Add a mod to search for…, new-group, tip-gone, search, bulk, trade, bar, league, pin, divine-rate

![](pictures/price-check-pinned-poe1-try-1-1.png)

![](pictures/price-check-pinned-poe1-try-2-1.png)

```
  12.89  did front true
  12.96  did front true
  13.02  did front true
  13.08  did front true
  13.14  did front true
  13.21  did front true
  13.27  did front true
  13.33  did front true
  13.40  did front true
  13.46  did front true
  13.52  did front true
  13.58  did front true
  13.65  did front true
  13.71  did front true
  13.77  did front true
  13.84  did front true
  14.13  did front true
  14.20  did move 
  14.20  did got click  
  14.20  did front true
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
