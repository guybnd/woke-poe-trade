# Sessions

Play sessions, maps and deaths, recorded from the game's log with no window
open, and what the window counts from them. Built as `SHARED.md` says.

- `feature.rs`: the part that runs. Reads the files, follows the log, saves.
- `recorder.rs`: what a line of the log comes to: a session, map or death.
  `night.rs`, `maps.rs`, `deaths.rs` hold the three and how each list is kept.
- `modlist.rs`: a map's mods, from a copied map or the game's list on screen.
- `after.rs`: the summary after a map; `ui/after.rs` draws it over the game.
- `glance.rs`: the bar while you're in a map, its settings and when it shows; `ui/glance.rs` draws it.
- `history.rs`, `sales.rs`, `spend.rs`, `rates.rs`, `totals.rs`: the window's numbers.
- `crates/play`: what the log says of areas, runs and time, for other tools too.

## Files

Today's, with the same names and shapes (PoE 2: `-poe2` after the folder). What
this version doesn't know in a record stays in it.

| File | What |
|---|---|
| `woke-docs/session-story/nights` | the last 20 sessions |
| `woke-docs/session-story/tonight` | the one going on |
| `woke-docs/session-story/recent-maps` | the last 20 maps, without vaults |
| `woke-docs/map-history/<day>` | every map, on the day of its first visit |
| `woke-death-recap/deaths.json` | deaths, and maps with known mods |

## Other than today's app

- The log is read back to where it stopped, up to 14 days, instead of the last
  256 KB: a long evening with the app closed is counted whole.
- The map you're in when the app closes isn't cut there. It's read again.
- The Strategies tab is retired and wasn't ported.

## Checked against today's app

`goldens/sessions/*.golden.ts` run today's code on the log fixtures and made-up
logs of both games; `tests/` compares. From `renderer/`:

    node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/sessions/sessions.config.mts
