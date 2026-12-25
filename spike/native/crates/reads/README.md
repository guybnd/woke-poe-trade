# What the on-screen reads found

The windows and icons of Essence scan and Wickerman and Soul cores (PoE 1) and Expedition
Solver (PoE 2). Reading the screen is `crates/screen`, the marks over the game and the rules
that rate a read are `crates/over`: nothing here rates a monolith or a rune itself.

- `essence.rs`: the monoliths read, rated by `woke_over::rules::essence` with the prices the
  marks count with, and rated again when prices or the flagged essences change. Starts and
  stops by its key, and by itself in maps when that's on.
- `solver.rs`: Read once and Watch, the runes carried, and the runes without a name.
- `ui/bar.rs`: the carried runes in a row over the game, in the map they were taken in (`solver.rs` keeps it as `carriedIn`). crates/app/src/overlay/carried.rs connects it: clicks stay the game's, the mouse is told of by hit areas that take nothing.
- `soul_cores.rs`: what a random support is worth on each skill gem. poe.ninja is asked only
  while its window is open, at most hourly.
- `wickerman.rs`: which Viscera the zone you're in drops. The table is
  `woke_net::prices::special`, which Campaign and the search use too.
- `ui/`: the four windows, and `dock.rs` with the three icons and their cards.

The box to set the scan area is `crates/over/src/area.rs`: it lies over the game like the marks.

Checks: `cargo test -p woke-reads`. `tests/golden.rs` and the first two of `tests/feature.rs`
hold it against what today's app makes of the same tables and of every saved screenshot. The
goldens, from `renderer/`:
`node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/reads/reads.config.mts`

On Linux: `cargo run -p woke-reads --example reads_window <out>` works the windows as a player
does and leaves pictures; `--example key_to_answer` times the key to the drawn answer with the
real reader. Today's app is timed by `goldens/reads/key-to-answer.spec.ts`. On Windows:
`node tools/test/run.mjs --only scan-results-essence` and the others of `parts/scan-results.mjs`.

Switched on from anywhere (Setup, an import, All tools), Essence scan and the Expedition Solver get their entry with their keys from `Settings::add_scans` (crates/settings/src/scans.rs), which the app calls each time the settings change. No page has to run for it.
