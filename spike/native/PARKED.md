# Parked, 24 December 2026

Order of work: the next release, then the big cut, then this, if the speed is worth it. Nothing here merges to master as it is, and nothing has shipped.

## The question it answers

Is a native Windows app (Rust, no Electron, no browser engine for these screens) worth it, for the price check and the loot filter first? If yes, the shape is direction C: price check, loot filter, dock and hotkeys native, and the other windows start a browser only when opened.

Proposed rule, not confirmed by Guy: continue if native is clearly faster in both games on a real PC and stays under about 100 MB. Stop if it only saves memory.

## Numbers so far

All from GitHub's Windows machine, which has no graphics card and draws in software. **The run on a real PC is still open, and it decides.**

| | Native | Today's app |
|---|---|---|
| Private memory after a round of checks (price check only) | about 40 MB | about 230 to 340 MB |
| Start to first check on screen | about 0.2 s | about 1.5 s |
| Key press to last changed pixel, PoE 1: middle / slowest | 126 / 143 ms | 99 / 408 ms |
| Same, PoE 2 | 127 / 145 ms | 178 / 448 ms |
| Same without a fade, PoE 1 | 63 / 95 ms | not measured |
| Same without a fade, PoE 2 | 79 / 95 ms | not measured |

- One run, 8 items in PoE 1 and 6 in PoE 2, normal fades unless it says otherwise. Not a fair test yet: today's app also tried a trade search that native skipped offline. `tools/compare` fixes that.
- Our own work for a check is about 6 ms: reading, building and laying out. The rest is the game's copy and waiting for the screen.
- The loot filter window open: 59 MB in PoE 1, 46 MB in PoE 2, with only the Currency page.
- One browser window (WebView2): about 87 MB in 6 processes, all given back on closing.
- Finished price check, filter, dock and hotkeys: 60 to 100 MB. That is an estimate, not a measurement.

## What works

- **Price check**, both games: item reading, trade searches, filters, presets, listings, bulk exchange, related items, map strips, chips, poe.ninja prices, item tooltips. Compared with today's TypeScript answers on real items ("goldens").
- **Loot filter writer**: 21 of 21 test filters equal today's file for a fresh profile, in both games.
- **Loot filter window**: the frame and the Currency page.

Never tried by hand over a game: clicking, dragging, pinning, hovering, saved places, sign-in, travel, and a normal trade search over the new cookies and redirects. Try those first.

## Branches

Everything is pushed. `native-spike` is the main one.

| Branch | State |
|---|---|
| `native-spike` | Price check, filter writer, filter window base. Builds. The last merge (By value, share tags, item menu, tooltips by name) has not been through its tests |
| `native-spike-speed` | The same, running only the comparison |
| `native-spike-loot-tab` | The other Loot tab pages, both games. `4f7432cd` passed its tests and was drawn. The item card and search after it compile but were never seen. The last commit, `dd58073f`, never compiled |
| `native-spike-loot-gear` | Gear, base ranks, flasks, levelling, Alt+F card, filter chip. Doesn't compile: start at `crates/filter-ui/src/card/score.rs:180` |
| `native-spike-loot-rules` | Your rules, always on, styles, prices, preview, history, share, tour. Holds the two above, merged by hand, except `dd58073f` (a small layout fix in `priced.rs`). Never compiled |

The other `native-spike-*` branches are already in `native-spike`.

To pick the filter up: merge `native-spike` into `native-spike-loot-rules`, push, and fix until `check` passes. Then read the `screens` job and its `loot` pictures.

## Build and test

- On GitHub: push to a `native-spike*` branch with `[run]` in the newest commit's message; without it nothing runs. `.github/workflows/native-spike.yml` compiles, tests, draws pictures and presses real keys. A new branch with no new commit starts nothing.
- On Windows: `source env.sh` in Git Bash, then `cargo build --release -p woke-app`. The paths in it are the laptop's: `C:\GitHub\woke\tools`. Rust 1.100.1 `x86_64-pc-windows-gnullvm` with llvm-mingw, no admin needed. One build at a time, and none while PoE is open.
- Tests: `cargo test -p woke-core -p woke-price -p woke-net -p woke-panel`. The goldens they read are written by the scripts in `goldens/`.

## The comparison on a real PC

The `compare` job packs everything into the artifact `kit` (kept for 90 days; push to `native-spike-speed` for a new one). It needs PoE closed, the screen unlocked, the PC plugged in and nobody using it. It takes over the screen, keyboard, mouse and clipboard; Alt+Tab ends it. It keeps its own data folders.

```
node run.mjs today\<app>.exe native\woke-app.exe native\press.exe items out 3 3
```

The short run is `2 1 today,native` in place of `3 3`, with `COMPARE_REST=8000`. The answer is in `out\table.md`.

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

Much of `native-spike-loot-rules` may therefore not be worth finishing: compare its pages with the list before fixing its compile errors.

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
