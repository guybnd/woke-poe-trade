# Test of the native app, 2026-12-25 14:05 UTC

Build ba03f0483e38, screen 2560x1440 at 150 %. 16 PASS, 5 FAIL.

Loot filters in the real game folders: 1, unchanged.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 14.6 | 21 of 21 |  |
| refused-front | PoE 1 | FAIL | 36.3 | 30 of 31 | refused the front, it has no keyboard |
| refused-by-windows | PoE 1 | PASS | 19.9 | 7 of 7 |  |
| hung-alone | PoE 1 | PASS | 32.9 | 19 of 19 |  |
| hung-play | PoE 1 | PASS | 31 | 35 of 35 |  |
| hung-game | PoE 1 | PASS | 41.4 | 12 of 12 |  |
| quick-tap | PoE 1 | PASS | 54 | 22 of 22 |  |
| check-key-twice | PoE 1 | PASS | 55.2 | 22 of 22 |  |
| held-as-it-opens | PoE 1 | FAIL | 56.5 | 11 of 13 | the right mouse button is held (and 1 more) |
| fast-keys | PoE 1 | FAIL | 69.4 | 14 of 23 | 20 ms from press to press, the overlay's key four times (and 8 more) |
| overlay-key-changed | PoE 1 | PASS | 29.4 | 22 of 22 |  |
| refused-front | PoE 2 | PASS | 37 | 31 of 31 |  |
| refused-by-windows | PoE 2 | PASS | 21.3 | 7 of 7 |  |
| hung-alone | PoE 2 | PASS | 34.5 | 19 of 19 |  |
| hung-play | PoE 2 | PASS | 32.3 | 35 of 35 |  |
| hung-game | PoE 2 | PASS | 41.8 | 12 of 12 |  |
| quick-tap | PoE 2 | PASS | 53.1 | 22 of 22 |  |
| check-key-twice | PoE 2 | PASS | 54.6 | 22 of 22 |  |
| held-as-it-opens | PoE 2 | FAIL | 56.6 | 12 of 13 | the right mouse button is held |
| fast-keys | PoE 2 | FAIL | 67.8 | 11 of 23 | 20 ms from press to press, the overlay's key four times (and 11 more) |
| overlay-key-changed | PoE 2 | PASS | 27.7 | 22 of 22 |  |

## refused-front, PoE 1

- refused the front, it has no keyboard: a click on it gives it the keyboard: in front Zed::Window 0x2b08c2 of process 14128, open: false, game []

![](pictures/refused-front-poe1-1.webp)

```
  29.46  PASS no key stuck after refused the front, the overlay's key: the game was told of no end of [], and may be of ["Shift"], as with an overlay that doesn't hang; up as it got the keyboard back: []; Windows says []
  29.59    app: hotkey Ctrl + D
  29.59    app: item key Ctrl + D: left Alt wasn't let go, right Alt was up, the clipboard changed after 2 ms
  29.59    app: check: copied 4.3 ms, built 5.0 ms
  29.59    app: shown 5 ms after the key
  29.59    app: steps: window shown 1271.5, frame 1272.3
  29.59    app: overlay where {"areas":[["scroll",[904,61,689,118]],["filters",[928,68,641,36]],["name",[928,68,216,36]],["search",[929,117,118,37]],["bulk",[1055,117,140,37]],["trade",[1476,118,92,34]],["bar",[888,1,721,60]],["league",[1189,1,119,60]],["pin",[975,10,36,36]],["look",[1459,10,36,36]],["close",[1561,11,33,33]],["edge-right",[1602,13,7,170]],["edge-bottom",[900,188,697,7]],["corner",[1591,177,18,18]]],"words":[["Black Mórrigan",[928,68,216,36]],["league Standard",[1189,1,119,60]]]}
  30.00    app: the overlay's window didn't answer within 250 ms: the keys go on without it
  30.01    app: the overlay is open without the keyboard: Escape shuts it, a click on it takes the keyboard
  30.01    app: rig focus game=false overlay=true
  30.04  PASS refused the front, for another program: the check is open, once: without the keyboard, which the game keeps; ["the overlay is open without the keyboard: Escape shuts it, a click on it takes the keyboard"], in front WokeActsGame 0x99003a8 of process 16776
  30.05    app: overlay where {"areas":[["row-grip",[1280,1325,22,40]],["scroll",[904,61,689,118]],["filters",[928,68,641,36]],["name",[928,68,216,36]],["search",[929,117,118,37]],["bulk",[1055,117,140,37]],["trade",[1476,118,92,34]],["bar",[888,1,721,60]],["league",[1189,1,119,60]],["pin",[975,10,36,36]],["look",[1459,10,36,36]],["close",[1561,11,33,33]],["edge-right",[1602,13,7,170]],["edge-bottom",[900,188,697,7]],["corner",[1591,177,18,18]]],"words":[["Black Mórrigan",[928,68,216,36]],["league Standard",[1189,1,119,60]]]}
  30.05    app: the overlay lost the front unasked, to another program
  30.05    app: another one in front: in front is another window (0x9904d6), the overlay is shut
  30.05    app: rig focus game=false overlay=false
  30.05    app: overlay where {"areas":[],"words":[]}
  30.05    app: dock where {"areas":[],"words":[]}
  30.79  PASS refused the front, it has no keyboard, and the player goes to another program: Escape is that program's: it got ["+Esc", "-Esc"], in front WokeActsOther 0x9904d6 of process 16776
  30.79  PASS no key stuck after refused the front, another program: the game was told of no end of [], and may be of ["Shift"], as with an overlay that doesn't hang; up as it got the keyboard back: []; Windows says []
  30.91    app: another one in front: in front is the game (0x99003a8), the overlay is shut
```

