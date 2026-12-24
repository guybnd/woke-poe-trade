# Test of the native app, 2026-12-24 21:37 UTC

Build baf3926afabf, screen 2560x1440 at 150 %. 5 PASS.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14 | 21 of 21 |  |
| alert-sounds | PoE 1 | PASS | 318.1 | 35 of 35 | 5 of 5 passed |
| alert-while-loading | PoE 1 | PASS | 96.9 | 45 of 45 | 5 of 5 passed |
| alert-sounds | PoE 2 | PASS | 317.5 | 35 of 35 | 5 of 5 passed |
| alert-while-loading | PoE 2 | PASS | 96.2 | 45 of 45 | 5 of 5 passed |

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- alert-sounds: What the app gives to Windows, not the speakers. A live search needs the real site, so its sound is on no script; it is played by the same code.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
