# The native app

The app players have: Rust, drawn with gpui, Windows only, PoE 1 and PoE 2. Features join `native-release-prep`, a release is built from a `native-release` branch cut from that, and master gets it once per release. Nothing is released without Guy. How a change is made, checked and merged: "How a feature is made here" in the root `CLAUDE.md`. How a tool is built: [SHARED.md](SHARED.md).

## Find the file

Every file says on its first line what it holds. So look there first, before you search the code:

```
grep -rm1 '^//!' crates/panel/src          # what each file of a module is for
grep -rm1 '^//!' crates/*/src | grep -i 'chat line'
```

A tool is one module: `src/feature.rs` (what it knows and does, no drawing), `src/ui/` (its window). `crates/app/src/features.rs` starts them all.

| What the player sees | Module | Its name in settings |
|---|---|---|
| Price check: the rules, which filters, the trade request | `price` | |
| Price check: the window | `panel` | `price-check` |
| Price check: listings, leagues, poe.ninja prices, rate limits | `net`, `allowance` | |
| Reading a copied item | `core` | |
| Loot filter: the written file / its window | `loot` / `filter-ui` | `woke-loot-filter` |
| Toolbar, its menus and cards, icons over the game | `dock` | |
| Settings, first setup, All tools | `settings-window` (window), `options` (what a tool's page is made of), `settings` (the file), `choices` | `settings` |
| Ctrl + Space search | `search` (finds), `search-box` (window), `search-rows` (what tools offer it) | `woke-search` |
| Atlas strategies | `atlas` | `woke-atlas-strategies` |
| Boss runs | `boss-runs` | `woke-boss-runs` |
| Builds | `builds`, `pob` (reads Path of Building) | `woke-pob-builds` |
| What is left to take, on the game's own tree | `on-tree` | |
| Campaign guide, run timer, lab | `campaign` | `woke-campaign`, `woke-run-timer`, `woke-lab` |
| Challenges | `challenges` | `woke-challenges` |
| Craft, Lab gems | `craft` | `woke-craft`, `woke-lab-gems` |
| Item info | `item-info` | `item-check` |
| Jewel searcher, Watcher's Eye | `jewels` | `woke-megalo`, `woke-watchers-eye` |
| Map mods and its check | `map-mods` | `woke-map-mods`, `woke-map-check` |
| Market, flips, dust, stacked decks | `market` | `woke-market-tracker`, `woke-scarab-flip`, `woke-disenchant`, `woke-stacked-decks` |
| League mechanics | `mechanics` | `woke-mechanics` |
| Net worth | `net-worth` | `woke-net-worth` |
| Essence, Soul core, Wickerman and Runeshape scans | `screen` (reads the picture), `reads` (windows), `over` (marks on the game) | `woke-essence-scan`, `woke-soul-cores`, `woke-wickerman`, `woke-runeshape-scan` |
| Regex library | `regex-library` | `woke-regex-library` |
| Scrying | `scrying` | `woke-scrying` |
| Sessions | `sessions` | `woke-session-analytics` |
| Trades / Trade searches | `trades` / `searches` | `woke-trade` / `woke-trade-searches` |
| Updates and the installer | `install`, `setup` (what comes over from the old app) | |

| Shared by all | Module |
|---|---|
| Buttons, fields, rows, tooltips, colours | `ui` |
| The frame every tool's window stands in | `window` |
| What a tool is: its thread, files, hotkeys, prices; notes with Undo | `feature` |
| Saved lists in folders | `tree` |
| Whole-file writes, times, small texts | `base`, `clock` |
| Hotkeys, focus, finding the game (all Windows calls) | `app/src/platform.rs` and a file for each part in `platform/`, rules in `desktop` |
| What a hotkey does to the game (chat, stash search, copy) | `app/src/game_actions.rs` |
| The window over the game, and what opens on it | `app/src/overlay.rs` and `app/src/overlay/` |
| The one pathofexile.com login; sites in a window | `signin`; `web` |

Smaller ones: `play` (what the game's log says), `live` (new league data without a new version), `background` (work with no window), `capture` (a picture of the game), `home` and `prefs-lock` (whose files, one writer at a time), `look` and `pictures` (seeing a window without the app), `made-up` (the test build's own PC), `pages` and `tab` (the old web page, and "Open in Browser").

## Where a usual change goes

| Change | Files |
|---|---|
| A chip or number row on a price check | `price/src/filters/item_filters.rs` (chips) or `stat_filters.rs` (mods); what starts ticked: `tweaks.rs`; what is sent: `price/src/trade/request.rs` |
| A column or a row of the listings | `net/src/table/columns.rs`, `rows.rs`; drawn in `panel/src/listings/drawn.rs`, its words in `listing_words.rs` |
| The search box of maps and waystones | `price/src/maps/`, drawn in `panel/src/map_board.rs`, `map_strip.rs` |
| A setting of a tool | `options.rs` in the tool's own module (how: `options/src/lib.rs`), drawn by `settings-window/src/ui/rows.rs` |
| An icon over the game | `dock/src/play/tools/`, one file each |

## The papers here

| File | For |
|---|---|
| [SHARED.md](SHARED.md) | How a tool is built. Read it before a new one |
| `FEATURES-price-check.md`, `FEATURES-loot-filter.md` | Every rule of the two, line by line. Far too long to read whole: search them |
| [GAPS.md](GAPS.md), [WINDOWS-LIST.md](WINDOWS-LIST.md) | What was missing in December, and what is proven on real Windows |
| [PAGE-NEEDS.md](PAGE-NEEDS.md) | Written by a test, not by hand |
| [old/](old) | How the app came to be, 24 December 2026. **Not how it is now** |

## Building

The steps and limits: "How a feature is made here" in `CLAUDE.md`. In Git Bash, from `spike/native`, after `source env.sh`, in the background.

| When | Command |
|---|---|
| A new worktree on the laptop | nothing to copy or build first: `check.mjs` and `join.mjs` go to the devbox by themselves |
| What the live preview can't show | `node tools/turn.mjs cargo build --profile fast -p woke-app --bin woke-app` |
| For Guy to try it while playing | `node tools/dev.mjs "What is new"` on the laptop, `--from <folder>` for a workspace on the devbox: it waits on the dock of their dev copy, and one press there restarts into it. Nothing to install |
| While writing | the one test: `node tools/turn.mjs cargo test --profile quick -p woke-panel <name>` |
| A release, or measuring speed | `node tools/turn.mjs cargo build --release -p woke-app --bin woke-app` |

- `turn.mjs` lets one build run at a time, first come, first served.
  - On the laptop `cargo` itself takes a turn, in every worktree and script, once `node tools/line/install.mjs status` says On. Just call `cargo`, in the background; `turn.mjs` before it does no harm. `cargo.exe` refuses to build without a turn. What compiles nothing (`metadata`, `tree`, `fmt`, `--version`) goes straight through, and `cargo run` gives the turn back before the program starts (not with `turn.mjs` before it: then the program holds the turn while it is open). On and off: `tools/line/install.mjs`, also in `C:\GitHub\woke\tools\line\cargo`; `off` always works, without a turn too. Everybody then uses the `turn.mjs` in `C:\GitHub\woke\tools\line`: after a change to it, run `on` again.
  - Don't wait for a moment without `cargo.exe` in a script: with others in the line it may never come. Call `cargo`, and it waits for its turn.
  - `--release-first` goes before everything that waits. Only for the one who makes the release, and for what it waits for.
  - If builds stop working because of it: `node C:/GitHub/woke/tools/line/cargo/install.mjs off` makes `cargo` itself again at any time, also with the line stuck. Tell Guy when you do.
  - A short build goes before a long one that came up to ten minutes earlier. A release build, `affected.mjs`, `warm.mjs`, `make.sh`, and `cargo test` for more than two modules or with none named count as long; `--long` or `--short` before the command says it yourself.
  - While Path of Exile is open it waits and keeps its place. `--no-wait` ends with exit code 3 instead.
  - It stops a command (exit code 124) after 30 minutes, a long one after 60, and one that does nothing at all for 5: a test that hangs would hold up everybody. `--minutes <n>` for one that needs more, such as a first release build while the PC is busy.
- A worktree you're done with: delete its `spike/native/target`. It is only compiled output, 2 to 40 GB of it. Not the worktree `native-spike`: `env.sh` takes the shaders from its `out` folder.
- `affected.mjs` picks the tests by what changed: the changed modules, those that show their results, and a compile check of the rest that uses them. It names the on-screen parts too: play one only if nothing else can show your change. A new module or a new part file goes in its `SHOWS` and `PARTS`. It counts the commits that no other pushed branch has. If another one has them all, it says so: give it `--base <commit>`.
- The `fast` profile is in `target/fast`. After a small price check edit it took 26 s on the laptop, a release build 7 minutes. Its speed says nothing about the release's.
- In a new worktree nothing is compiled, and until its tests were built there the checks run on the devbox, where everything is. Its first build on the laptop itself starts from nothing.
- `warm.mjs from <worktree>` takes over what another worktree built for tests and the preview (`quick`, not `fast`), once `warm.mjs save` was run there. Nothing is saved now, `native-warm` included, and nobody needs it for the checks. To save it there (nobody works in it):

      git -C /c/GitHub/woke/wt/native-warm fetch origin
      git -C /c/GitHub/woke/wt/native-warm checkout --detach origin/native-release-prep
      cd /c/GitHub/woke/wt/native-warm/spike/native && source env.sh && node tools/turn.mjs node tools/warm.mjs save

- A build script or `include_bytes!` must not use a full path inside the worktree (`OUT_DIR`, `CARGO_MANIFEST_DIR`): every module that uses it is then built again in each new worktree, or worse, watches the wrong one's files.
- The toolchain on the laptop sits in `C:\GitHub\woke\tools`; no admin and no Windows SDK needed.
- The app keeps its own data folder and never touches the old app's settings.