## held-as-it-opens, PoE 1

- the right mouse button is held: it ends the same whichever way the overlay came to the front: ["the ordinary way", "the ordinary way", "joined to both", "joined to both", "joined to both", "joined to both"]
- the game stops as the check asks for the front, and Escape shuts the check meanwhile: given up in time: false, the check showed: true, 1.5 s later rig did state: open=true active=true pinned=false hidden=false, on screen: true, in front WokeActsGame 0x13a098e of process 26136, after the rescue key Some(0) ms; []

![](pictures/held-as-it-opens-poe1-1.webp)

![](pictures/held-as-it-opens-poe1-2.webp)

```
  35.33    app: rig focus game=true overlay=false
  36.31    app: hotkey Ctrl + D
  36.37    app: item key Ctrl + D: left Alt wasn't let go, right Alt was up, the clipboard changed after 63 ms
  36.37    app: check: copied 64.3 ms, built 64.9 ms
  36.37    app: shown 65 ms after the key
  36.37    app: overlay where {"areas":[["scroll",[904,61,689,118]],["filters",[928,68,641,36]],["name",[928,68,216,36]],["search",[929,117,118,37]],["bulk",[1055,117,140,37]],["trade",[1476,118,92,34]],["bar",[888,1,721,60]],["league",[1189,1,119,60]],["pin",[975,10,36,36]],["look",[1459,10,36,36]],["close",[1561,11,33,33]],["edge-right",[1602,13,7,170]],["edge-bottom",[900,188,697,7]],["corner",[1591,177,18,18]]],"words":[["Black Mórrigan",[928,68,216,36]],["league Standard",[1189,1,119,60]]]}
  36.41    app: the overlay asked joined to the game and the overlay: given, 39 ms
  36.41    app: rig focus game=false overlay=true
  36.44    app: overlay where {"areas":[["row-grip",[1280,1325,22,40]],["scroll",[904,61,689,118]],["filters",[928,68,641,36]],["name",[928,68,216,36]],["search",[929,117,118,37]],["bulk",[1055,117,140,37]],["trade",[1476,118,92,34]],["bar",[888,1,721,60]],["league",[1189,1,119,60]],["pin",[975,10,36,36]],["look",[1459,10,36,36]],["close",[1561,11,33,33]],["edge-right",[1602,13,7,170]],["edge-bottom",[900,188,697,7]],["corner",[1591,177,18,18]]],"words":[["Black Mórrigan",[928,68,216,36]],["league Standard",[1189,1,119,60]]]}
  36.47    app: overlay where {"areas":[["row-grip",[1269,1325,22,40]],["scroll",[904,61,689,118]],["filters",[928,68,641,36]],["name",[928,68,216,36]],["search",[929,117,118,37]],["bulk",[1055,117,140,37]],["trade",[1476,118,92,34]],["bar",[888,1,721,60]],["league",[1189,1,119,60]],["pin",[975,10,36,36]],["look",[1459,10,36,36]],["close",[1561,11,33,33]],["edge-right",[1602,13,7,170]],["edge-bottom",[900,188,697,7]],["corner",[1591,177,18,18]]],"words":[["Black Mórrigan",[928,68,216,36]],["league Standard",[1189,1,119,60]]]}
  36.64    app: steps: window shown 65.1, frame 65.9, render 65.9, painted 67.1, render 106.7, painted 107.2, frame 130.3, render 130.3, painted 131.0, frame 161.2, render 161.3, painted 162.6, frame 191.3, frame 221.5, frame 238.3, frame 269.7, frame 301.3, frame 332.7
  37.06    app: the overlay is shut by overlay.rs:1061
  37.06    app: overlay where {"areas":[],"words":[]}
  37.07    app: another one in front: in front is the game (0x13a098e), the overlay is shut
  37.07    app: rig focus game=true overlay=false
  38.06    app: rig did refuse off: open=false active=false pinned=false hidden=false
  38.21  PASS the right mouse button is held as the check opens: the overlay has the front, nothing is stuck, and the next press counts once: held on: the overlay in front: true, before it the game heard ["+right"], of the end [], its key shut it: true, the next press ["+right", "-right"], a held one taken for let go: false, Ok(()); held on: the overlay in front: true, before it the game heard ["+right"], of the end [], its key shut it: true, the next press ["+right", "-right"], a held one taken for let go: false, Ok(()); tapped: the overlay in front: true, before it the game heard ["+right"],
  38.21  FAIL the right mouse button is held: it ends the same whichever way the overlay came to the front: ["the ordinary way", "the ordinary way", "joined to both", "joined to both", "joined to both", "joined to both"]
  38.21    app: rig did refuse off: open=false active=false pinned=false hidden=false
  38.49    app: hotkey Ctrl + D
  48.56    app: check: copied 65.7 ms, built 66.7 ms
  48.56    app: shown 67 ms after the key
  48.56    app: overlay where {"areas":[["scroll",[904,61,689,118]],["filters",[928,68,641,36]],["name",[928,68,216,36]],["search",[929,117,118,37]],["bulk",[1055,117,140,37]],["trade",[1476,118,92,34]],["bar",[888,1,721,60]],["league",[1189,1,119,60]],["pin",[975,10,36,36]],["look",[1459,10,36,36]],["close",[1561,11,33,33]],["edge-right",[1602,13,7,170]],["edge-bottom",[900,188,697,7]],["corner",[1591,177,18,18]]],"words":[["Black Mórrigan",[928,68,216,36]],["league Standard",[1189,1,119,60]]]}
  49.04    app: the overlay's window didn't answer within 250 ms: the keys go on without it
  49.26    app: the overlay asked joined to both, and no answer in time: taken apart, 215 ms
  49.26    app: the overlay is open without the keyboard: Escape shuts it, a click on it takes the keyboard
  49.26    app: rig focus game=false overlay=true
  49.31    app: the overlay is open, the mouse is on it
  49.84    app: overlay where {"areas":[["row-grip",[1280,1325,22,40]],["scroll",[904,61,689,118]],["filters",[928,68,641,36]],["name",[928,68,216,36]],["search",[929,117,118,37]],["bulk",[1055,117,140,37]],["trade",[1476,118,92,34]],["bar",[888,1,721,60]],["league",[1189,1,119,60]],["pin",[975,10,36,36]],["look",[1459,10,36,36]],["close",[1561,11,33,33]],["edge-right",[1602,13,7,170]],["edge-bottom",[900,188,697,7]],["corner",[1591,177,18,18]]],"words":[["Black Mórrigan",[928,68,216,36]],["league Standard",[1189,1,119,60]]]}
  49.90    app: overlay where {"areas":[["row-grip",[1269,1325,22,40]],["scroll",[904,61,689,118]],["filters",[928,68,641,36]],["name",[928,68,216,36]],["search",[929,117,118,37]],["bulk",[1055,117,140,37]],["trade",[1476,118,92,34]],["bar",[888,1,721,60]],["league",[1189,1,119,60]],["pin",[975,10,36,36]],["look",[1459,10,36,36]],["close",[1561,11,33,33]],["edge-right",[1602,13,7,170]],["edge-bottom",[900,188,697,7]],["corner",[1591,177,18,18]]],"words":[["Black Mórrigan",[928,68,216,36]],["league Standard",[1189,1,119,60]]]}
  49.96    app: steps: window shown 66.9, frame 67.8, render 67.9, painted 68.7, window shown 551.4, frame 553.8, render 553.8, painted 554.3, frame 612.1, render 612.2, painted 612.8, frame 674.0, frame 735.5, frame 768.1, frame 1344.6, render 1344.7, painted 1345.3, frame 1407.1, render 1407.1, painted 1408.1, frame 1469.4
  50.68    app: rig did state: open=true active=true pinned=false hidden=false
  50.83    app: rig did refuse off: open=true active=true pinned=false hidden=false
  50.98    app: rescue hotkey: clicks go back to the game
  50.98    app: another one in front: in front is the game (0x13a098e), the overlay is shut
  50.98    app: rig focus game=true overlay=false
  50.98    app: overlay where {"areas":[],"words":[]}
  51.32  FAIL the game stops as the check asks for the front, and Escape shuts the check meanwhile: given up in time: false, the check showed: true, 1.5 s later rig did state: open=true active=true pinned=false hidden=false, on screen: true, in front WokeActsGame 0x13a098e of process 26136, after the rescue key Some(0) ms; []
  51.39  ## picture taken
  51.44    app: rig did refuse plain: open=false active=false pinned=false hidden=false
```

