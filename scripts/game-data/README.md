# Game data reader

`game-data.mjs` reads Path of Exile 1 and 2 tables and files for the data build
scripts (`openGame('poe1' | 'poe2')`). Install its packages once with
`npm ci --prefix scripts/game-data`.

## Where the bundles come from

- **CDN** (default): GGG's patch servers. Only the bundles a build reads are
  downloaded, cached in `.game-data-cache/<game>/<patch>`.
- **Steam install** (launch-day mode): the game's own `Bundles2` folder. Use it
  when a patch has just landed: no download, no wait for anyone to publish.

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

Launch-day mode asks GGG's own patch server (the one the game client asks) for
the live patch, so it's right the second a patch goes live. CDN builds keep the
published number (poe-tool-dev, repoe-fork) first, since it moves about when the
dat-schema does: CI keeps building the last patch until the schema can read the
new one. Each falls back to the other.

A Steam install is labelled with the live patch only when its `_.index.bin` is
the CDN's for that patch (by hash when the CDN copy is cached, else by size and
its first and last 64 KB). Otherwise it is labelled `steam-<hash>` with a
warning: Steam hasn't updated yet, or is mid-update (its appmanifest
`StateFlags` isn't 4).

## Launch-day limits

The column layout comes from the community dat-schema. When a patch changes a
table before the schema catches up, reading it throws ("Wait for a schema
update") in either mode: the Steam install saves the download, not that wait.

## Proving the two sources agree

```powershell
node scripts/game-data/compare-sources.mjs poe1
node scripts/game-data/compare-sources.mjs poe2
```

Opens the Steam install and the CDN at the same patch and checks that the index,
every table the schema knows (decoded), the text files the builds read, and every
bundle behind them are identical. Exits 1 on any difference.
