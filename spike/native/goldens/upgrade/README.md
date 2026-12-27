# Old settings, brought up to date

What today's `Config.ts` makes of older, damaged and newer settings files, to hold
`crates/settings/src/upgrade.rs` and `crates/setup/src/store.rs` against. Everything in
them is made up.

- `releases.ndjson.gz`: 380 settings files of all 54 releases (v0.1.0 to v1.330.47), each
  made by that release's own code from its git tag: a new player's, one after setup, and
  some with every tool placed. `releases.sh` makes them again (needs the tags).
- `upgrade-poe1.ndjson.gz`, `upgrade-poe2.ndjson.gz`: 2868 cases a game, each a release's
  file with changes to it (`ops`) and today's answer: used, damaged, older, newer.
  Read by `crates/settings/tests/upgrade.rs`.
- `files-poe1.ndjson.gz`, `files-poe2.ndjson.gz`: 128 cases a game of a whole file and the
  copy beside it, with what is on the disk after today's app read them. Read by
  `crates/setup/tests/all/upgrade.rs`.

Make them again after a change to `Config.ts` or a new release, from `renderer/`:
`node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/upgrade/upgrade.config.mts`

They also write `crates/settings/data/start-poe{1,2}.json`: a new window of each tool, as
the page makes it. The Expedition Solver's own keys here (Watch on Alt + J, the next Remnant
on Alt + X) are put over it in `crates/settings/src/upgrade.rs`.

Where native means to differ, the tests count each kind and fail on anything else: a file
without the price check or item info gets it back and keeps everything else, new windows
get a number also when a damaged one is there, a tool that shares its number with a removed
one stays, and Stacked decks isn't switched off by what the page heard first.
