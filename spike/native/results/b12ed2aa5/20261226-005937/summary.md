# Test of the native app, 2026-12-25 13:59 UTC

**It was still going, or stopped half way.**

Build ba03f0483e38, screen 2560x1440 at 150 %. 6 PASS, 2 FAIL, 1 NOT REACHED.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 16.5 | 21 of 21 |  |
| alt-see-through | PoE 1 | PASS | 14.8 | 7 of 7 |  |
| item-keys | PoE 1 | PASS | 17.3 | 3 of 3 |  |
| item-keys-late | PoE 1 | FAIL | 97.3 | 56 of 63 | Alt held and Q, whose check leaves the game the keyboard, and the game looks at the keys 0 ms after the C (and 6 more) |
| menu-on-empty-screen | PoE 1 | PASS | 31.3 | 50 of 50 |  |
| alt-see-through | PoE 2 | PASS | 14.3 | 7 of 7 |  |
| item-keys | PoE 2 | PASS | 17.3 | 3 of 3 |  |
| item-keys-late | PoE 2 | FAIL | 96.6 | 57 of 63 | Alt held and Q, whose check leaves the game the keyboard, and the game looks at the keys 0 ms after the C (and 5 more) |
| menu-on-empty-screen | PoE 2 | NOT REACHED |  | 0 of 0 | the run was stopped before it |

## item-keys-late, PoE 1

- Alt held and Q, whose check leaves the game the keyboard, and the game looks at the keys 0 ms after the C: it copies once, no plain key, none stuck, the clipboard put back: Err("the check doesn't show"), 1 copies, ["looked: Ctrl down, Alt up"], plain Q: 0, no item: false, ["item key Alt + Q: left Alt was let go and pressed again, right Alt was up, the clipboard changed after 3 ms"], Ok(()), clipboard "MINE", game ["+Alt", "-Q", "-Alt", "+Ctrl", "+C", "-C", "looked: Ctrl down, Alt up", "-Ctrl", "+Alt", "-Q", "-Alt"] then [], in front WokeActsGame 0x37044a of process 26124
- Alt held and Q, whose check leaves the game the keyboard, and the game looks at the keys 16 ms after the C: it copies once, no plain key, none stuck, the clipboard put back: Err("the check doesn't show"), 1 copies, ["looked: Ctrl down, Alt up"], plain Q: 0, no item: false, ["item key Alt + Q: left Alt was let go and pressed again, right Alt was up, the clipboard changed after 22 ms"], Ok(()), clipboard "MINE", game ["+Alt", "-Q", "-Alt", "+Ctrl", "+C", "-C", "-Q", "looked: Ctrl down, Alt up", "-Ctrl", "+Alt", "-Alt"] then [], in front WokeActsGame 0x37044a of process 26124
- Alt let go during the copy, and the game looks at the keys 50 ms after the C: it copies once, no plain key, none stuck, the clipboard put back: Ok(()), 0 copies, [], plain F: 0, no item: false, [], Ok(()), clipboard "MINE", game [] then [], in front WokeActsGame 0x37044a of process 26124
- Alt held and Q, whose check leaves the game the keyboard, and the game looks at the keys 50 ms after the C: it copies once, no plain key, none stuck, the clipboard put back: Err("the check doesn't show"), 1 copies, ["looked: Ctrl down, Alt up"], plain Q: 0, no item: false, ["item key Alt + Q: left Alt was let go and pressed again, right Alt was up, the clipboard changed after 54 ms"], Ok(()), clipboard "MINE", game ["+Alt", "-Q", "-Alt", "+Ctrl", "+C", "-C", "-Q", "looked: Ctrl down, Alt up", "-Ctrl", "+Alt", "-Alt"] then [], in front WokeActsGame 0x37044a of process 26124
- Alt held and Q, whose check leaves the game the keyboard, and the game looks at the keys 120 ms after the C: it copies once, no plain key, none stuck, the clipboard put back: Err("the check doesn't show"), 1 copies, ["looked: Ctrl down, Alt up"], plain Q: 0, no item: false, ["item key Alt + Q: left Alt was let go and pressed again, right Alt was up, the clipboard changed after 125 ms"], Ok(()), clipboard "MINE", game ["+Alt", "-Q", "-Alt", "+Ctrl", "+C", "-C", "-Q", "looked: Ctrl down, Alt up", "-Ctrl", "+Alt", "-Alt"] then [], in front WokeActsGame 0x37044a of process 26124
- Alt held and F, and to another program meanwhile, and the game looks at the keys 120 ms after the C: it copies once, no plain key, none stuck, the clipboard put back: Err("the other program got [\"-Alt\"], Alt up there: false"), 0 copies, [], plain F: 0, no item: false, [], Ok(()), clipboard "MINE", game [] then [], in front WokeActsGame 0x37044a of process 26124
- the overlay stays on screen all through Alt + F: away 84 times

