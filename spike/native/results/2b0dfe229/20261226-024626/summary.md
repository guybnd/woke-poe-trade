# Test of the native app, 2026-12-25 15:46 UTC

Build 78d209f6cd08, screen 2560x1440 at 150 %. 9 PASS, 2 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 16 | 21 of 21 |  |
| item-keys-late | PoE 1 | FAIL | 113.5 | 71 of 73 | Alt let go during the copy, and the game looks at the keys 120 ms after the C (and 1 more) |
| hotkey-with-alt | PoE 1 | PASS | 12.3 | 5 of 5 |  |
| windows-left-open | PoE 1 | PASS | 53.4 | 9 of 9 |  |
| mouse-pointers | PoE 1 | PASS | 10.6 | 12 of 12 |  |
| pins | PoE 1 | PASS | 22.7 | 12 of 12 |  |
| item-keys-late | PoE 2 | FAIL | 115.1 | 72 of 73 | Alt held alone looks at the game, and Alt + F brings the overlay back for good |
| hotkey-with-alt | PoE 2 | PASS | 12.3 | 5 of 5 |  |
| windows-left-open | PoE 2 | PASS | 53.4 | 9 of 9 |  |
| mouse-pointers | PoE 2 | PASS | 10.6 | 12 of 12 |  |
| pins | PoE 2 | PASS | 22.9 | 12 of 12 |  |

## item-keys-late, PoE 1

- Alt let go during the copy, and the game looks at the keys 120 ms after the C: it copies once, no plain key, none stuck, the clipboard put back: Ok(()), 0 copies, [], plain F: 0, no item: false, [], Ok(()), clipboard "MINE", game ["+Alt"] then ["-Esc"], in front WokeActsGame 0x15b09a0 of process 15788
- Alt held alone looks at the game, and Alt + F brings the overlay back for good: looked at the game: false, away 0 times after the F

![](pictures/item-keys-late-poe1-1.webp)

![](pictures/item-keys-late-poe1-2.webp)

```
  77.01  PASS Alt let go together with F, and the game looks at the keys 120 ms after the C: it copies once, no plain key, none stuck, the clipboard put back: Ok(()), 1 copies, ["looked: Ctrl down, Alt up"], plain F: 0, no item: false, ["item key Alt + F: left Alt wasn't let go, right Alt was up, the clipboard changed after 124 ms"], Ok(()), clipboard "MINE", game ["+Alt", "-F", "-Alt", "-F", "+Ctrl", "+C", "-C", "looked: Ctrl down, Alt up", "-Ctrl"] then [], in front WokeActsGame 0x15b09a0 of process 15788
  77.20    app: the overlay's window answered after 510 ms
  77.20    app: Windows refused to change who is in front: in front is the game (0x15b09a0), the overlay is open; joined to its thread, error 0, 639 ms after a hotkey, still held
  77.24    app: the overlay asked joined to the game and the overlay: given, 40 ms
  77.24    app: rig focus game=false overlay=true
  77.24    app: window kept up by: a filter card, the open overlay
  77.24    app: dock over the game: put away
  77.25    app: overlay where {"areas":[["row-grip",[1280,1325,22,40]],["item-card",[888,441,581,557]],["card-body",[903,495,551,435]],["area",[1234,523,45,24]],["area-level",[1258,523,21,24]],["go",[1291,516,146,38]],["icon",[1235,598,14,25]],["tour-end",[1399,725,27,27]],["tour-done",[1254,787,71,28]],["tour-next",[1331,786,95,38]],["key-9",[920,850,76,66]],["key-0",[1003,850,49,66]],["key-1",[1059,850,70,66]],["key-2",[1136,850,82,66]],["key-3",[1225,850,83,66]],["key-4",[1315,850,53,66]],["key-5",[1375,850,62,66]],["save",[1200,938,241,38]],["title",[888,441,581,54]],["close",[1426,450,30,
  77.25    app: Click into the game first, hover the item, then press Alt + F.
  77.25    app: overlay where {"areas":[["row-grip",[1269,1325,22,40]],["item-card",[888,441,581,557]],["card-body",[903,495,551,435]],["area",[1234,523,45,24]],["area-level",[1258,523,21,24]],["go",[1291,516,146,38]],["icon",[1235,598,14,25]],["tour-end",[1399,725,27,27]],["tour-done",[1254,787,71,28]],["tour-next",[1331,786,95,38]],["key-9",[920,850,76,66]],["key-0",[1003,850,49,66]],["key-1",[1059,850,70,66]],["key-2",[1136,850,82,66]],["key-3",[1225,850,83,66]],["key-4",[1315,850,53,66]],["key-5",[1375,850,62,66]],["save",[1200,938,241,38]],["title",[888,441,581,54]],["close",[1426,450,30,
  77.30    app: the overlay is open, the mouse is on it
  77.42    app: steps: frame 129.1, render 129.1, painted 130.8, frame 638.3, frame 670.9, render 670.9, painted 671.9, render 676.4, painted 676.9, render 687.8, painted 688.5, render 689.0, painted 690.2, frame 701.7, render 701.7, painted 702.2, frame 732.9, render 732.9, painted 734.1, frame 764.3, render 764.4, painted 765.8, frame 794.3, frame 825.5, frame 856.1
  78.53    app: the overlay is shut by overlay.rs:1525
  78.53    app: window kept up by: a filter card, dock
  78.53    app: window kept up by: dock
  78.53    app: dock over the game: a note
  78.53    app: overlay where {"areas":[],"words":[["Click into the game first, hover the item, then press Alt + F.",[1077,1338,412,27]]]}
  78.72  FAIL Alt let go during the copy, and the game looks at the keys 120 ms after the C: it copies once, no plain key, none stuck, the clipboard put back: Ok(()), 0 copies, [], plain F: 0, no item: false, [], Ok(()), clipboard "MINE", game ["+Alt"] then ["-Esc"], in front WokeActsGame 0x15b09a0 of process 15788
  78.80    app: another one in front: in front is the game (0x15b09a0), the overlay is shut
  78.80    app: rig focus game=true overlay=false
 103.08    app: window kept up by: rig, dock
 103.08    app: rig did areas on: open=false active=false pinned=false hidden=false
 103.66    app: rig alt true
 104.11    app: hotkey Alt + F
 104.62    app: item key Alt + F: left Alt was let go and pressed again, right Alt was up, the clipboard didn't change
 104.62    app: no item text for woke-loot-filter
 104.62    app: a note was shown
 104.62    app: note: The game gave no item text for what is under the mouse.
 105.59    app: rig alt false
 105.89  PASS the overlay stays on screen all through Alt + F: away 0 times
 106.32    app: rig alt true
 107.05    app: rig alt false
 107.05    app: hotkey Alt + F
 107.56    app: item key Alt + F: left Alt was let go and pressed again, right Alt was up, the clipboard didn't change
 107.56    app: no item text for woke-loot-filter
 107.56    app: a note was shown
 107.56    app: note: The game gave no item text for what is under the mouse.
 108.85  FAIL Alt held alone looks at the game, and Alt + F brings the overlay back for good: looked at the game: false, away 0 times after the F
 109.16    app: rig alt true
 109.31  ## picture taken
```

