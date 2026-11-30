Path of Exile 2 item and stat data, from Exiled Exchange 2
(https://github.com/Kvan7/Exiled-Exchange-2, MIT, commit cca3066, 2026-09-06),
re-saved as compact JSON lines. English only. Loaded only when the overlay
runs for PoE 2 (web/woke/game.ts). The .index.bin files are built from these
(src/assets/make-index-files.mjs).

areas.json: PoE 2's areas by the id Client.txt logs (G1_1, MapAugury...), from
RePoE's PoE 2 export of the WorldAreas table
(https://repoe-fork.github.io/poe2/world_areas.json, game 0.5.5.10). Built by
scripts/build-poe2-areas.mjs; read through src/assets/data/poe2/areas.ts, only
in PoE 2. For a new game version, rerun the script on the new export.