![](pictures/item-keys-late-poe1-1.webp)

![](pictures/item-keys-late-poe1-2.webp)

![](pictures/item-keys-late-poe1-3.webp)

```
  73.06    app: overlay where {"areas":[["row-grip",[1269,1325,22,40]],["scroll",[904,61,689,118]],["filters",[928,68,641,36]],["name",[928,68,216,36]],["filter-chip",[1485,72,82,27]],["search",[929,117,118,37]],["bulk",[1055,117,140,37]],["trade",[1476,118,92,34]],["bar",[888,1,721,60]],["league",[1189,1,119,60]],["pin",[975,10,36,36]],["look",[1459,10,36,36]],["close",[1561,11,33,33]],["edge-right",[1602,13,7,170]],["edge-bottom",[900,188,697,7]],["corner",[1591,177,18,18]]],"words":[["Black Mórrigan",[928,68,216,36]],["league Standard",[1189,1,119,60]],["The game gave no item text for what 
  73.09    app: the overlay is open, the mouse is on it
  73.23    app: steps: frame 0.7, render 0.7, window shown 0.7, window shown 1.3, painted 1.8, render 6.2, window shown 6.2, painted 6.6, window shown 7.4, window shown 7.4, frame 8.3, render 8.3, painted 8.8, frame 30.9, render 31.0, painted 31.5, frame 61.7, render 61.8, painted 62.7, frame 91.4, frame 122.0, frame 138.3, frame 168.3, frame 199.7
  73.65    app: the overlay is shut by overlay.rs:1501
  73.65    app: window kept up by: a price check, dock
  73.65    app: window kept up by: dock
  73.65    app: dock over the game: a note
  73.65    app: overlay where {"areas":[],"words":[["The game gave no item text for what is under the mouse.",[1081,1345,403,27]]]}
  73.66    app: another one in front: in front is the game (0x37044a), the overlay is shut
  73.66    app: rig focus game=true overlay=false
  73.84  PASS Alt held, F, and Q 100 ms later, and the game looks at the keys 120 ms after the C: it copies once, no plain key, none stuck, the clipboard put back: Ok(()), 1 copies, ["looked: Ctrl down, Alt up"], plain Q: 0, no item: true, ["item key Alt + F, Alt + Q: left Alt was let go and not pressed again: it opens the overlay, right Alt was up, the clipboard didn't change"], Ok(()), clipboard "MINE", game ["+Alt", "-F", "-Alt", "+Ctrl", "+C", "-C", "-F", "-Q", "-Q", "looked: Ctrl down, Alt up", "-Ctrl"] then ["-Esc"], in front WokeActsGame 0x37044a of process 26124
  74.09    app: hotkey Alt + Q
  74.22    app: item key Alt + Q: left Alt was let go and pressed again, right Alt was up, the clipboard changed after 125 ms
  74.22    app: check: copied 131.0 ms, built 131.9 ms
  74.22    app: shown 132 ms after the key
  74.22    app: overlay where {"areas":[["scroll",[904,61,689,118]],["filters",[928,68,641,36]],["name",[928,68,216,36]],["search",[929,117,118,37]],["bulk",[1055,117,140,37]],["trade",[1476,118,92,34]],["bar",[888,1,721,60]],["league",[1189,1,119,60]],["pin",[975,10,36,36]],["look",[1459,10,36,36]],["close",[1561,11,33,33]],["edge-right",[1602,13,7,170]],["edge-bottom",[900,188,697,7]],["corner",[1591,177,18,18]]],"words":[["Black Mórrigan",[928,68,216,36]],["league Standard",[1189,1,119,60]],["The game gave no item text for what is under the mouse.",[1081,1345,403,27]]]}
  74.86    app: overlay where {"areas":[["scroll",[904,61,689,118]],["filters",[928,68,641,36]],["name",[928,68,216,36]],["filter-chip",[1485,72,82,27]],["search",[929,117,118,37]],["bulk",[1055,117,140,37]],["trade",[1476,118,92,34]],["bar",[888,1,721,60]],["league",[1189,1,119,60]],["pin",[975,10,36,36]],["look",[1459,10,36,36]],["close",[1561,11,33,33]],["edge-right",[1602,13,7,170]],["edge-bottom",[900,188,697,7]],["corner",[1591,177,18,18]]],"words":[["Black Mórrigan",[928,68,216,36]],["league Standard",[1189,1,119,60]],["The game gave no item text for what is under the mouse.",[1081,1345
  74.91  FAIL Alt held and Q, whose check leaves the game the keyboard, and the game looks at the keys 120 ms after the C: it copies once, no plain key, none stuck, the clipboard put back: Err("the check doesn't show"), 1 copies, ["looked: Ctrl down, Alt up"], plain Q: 0, no item: false, ["item key Alt + Q: left Alt was let go and pressed again, right Alt was up, the clipboard changed after 125 ms"], Ok(()), clipboard "MINE", game ["+Alt", "-Q", "-Alt", "+Ctrl", "+C", "-C", "-Q", "looked: Ctrl down, Alt up", "-Ctrl", "+Alt", "-Alt"] then [], in front WokeActsGame 0x37044a of process 26124
  75.17    app: hotkey Ctrl + Alt + W
  75.17    app: the overlay's window answered after 322 ms
  79.99    app: the overlay is open, the mouse is on it
  80.04    app: Click into the game first, hover the item, then press Alt + F.
  80.06    app: overlay where {"areas":[["row-grip",[1269,1325,22,40]],["item-card",[888,441,581,557]],["card-body",[903,495,551,435]],["area",[1234,523,45,24]],["area-level",[1258,523,21,24]],["go",[1291,516,146,38]],["icon",[1235,598,14,25]],["tour-end",[1399,725,27,27]],["tour-done",[1254,787,71,28]],["tour-next",[1331,786,95,38]],["key-9",[920,850,76,66]],["key-0",[1003,850,49,66]],["key-1",[1059,850,70,66]],["key-2",[1136,850,82,66]],["key-3",[1225,850,83,66]],["key-4",[1315,850,53,66]],["key-5",[1375,850,62,66]],["save",[1200,938,241,38]],["title",[888,441,581,54]],["close",[1426,450,30,
  80.12    app: steps: frame 125.9, render 125.9, painted 127.4, frame 539.4, frame 569.2, render 569.2, painted 569.7, render 580.5, painted 581.0, frame 600.7, render 600.7, painted 601.6, render 617.7, painted 618.3, frame 632.0, render 632.1, painted 632.9, frame 664.2, render 679.1, painted 680.3, render 695.6, painted 697.0, frame 697.5, render 697.5, painted 698.1, frame 727.0, frame 757.8
  80.22    app: the overlay lost the front unasked, to another program
  80.23    app: another one in front: in front is another window (0x6b60256), the overlay is shut
  80.23    app: rig focus game=false overlay=false
  80.23    app: overlay where {"areas":[],"words":[]}
  80.23    app: dock where {"areas":[],"words":[]}
  80.23    app: window kept up by: nothing
  80.23    app: window kept up by: dock
  80.23    app: dock over the game: a note
  81.03    app: another one in front: in front is the game (0x37044a), the overlay is shut
  81.03    app: rig focus game=true overlay=false
  81.03    app: dock where {"areas":[],"words":[]}
  81.03    app: overlay where {"areas":[],"words":[["Click into the game first, hover the item, then press Alt + F.",[1076,1345,412,27]]]}
  81.49    app: the overlay's window answered after 455 ms
  82.55  FAIL Alt held and F, and to another program meanwhile, and the game looks at the keys 120 ms after the C: it copies once, no plain key, none stuck, the clipboard put back: Err("the other program got [\"-Alt\"], Alt up there: false"), 0 copies, [], plain F: 0, no item: false, [], Ok(()), clipboard "MINE", game [] then [], in front WokeActsGame 0x37044a of process 26124
  82.73    app: hotkey Alt + F
  82.75    app: item key Alt + F: left Alt was let go and not pressed again: it opens the overlay, right Alt was up, the clipboard changed after 18 ms
  88.82    app: steps: 
  88.94    app: hotkey Alt + F
  89.44    app: item key Alt + F: left Alt was let go and pressed again, right Alt was up, the clipboard didn't change
  89.44    app: no item text for woke-loot-filter
  89.44    app: a note was shown
  89.44    app: note: The game gave no item text for what is under the mouse.
  90.26  PASS another key right after Alt + F reaches the game without our Ctrl: ["-F", "-Alt", "+Ctrl", "+C", "-C", "-F", "-Ctrl", "+G", "-G", "looked: Ctrl up, Alt up", "+Alt", "-Alt"]
  90.26  PASS no key stuck after that key: the game thinks [], Windows says []
  90.26    app: window kept up by: rig, dock
  90.26    app: rig did areas on: open=false active=false pinned=false hidden=false
  90.83    app: rig alt true
  91.12    app: hotkey Alt + F
  91.12    app: rig alt false
  91.40    app: item key Alt + F: left Alt was let go and pressed again, right Alt was up, the clipboard didn't change
  91.40    app: no item text for woke-loot-filter
  91.40    app: a note was shown
  91.40    app: note: The game gave no item text for what is under the mouse.
  92.32  FAIL the overlay stays on screen all through Alt + F: away 84 times
  92.32    app: window kept up by: dock
  92.32    app: rig did areas off: open=false active=false pinned=false hidden=false
```

