Path of Exile 2 item and stat data (en/items.ndjson, en/stats.ndjson,
en/client_strings.js), built by our own scripts from the game's exports and the
trade site's lists (WOKEPOET-885). English only. Installed apps download
changes here once `node src/assets/bump-data-version.mjs` has run. Loaded only when the overlay
runs for PoE 2 (web/woke/game.ts). The .index.bin files are built from these
(src/assets/make-index-files.mjs).
Built from: the game's files (1.0.0.2; stats rebuilt from the 1.0 Steam install's stat descriptions with --stats-only) and the trade site's lists, 2026-12-12 (second sync after launch).

Rebuild en/ with `node scripts/refresh-poe2-data.mjs` in renderer/ (`--check`
to compare without writing; needs `npm ci --prefix scripts/game-data` once). It
reads the game's own files (scripts/game-data/poe2-sources.mjs), or RePoE's
copy with `--repoe [<dir>]`: stats from the game's stat descriptions joined to
the trade site's stat ids (scripts/poe2-stat-build.mjs), items from the trade
site's item list and the game's base items (scripts/poe2-item-build.mjs), the
client strings, this source line, then the trade site sync. Item art, a
unique's fixed stats and a few other fields no export carries are kept from the
files being replaced. mod-tiers.json (mod tiers from poe2db) is its own file:
rebuild it with `npm run poe2-mod-tiers`.

passive-tree.json is PoE 2's passive tree and ascendancies, built from GGG's
own export (https://github.com/grindinggear/poe2-skilltree-export) by
scripts/build-poe2-tree.mjs, and read by src/assets/data/poe2/passive-tree.ts.

campaign-route.json (the Campaign tool's PoE 2 route, from Exile-UI's act guide, MIT, see src/web/woke/poe2/campaign/LICENSE-exile-ui.txt) is its own file too: rebuild it with `npm run poe2-route`.

A new game version (1.0): `npm run poe2-refresh` in renderer/ rebuilds every file
here at once and reports what changed; scripts/poe2-launch-day.md is the checklist.
