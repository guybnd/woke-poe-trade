# Game data reader

`game-data.mjs` reads Path of Exile 1 and 2 tables and files for the data build
scripts (`openGame('poe1' | 'poe2')`). Install its one package with
`npm ci --prefix scripts/game-data`.

| File | What it does |
|---|---|
| `bundle.mjs` | the game's bundles: the index, path hashes, folder lists, files |
| `dat.mjs` | the game's tables (`.datc64`) and the notation of our layouts |
| `layouts/poe1.json`, `poe2.json` | the columns of every table the builds read, and the last patch they all read clean on |
| `source.mjs` | where the bundles come from and which patch they are |
| `oodle.mjs` | the only third-party code: the decompressor |
| `check-layouts.mjs` | do the layouts still read the game? With a proposal when they don't |

## Where the bundles come from

- **CDN** (default): GGG's patch servers. Only the bundles a build reads are
  downloaded, cached in `.game-data-cache/<game>/<patch>`.
- **Steam install** (launch-day mode): the game's own `Bundles2` folder. Use it
  when a patch has just landed: no download.

Turn launch-day mode on for every build script at once:

```powershell
$env:GAME_DATA_SOURCE = 'steam'; node renderer/scripts/build-mod-tiers.mjs
```

or per call with `openGame(game, { steam: true })` (find the install) or
`{ steam: '<install folder>' }`. Scripts that take `--steam <folder>` still do.

The install is found through Steam's `libraryfolders.vdf` (then
`F:\SteamLibrary` and the default Steam folder). `POE1_STEAM_DIR` /
`POE2_STEAM_DIR` point at an install Steam doesn't list.

## The patch number

It comes from GGG's own patch server, the one the game client asks. A CDN build
reads that patch when our layouts do. The first time it meets a new one it checks
every table (once per patch, noted in the cache). If a table doesn't read, it
goes back to the last patch that read clean (`patch` in the layouts file) when
that can still be had: from the cache, or from the CDN if GGG still serves it.
Otherwise it reads the live patch, and only a build that needs a changed table
stops.

`GAME_DATA_VERSION=<patch>` pins one. `GAME_DATA_PATCH=live` never goes back.

A Steam install is labelled with the live patch only when its `_.index.bin` is
the CDN's for that patch (by hash when the CDN copy is cached, else by size and
its first and last 64 KB). Otherwise it is labelled `steam-<hash>` with a
warning: Steam hasn't updated yet, or is mid-update (its appmanifest
`StateFlags` isn't 4).

## Patch day

```powershell
node scripts/game-data/check-layouts.mjs            # both games, live patch
node scripts/game-data/check-layouts.mjs poe2 --steam
```

It says which tables changed and proposes where the new bytes sit, by laying the
old columns over the new rows and comparing the values with the patch before.
That patch comes from `.game-data-cache` (this clone's or another worktree's) or
from a Steam install that hasn't updated yet; `--previous <folder>` names one.
Without it the proposal only knows which values look real, so read it harder.

1. `--apply` writes the proposals into `layouts/<game>.json`. Read the diff,
   above all the columns it says to look at.
2. Run it again. When every table reads clean, `--write` notes the patch.
3. `--compare-schema` lists where the community dat-schema disagrees, once that
   has caught up. It is a second opinion: no build reads it.

A build that needs a table we have no layout for:
`check-layouts.mjs <poe1|poe2> --add <Table>` takes its columns from the
community schema and checks them; `dat.mjs` explains the notation for writing
one by hand. The column names came from that schema at first (MIT,
`layouts/LICENSE-dat-schema.txt`).

The weekly workflows run `check-layouts.mjs poe1 --pick` first. When no patch can
be read, a scheduled run ends with a warning, not a failure.

## The decompressor

The bundles are packed with Oodle. `ooz-wasm`, the open decoder, is GPL-3.0, so
it stays a build-time package behind `oodle.mjs` and no copy of it goes in this
MIT repo. In case npm loses it, `node scripts/game-data/oodle.mjs --keep` puts a
private copy (licence included) in `.game-data-cache`, which is used when the
package isn't installed; `GAME_DATA_OOZ=<folder>` points at a copy elsewhere.
Copies must match the pinned hashes.

## Proving the two sources agree

```powershell
node scripts/game-data/compare-sources.mjs poe1
node scripts/game-data/compare-sources.mjs poe2
```

Opens the Steam install and the CDN at the same patch and checks that the index,
every table we have a layout for (decoded), the text files the builds read, and
every bundle behind them are identical. Exits 1 on any difference.
