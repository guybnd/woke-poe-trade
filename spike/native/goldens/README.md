# Goldens

What today's app answers, written down for the tests. Only as many cases as it takes to have every kind of thing in them: after making those of `craft`, `price`, `market`, `trades`, `sessions`, `net-worth` or `searches` again, run `node goldens/thin.mjs` (from `spike/native`; a name such as `price/price-poe1` for one file), which leaves out the rest. A new kind of case needs a rule there only if its keys don't tell it apart.

## The parser

Today's TypeScript parser's answer for every item text of the fixtures and of the renderer's tests. `crates/core/tests/goldens.rs` compares the Rust reader with them.

- `parser-poe1.ndjson.gz`, `parser-poe2.ndjson.gz`: first line, the game data's records; then one item per line, `{"$": n}` standing for record n.
- Make them again after a change to the parser, the data or a fixture. From `renderer/`, with Node 22:
  `node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/parser.config.mts`
- `embedded-items.json`: item texts written inside the renderer's tests. `capture.mjs` says how to record them again.
- `client-strings.mjs`: turns both games' `client_strings.js` into `crates/core/src/data/client_strings_gen.rs`. Run it after they change.
- A larger check, not committed: set `WOKE_EXTRA` to a file of `[game, text]` lines, make the goldens, then run `cargo test -p woke-core` with it still set. Both games read every text.
- `pasted-poe1.ndjson.gz`, `pasted-poe2.ndjson.gz`: what those items become when pasted from outside the game (`pasted.ts`), `[text, made]`, 0 for the same text. Same command; read by `crates/pob/tests/all/pasted.rs`.
- `craft/`: today's Craft and Lab gems on every item of the fixtures: the item, each currency's odds and outcomes, a run of crafts, anoints, gem sums. From `renderer/`, one command per game (`-t "PoE 1"`, `-t "PoE 2"`, `-t lab-gems`): `node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/craft/craft.config.mts`. They were made with this branch's `renderer/src/web/woke/craft`, which has two sums put right that master doesn't have yet: a base's own mod room (Cogwork Ring, Dusk Ring), and a rune's room after a change of base. Made from a master without them, those items differ. Compared by `cargo test --release -p woke-craft --test all golden`; `WOKE_CRAFT_FULL=<folder>` for both writes the whole answers, to see where one differs.
- `jewels/`: today's Jewel searcher (all its tabs, seed scans included) and Watcher's Eye finder: the lists, scores, trade searches and item texts. From `renderer/`, one command per game (`-t "PoE 1"`, `-t "PoE 2"`, `-t eye`): `node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/jewels/jewels.config.mts`. Compared by `cargo test --release -p woke-jewels`; `WOKE_JEWELS_FULL=<folder>` for both writes the seeds' whole answers. Times of each step: `jewels_window <folder> speed` against `testing/perf/jewels-speed.spec.ts`.

Speed and memory: `cargo run --release -p woke-core --example bench`.
