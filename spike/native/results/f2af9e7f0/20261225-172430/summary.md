# Test of the native app, 2026-12-25 06:24 UTC

Build cfa234ab0865, screen 2560x1440 at 150 %. 21 PASS, 2 FAIL, 1 NOT REACHED.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14.1 | 21 of 21 |  |
| old-settings/older-version | PoE 1 | PASS | 14.5 | 11 of 11 |  |
| old-settings/damaged-or-newer | PoE 1 | PASS | 23.4 | 14 of 14 |  |
| old-settings/other-game-at-once | PoE 1 | PASS | 9.3 | 9 of 9 |  |
| stacked-decks | PoE 1 | PASS | 26.9 | 11 of 11 |  |
| boss-runs-window | PoE 1 | PASS | 10.5 | 9 of 9 |  |
| boss-runs-numbers | PoE 1 | PASS | 13.5 | 9 of 9 |  |
| boss-runs-price-unit | PoE 1 | PASS | 8.9 | 6 of 6 |  |
| boss-runs-kills | PoE 1 | PASS | 17.3 | 7 of 7 |  |
| boss-runs-arena | PoE 1 | PASS | 10.6 | 12 of 12 |  |
| sessions-window | PoE 1 | PASS | 13.7 | 6 of 6 |  |
| sessions-record | PoE 1 | FAIL | 25.1 | 8 of 9 | the card has this session, with two maps |
| sessions-farming | PoE 1 | PASS | 13.2 | 9 of 9 |  |
| old-settings/older-version | PoE 2 | NOT REACHED | 15 | 2 of 2 | the price check before this one stays open |
| old-settings/damaged-or-newer | PoE 2 | PASS | 23.3 | 14 of 14 |  |
| old-settings/other-game-at-once | PoE 2 | PASS | 9.2 | 9 of 9 |  |
| boss-runs-window | PoE 2 | PASS | 10.5 | 9 of 9 |  |
| boss-runs-numbers | PoE 2 | PASS | 13.4 | 9 of 9 |  |
| boss-runs-price-unit | PoE 2 | PASS | 8.9 | 6 of 6 |  |
| boss-runs-kills | PoE 2 | PASS | 17.4 | 7 of 7 |  |
| boss-runs-arena | PoE 2 | PASS | 10.5 | 12 of 12 |  |
| sessions-window | PoE 2 | PASS | 13.7 | 6 of 6 |  |
| sessions-record | PoE 2 | FAIL | 25.1 | 8 of 9 | the card has this session, with two maps |
| sessions-farming | PoE 2 | PASS | 13.2 | 9 of 9 |  |

## sessions-record, PoE 1

- the card has this session, with two maps

![](pictures/sessions-record-poe1-1.webp)

```
   7.85  did front true
   7.86    app: window kept up by: the open overlay
   7.86    app: dock over the game: put away
   7.86    app: hotkey Shift + Space
   7.86    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1167,1325,22,40]]],"words":[]}
   7.89  did key 
   7.89  did front false
   7.90    app: the overlay is open, the mouse is on it
   8.20  did front false
   8.20    app: the overlay is shut by overlay.rs:2111
   8.20    app: window kept up by: dock
   8.20    app: dock over the game: whats-new, session-analytics, essence-scan, wickerman
   8.21    app: overlay where {"areas":[["row-grip",[1167,1325,22,40]]],"words":[]}
   8.21    app: tools: none open, the browser window rests
   8.22    app: another one in front: in front is the game (0x17e03a0), the overlay is shut
   8.24  did key 
   8.24  did front true
   8.30  did move 
   8.30  did got 
   8.30  did front true
```

## sessions-record, PoE 2

- the card has this session, with two maps

![](pictures/sessions-record-poe2-1.webp)

```
   7.83  did front true
   7.84    app: window kept up by: the open overlay
   7.84    app: dock over the game: put away
   7.84    app: hotkey Shift + Space
   7.84    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1218,1325,22,40]]],"words":[]}
   7.87  did key 
   7.87  did front false
   7.88    app: the overlay is open, the mouse is on it
   8.18  did front false
   8.19    app: the overlay is shut by overlay.rs:2111
   8.19    app: window kept up by: dock
   8.19    app: dock over the game: whats-new, session-analytics
   8.19    app: overlay where {"areas":[["row-grip",[1218,1325,22,40]]],"words":[]}
   8.19    app: tools: none open, the browser window rests
   8.20    app: another one in front: in front is the game (0x6f00780), the overlay is shut
   8.22  did key 
   8.22  did front true
   8.29  did move 
   8.29  did got 
   8.29  did front true
```

## old-settings/older-version, PoE 2: not reached

```
  13.21  did front false
  13.27  did front false
  13.33  did front false
  13.39  did front false
  13.46  did front false
  13.52  did front false
  13.58  did front false
  13.64  did front false
  13.71  did front false
  13.77  did front false
  13.83  did front false
  13.89  did front false
  13.96  did front false
  14.02  did front false
  14.08  did front false
  14.14  did front false
  14.21  did front false
  14.27  did front false
  14.33  did front false
  14.39  did move 
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- old-settings/older-version: That every tool shows what it had: only the settings file is looked at.
- old-settings/damaged-or-newer: The words in the notice come from the app's own places; the pictures show them.
- old-settings/other-game-at-once: A change of games in the very moment the file is read: that is a test of the crate.
- stacked-decks: The past sessions.
- boss-runs-window: That the numbers are right: the tests hold them against today's app.
- boss-runs-price-unit: That every other window shows it too.
- boss-runs-arena: The item's own menu on the card: that is in dock-cards.
- sessions-window: That the numbers are right: the part "sessions" and the tests hold them against today's app.

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
