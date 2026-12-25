# Net worth

What your stash is worth, what came and went, your sales, what is still listed
at Faustus and your runs, for PoE 1 and PoE 2. Ported from
`renderer/src/web/woke/net-worth`; the saved files are today's, unchanged.

- `price.rs`, `guard.rs`, `value.rs`: which price an item counts at (yours, a
  held one when poe.ninja's jumped, else poe.ninja's), and the sums.
- `baseline.rs`, `ledger.rs`, `history.rs`, `rates.rs`, `inflation.rs`,
  `basket.rs`: what changed between reads, the chart, profit per hour, and
  what prices did.
- `sale.rs`, `listed.rs`, `outside.rs`: sales, listings, and a run's part of both.
- `runs.rs`, `open_run.rs`, `run_edits.rs`, `summary.rs`: runs.
- `poe2.rs`: PoE 2's public tabs, which have their own files.
- `feature.rs` and `feature/`: keeps all of it going on its own thread, with
  no window open. Files are read when a window or a read of your stash needs
  them, and let go of a minute after nothing does.
- `ui/`: the window (one file a tab) and `dock.rs`, the icon and its card.
- `offers.rs`: its answers in the Ctrl + Space search. The search box adds them
  with `woke_net_worth::offers::all(&handle)`.

Checks: `cargo test -p woke-net-worth`. The goldens, from `renderer/`:
`node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/net-worth/net-worth.config.mts`.
Pictures: `cargo run -p woke-net-worth --example net_worth_window -- <folder> [poe1|poe2]`.
