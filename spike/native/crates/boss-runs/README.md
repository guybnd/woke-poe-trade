# Boss runs

What a boss gives against what it costs, for PoE 1 and PoE 2. Ported from
`renderer/src/web/woke/boss-runs`.

- `data/`: PoE 1's bosses, their entries and drops. Written from today's tables by
  `goldens/boss-runs` for as long as today's app has them. PoE 2's, with the
  chances players counted, are `../net/data/poe2-bosses.json` (`woke_net::boss2`),
  which the price check and the search read too; uniques nobody counted come
  from the game data (`data/poe2/uniques.json`).
- `prices.rs`: what a name costs. PoE 1 reads the book's rows once, at the
  price the windows count (`woke_net::prices::market`).
- `calc.rs`, `luck.rs`, `notes.rs`, `times.rs`: the numbers and words.
- `nightmare.rs`: the five Tier 17 maps as bosses, and the strip the price
  check shows on a Nightmare Map. Both use `calc.rs`.
- `prefs.rs`: what the player set and logged, in the tool's own settings as
  today's app keeps them. `change` touches only the key it means.
- `feature.rs`: which boss you stand before, and the numbers, worked out only
  while the window is open or you're in an arena.

Checks: `cargo test -p woke-boss-runs`. The goldens, from `renderer/`:
`node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/boss-runs/boss-runs.config.mts`
