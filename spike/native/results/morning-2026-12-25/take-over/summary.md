# Test of the native app, 2026-12-24 20:04 UTC

Build 51a64d993129, screen 2560x1440 at 150 %. 7 PASS.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 13.9 | 21 of 21 |  |
| taking-over-your-settings/your-loot-filter | PoE 1 | PASS | 11.2 | 11 of 11 |  |
| taking-over-your-settings/both-sides-shown | PoE 1 | PASS | 23.2 | 5 of 5 |  |
| first-setup | PoE 1 | PASS | 19.4 | 10 of 10 |  |
| taking-over-your-settings/your-loot-filter | PoE 2 | PASS | 10.8 | 11 of 11 |  |
| taking-over-your-settings/both-sides-shown | PoE 2 | PASS | 23 | 5 of 5 |  |
| first-setup | PoE 2 | PASS | 19.4 | 10 of 10 |  |

## Pictures not taken

A picture holds only the stand-in game, so there is none while something else is in front or over it.

- first-setup, PoE 1: import-setup-poe1-4-setup.png: a window of explorer.exe lies over the stand-in
- first-setup, PoE 1: import-setup-poe1-4-setup-end.png: a window of explorer.exe lies over the stand-in
- first-setup, PoE 2: import-setup-poe2-7-setup.png: a window of explorer.exe lies over the stand-in
- first-setup, PoE 2: import-setup-poe2-7-setup-end.png: a window of explorer.exe lies over the stand-in

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- taking-over-your-settings/your-loot-filter: The filter's window isn't opened, and nothing is saved.
- taking-over-your-settings/both-sides-shown: It opens no search.
- first-setup: The league list and the log of the game: there is no internet, and no game installed.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
