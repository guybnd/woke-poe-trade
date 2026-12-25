# Test of the native app, 2026-12-25 07:55 UTC

Build 3ac03e2eba96, screen 2560x1440 at 150 %. 5 PASS.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14.5 | 21 of 21 |  |
| tips-and-tours | PoE 1 | PASS | 206 | 60 of 60 | 5 of 5 passed |
| old-settings/older-version | PoE 1 | PASS | 67.2 | 55 of 55 | 5 of 5 passed |
| tips-and-tours | PoE 2 | PASS | 205.9 | 60 of 60 | 5 of 5 passed |
| old-settings/older-version | PoE 2 | PASS | 67.1 | 55 of 55 | 5 of 5 passed |

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- tips-and-tours: The short lines at the foot of a window, and those of the tools' own pages, are for the pictures. A button's own tooltip isn't one of the Tips and always shows.
- old-settings/older-version: That every tool shows what it had: only the settings file is looked at.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
