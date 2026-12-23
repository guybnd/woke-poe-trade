# PoE 2 launch day: refreshing the data (1.0, Dec 11)

One command rebuilds every PoE 2 data file from its source, says what changed,
and stops on anything a reader might not survive. This page is what to run,
what to look at by eye, and which tests guard each file.

1.0 opens 11 December 2026 19:00 UTC; the realms close 12 hours before (GGG's
launch FAQ, https://pathofexile2.com/news/93). Its league is Conquerors of
Wraeclast. Patch notes: https://pathofexile2.com/news/683.

## 1. Run it

From `renderer/` in a fresh worktree off master (PoE closed: the last step runs
the PoE 2 unit tests locally). The game file reader has its own packages: a
worktree without them fails every game step.

```
(cd ../scripts/game-data && npm ci)
npm run poe2-refresh
```

About 15 to 25 minutes, most of it poe2db (one page every 2.5 s) and the wiki.
The report prints at the end and is saved to `renderer/.poe2-refresh-report.md`
(`--report <file>` puts it elsewhere). Useful options:

- `--dry-run`: rebuild and report, then put every file back (also on Ctrl+C or a
  crash). Not put back: the gitignored page caches and `.index.bin` files, which
  rebuild themselves; restart a running dev server after one.
- `--only areas,tree` / `--skip modtiers`: some steps. Rerun a failed step on its own.
- `--report-only`: no builds; compare the files as they are with HEAD.
- `--cached`: reuse the poe2db and wiki page caches (a rerun the same hour).
- `--route-sha pinned`: keep the campaign route at the commit in `build-poe2-route.mjs`.
- `--league "<name>"`: the poe.ninja league for the price check (default: the first
  indexed softcore league that isn't Standard).
- `--accept-shapes`: after you have read the report and fixed the readers, take
  the new shapes as expected (`testing/fixtures/poe2-data-shapes.json`). Taken
  only when shape changes are the run's only problem, never with `--dry-run`.
  Usually `--report-only --accept-shapes` once the data is in place.
- Options are exact: `--only=areas` or a misspelt option stops before anything runs.

Steps (ids for `--only`): `data`, `trade`, `art`, `areas`, `route`, `tree`, `wiki`,
`item-text`, `modtiers`, `waystone`, `trials`, `expedition`, `ninja`, `tests`.

## 2. When each source is ready

The sources update at different times. Rerun a step when its source has moved;
the report's Sources part shows each one's version.

| Step | Source | Ready when | The report shows |
|---|---|---|---|
| `data` | the game's own files (base items, stat descriptions, runes, mods; `scripts/game-data`) and the trade2 lists | at launch: the patch is live, or the Steam install has updated (`GAME_DATA_SOURCE=steam`), and our column layouts read its tables (`node scripts/game-data/check-layouts.mjs poe2` from the repo root says so, and proposes the fix for a table that grew); trade2 at launch. If a table won't read yet, `--repoe download` builds from RePoE once its index page shows 1.0 | the game version and the date |
| `trade` | pathofexile.com trade2 lists | at launch | ids, stats and items new since the last snapshot |
| `art` | poe.ninja's PoE 2 replies for the league and the trade2 exchange list | whenever: an item gets its picture once it's listed, so rerun it (`--only art`) as the league fills | items given art, and how many still have none |
| `areas` | the game's `WorldAreas` table (`scripts/game-data`); RePoE's `poe2/world_areas.json` with `--repoe` | at launch, as `data` | the game version |
| `gem-levels` | the game's skill gem tables and skill stat description files (`scripts/game-data/poe2-gems.mjs`); RePoE's `poe2/skill_gems` + `skills` with `--repoe` | at launch, as `data` | the game version |
| `filter-names` | the game's `BaseItemTypes` and `ItemClasses` tables. The loot filter drops or swaps names that aren't in this list when it saves, so read what it prints: each name under "in NeverSink's filter but not the game's tables" must be one the patch dropped or renamed. The file ships empty, so its first run changes its shape: take it with `--accept-shapes` (and again on the first run that finds a rename). Undo it only together with `scripts/poe2-base-ids.json`. Renames are found against `scripts/poe2-base-ids.json`, saved from 0.5.5.10. GGG's own 1.0 list (`scripts/poe2-1.0-filter-notes.json`, from their item filter news post) fills in renames the ids miss, and the run prints a "patch notes:" line wherever the tables disagree with it: each one needs reading. Don't fill `filter-names.json` from a patch older than the live game: it would drop the new patch's classes | at launch, as `data` | the game version |
| `route` | Exile-UI act guide | Exile-UI's guide commit moves past "post-0.5.5 tweaks" (2026-10-27) | the guide's last change; "file kept" when the steps are the same |
| `tree` | GGG `poe2-skilltree-export` | GGG's "1.0.0 preview" export (11 Dec) is already in, from the PR that brought it; rerun if GGG pushes a later one. From 1.0 the export lists links on each node and choice notables as variants, both read by the build | the export's commit and version |
| `wiki` | poe2wiki.net Cargo tables (uniques, bosses; item-text too with `--wiki-item-text`) | the wiki fills in over the first days | |
| `item-text` | the game's gem and currency tables (`scripts/game-data/poe2-item-text.mjs`); stat, augment and outcome lines the tables lack stay from the last file. Once the wiki has the new items, run `--only wiki,item-text --wiki-item-text` to bring their lines in | at launch, as `data` | the game version |
| `waystone` | the game's mod tables (`scripts/game-data/poe2-waystone.mjs`): waystone, desecrated and tablet mods and their rewards; poe2db.tw with `--repoe` | at launch, as `data`. The build lists first lines no longer in the file: add each to `RENAMED_KEYS` (`map-mods/poe2/waystone-rules.ts`) so saved ratings follow | the game version |
| `modtiers` | the game's mod tables; spawn weights from poe2db.tw | poe2db updates from the patch files, usually on launch day | More than 20 tiers gone stops the step, and 1.0 reworks many: read the list, then run `npm run poe2-mod-tiers -- --accept`. It also stops when half the weights vanish: poe2db changed its pages |
| `trials` | the game's tables (`scripts/game-data/poe2-trials.mjs`): UltimatumModifiers (Trial of Chaos) and SanctumPersistentEffects (Sekhemas afflictions); poe2db.tw with `--repoe` | at launch, as `data` | the game version |
| `expedition` | the game's mod tables (`scripts/game-data/poe2-expedition.mjs`): remnant mods (domain 29) and Logbook island mods; poe2db.tw with `--repoe`. The build lists remnant mods whose lines left the file: add each to `RENAMED_REMNANT_KEYS` (`map-mods/poe2/expedition.ts`) and raise `REMNANT_RENAMED_VERSION` so saved ratings follow | at launch, as `data` | the game version |
| `ninja` | poe.ninja | the new league shows indexed ("Conquerors of Wraeclast"; on 10 December it listed only Standard and Hardcore, not indexed) | rows per category, new or gone reply fields |

Until a source has its 1.0 data, leave its step for later
(`--skip data`), or run it and expect "no change".

## 3. Read the report

- **FAILED / problems**: fix before shipping. Each kind:
  - *shape changed*: a field is gone, new, or has another type in a file. A
    "gone" line can mean a reader reads nothing now: find the reader (the
    file's loader under `src/assets/data/poe2/` or the tool's), fix it or the
    build script, then `npm run poe2-refresh -- --report-only --accept-shapes`.
  - *lost more than half*: a list shrank by over half. Usually a source changed
    its format and the build script read little of it. Check the source by eye.
  - *step failed*: the script's own error is above it in the log. A source can be
    down for a while; rerun that step alone later.
  - *poe.ninja: the reader's fields are missing*, or *prices are in "…", not
    divine*: every PoE 2 price would break. `background/poe2/ninja.ts` needs to
    read the new reply. Softer gaps (no volume, no Exalted rate) are notes.
  - *could not be read*: a file's format changed so much its ids can't be listed.
  - *rebuilt without the trade sync*: run `--only trade`; the data step alone
    lacks the game wordings, Ultimatum stats and exchange tags the trade sync adds.
- **Files**: for each list, how many ids are new, removed and changed, with up
  to 40 of each. Read the removed ones: a removed unique or base that still
  drops is a source problem, not a game change.

### Send it to players

When the report is clean, run `node src/assets/bump-data-version.mjs` in `renderer/` and
merge: PoE 2 apps from this version on download the items, stats and tables in
`public/data/poe2` by themselves, every 30 minutes in the league's first two weeks.
New items and stats work at once, in the price check, Ctrl+Space and the loot filter's lists.
A tool left open can keep its old table until it's opened again or the app restarts.
`client_strings.js` and code still need a release. When the new data needs new code to
read it, raise `FORMATS.poe2` (`bump-data-version.mjs`) and `POE2_FORMAT`
(`main/src/woke/live-data.ts`) in the same pull request: older apps then keep the data
they have until they update.

## 4. Look by eye

These the command can't judge:

1. **New poe.ninja categories.** The check reads the lists in `background/poe2/ninja.ts`
   (`POE2_EXCHANGE_TYPES`, `POE2_ITEM_TYPES`). A new category on poe.ninja's PoE 2
   pages isn't in them: compare the site's menu with the lists.
2. **Areas left out.** `build-poe2-areas.mjs` prints "left out (N)": a new kind of
   area a tool needs (a new act's towns, a new league hub) needs a rule there.
3. **Acts.** The run timer, Timeline and Campaign know acts 1-6 by the id shape
   `G<act>_` (Early Access's interludes, `P1_`-`P3_`, only for old runs). Check that
   acts 5 and 6 use it, that the endgame town is still `G_Endgame_Town`
   (`poe2/run-timer.ts`), and add their last bosses to `SUB_SPLITS`.
4. **Waystone tiers.** Tiers 1-16 are area levels 65-80 in `poe2/area-rules.ts`,
   `death-recap/poe2/rules.ts`, `loot-filter/poe2/ladder2.ts` and
   `search/poe2/atlas-progress.ts`. A changed map level range needs all four.
5. **Logbooks.** In 0.5 a Logbook is plain currency (`create-item-filters.ts`,
   `create-presets.ts`). If 1.0 gives them area levels again, those notes go.
6. **New item texts.** Copy a few new items in game (Ctrl+Alt+C) into
   `testing/fixtures/poe2/` and add them to the reader tests: a new mod type or
   line the reader doesn't know shows up there first.
7. **Shields.** 1.0 splits the Shield class into Tower Shields, Crest Shields and
   Targes. If `items.ndjson` gets new `craftable.category` values, map them to Shield
   in `CATEGORY_NAMES` (`parser/poe2/steps.ts`), add them to the rune slots in
   `poe2-item-build.mjs` and `lists2.ts`, and check the trade site's category list.
   If the item class itself splits, `modtiers` stops with "no bases for Shields_...":
   give `KINDS` in `build-poe2-mod-tiers.mjs` the new classes.
8. **The league.** Its trade site id must be exactly "Conquerors of Wraeclast"
   (`POE2_LEAGUE_STARTS`, `POE2_FIRST_LEAGUE`). The app reads PoE 2's leagues from `api/trade2/data/leagues`
   (`background/Leagues.ts`), so the new league appears on its own; check the
   picker in Settings once it's live.
9. **PoB builds.** `pob-builds/build-model.ts` has act start levels and quest passive
   points for acts 1-4 only (`POE2_ACT_START_LEVEL`, `POE2_QUEST_POINTS`): add acts 5
   and 6 from the first real 1.0 log.
10. **Trade option ids.** `poe2-trade-sync.mjs probe` checks the option stats
   (`POE2_OPTION_BY_ID`) by searching each both ways. Run it once after `trade`.

## 5. Tests that guard each file

| File | Tests |
|---|---|
| every file below | `poe2-data-shapes.test.ts` (shapes as expected; every file in `public/data/poe2` is covered by the refresh) |
| `en/items.ndjson`, `en/stats.ndjson`, `en/client_strings.js` | `poe2-refresh.test.ts`, `poe2-data.test.ts`, `poe2-reader.test.ts`, the price check tests (`poe2-price-*.test.ts`) |
| `testing/fixtures/poe2-trade2/*` | `poe2-trade-sync.test.ts` (every id we search by is listed; every listed mod is read) |
| `areas.json` | `poe2-areas.test.ts`, `poe2-run-timer.test.ts`, `poe2-session-story.test.ts`, `poe2-death-recap.test.ts` |
| `campaign-route.json` | `poe2-campaign.test.ts` |
| `passive-tree.json` | `poe2-passive-tree.test.ts` |
| `uniques.json`, `item-text.json`, `bosses.json` | `poe2-wiki.test.ts`, `poe2-boss-runs.test.ts` |
| `mod-tiers.json` | `poe2-mod-tiers.test.ts`, `poe2-tier-table.test.ts`, `poe2-tier-rows.test.ts` |
| `waystone-mods.json` | `poe2-waystone-mods.test.ts`, `poe2-waystone-game.test.ts` |
| `trials.json` | `poe2-trials.test.ts`, `poe2-trials-expedition-game.test.ts` |
| `expedition-mods.json` | `poe2-expedition.test.ts`, `poe2-trials-expedition-game.test.ts` |
| poe.ninja replies | `poe2-ninja.test.ts`, `poe2-data-shapes.test.ts` (fixtures and the last live replies have every field the reader uses) |

The `tests` step runs all of `test/woke/poe2*`. Tests that pin a 0.5 count or name
("424 areas", a removed unique) fail when the data moves: update the number only
when the report shows the change is the game's.

Then the usual PR flow, with the report in the PR body. Both games: the PoE 1
data isn't touched, but run the whole suite in CI as always.
