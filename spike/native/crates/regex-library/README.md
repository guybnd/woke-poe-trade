# Regex library

Saved searches for the game's own search box, in folders, each game its own
list. PoE 1 and PoE 2. Ported from `renderer/src/web/woke/regex-library`.

- `data/starters.json`: the searches a new list starts with, the patch and the
  longest search the game takes. Written from today's tables by
  `goldens/regex-library` for as long as today's app has them.
- `text.rs`: a search as the game's box takes it ("not" included), its slips,
  length and old patch.
- `list.rs`, `change.rs`: the list as the settings hold it, and what is done to
  it. A change touches only what it means; what this app doesn't know stays.
- `poe2.rs`: PoE 2's list and its starters, made once.
- `apart.rs`: takes the strings the two lists got from the one they shared out of
  the game they aren't for, once. Both lists as they were stay under `poe2.before`.
- `save.rs`: how another tool saves a search here (Map mods, the site), with
  this window closed or never opened. The tools' own folders (`ATLAS`, `POB`)
  can't be renamed or moved.
- `site.rs`: poe.re and poe2.re: their page, and what is read there.
- `search_box.rs`: your searches in the Ctrl + Space search.
- `feature.rs`: the list, with no window open. The keys of saved searches are
  the settings' own (`woke_settings::keys`), and the icon is the dock's
  (`crates/dock/src/play/tools/regexes.rs`).
- `ui/`: the window, the form in a row's place, and the site beside the list.
  The site's page loads when you open it and goes with its X, or a minute
  after the window was closed.

Checks: `cargo test -p woke-regex-library`, and on Linux the window itself in
both games: `cargo run -p woke-regex-library --example regex_window <folder>`.
The goldens, from `renderer/`:
`node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/regex-library/regex-library.config.mts`
