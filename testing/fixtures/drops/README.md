# The drop corpus (PoE 1)

Real PoE 1 drops, each with the step our own loot filter should put it on
(WOKEPOET-859, Guy's pick A on the NeverSink gap page). The unit test
`renderer/test/woke/filter-drop-corpus.test.ts` runs on every pull request:
the real filter store builds what a fresh profile gets (our own filter,
Regular, Loot and Equipment on, the safety net on), saves it, and every drop
goes through the saved file. A drop on another step fails the test by name.

- `poe1-drops.json`: one drop per line. `item` is an item as the stash or
  trade API gave it (Guy's Covens stash, his Covens trade sales, his Standard
  stash), trimmed to what a filter sees; `text` is a Ctrl+C fixture from
  `testing/fixtures/items`. `stack` is how it lies on the ground (stackables
  one at a time). `expect` is its step: Hidden, Small, Normal, Decent, Big or
  Tink. `why` says why, where the price alone doesn't, and marks the open
  questions.
- `poe1-prices.json`: the prices, frozen: the app's Covens poe.ninja snapshot
  of 2026-12-01 and poe.ninja's cluster jewel page the same day.

How a stash item becomes what the filter sees is in
`renderer/test/helpers/drop-corpus.ts` (`dropFacts`): gear, jewels and
uniques lie unidentified, maps, gems and stackables as they are, every drop
in a T16 map (area level 83).

## When the test fails

Either the filter broke, or the change moves steps on purpose. Then:

```
cd renderer
WOKE_DROPS_ACCEPT=1 npx vitest run test/woke/filter-drop-corpus.test.ts
```

writes the steps the filter gives now into `poe1-drops.json`. Read the diff:
each moved line is a drop that now looks different in game, and the PR says
why. `WOKE_DROPS_OUT=<file>.json` writes every drop's step and rule for
review, the saved filter beside it, and the Loot tab's rows with the pile
size each step starts at.

## Strictness levels

`poe1-levels.json` labels every corpus drop (at area level 83) and a
campaign set (`renderer/test/helpers/campaign-drops.ts`: what a new player
sees from Act 1 into yellow maps, at seven area levels) with the strictest
level it should show at: 0 Soft .. 6 Uber plus, -1 never. Soft through
Strict are for the campaign into yellow maps, Very strict for red maps,
Uber and Uber plus for the high end. `now` marks an open question: where the
filter shows it today, when that isn't `show` yet (`why` says what's
wanted). `renderer/test/woke/filter-strictness-corpus.test.ts` builds a fresh
profile at each level and checks each shows exactly what's labelled for it,
and fewer than the level before. `ns` is NeverSink's own filter's strictest
level for the item (NeverSink's newest release, gzipped in `testing/fixtures/filters/neversink-latest`,
its prices baked in): a yardstick written by GEN and ACCEPT, never checked.

```
cd renderer
WOKE_LEVELS_ACCEPT=1 npx vitest run test/woke/filter-strictness-corpus.test.ts
```

writes what the filter does now into `show`, for a change that moves items
on purpose. `WOKE_LEVELS_GEN=1` rebuilds the file from the corpus and the
campaign set with the recommended labels (`recommend` in campaign-drops.ts).

## A new league

`node scripts/gen-drop-corpus.mjs [league]` reads the app's own stash and
sale reads and its newest price snapshot on Guy's PC, and writes both files
afresh (every drop at Hidden). Then run with `WOKE_DROPS_ACCEPT=1`, check the
steps by hand (prices against steps, Loot tab rows against the game's
rules), and commit.
