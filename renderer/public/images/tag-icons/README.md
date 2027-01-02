# Tag icons

Path of Exile's own passive skill icons, (c) Grinding Gear Games, one per tag
(`megalo/rare/tags.ts` `art`, drawn by `woke/ui/TagIcon.vue`). Each game shows
its own tree's art: `poe1/` and `poe2/`.

Cut from GGG's passive tree exports (`grindinggear/skilltree-export` for PoE 1,
the PoE 2 tree export for PoE 2): the largest copy of
`Art/2DArt/SkillIcons/passives/<name>.png` in the skills sheet, clipped round,
40 px, WebP. The cutter and the tag -> passive table are in Guy's scratch
folder (`scratch/iconography/cut-repo.py`); WOKEPOET-1118.

`stats/`: the price check's number tiles (`spike/native/crates/panel/src/stat_tiles.rs`),
both games. PoE 1's passive mastery symbols, (c) Grinding Gear Games, cut from
`mastery-active-selected-3.png` and `mastery-disabled-3.png` of the same export
at 44 px without their round ground, each in its tile's colours. `armour-ele.png` is `armour.png` and `ele.png` put together.
