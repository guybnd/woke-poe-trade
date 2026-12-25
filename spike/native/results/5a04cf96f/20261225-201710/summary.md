# Test of the native app, 2026-12-25 09:17 UTC

Build 7b727016caeb, screen 2560x1440 at 150 %. 7 PASS.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14.3 | 21 of 21 |  |
| kept-tooltips/over-game | PoE 1 | PASS | 8.4 | 7 of 7 |  |
| small-price-check-bits/watch | PoE 1 | PASS | 8.3 | 9 of 9 |  |
| filter-dock-icon/rebuild | PoE 1 | PASS | 43 | 5 of 5 |  |
| kept-tooltips/over-game | PoE 2 | PASS | 8.4 | 7 of 7 |  |
| small-price-check-bits/watch | PoE 2 | PASS | 7.1 | 4 of 4 |  |
| filter-dock-icon/rebuild | PoE 2 | PASS | 43 | 5 of 5 |  |

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- filter-dock-icon/rebuild: Prices of this league would go into the file by themselves. A file changed by hand waits for Save instead: a_file_changed_outside_stays_until_you_save.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