## item-keys-late, PoE 2

- Alt held and Q, whose check leaves the game the keyboard, and the game looks at the keys 0 ms after the C: it copies once, no plain key, none stuck, the clipboard put back: Err("the check doesn't show"), 1 copies, ["looked: Ctrl down, Alt up"], plain Q: 0, no item: false, ["item key Alt + Q: left Alt was let go and pressed again, right Alt was up, the clipboard changed after 3 ms"], Ok(()), clipboard "MINE", game ["+Alt", "-Q", "-Alt", "+Ctrl", "+C", "-C", "looked: Ctrl down, Alt up", "-Ctrl", "+Alt", "-Q", "-Alt"] then [], in front WokeActsGame 0x790548 of process 13488
- Alt held and Q, whose check leaves the game the keyboard, and the game looks at the keys 16 ms after the C: it copies once, no plain key, none stuck, the clipboard put back: Err("the check doesn't show"), 1 copies, ["looked: Ctrl down, Alt up"], plain Q: 0, no item: false, ["item key Alt + Q: left Alt was let go and pressed again, right Alt was up, the clipboard changed after 18 ms"], Ok(()), clipboard "MINE", game ["+Alt", "-Q", "-Alt", "+Ctrl", "+C", "-C", "-Q", "looked: Ctrl down, Alt up", "-Ctrl", "+Alt", "-Alt"] then [], in front WokeActsGame 0x790548 of process 13488
- Alt held and Q, whose check leaves the game the keyboard, and the game looks at the keys 50 ms after the C: it copies once, no plain key, none stuck, the clipboard put back: Err("the check doesn't show"), 1 copies, ["looked: Ctrl down, Alt up"], plain Q: 0, no item: false, ["item key Alt + Q: left Alt was let go and pressed again, right Alt was up, the clipboard changed after 52 ms"], Ok(()), clipboard "MINE", game ["+Alt", "-Q", "-Alt", "+Ctrl", "+C", "-C", "-Q", "looked: Ctrl down, Alt up", "-Ctrl", "+Alt", "-Alt"] then [], in front WokeActsGame 0x790548 of process 13488
- Alt held and F twice, 100 ms apart, and the game looks at the keys 120 ms after the C: it copies once, no plain key, none stuck, the clipboard put back: Ok(()), 2 copies, ["looked: Ctrl down, Alt up", "looked: Ctrl down, Alt up"], plain F: 0, no item: true, ["item key Alt + F: left Alt was let go and pressed again, right Alt was up, the clipboard didn't change", "item key Alt + F: left Alt was let go and pressed again, right Alt was up, the clipboard didn't change"], Ok(()), clipboard "MINE", game ["+Alt", "-F", "-Alt", "+Ctrl", "+C", "-C", "-F", "looked: Ctrl down, Alt up", "-Ctrl", "+Alt", "-F", "-Alt", "+Ctrl", "+C", "-C", "-F", "looked: Ctrl down, Alt up", "-Ctrl", "+Alt", "-Alt"] then [], in front WokeActsGame 0x790548 of process 13488
- Alt held and Q, whose check leaves the game the keyboard, and the game looks at the keys 120 ms after the C: it copies once, no plain key, none stuck, the clipboard put back: Err("the check doesn't show"), 1 copies, ["looked: Ctrl down, Alt up"], plain Q: 0, no item: false, ["item key Alt + Q: left Alt was let go and pressed again, right Alt was up, the clipboard changed after 123 ms"], Ok(()), clipboard "MINE", game ["+Alt", "-Q", "-Alt", "+Ctrl", "+C", "-C", "-Q", "looked: Ctrl down, Alt up", "-Ctrl", "+Alt", "-Alt"] then [], in front WokeActsGame 0x790548 of process 13488
- the overlay stays on screen all through Alt + F: away 42 times

