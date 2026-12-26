# Native app: status, 24 December 2026

Guy picked: go, and keep today's fade. Work goes on here, on `native-spike`. It never merges to master and nothing has shipped.

The shape is direction C: price check, loot filter, dock and hotkeys native; every other tool is today's own page in one browser window, there only while a tool is open.

## Where it stands

| Part | State |
|---|---|
| Price check | Matches master of 24 December in the recorded comparisons, both games. Real searches on the trade site returned 15 to 20 listings each. |
| Hotkeys, dock | Real key presses on a GitHub Windows machine pass in both games. The filter's stricter and looser keys work; its reload key waits until filters are written to the game's own folder. |
| Loot filter | Merged in, all pages and the Alt+F card. Matches master of 24 December in the recorded comparisons, both games. Still to come: the "Wrong filter in game" and "older version" banners. |
| Other tools | 11 open from the dock. What the rest need is in `WINDOWS.md`. |
| Sign-in | **Not tested.** It needs Guy's own login. |
| A real game client | **Not tested.** Only a stand-in window. |

Dock, still missing: What's new counts and seals, first-run help, prices in the find box, Ctrl + Space search, theme and size in the layout pop-up, "Next time" keys.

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
- The first program to use WebView2 after Windows starts waits for Edge's files to come off the disk: 5, 11, 25 and 50 s on GitHub's fresh machines, 0.3 s for the next program on the same one, with its own new data folder. Not measured after a restart of a real PC. While a tool waits longer than 0.7 s the overlay says "Opening" and its name.
- Native has only the price check, filter and hotkeys, so its memory is not a forecast for a finished app. One browser window (WebView2) adds about 87 MB, measured on GitHub's machine.
- Not measured: a real game running, the rare slow check, a new item's first check on its own, live trade searches.

## What works

- **Price check**, both games: item reading, trade searches, filters, presets, listings, bulk exchange, related items, map strips, chips, poe.ninja prices, item tooltips. Compared with today's TypeScript answers on real items ("goldens").
- **Loot filter writer**: 21 of 21 test filters equal today's file for a fresh profile, in both games.
- **Loot filter, 24 December**: in line with master after the big cut: one Alt+F card, one style editor, whole-filter share codes, extra scores on Base ranks.
- **Loot filter window**: all pages and the Alt+F card compile and are drawn in both games, 98 unit tests pass.

Never tried by hand over a real game: dragging, pinning, saved places, sign-in and travel.

## Branches

Everything is pushed. `native-spike` is the main one.

`native-spike` holds everything, all filter pages included, and builds. `native-spike-speed` is the same, running only the comparison. The others are already merged into it.

## Build and test

- On GitHub: push to a `native-spike*` branch with `[run]` in the newest commit's message; without it nothing runs. `[long]` adds the long session: 300 checks, the dock, the filter and a browser window opened over and over, with memory after each step. A new push ends a long session still going. `.github/workflows/native-spike.yml` compiles, tests, draws pictures and presses real keys. A new branch with no new commit starts nothing. The app's pictures are the artifact `pictures`, up before the run is over; `draws` has all of them at the end. `tools/keep-dates.mjs` makes a run build only what changed since the saved build. After the pictures it runs the tests that `tools/affected.mjs` picks for what the branch changed.
- On Windows: `source env.sh` in Git Bash, then `cargo build --release -p woke-app`. The paths in it are the laptop's: `C:\GitHub\woke\tools`. Rust 1.100.1 `x86_64-pc-windows-gnullvm` with llvm-mingw, no admin needed. One build at a time, and none while PoE is open. For anything but a release or a speed measurement, use the fast build: README.md, "Building and testing without the wait".
- Tests for a change: `node tools/affected.mjs --run`. All of them, for a release: `native-release.yml` runs them on GitHub when something lands on the release branch. The goldens they read are written by the scripts in `goldens/`.

## The comparison on a real PC

The `compare` job packs everything into the artifact `kit` (kept for 90 days; push to `native-spike-speed` for a new one). It needs PoE closed, the screen unlocked, the PC plugged in and nobody using it. It takes over the screen, keyboard, mouse and clipboard; Alt+Tab ends it. It keeps its own data folders.

```
node run.mjs today\<app>.exe native\woke-app.exe native\press.exe items out 3 3
```

