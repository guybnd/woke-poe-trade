# Performance checks

By hand only since 27 December 2026: they measure the old overlay, which the
native app replaced, so GitHub no longer runs them.

`perf.spec.ts` runs the toolkit with **every module on** against the fake game
(see ../README.md) and measures:

| Area | What | Kind |
| --- | --- | --- |
| Bundle | JS loaded at startup, all JS | size |
| Startup | bundle evaluated, app on screen, page load → hotkeys registered | time |
| In a map (mouse still, then moving at 125 Hz) | timer callbacks, animation frames, messages between app and overlay, layouts, style recalcs, overlay main-thread time | count (time for CPU) |
| Opening the overlay (Shift+Space) | main-thread work, style + layout | time |
| Price check | item text → panel drawn (median of 5) | time |
| Dragging a window (price check, 150 mouse moves) | layouts, messages between app and overlay (a drag only shifts the window; its spot is saved on release), main-thread time | count (time for CPU) |
| Memory | OCR workers loaded before any scan, overlay JS heap after GC, DOM nodes, event listeners | count / size |

Counts and sizes are the same on any machine, so going over `budgets.json`
fails the run. Times depend on the machine, so their budgets are loose (3x)
and going over is a warning on the PR, not a failure.

```sh
cd renderer && npx vite build
cd ../testing && npm run test:perf
```

Results: `perf-results/perf.md` (the table, also in the GitHub job summary)
and `perf-results/perf.json` (plus details: startup marks, timings, which
intervals ticked, DOM elements per widget).

## Price check, key press to finished

`price-check-open.spec.ts` times the check a player sees: from the hotkey to the
last row, roll bar, tile, chip, side card and picture drawn, the fade-in over.
Guy's limit is 150 ms (23 Dec), in both games, for the first check after launch
too. The trade site never answers in it: its reply isn't part of the measure.

It runs a few heavy items and warns when their median is over the limit
(200 ms on CI's shared machines). `perf-results/price-check-<game>.json`
lists what changed last for each check, which finds what to blame. Time it on a
quiet machine: a busy one adds 50 ms and more.

| Setting | What |
| --- | --- |
| `WOKE_PC_ITEMS` | fixtures, comma separated; `all` for every one |
| `WOKE_PC_GAME` | `poe1` or `poe2` only |
| `WOKE_PC_ROUNDS` | times through the list (2) |
| `WOKE_PC_FRESH=1` | each check is the first after a launch |

`e2e/price-check-ready.spec.ts` holds what keeps it quick, the same on any machine:
no code left to load on the first check, and no set wait before the fade.

## Over budget?

- **A new timer or message while playing** (`map.*.wakeups`, `messages`):
  something now ticks or talks while you play. Tick only while the thing is
  on screen (`useVisibleClock`, `tickWhile`) or react to an event instead.
  `perf.json` → `details["map.still"].intervalsByDelay` shows the interval's
  delay, which usually finds it.
- **An OCR worker before any scan**: something loads tesseract
  (about 100 MB) at startup. Load it on first use.
- **All JS** (`bundle.allJs`): a fixed target (7000 KB, trimmed from 7500 on 2026-12-23 when eight packages left; before that Guy raised it from 5120 on 2026-11-28, from 5600 on 2026-11-30, from 7000 on 2026-12-17, when master sat at 7000.5, and from 7100 on 2026-12-20, when master sat at 7104.8 with the polish passes waiting; the headroom for PoE 2's lazy chunks, which PoE 1 never loads). Don't raise it per
  feature. Startup JS (`bundle.startupJs`) is the one that costs RAM: keep it strict (1850 KB; Guy raised it from 1650 on 2026-12-16, when master sat at 1650.7).
- **Heap and DOM nodes**: expected to grow a little with features. The heap
  budget is 30 MB (Guy raised it from 25 on 2026-12-13: the heap sat at 25 MB
  on every run, so normal growth failed master). It is there to catch a sudden
  jump (a leak, a data file loaded by accident), not to hold the overlay small.
  When the growth is intended, refresh the budgets and commit them:

```sh
WOKE_PERF_UPDATE=1 npm run test:perf   # rewrites perf/budgets.json (+15%, times 3x; All JS stays at 7000)
```
