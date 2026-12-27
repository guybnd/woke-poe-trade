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

## Different from today's app, on purpose

- **PoE 2, while the tabs aren't there yet.** The window says "Reading what your
  tabs had…", "Couldn't read what your tabs had. Trying again…" or "Waiting for
  poe.ninja prices…", over the total it had last. The items are let go of while
  nothing looks, so there is such a moment at each opening; without words it
  would look like an empty stash.
- **PoE 2 looks and works as PoE 1.** Today its Net worth is a small page of its
  own. Here both games draw from the same parts: PoE 2's syncs are kept as PoE
  1's reads are (`net-worth-poe2/`), so it has the chart's ranges, what came
  and went with each sync, the hours, sessions and a number at the icon.
- **PoE 2's first read.** The window, the icon's card and Settings offer it, and
  say why nothing came (`poe2::Start`). You pick the tabs before any counts.
  The bars of the trade site's limit come with the first tab that was read, or
  when a read waits for them; today they are there as soon as you have a league.
- **One line at the foot.** What the list is made of, the keys, the trade site's
  limit and how old it is share one line; today they are four. With less room
  the bars get shorter, then the keys go, then the bars, then words that stand
  under the mouse too (`parts::Foot::ways`).
- **PoE 2's runs.** Today it has none. One goes from a sync to a sync. What is
  priced is in the tabs and counted there, so nothing is asked about listings,
  and a sale counts as of the last sync: until then its item still does. Stop
  syncs once more; when the trade site can't be asked yet, the run ends with the
  last sync, or goes on when there was none since its start.
- **PoE 2, the search box and the tab labels under Changed and Falling.** Today
  PoE 2's list ignores both while one of those chips is on: you type and nothing
  happens. Here they narrow the list, as they do in PoE 1, today and here.
- **A run's Faustus rows.** Today a stack of three reads "3 × 3 × Chaos Orb":
  the row puts the number before a name that has it already. Here it's said
  once. The sums are the same.
- **"Turn off Net worth" isn't in its icon's menu.** Today the line is there and
  does nothing: it says "Net worth turned off" and adds `net-worth` to
  `woke.off`, but the module is `optIn` (`net-worth/enable.ts`), and
  `isModuleOn` says yes to those before it looks at that list. Its real switch
  is the stash reader's in Settings, which also signs you out, so an Undo
  couldn't bring everything back.

Known, and left so: a read is saved in several files, one after the other (what
came in, the chart, the history, then what the next read is compared with). An
app that dies right between the last two sets its next read against the older
one, so what the read before it gained shows in both. The files are today's, so
there's no one file to save it all in.

Checks: `cargo test -p woke-net-worth`. The goldens, from `renderer/`:
`node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/net-worth/net-worth.config.mts`.
Pictures: `cargo run -p woke-net-worth --example net_worth_window -- <folder> [poe1|poe2]`.