The short run is `2 1 today,native` in place of `3 3`, with `COMPARE_REST=8000`. `COMPARE_SWEEP=42` takes one picture a press and finds when half of the checks are readable: the final numbers used it. The answer is in `out\table.md`.

## What changed in today's app since

The spike matches master as merged on 24 December (`git merge-base HEAD origin/master`).

```
git log --oneline $(git merge-base HEAD origin/master)..origin/master -- renderer/src/parser renderer/src/web/price-check renderer/src/web/woke/price-insight renderer/src/web/woke/loot-filter
```

1. Merge master into `native-spike` (only `spike/` and one workflow file are ours, so it should not conflict).
2. Rerun the scripts in `goldens/` and the Rust tests. What fails is what changed in reading, searches, prices and the written filter.
3. Screens, clicks and wording are not covered by goldens: read the log above for those, and drop from `FEATURES-*.md` whatever the cut removed.

## What the big cut takes out

Ticket WOKEPOET-1148. The full list is `/home/guy/work/shrink-app-picks.md` on the devbox; this is a short version passed on by another thread, not checked against that file. Don't port, finish or fix these natively, and take out what is already here.

- **Price check, whole:** harvest swap, unique premiums, price prediction (check first whether By value and the share tags go with it), the Rows layout, Classic results.
- **Price check, smaller:** the bulk table (no bulk verdict, insight or ladder), the instant poe.ninja card, stat actions, removing a mod, pseudo split.
- **Loot filter:** done, nothing of the cut is left in the native one.
- **Elsewhere:** the Hybrid, PoE-native, Modern and Classic themes. Whether that touches the default look is still being checked.

## Known gaps in the price check

- Tooltips and the small extras are all built, for both games: dragging one off to keep, compare or leave over the game, keyword cards kept with Alt + click, a PoE 2 gem's level by the wheel, "You have N", a unique's other versions, cards and conquerors, Viscera effects, keystones, the pulse of an open unticked group, "N waiting", and the small card saying what Watch did. None of it has run on Windows yet: the pinned tooltip over the game (clicks go through until Alt is held) is the part only a real game can prove.
- Not in today's app any more, so not here: the build fit chip, Filters in the look menu, the Rows layout's fold headings.
- PoE 2: a fake price jump that only your own saved prices show is not marked, as in today's app.
- Your own checks from today's app come along and show in the chart: a search is written down in the same order as today's, so it has the same name (`goldens/price/names-*`).
- On purpose not as in today's app (Guy's picks, 25 December 2026): the shorter top (`panel/src/top.rs`): switches that say their own name, no Pseudo / Base item switch (a click on the name steps through the three searches), All / Mods N of M / +N hidden / the roll buttons on the mod box's edge while the mouse is over it, no Mod details, coloured prefix and suffix edges, and the roll buttons in PoE 2 too. By value there is tight on the wanted mods of that kind of gear (`wanted-mods.json`, what a new check ticks), as no list says which PoE 2 mod is worth more; so there are no worth tags, and no By value on jewels and other gear without a list.
- Also Guy's (25 December 2026): a pseudo total of several mods says "Pseudo", underlined, at its left. A click opens it into its mods as unticked rows in their own places (an implicit over the Prefixes), another folds them. Ticking one unticks the total and the other way round, and folding a total whose mods were ticked ticks the total (`price/src/actions/unfold.rs`). An opened mod is sent to the site only once it's ticked. A total of one mod says Pseudo too, with that mod's tier beside it.
- Also Guy's (25 December 2026): pointing at a listing puts the seller's name where its time was, cut to that cell, and "Sold by" with the whole name under the item's tooltip; an unidentified copy and things that are no gear have a tooltip too. "3/3" beside Prefixes or Suffixes is a button that searches for copies with an empty one. An added mod has a right-click menu (remove, leave out, another group) and takes the same clicks as the item's own.
- Not as in today's app until its patch is in (`patches/ticked-line-in-sight.patch`): a ticked line that was hidden stays in the list when the hidden ones are folded, as it is searched.
- Left as they are, side by side in `pictures/price-check-final`: the item level tile stands at the top right, so a cluster jewel's title is cut at another place; "Add a mod" isn't slanted; the lit Pseudo tab is brighter; "By value" has a ≈; the table's headings stand a little to the side while it is empty.
- PoE 2's "18%" chip shows no icon in offline pictures. Open: it may only be the missing picture.
- Long names cut at a different width than today's.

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