## fast-keys, PoE 1

- 20 ms from press to press, the overlay's key four times: it ends shut, with the game in front: 0 of 2; began right: true, 2 of 4 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x25050c of process 7100, game ["+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "the overlay is shut by overlay.rs:1061", "another one in front: in front is the game (0x25050c), the overlay is shut", "rig focus game=true overlay=false", "hotkey Shift + Space", "hotkey Shift + Space"]; began right: true, 2 of 4 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x25050c of process 7100, game ["+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "the overlay is shut by ov
- 20 ms from press to press, the overlay's key three times: it ends open, with the keyboard: 0 of 2; began right: true, 2 of 3 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x25050c of process 7100, game ["+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "the overlay is shut by overlay.rs:1061", "another one in front: in front is the game (0x25050c), the overlay is shut", "rig focus game=true overlay=false", "hotkey Shift + Space"]; began right: true, 2 of 3 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x25050c of process 7100, game ["+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "the overlay is shut by overlay.rs:1061", "another one in front: in front is the game (0x25050c), the overlay is sh
- 20 ms from press to press, the overlay's key, Escape, the overlay's key: it ends open, with the keyboard: 0 of 2; began right: true, 1 of 2 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x25050c of process 7100, game ["+Shift", "-Space", "-Esc", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "the overlay is shut by overlay.rs:1501", "another one in front: in front is the game (0x25050c), the overlay is shut", "rig focus game=true overlay=false", "hotkey Shift + Space"]; began right: true, 1 of 2 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x25050c of process 7100, game ["+Shift", "-Space", "-Esc", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "the overlay is shut by overlay.rs:1501", "another one in front: in front is the game (0x25050c), the overlay is shut", "rig focus game=tru
- 40 ms from press to press, the overlay's key four times: it ends shut, with the game in front: 0 of 2; began right: true, 2 of 4 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x25050c of process 7100, game ["+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "another one in front: in front is the game (0x25050c), the overlay is shut", "rig focus game=true overlay=false", "hotkey Shift + Space", "hotkey Shift + Space", "hotkey Shift + Space"]; began right: true, 2 of 4 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x25050c of process 7100, game ["+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "the overlay's window
- 40 ms from press to press, the overlay's key three times: it ends open, with the keyboard: 0 of 2; began right: true, 2 of 3 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x25050c of process 7100, game ["+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "the overlay is shut by overlay.rs:1061", "another one in front: in front is the game (0x25050c), the overlay is shut", "rig focus game=true overlay=false", "hotkey Shift + Space"]; began right: true, 2 of 3 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x25050c of process 7100, game ["+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "hotkey Shift + Space", "hotkey Shift + Space", "another one in front: in front is th
- 40 ms from press to press, the overlay's key, Escape, the overlay's key: it ends open, with the keyboard: 1 of 2; began right: true, 44 of 2 presses of its key counted, 32 of 2 to open it, open: true, in front Zed::Window 0x4b007ac of process 4832, game ["+Shift", "-Space", "-Shift", "+Esc", "-Esc", "+Shift", "-Space", "-Shift", "-Space"], the app ["hotkey Shift + Space", "hotkey Shift + Space", "rig focus game=false overlay=true", "the overlay is open, the mouse is on it"]
- 80 ms from press to press, the overlay's key four times: it ends shut, with the game in front: 0 of 2; began right: true, 2 of 4 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x25050c of process 7100, game ["+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "hotkey Shift + Space", "hotkey Shift + Space", "another one in front: in front is the game (0x25050c), the overlay is shut", "rig focus game=true overlay=false", "hotkey Shift + Space"]; began right: true, 1 of 4 presses of its key counted, 1 of 2 to open it, open: true, in front Zed::Window 0x4b007ac of process 4832, game ["+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "hotkey Shift + Space"
- 80 ms from press to press, the overlay's key, Escape, the overlay's key: it ends open, with the keyboard: 1 of 2; began right: true, 18446744073709551544 of 2 presses of its key counted, 18446744073709551566 of 2 to open it, open: true, in front Zed::Window 0x4b007ac of process 4832, game ["+Shift", "-Space", "-Space", "-Shift", "+Esc", "-Esc", "+Shift", "-Space", "-Shift", "-Space"], the app ["hotkey Shift + Space", "the overlay's window didn't answer within 250 ms: the keys go on without it", "rig focus game=false overlay=true", "Escape right after the overlay's key, before the overlay was in front: it shuts", "another one in front: in front is the game (0x25050c), the overlay is shut", "rig focus game=true overlay=false", "hotkey Shift + Space", "the overlay (0x4b007ac) is made active while shut: in front is the game (0x25050c), the overlay is shut", "the overlay's window answered after 416 ms", "rig focus game=false overlay=true", "the overlay is open, th
- the overlay's key held for a second opens it, once: ours in front at each repeat [true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false], then WokeActsGame 0x25050c of process 7100

![](pictures/fast-keys-poe1-1.webp)

![](pictures/fast-keys-poe1-2.webp)

![](pictures/fast-keys-poe1-3.webp)

```
  41.28    app: rig did own: open=false active=true pinned=false hidden=false
  41.43    app: the overlay is shut by overlay.rs:1061
  41.43    app: overlay where {"areas":[],"words":[]}
  41.44    app: another one in front: in front is the game (0x25050c), the overlay is shut
  41.44    app: rig focus game=true overlay=false
  41.67  FAIL 40 ms from press to press, the overlay's key, Escape, the overlay's key: it ends open, with the keyboard: 1 of 2; began right: true, 44 of 2 presses of its key counted, 32 of 2 to open it, open: true, in front Zed::Window 0x4b007ac of process 4832, game ["+Shift", "-Space", "-Shift", "+Esc", "-Esc", "+Shift", "-Space", "-Shift", "-Space"], the app ["hotkey Shift + Space", "hotkey Shift + Space", "rig focus game=false overlay=true", "the overlay is open, the mouse is on it"]
  41.79    app: hotkey Shift + Space
  42.18    app: the overlay's window didn't answer within 250 ms: the keys go on without it
  52.71    app: hotkey Shift + Space
  52.71    app: overlay where {"areas":[],"words":[]}
  52.71    app: hotkey Shift + Space
  52.71    app: hotkey Shift + Space
  52.71    app: hotkey Shift + Space
  52.72    app: rig focus game=false overlay=true
  52.72    app: keys that nobody held any more counted as down, put right: 0x10, 0xa0
  52.73    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1280,1325,22,40]]],"words":[]}
  52.75    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1269,1325,22,40]]],"words":[]}
  52.77    app: the overlay is open, the mouse is on it
  53.21    app: rig did state: open=false active=true pinned=false hidden=false
  53.36    app: rig the own key counted 60 43 times
  53.36    app: rig did own: open=false active=true pinned=false hidden=false
  53.51    app: the overlay is shut by overlay.rs:1061
  53.51    app: overlay where {"areas":[],"words":[]}
  53.52    app: another one in front: in front is the game (0x25050c), the overlay is shut
  53.52    app: rig focus game=true overlay=false
  53.75  FAIL 80 ms from press to press, the overlay's key four times: it ends shut, with the game in front: 0 of 2; began right: true, 2 of 4 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x25050c of process 7100, game ["+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "hotkey Shift + Space", "hotkey Shift + Space", "another one in front: in front is the game (0x25050c), the overlay is shut", "rig focus game=
  53.87    app: rig the own key counted 61 43 times
  53.87    app: rig did own: open=false active=false pinned=false hidden=false
  61.27    app: the overlay is shut by overlay.rs:1501
  61.27    app: overlay where {"areas":[],"words":[]}
  61.27    app: another one in front: in front is the game (0x25050c), the overlay is shut
  61.27    app: rig focus game=true overlay=false
  61.35    app: hotkey Shift + Space
  61.35    app: rig focus game=false overlay=true
  61.35    app: keys that nobody held any more counted as down, put right: 0x1b
  61.38    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1280,1325,22,40]]],"words":[]}
  61.39    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1269,1325,22,40]]],"words":[]}
  61.41    app: the overlay is open, the mouse is on it
  61.89    app: rig did state: open=false active=true pinned=false hidden=false
  62.04    app: rig the own key counted 76 53 times
  62.04    app: rig did own: open=false active=true pinned=false hidden=false
  62.19    app: the overlay is shut by overlay.rs:1061
  62.19    app: overlay where {"areas":[],"words":[]}
  62.20    app: another one in front: in front is the game (0x25050c), the overlay is shut
  62.20    app: rig focus game=true overlay=false
  62.43  FAIL 80 ms from press to press, the overlay's key, Escape, the overlay's key: it ends open, with the keyboard: 1 of 2; began right: true, 18446744073709551544 of 2 presses of its key counted, 18446744073709551566 of 2 to open it, open: true, in front Zed::Window 0x4b007ac of process 4832, game ["+Shift", "-Space", "-Space", "-Shift", "+Esc", "-Esc", "+Shift", "-Space", "-Shift", "-Space"], the app ["hotkey Shift + Space", "the overlay's window didn't answer within 250 ms: the keys go on without it", "rig focus game=false overlay=true", "Escape right after the overlay's key, before the
  62.55    app: hotkey Shift + Space
  62.57    app: rig focus game=false overlay=true
  62.57    app: keys that nobody held any more counted as down, put right: 0x20
  62.59    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1280,1325,22,40]]],"words":[]}
  62.61    app: the overlay is open, the mouse is on it
  62.62    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1269,1325,22,40]]],"words":[]}
  63.45    app: the overlay is shut by overlay.rs:1061
  63.45    app: overlay where {"areas":[],"words":[]}
  63.46    app: another one in front: in front is the game (0x25050c), the overlay is shut
  63.46    app: rig focus game=true overlay=false
  63.48    app: hotkey Shift + Space
  64.91  FAIL the overlay's key held for a second opens it, once: ours in front at each repeat [true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false], then WokeActsGame 0x25050c of process 7100
  64.91    app: rig did state: open=false active=false pinned=false hidden=false
  65.04    app: hotkey Shift + Space
```

## held-as-it-opens, PoE 2

- the right mouse button is held: it ends the same whichever way the overlay came to the front: ["the ordinary way", "the ordinary way", "joined to both", "joined to both", "joined to both", "joined to both"]

![](pictures/held-as-it-opens-poe2-1.webp)

```
  35.33    app: rig focus game=true overlay=false
  36.13    app: hotkey Ctrl + D
  36.20    app: item key Ctrl + D: left Alt wasn't let go, right Alt was up, the clipboard changed after 63 ms
  36.20    app: check: copied 66.6 ms, built 68.9 ms
  36.20    app: shown 69 ms after the key
  36.20    app: overlay where {"areas":[["scroll",[904,61,689,439]],["filters",[928,68,641,357]],["name",[928,68,231,36]],["rarity",[1167,69,127,34]],["corrupted",[929,114,192,34]],["uncatalysed",[1130,114,153,34]],["num-6",[1440,69,126,34]],["word",[1452,70,38,32]],["less",[1492,70,18,32]],["box ",[1511,70,33,31]],["more",[1545,70,18,32]],["row-1",[930,179,637,49]],["tier-1",[936,192,30,27]],["text",[1082,188,326,29]],["row-2",[930,236,637,49]],["tier-2",[936,249,30,27]],["text",[1093,245,305,29]],["row-3",[930,312,637,54]],["tier-3",[936,325,30,27]],["text",[1100,321,290,29]],["min-3",[1411,
  36.38    app: the overlay asked joined to the game and the overlay: given, 37 ms
  36.38    app: rig focus game=false overlay=true
  36.40    app: overlay where {"areas":[["row-grip",[1280,1325,22,40]],["scroll",[904,61,689,439]],["filters",[928,68,641,357]],["name",[928,68,231,36]],["rarity",[1167,69,127,34]],["corrupted",[929,114,192,34]],["uncatalysed",[1130,114,153,34]],["num-6",[1440,69,126,34]],["word",[1452,70,38,32]],["less",[1492,70,18,32]],["box ",[1511,70,33,31]],["more",[1545,70,18,32]],["row-1",[930,179,637,49]],["tier-1",[936,192,30,27]],["text",[1082,188,326,29]],["row-2",[930,236,637,49]],["tier-2",[936,249,30,27]],["text",[1093,245,305,29]],["row-3",[930,312,637,54]],["tier-3",[936,325,30,27]],["text",[11
  36.44    app: overlay where {"areas":[["row-grip",[1269,1325,22,40]],["scroll",[904,61,689,439]],["filters",[928,68,641,357]],["name",[928,68,231,36]],["rarity",[1167,69,127,34]],["corrupted",[929,114,192,34]],["uncatalysed",[1130,114,153,34]],["num-6",[1440,69,126,34]],["word",[1452,70,38,32]],["less",[1492,70,18,32]],["box ",[1511,70,33,31]],["more",[1545,70,18,32]],["row-1",[930,179,637,49]],["tier-1",[936,192,30,27]],["text",[1082,188,326,29]],["row-2",[930,236,637,49]],["tier-2",[936,249,30,27]],["text",[1093,245,305,29]],["row-3",[930,312,637,54]],["tier-3",[936,325,30,27]],["text",[11
  36.57    app: steps: window shown 69.3, frame 70.3, render 70.4, painted 72.4, frame 210.9, render 210.9, painted 212.2, frame 271.5, render 271.5, painted 272.6, frame 302.9, render 302.9, painted 304.7, frame 334.5, frame 365.7, frame 397.5, frame 427.1, frame 443.4
  37.43    app: the overlay is shut by overlay.rs:1061
  37.43    app: overlay where {"areas":[],"words":[]}
  37.44    app: another one in front: in front is the game (0xae07e0), the overlay is shut
  37.44    app: rig focus game=true overlay=false
  38.00    app: rig did refuse off: open=false active=false pinned=false hidden=false
  38.15  PASS the right mouse button is held as the check opens: the overlay has the front, nothing is stuck, and the next press counts once: held on: the overlay in front: true, before it the game heard ["+right"], of the end [], its key shut it: true, the next press ["+right", "-right"], a held one taken for let go: false, Ok(()); held on: the overlay in front: true, before it the game heard ["+right"], of the end [], its key shut it: true, the next press ["+right", "-right"], a held one taken for let go: false, Ok(()); tapped: the overlay in front: true, before it the game heard ["+right"],
  38.15  FAIL the right mouse button is held: it ends the same whichever way the overlay came to the front: ["the ordinary way", "the ordinary way", "joined to both", "joined to both", "joined to both", "joined to both"]
  38.15    app: rig did refuse off: open=false active=false pinned=false hidden=false
  38.21  ## picture taken
```

## fast-keys, PoE 2

- 20 ms from press to press, the overlay's key four times: it ends shut, with the game in front: 0 of 2; began right: true, 2 of 4 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x87506ca of process 13040, game ["+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "the overlay is shut by overlay.rs:1061", "another one in front: in front is the game (0x87506ca), the overlay is shut", "rig focus game=true overlay=false", "hotkey Shift + Space", "hotkey Shift + Space"]; began right: true, 2 of 4 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x87506ca of process 13040, game ["+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "the overlay is shut 
- 20 ms from press to press, the overlay's key three times: it ends open, with the keyboard: 0 of 2; began right: true, 2 of 3 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x87506ca of process 13040, game ["+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "the overlay is shut by overlay.rs:1061", "another one in front: in front is the game (0x87506ca), the overlay is shut", "rig focus game=true overlay=false", "hotkey Shift + Space"]; began right: true, 2 of 3 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x87506ca of process 13040, game ["+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "the overlay is shut by overlay.rs:1061", "another one in front: in front is the game (0x87506ca), the overlay
- 20 ms from press to press, the overlay's key, Escape, the overlay's key: it ends open, with the keyboard: 0 of 2; began right: true, 1 of 2 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x87506ca of process 13040, game ["+Shift", "-Space", "-Esc", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "the overlay is shut by overlay.rs:1501", "another one in front: in front is the game (0x87506ca), the overlay is shut", "rig focus game=true overlay=false", "hotkey Shift + Space"]; began right: true, 1 of 2 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x87506ca of process 13040, game ["+Shift", "-Space", "-Esc", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "the overlay is shut by overlay.rs:1501", "another one in front: in front is the game (0x87506ca), the overlay is shut", "rig focus ga
- 40 ms from press to press, the overlay's key four times: it ends shut, with the game in front: 0 of 2; began right: true, 2 of 4 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x87506ca of process 13040, game ["+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "the overlay is shut by overlay.rs:1061", "another one in front: in front is the game (0x87506ca), the overlay is shut", "rig focus game=true overlay=false", "hotkey Shift + Space", "hotkey Shift + Space"]; began right: true, 2 of 4 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x87506ca of process 13040, game ["+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "the overlay's window didn't
- 40 ms from press to press, the overlay's key three times: it ends open, with the keyboard: 0 of 2; began right: true, 2 of 3 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x87506ca of process 13040, game ["+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "the overlay is shut by overlay.rs:1061", "another one in front: in front is the game (0x87506ca), the overlay is shut", "rig focus game=true overlay=false", "hotkey Shift + Space"]; began right: true, 2 of 3 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x87506ca of process 13040, game ["+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "the overlay's window didn't answer within 250 ms: the keys go on without it", "rig focus game=false overlay=true", "
- 40 ms from press to press, the overlay's key, Escape, the overlay's key: it ends open, with the keyboard: 1 of 2; began right: true, 1 of 2 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x87506ca of process 13040, game ["+Shift", "-Space", "-Esc", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "the overlay is shut by overlay.rs:1501", "another one in front: in front is the game (0x87506ca), the overlay is shut", "rig focus game=true overlay=false", "hotkey Shift + Space"]
- 80 ms from press to press, Escape, the overlay's key, Escape: it ends shut, with the game in front: 1 of 2; began right: true, 1 of 1 presses of its key counted, 0 of 1 to open it, open: false, in front WokeActsGame 0x87506ca of process 13040, game [], the app ["the overlay is shut by overlay.rs:1501", "another one in front: in front is the game (0x87506ca), the overlay is shut", "rig focus game=true overlay=false"]
- 80 ms from press to press, Escape, the overlay's key: it ends open, with the keyboard: 1 of 2; began right: true, 1 of 1 presses of its key counted, 1 of 1 to open it, open: false, in front Zed::Window 0x4bd07ac of process 1200, game ["-Esc", "+Shift", "-Space"], the app ["the overlay is shut by overlay.rs:1501", "another one in front: in front is the game (0x87506ca), the overlay is shut", "rig focus game=true overlay=false", "hotkey Shift + Space", "rig focus game=false overlay=true", "the overlay is open, the mouse is on it"]
- 80 ms from press to press, the overlay's key four times: it ends shut, with the game in front: 0 of 2; began right: true, 2 of 4 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x87506ca of process 13040, game ["+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "hotkey Shift + Space", "hotkey Shift + Space", "another one in front: in front is the game (0x87506ca), the overlay is shut", "rig focus game=true overlay=false", "hotkey Shift + Space"]; began right: true, 18446744073709551557 of 4 presses of its key counted, 18446744073709551574 of 2 to open it, open: true, in front Zed::Window 0x4bd07ac of process 1200, game ["+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "-Space"], the app ["hotk
- 80 ms from press to press, the overlay's key three times: it ends open, with the keyboard: 0 of 2; began right: true, 2 of 3 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x87506ca of process 13040, game ["+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "the overlay's window didn't answer within 250 ms: the keys go on without it", "rig focus game=false overlay=true", "another one in front: in front is the game (0x87506ca), the overlay is shut", "rig focus game=true overlay=false", "hotkey Shift + Space", "hotkey Shift + Space", "the overlay's window answered after 275 ms"]; began right: true, 3 of 3 presses of its key counted, 2 of 2 to open it, open: false, in front Zed::Window 0x4bd07ac of process 1200, game ["+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space"], the app ["hotkey Shift + Space", "rig focus game=false 
- 80 ms from press to press, the overlay's key, Escape, the overlay's key: it ends open, with the keyboard: 1 of 2; began right: true, 18446744073709551544 of 2 presses of its key counted, 18446744073709551566 of 2 to open it, open: true, in front Zed::Window 0x4bd07ac of process 1200, game ["+Shift", "-Space", "-Space", "-Shift", "+Esc", "-Esc", "+Shift", "-Space", "-Shift", "-Space"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "Escape right after the overlay's key, before the overlay was in front: it shuts", "rig focus game=true overlay=false", "hotkey Shift + Space", "another one in front: in front is the game (0x87506ca), the overlay is shut", "rig focus game=true overlay=false", "rig focus game=false overlay=true", "the overlay is open, the mouse is on it"]
- the overlay's key held for a second opens it, once: ours in front at each repeat [true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false], then WokeActsGame 0x87506ca of process 13040

![](pictures/fast-keys-poe2-1.webp)

![](pictures/fast-keys-poe2-2.webp)

![](pictures/fast-keys-poe2-3.webp)

```
  52.07    app: rig did own: open=false active=true pinned=false hidden=false
  52.07    app: the overlay is shut by overlay.rs:1061
  52.07    app: overlay where {"areas":[],"words":[]}
  52.08    app: another one in front: in front is the game (0x87506ca), the overlay is shut
  52.08    app: rig focus game=true overlay=false
  52.28  FAIL 80 ms from press to press, the overlay's key four times: it ends shut, with the game in front: 0 of 2; began right: true, 2 of 4 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x87506ca of process 13040, game ["+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "hotkey Shift + Space", "hotkey Shift + Space", "another one in front: in front is the game (0x87506ca), the overlay is shut", "rig focus ga
  52.40    app: rig the own key counted 60 42 times
  52.40    app: rig did own: open=false active=false pinned=false hidden=false
  54.07    app: the overlay is shut by overlay.rs:1061
  54.07    app: overlay where {"areas":[],"words":[]}
  54.07    app: another one in front: in front is the game (0x87506ca), the overlay is shut
  54.07    app: rig focus game=true overlay=false
  54.15    app: hotkey Shift + Space
  54.16    app: rig focus game=false overlay=true
  54.16    app: keys that nobody held any more counted as down, put right: 0x20
  54.16    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1280,1325,22,40]]],"words":[]}
  54.18    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1269,1325,22,40]]],"words":[]}
  54.20    app: the overlay is open, the mouse is on it
  55.08    app: rig did state: open=false active=true pinned=false hidden=false
  55.09    app: rig the own key counted 65 45 times
  55.09    app: rig did own: open=false active=true pinned=false hidden=false
  55.23    app: the overlay is shut by overlay.rs:1061
  55.24    app: overlay where {"areas":[],"words":[]}
  55.24    app: another one in front: in front is the game (0x87506ca), the overlay is shut
  55.24    app: rig focus game=true overlay=false
  55.47  FAIL 80 ms from press to press, the overlay's key three times: it ends open, with the keyboard: 0 of 2; began right: true, 2 of 3 presses of its key counted, 1 of 2 to open it, open: false, in front WokeActsGame 0x87506ca of process 13040, game ["+Shift", "-Space", "-Space", "-Shift", "+Shift", "-Space", "-Shift", "+Shift", "-Space", "-Shift"], the app ["hotkey Shift + Space", "the overlay's window didn't answer within 250 ms: the keys go on without it", "rig focus game=false overlay=true", "another one in front: in front is the game (0x87506ca), the overlay is shut", "rig focus game=
  55.59    app: rig the own key counted 66 45 times
  55.59    app: rig did own: open=false active=false pinned=false hidden=false
  59.89    app: rig focus game=true overlay=false
  59.89    app: hotkey Shift + Space
  59.90    app: another one in front: in front is the game (0x87506ca), the overlay is shut
  59.90    app: rig focus game=true overlay=false
  59.91    app: overlay where {"areas":[],"words":[]}
  59.91    app: rig focus game=false overlay=true
  59.91    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1280,1325,22,40]]],"words":[]}
  59.95    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1269,1325,22,40]]],"words":[]}
  59.96    app: the overlay is open, the mouse is on it
  60.35    app: rig did state: open=false active=true pinned=false hidden=false
  60.71    app: rig the own key counted 73 51 times
  60.71    app: rig did own: open=false active=true pinned=false hidden=false
  60.71    app: the overlay is shut by overlay.rs:1061
  60.71    app: overlay where {"areas":[],"words":[]}
  60.71    app: another one in front: in front is the game (0x87506ca), the overlay is shut
  60.71    app: rig focus game=true overlay=false
  60.81    app: memory a minute after launch: 56 MB (app 56)
  60.91  FAIL 80 ms from press to press, the overlay's key, Escape, the overlay's key: it ends open, with the keyboard: 1 of 2; began right: true, 18446744073709551544 of 2 presses of its key counted, 18446744073709551566 of 2 to open it, open: true, in front Zed::Window 0x4bd07ac of process 1200, game ["+Shift", "-Space", "-Space", "-Shift", "+Esc", "-Esc", "+Shift", "-Space", "-Shift", "-Space"], the app ["hotkey Shift + Space", "rig focus game=false overlay=true", "Escape right after the overlay's key, before the overlay was in front: it shuts", "rig focus game=true overlay=false", "hotkey 
  61.04    app: hotkey Shift + Space
  61.05    app: rig focus game=false overlay=true
  61.05    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1280,1325,22,40]]],"words":[]}
  61.08    app: overlay where {"areas":[["layout",[11,167,79,56]],["all-tools",[11,260,79,79]],["tool-2",[11,376,79,79]],["tool-3",[11,462,79,79]],["tool-18",[11,578,79,79]],["grip",[11,664,79,33]],["row-grip",[1269,1325,22,40]]],"words":[]}
  61.10    app: the overlay is open, the mouse is on it
  61.54    app: the overlay is shut by overlay.rs:1061
  61.54    app: overlay where {"areas":[],"words":[]}
  61.54    app: another one in front: in front is the game (0x87506ca), the overlay is shut
  61.54    app: rig focus game=true overlay=false
  61.57    app: hotkey Shift + Space
  62.93    app: rig did state: open=false active=false pinned=false hidden=false
  63.08  FAIL the overlay's key held for a second opens it, once: ours in front at each repeat [true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false], then WokeActsGame 0x87506ca of process 13040
  63.20    app: hotkey Shift + Space
  63.21    app: rig focus game=false overlay=true
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- refused-front: Windows' own refusal: the app is told to act as if.
- refused-by-windows: Where Windows lets it through all the same this is UNPROVEN.
- hung-alone: The overlay is stopped on purpose, by the test.
- hung-play: The overlay is stopped on purpose, by the test.
- hung-game: Where another program holds the clipboard meanwhile this is UNPROVEN, with its name.
- quick-tap: How long the real game takes to copy.
- check-key-twice: How long the real game takes to copy.
- held-as-it-opens: The real game, and its own fullscreen mode.
- fast-keys: What the game does with an Escape that comes before the overlay is in front: it's the game's too.
- overlay-key-changed: Changing it in Settings: here it is in the settings at the start.

## By hand, never by this script (37)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game, checkboxes-and-switches, age-of-prices-in-market, count-bubbles-on-the-toolbar, gold-outline-under-the-mouse, price-check-colours, settings-as-the-game-s-options, own-colours-in-settings, loot-filter-s-tabs-and-loading, when-and-where-tooltips-show, click-beside-an-open-menu, wheel-and-arrows-on-number-boxes, sweep-over-mods, menus-and-dropdowns-by-keyboard, selecting-text, cut-off-names, editing-in-text-boxes, keys-that-scroll, waiting-and-old-listings