## item-keys-late, PoE 2

- Alt held alone looks at the game, and Alt + F brings the overlay back for good: looked at the game: false, away 0 times after the F

![](pictures/item-keys-late-poe2-1.webp)

```
 104.42    app: window kept up by: rig, dock
 104.42    app: rig did areas on: open=false active=false pinned=false hidden=false
 105.00    app: rig alt true
 105.50    app: hotkey Alt + F
 106.01    app: item key Alt + F: left Alt was let go and pressed again, right Alt was up, the clipboard didn't change
 106.01    app: no item text for woke-loot-filter
 106.01    app: a note was shown
 106.01    app: note: The game gave no item text for what is under the mouse.
 106.94    app: rig alt false
 107.24  PASS the overlay stays on screen all through Alt + F: away 0 times
 107.67    app: rig alt true
 108.40    app: rig alt false
 108.40    app: hotkey Alt + F
 108.91    app: item key Alt + F: left Alt was let go and pressed again, right Alt was up, the clipboard didn't change
 108.91    app: no item text for woke-loot-filter
 108.91    app: a note was shown
 108.91    app: note: The game gave no item text for what is under the mouse.
 110.20  FAIL Alt held alone looks at the game, and Alt + F brings the overlay back for good: looked at the game: false, away 0 times after the F
 110.52    app: rig alt true
 110.69  ## picture taken
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- item-keys-late: When the real game looks at them.
- hotkey-with-alt: The key itself isn't pressed in the game after that.
- mouse-pointers: How they look: a picture of the screen has no pointer in it.

## By hand, never by this script (37)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game, checkboxes-and-switches, age-of-prices-in-market, count-bubbles-on-the-toolbar, gold-outline-under-the-mouse, price-check-colours, settings-as-the-game-s-options, own-colours-in-settings, loot-filter-s-tabs-and-loading, when-and-where-tooltips-show, click-beside-an-open-menu, wheel-and-arrows-on-number-boxes, sweep-over-mods, menus-and-dropdowns-by-keyboard, selecting-text, cut-off-names, editing-in-text-boxes, keys-that-scroll, waiting-and-old-listings
