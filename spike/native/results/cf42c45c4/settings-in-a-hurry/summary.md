# Test of the native app, 2026-12-25 04:20 UTC

Build 45901bef9a7f, screen 2560x1440 at 150 %. 2 PASS, 1 NOT REACHED.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 13.9 | 21 of 21 |  |
| settings-in-a-hurry | PoE 1 | PASS | 335.6 | 54 of 54 | 3 of 3 passed |
| settings-in-a-hurry | PoE 2 | NOT REACHED | 315.5 | 44 of 44 | 2 of 3 passed; try 1: Settings has no button to shut it |

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- settings-in-a-hurry: A window that this build draws itself: these are the page's. Two changes at the very same moment: that is tried in every order by crates/pages/tests and renderer/test/woke/native-unsaved.test.ts.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
