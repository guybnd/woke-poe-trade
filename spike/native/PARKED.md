# Parked, 24 December 2026

Order of work: the next release, then the big cut, then this, if the speed is worth it. Nothing here merges to master as it is, and nothing has shipped.

## The question it answers

Is a native Windows app (Rust, no Electron, no browser engine for these screens) worth it, for the price check and the loot filter first? If yes, the shape is direction C: price check, loot filter, dock and hotkeys native, and the other windows start a browser only when opened.

Proposed rule, not confirmed by Guy: continue if native is clearly faster in both games on a real PC and stays under about 100 MB. Stop if it only saves memory.

## Final numbers, on a real laptop

Run of 24 December: i9-12900H, 2560x1440 at 240 Hz, both games, four starts a setup, 42 checks a start. It stopped just before the end: today's app with its fade has three starts in PoE 2.

| | PoE 1 | PoE 2 |
|---|---|---|
| Half of the checks readable: today, as it ships | 114 ms | 105 ms |
| Today, no fade | 52 ms | 51 ms |
| Today, no fade, graphics card on | 52 ms | 52 ms |
| Native, with its fade | 59 ms | 59 ms |
| Native, no fade | 19 ms | 17 ms |
| Launch to a readable check: today / native | 2.5 / 0.3 s | 2.7 / 0.3 s |
| Private memory after the checks: today / native | 286 / 91 MB | 286 / 80 MB |

- The times compare the setups. The real time from key press to screen is longer by a delay that wasn't measured.
- Today's app here is `9d793972`, with the same `one-piece.ts` as 1.330.47.
- "No fade" for today's app is its reduced motion setting, which also skips the wait that shows the window in one piece.
- Today's app looks at the clipboard every 24 ms (`HostClipboard.ts`); native is told of a change. Estimated at 10 to 16 ms of the 34 ms left between them.
- Native has only the price check, filter and hotkeys, so its memory is not a forecast for a finished app. One browser window (WebView2) adds about 87 MB, measured on GitHub's machine.
- Not measured: a real game running, the rare slow check, a new item's first check on its own, live trade searches.

**Recommendation: stop.** Dropping today's fade gets most of the speed. By the unconfirmed rule above native passes; the reason to stop is that the fade was most of the gap and shared logic would live in two languages. Guy's pick is on the page: https://claude.ai/artifact/Ds2WRZuRKDpFDaiecUsTqR

## What works

- **Price check**, both games: item reading, trade searches, filters, presets, listings, bulk exchange, related items, map strips, chips, poe.ninja prices, item tooltips. Compared with today's TypeScript answers on real items ("goldens").
- **Loot filter writer**: 21 of 21 test filters equal today's file for a fresh profile, in both games.
- **Loot filter window**: all pages and the Alt+F card compile and are drawn in both games, 98 unit tests pass.

Never tried by hand over a game: clicking, dragging, pinning, hovering, saved places, sign-in, travel, and a normal trade search over the new cookies and redirects. Try those first.

## Branches

Everything is pushed. `native-spike` is the main one.

`native-spike` holds everything, all filter pages included, and builds. `native-spike-speed` is the same, running only the comparison. The others are already merged into it.

Not run since the last merges: the worth and item text tests (`cargo test -p woke-net --lib pob`) and the drawn pictures of the price check. Push with `[run]` to run them.

## Build and test

- On GitHub: push to a `native-spike*` branch with `[run]` in the newest commit's message; without it nothing runs. `.github/workflows/native-spike.yml` compiles, tests, draws pictures and presses real keys. A new branch with no new commit starts nothing.
- On Windows: `source env.sh` in Git Bash, then `cargo build --release -p woke-app`. The paths in it are the laptop's: `C:\GitHub\woke\tools`. Rust 1.100.1 `x86_64-pc-windows-gnullvm` with llvm-mingw, no admin needed. One build at a time, and none while PoE is open.
- Tests: `cargo test -p woke-core -p woke-price -p woke-net -p woke-panel`. The goldens they read are written by the scripts in `goldens/`.

## The comparison on a real PC

The `compare` job packs everything into the artifact `kit` (kept for 90 days; push to `native-spike-speed` for a new one). It needs PoE closed, the screen unlocked, the PC plugged in and nobody using it. It takes over the screen, keyboard, mouse and clipboard; Alt+Tab ends it. It keeps its own data folders.