![](pictures/item-keys-late-poe2-1.webp)

![](pictures/item-keys-late-poe2-2.webp)

![](pictures/item-keys-late-poe2-3.webp)

```
  69.29    app: hotkey Alt + F, its Alt up for a copy
  69.55    app: item key Alt + F: left Alt was let go and pressed again, right Alt was up, the clipboard didn't change
  69.55    app: no item text for woke-loot-filter
  69.55    app: a note was shown
  69.55    app: note: The game gave no item text for what is under the mouse.
  69.56    app: hotkey Alt + F
  70.73  PASS Alt held and F held, so that it repeats, and the game looks at the keys 120 ms after the C: it copies once, no plain key, none stuck, the clipboard put back: Ok(()), 1 copies, ["looked: Ctrl down, Alt up"], plain F: 0, no item: true, ["item key Alt + F: left Alt was let go and pressed again, right Alt was up, the clipboard didn't change"], Ok(()), clipboard "MINE", game ["+Alt", "-F", "-Alt", "+Ctrl", "+C", "-C", "looked: Ctrl down, Alt up", "-Ctrl", "+Alt", "-F", "-Alt"] then [], in front WokeActsGame 0x790548 of process 13488
  70.98    app: hotkey Alt + F
  71.51    app: item key Alt + F: left Alt was let go and pressed again, right Alt was up, the clipboard didn't change
  71.51    app: no item text for woke-loot-filter
  71.51    app: a note was shown
  71.51    app: note: The game gave no item text for what is under the mouse.
  71.52    app: hotkey Alt + F, its Alt up for a copy
  72.02    app: item key Alt + F: left Alt was let go and pressed again, right Alt was up, the clipboard didn't change
  72.02    app: no item text for woke-loot-filter
  72.02    app: a note was shown
  72.02    app: note: The game gave no item text for what is under the mouse.
  72.53  FAIL Alt held and F twice, 100 ms apart, and the game looks at the keys 120 ms after the C: it copies once, no plain key, none stuck, the clipboard put back: Ok(()), 2 copies, ["looked: Ctrl down, Alt up", "looked: Ctrl down, Alt up"], plain F: 0, no item: true, ["item key Alt + F: left Alt was let go and pressed again, right Alt was up, the clipboard didn't change", "item key Alt + F: left Alt was let go and pressed again, right Alt was up, the clipboard didn't change"], Ok(()), clipboard "MINE", game ["+Alt", "-F", "-Alt", "+Ctrl", "+C", "-C", "-F", "looked: Ctrl down, Alt up", "-Ct
  72.78    app: hotkey Alt + F
  72.88    app: hotkey Alt + Q, its Alt up for a copy
  73.31    app: overlay where {"areas":[["row-grip",[1269,1325,22,40]],["scroll",[904,61,689,439]],["filters",[928,68,641,357]],["name",[928,68,231,36]],["rarity",[1167,69,127,34]],["corrupted",[929,114,192,34]],["uncatalysed",[1130,114,153,34]],["filter-chip",[1345,117,82,27]],["num-6",[1440,69,126,34]],["word",[1452,70,38,32]],["less",[1492,70,18,32]],["box ",[1511,70,33,31]],["more",[1545,70,18,32]],["row-1",[930,179,637,49]],["tier-1",[936,192,30,27]],["text",[1082,188,326,29]],["row-2",[930,236,637,49]],["tier-2",[936,249,30,27]],["text",[1093,245,305,29]],["row-3",[930,312,637,54]],["tie
  73.34    app: the overlay is open, the mouse is on it
  73.50    app: steps: frame 0.8, render 0.9, window shown 0.9, window shown 1.4, painted 2.8, window shown 5.7, render 6.1, painted 6.9, frame 8.6, render 8.7, painted 9.5, frame 27.3, render 27.3, painted 28.2, frame 59.1, render 59.2, painted 60.7, frame 89.5, frame 120.1, frame 150.5, frame 182.4, frame 212.5
  73.91    app: the overlay is shut by overlay.rs:1501
  73.91    app: window kept up by: a price check, dock
  73.91    app: window kept up by: dock
  73.91    app: dock over the game: a note
  73.91    app: overlay where {"areas":[],"words":[["The game gave no item text for what is under the mouse.",[1081,1345,403,27]]]}
  73.92    app: another one in front: in front is the game (0x790548), the overlay is shut
  73.92    app: rig focus game=true overlay=false
  74.10  PASS Alt held, F, and Q 100 ms later, and the game looks at the keys 120 ms after the C: it copies once, no plain key, none stuck, the clipboard put back: Ok(()), 1 copies, ["looked: Ctrl down, Alt up"], plain Q: 0, no item: true, ["item key Alt + F, Alt + Q: left Alt was let go and not pressed again: it opens the overlay, right Alt was up, the clipboard didn't change"], Ok(()), clipboard "MINE", game ["+Alt", "-F", "-Alt", "+Ctrl", "+C", "-C", "-F", "-Q", "-Q", "looked: Ctrl down, Alt up", "-Ctrl"] then ["-Esc"], in front WokeActsGame 0x790548 of process 13488
  74.34    app: hotkey Alt + Q
  74.47    app: item key Alt + Q: left Alt was let go and pressed again, right Alt was up, the clipboard changed after 123 ms
  74.47    app: check: copied 128.3 ms, built 129.7 ms
  74.47    app: shown 130 ms after the key
  74.47    app: overlay where {"areas":[["scroll",[904,61,689,439]],["filters",[928,68,641,357]],["name",[928,68,231,36]],["rarity",[1167,69,127,34]],["corrupted",[929,114,192,34]],["uncatalysed",[1130,114,153,34]],["num-6",[1440,69,126,34]],["word",[1452,70,38,32]],["less",[1492,70,18,32]],["box ",[1511,70,33,31]],["more",[1545,70,18,32]],["row-1",[930,179,637,49]],["tier-1",[936,192,30,27]],["text",[1082,188,326,29]],["row-2",[930,236,637,49]],["tier-2",[936,249,30,27]],["text",[1093,245,305,29]],["row-3",[930,312,637,54]],["tier-3",[936,325,30,27]],["text",[1100,321,290,29]],["min-3",[1411,
  75.11    app: overlay where {"areas":[["scroll",[904,61,689,439]],["filters",[928,68,641,357]],["name",[928,68,231,36]],["rarity",[1167,69,127,34]],["corrupted",[929,114,192,34]],["uncatalysed",[1130,114,153,34]],["filter-chip",[1345,117,82,27]],["num-6",[1440,69,126,34]],["word",[1452,70,38,32]],["less",[1492,70,18,32]],["box ",[1511,70,33,31]],["more",[1545,70,18,32]],["row-1",[930,179,637,49]],["tier-1",[936,192,30,27]],["text",[1082,188,326,29]],["row-2",[930,236,637,49]],["tier-2",[936,249,30,27]],["text",[1093,245,305,29]],["row-3",[930,312,637,54]],["tier-3",[936,325,30,27]],["text",[
  75.17  FAIL Alt held and Q, whose check leaves the game the keyboard, and the game looks at the keys 120 ms after the C: it copies once, no plain key, none stuck, the clipboard put back: Err("the check doesn't show"), 1 copies, ["looked: Ctrl down, Alt up"], plain Q: 0, no item: false, ["item key Alt + Q: left Alt was let go and pressed again, right Alt was up, the clipboard changed after 123 ms"], Ok(()), clipboard "MINE", game ["+Alt", "-Q", "-Alt", "+Ctrl", "+C", "-C", "-Q", "looked: Ctrl down, Alt up", "-Ctrl", "+Alt", "-Alt"] then [], in front WokeActsGame 0x790548 of process 13488
  75.57    app: hotkey Ctrl + Alt + W
  75.57    app: the overlay's window answered after 460 ms
  88.27  PASS a click right after Alt + F is a plain click: ["+Alt", "-F", "-Alt", "+Ctrl", "+C", "-C", "-F", "looked: Ctrl down, Alt up", "-Ctrl", "+Alt", "press", "let go", "-Alt"]
  88.46    app: hotkey Alt + F
  88.97    app: item key Alt + F: left Alt was let go and pressed again, right Alt was up, the clipboard didn't change
  88.97    app: no item text for woke-loot-filter
  88.97    app: a note was shown
  88.97    app: note: The game gave no item text for what is under the mouse.
  89.39  PASS another key right after Alt + F reaches the game without our Ctrl: ["-F", "-Alt", "+Ctrl", "+C", "-C", "-F", "-Ctrl", "+G", "-G", "looked: Ctrl up, Alt up", "+Alt", "-Alt"]
  89.39  PASS no key stuck after that key: the game thinks [], Windows says []
  89.39    app: window kept up by: rig, dock
  89.39    app: rig did areas on: open=false active=false pinned=false hidden=false
  90.24    app: rig alt true
  90.53    app: hotkey Alt + F
  90.53    app: rig alt false
  90.81    app: item key Alt + F: left Alt was let go and pressed again, right Alt was up, the clipboard didn't change
  90.81    app: no item text for woke-loot-filter
  90.81    app: a note was shown
  90.81    app: note: The game gave no item text for what is under the mouse.
  91.72  FAIL the overlay stays on screen all through Alt + F: away 42 times
  91.72    app: window kept up by: dock
  91.72    app: rig did areas off: open=false active=false pinned=false hidden=false
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- item-keys: That the tool then opens with the item.
- item-keys-late: When the real game looks at them.
- menu-on-empty-screen: The menus of the other windows: the tests of crates/ui and crates/panel.

## By hand, never by this script (37)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game, checkboxes-and-switches, age-of-prices-in-market, count-bubbles-on-the-toolbar, gold-outline-under-the-mouse, price-check-colours, settings-as-the-game-s-options, own-colours-in-settings, loot-filter-s-tabs-and-loading, when-and-where-tooltips-show, click-beside-an-open-menu, wheel-and-arrows-on-number-boxes, sweep-over-mods, menus-and-dropdowns-by-keyboard, selecting-text, cut-off-names, editing-in-text-boxes, keys-that-scroll, waiting-and-old-listings
