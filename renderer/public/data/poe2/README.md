Path of Exile 2 item and stat data, from Exiled Exchange 2
(https://github.com/Kvan7/Exiled-Exchange-2, MIT, commit a45979b, 2026-11-29),
re-saved as compact JSON lines. English only. Loaded only when the overlay
runs for PoE 2 (web/woke/game.ts). The .index.bin files are built from these
(src/assets/make-index-files.mjs).

Refresh en/ with `node scripts/refresh-poe2-data.mjs` in renderer/ (Exiled
Exchange 2's latest data, the client strings, this source line, then the
trade site sync). mod-tiers.json (mod tiers from poe2db) is its own file:
rebuild it with `npm run poe2-mod-tiers`.

passive-tree.json is PoE 2's passive tree and ascendancies, built from GGG's
own export (https://github.com/grindinggear/poe2-skilltree-export) by
scripts/build-poe2-tree.mjs, and read by src/assets/data/poe2/passive-tree.ts.

campaign-route.json (the Campaign tool's PoE 2 route, from Exile-UI's act guide, MIT, see src/web/woke/poe2/campaign/LICENSE-exile-ui.txt) is its own file too: rebuild it with `npm run poe2-route`.

A new game version (1.0): `npm run poe2-refresh` in renderer/ rebuilds every file
here at once and reports what changed; scripts/poe2-launch-day.md is the checklist.