```
node run.mjs today\<app>.exe native\woke-app.exe native\press.exe items out 3 3
```

The short run is `2 1 today,native` in place of `3 3`, with `COMPARE_REST=8000`. `COMPARE_SWEEP=42` takes one picture a press and finds when half of the checks are readable: the final numbers used it. The answer is in `out\table.md`.

## What changed in today's app since

The spike matches master at `9d793972` (PR 1855, 23 December).

```
git log --oneline 9d793972..origin/master -- renderer/src/parser renderer/src/web/price-check renderer/src/web/woke/price-insight renderer/src/web/woke/loot-filter
```

1. Merge master into `native-spike` (only `spike/` and one workflow file are ours, so it should not conflict).
2. Rerun the scripts in `goldens/` and the Rust tests. What fails is what changed in reading, searches, prices and the written filter.
3. Screens, clicks and wording are not covered by goldens: read the log above for those, and drop from `FEATURES-*.md` whatever the cut removed.

## What the big cut takes out

Ticket WOKEPOET-1148. The full list is `/home/guy/work/shrink-app-picks.md` on the devbox; this is a short version passed on by another thread, not checked against that file. Don't port, finish or fix these natively, and take out what is already here.

- **Price check, whole:** harvest swap, unique premiums, price prediction (check first whether By value and the share tags go with it), the Rows layout, Classic results.
- **Price check, smaller:** the bulk table (no bulk verdict, insight or ladder), the instant poe.ninja card, stat actions, removing a mod, pseudo split.
- **Loot filter, whole:** the Rules and Prices tabs with the rule files and rule list, the cluster price band, stack scale, the add item field, the number line, the example item, the safety net control.
- **Loot filter, in part:** gear, presets, ladder, navigation, names, economy, groups, the store. Later: one Alt+F card, one style editor, no single-change list in History, no choice of parts in share codes.
- **Elsewhere:** the Hybrid, PoE-native, Modern and Classic themes. Whether that touches the default look is still being checked.

Much of the filter window may therefore not be worth finishing: compare its pages with the list first.

## Known gaps in the price check

- Not built: the item pickers and Mageblood lookup (PC-0816 to 0841, 1300 to 1326), the listed price bar (PC-1391 to 1397), the build fit chip (PC-1041), the tier table on hover (PC-1236 to 1241), warrant gem tooltips (PC-1229, 1230), the look menu's Filters and Size, the Rows layout's fold headings.
- Keep only's hint is cut off at the window's right edge: `panel/src/listings.rs`, needs to wrap.
- PoE 2's "18%" chip shows no icon in offline pictures. Open: it may only be the missing picture.
- Long names cut at a different width than today's.
- The bulk table's online menu opens on click, not on hover.

## Found in today's app on the way

Most come from reading the code and were not reproduced. Worth a look before or during the cut.

**Price check**
- Normal Blighted and Blight-ravaged maps can't be price checked when their text names no area (`create-item-filters.ts:181` throws). Seen when running today's code.
- PoE 2 elemental damage mods get Harvest swap and Flip with PoE 1 prices.
- The PoE 2 search silently drops filters it doesn't know.
- Grouping a seller's listings shows NaN when one has no stack size. Seen when running today's code.
- The first grouping folds a seller's last two rows even at different prices.
- The trade cache key has no game in it.
- Nothing fills `measuredDrivers` (`price-insight/check-state.ts:23`), so "measured with trade searches" never shows.
- PoE 2 rares keep an empty 40 px on each ticked row for a tag that never comes (`ModWorthTag.vue:3`).
- The map strip doesn't show on a fresh profile until Map mods has been used once.

**Loot filter**
- PoE 2 own rules using Waystone tier, Twice corrupted, Enchanted or Explicit mod are left out of the written filter: `compose.ts:272` checks them against PoE 1's list. Rechecked on master, 24 December.
- A fresh profile starts with "extra socket" pinned, so "Defaults" shows with nothing changed, (`WeightsTab.vue:674` counts any pin as a change). Rechecked on master, 24 December.
- PoE 2: the movement speed boots toggle writes nothing.
- Hand edits to the written filter are overwritten without a warning.
- Moving a special map's only base out of its tier can leave an empty `BaseType ==`.
