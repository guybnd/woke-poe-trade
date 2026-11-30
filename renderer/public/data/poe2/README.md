Path of Exile 2 item and stat data, from Exiled Exchange 2
(https://github.com/Kvan7/Exiled-Exchange-2, MIT, commit cca3066, 2026-09-06),
re-saved as compact JSON lines. English only. Loaded only when the overlay
runs for PoE 2 (web/woke/game.ts). The .index.bin files are built from these
(src/assets/make-index-files.mjs).

passive-tree.json is PoE 2's passive tree and ascendancies, built from GGG's
own export (https://github.com/grindinggear/poe2-skilltree-export) by
scripts/build-poe2-tree.mjs, and read by src/assets/data/poe2/passive-tree.ts.
