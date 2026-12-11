// Builds PoE 2's area list (public/data/poe2/areas.json) from the game's
// WorldAreas table (WOKEPOET-729, F4), read from the game's own files
// (scripts/game-data), or from RePoE's PoE 2 export of it. Keyed by the area
// id Client.txt logs ('Generating level 1 area "G1_1"'), so log readers know
// what kind of place a player entered without a list of names in code.
//
// Only the areas the tools need: acts, interludes, towns, hideouts, waystone
// maps (unique ones and towers too), the Realmgate, the Reliquary Vault, boss
// arenas ('pinnacle' when the game tags it so, 'boss' for the rest), trials
// and league areas. Left out: test worlds and the world map screens. The 1.0
// swap (WOKEPOET-736) is a rerun of this script on the new export.
//
//   node scripts/build-poe2-areas.mjs --game        (GGG's patch servers, or the
//                                                     Steam install with GAME_DATA_SOURCE=steam)
//   curl -o world_areas.json https://repoe-fork.github.io/poe2/world_areas.json
//   node scripts/build-poe2-areas.mjs world_areas.json <game version, e.g. 0.5.5.10>
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'

const SOURCE_REPOE = 'RePoE PoE 2 export of WorldAreas (https://repoe-fork.github.io/poe2/world_areas.json)'
const SOURCE_GAME = "the game's WorldAreas table (scripts/game-data)"
const OUT = path.join(path.dirname(fileURLToPath(import.meta.url)), '../public/data/poe2/areas.json')

// Areas the game files keep but no player reaches ("[DNT] Ship", test worlds).
const UNUSED = /^\[DNT/
// GGG's own test worlds, by id ("Programming World", level 80).
const TEST_WORLD = /^(Design|Programming)(_Lite)?$|^BlackTest$|^NULL$/

// The act number WorldAreas gives interludes (P1_*, P2_*, P3_*) and endgame areas.
// Acts 5 and 6 (1.0) may use 5 and 6 too, so an interlude is told by its P id.
const INTERLUDE_ACT = 6
const LAST_ACT = 6
const ENDGAME_ACT = 10

export function kindOf (a) {
  const id = a.id
  const tags = [...(a.tags ?? []), ...(a.area_type_tags ?? [])]
  if (/^(PersonalHideout|GuildHideout|Hideout|MapHideout|PlayerAtlasHideout)/.test(id)) return 'hideout'
  if (a.is_town && id !== 'G_login') return 'town'
  if (tags.includes('pinnacle_boss')) return 'pinnacle'
  // Map-device boss arenas that aren't tagged pinnacle: the citadels, league bosses.
  if (/^MapUberBoss_|^ExpeditionLeagueBoss$|^RitualLeagueBoss$|^Delirium_HungerBoss$|^Abyss_Boss\d$|^ChayulaLeague_TowerBoss$/.test(id)) return 'boss'
  // The Realmgate: the endgame hub league content opens from.
  if (id === 'MapLeaguePortal') return 'hub'
  // Opened with a key, not a waystone, like PoE 1's vaults.
  if (id === 'MapVoidReliquary') return 'vault'
  if (/^MapUnique|^Map_/.test(id)) return 'unique-map'
  // 1.0's league, Conquerors of Wraeclast. Level 1 rows (the faction town
  // maps, the Recruitment Outpost) are screens like the world maps: left out.
  if (/^Conquerors_/.test(id) && a.area_level > 1) {
    // Its castles (level 80): run like a map, so they count as map runs in
    // Session story, Drop counter and Death recap.
    if (/^Conquerors_Castle_/.test(id)) return 'map'
    // The endgame copies of its points of interest: the ones the game tags
    // "map" are maps; the rest (defences) are league areas.
    if (/_Endgame/.test(id)) return tags.includes('map') ? 'map' : 'league'
    // Its points of interest in the campaign keep their act.
    return 'league'
  }
  // Trials: entered in the campaign and again at endgame (Sekhemas floors,
  // Trial of Chaos, Trial of the Ancestors), so they're never 'act'.
  if (/^Sanctum_|^G2_13$|^G3_10(_|$)|^G4_4_3$/.test(id)) return 'trial'
  if (/^Map[A-Z]/.test(id) && tags.includes('map')) return 'map'
  if (/^G\d+_(?!town|WorldMap)/.test(id) && a.act >= 1 && a.act <= LAST_ACT) return 'act'
  if (/^P\d+_(?!Town)/.test(id) && a.act === INTERLUDE_ACT) return 'interlude'
  // League areas: Expedition logbooks and their islands, Simulacrum, Abyss
  // depths, Breach's hive, Incursion's temple, Precursor vaults. Some sit in the
  // campaign too (they keep their act).
  if (/^(Expedition(LogBook|SubArea)_|Delirium_|Abyss_|ChayulaLeague|Incursion|PrecursorVault$|EndgameDoodad_)/.test(id)) return 'league'
  return null
}

/** WorldAreas from the game's files, in RePoE's shape (the fields buildAreas reads). */
export async function gameWorldAreas () {
  // Loaded here: the tests import this file without the game reader's packages.
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const game = await openGame('poe2')
  const [areas, tags] = await Promise.all([
    game.table('WorldAreas', ['Id', 'Name', 'Act', 'IsTown', 'HasWaypoint', 'AreaLevel', 'Tags']),
    game.table('Tags', ['Id'])
  ])
  return {
    version: game.version,
    rows: areas.map(a => ({ id: a.Id, name: a.Name, act: a.Act, is_town: a.IsTown, has_waypoint: a.HasWaypoint, area_level: a.AreaLevel, tags: (a.Tags ?? []).map(k => tags[k].Id) }))
  }
}

export function buildAreas (worldAreas, version, source = SOURCE_REPOE) {
  const areas = {}
  const rows = Array.isArray(worldAreas) ? worldAreas : Object.values(worldAreas)
  for (const a of rows) {
    const name = String(a.name ?? '').trim()
    if (!a.id || !name || UNUSED.test(name)) continue
    const kind = kindOf(a)
    if (!kind) continue
    const tags = [...(a.tags ?? []), ...(a.area_type_tags ?? [])]
    const row = { name, kind, level: a.area_level }
    if (kind === 'act' || ((kind === 'town' || kind === 'league' || kind === 'trial') && a.act >= 1 && a.act <= LAST_ACT && !/^P\d+_/.test(a.id))) row.act = a.act
    if (kind === 'interlude' || (kind === 'town' && a.act === INTERLUDE_ACT)) {
      const m = /^P(\d+)_/.exec(a.id)
      if (m) row.interlude = Number(m[1])
    }
    if (kind === 'town' && a.act === ENDGAME_ACT) row.endgame = true
    if ((kind === 'map' || kind === 'unique-map') && (tags.includes('map_tower') || /^MapPrecursorTower/.test(a.id))) row.tower = true
    if (a.has_waypoint && (kind === 'act' || kind === 'interlude')) row.waypoint = true
    areas[a.id] = row
  }
  // Named areas a player could be in that no rule took: a new game version may
  // have added a kind (an Act 5, new interludes). The script prints them.
  const left = rows.filter(a => a.id && String(a.name ?? '').trim() && !UNUSED.test(a.name) && !TEST_WORLD.test(a.id) && a.area_level > 0 && !areas[a.id])
  const skipped = left.map(a => a.id)
  // Of those, the ones above level 1 are places a player walks into (level 1
  // rows are screens: world maps, the Atlas, the login scene). 1.0's league
  // areas went missing this way: the build fails on them until a rule takes them.
  const unplaced = left.filter(a => a.area_level > 1).map(a => a.id)
  const sorted = Object.fromEntries(Object.entries(areas).sort(([x], [y]) => x < y ? -1 : x > y ? 1 : 0))
  return {
    source,
    version,
    areas: sorted,
    skipped,
    unplaced
  }
}

if (process.argv[1] && fileURLToPath(import.meta.url) === path.resolve(process.argv[1])) {
  const [file, version] = process.argv.slice(2)
  if (file !== '--game' && (!file || !version)) {
    console.error('usage: node scripts/build-poe2-areas.mjs --game | <world_areas.json> <game version>')
    process.exit(1)
  }
  const game = file === '--game' ? await gameWorldAreas() : null
  const { skipped, unplaced, ...out } = game ? buildAreas(game.rows, game.version, SOURCE_GAME) : buildAreas(JSON.parse(fs.readFileSync(file, 'utf8')), version)
  // One area a line: small diffs when the game changes.
  const lines = Object.entries(out.areas).map(([id, row]) => `    ${JSON.stringify(id)}: ${JSON.stringify(row)}`)
  const text = `{\n  "source": ${JSON.stringify(out.source)},\n  "version": ${JSON.stringify(out.version)},\n  "areas": {\n${lines.join(',\n')}\n  }\n}\n`
  fs.writeFileSync(OUT, text)
  const kinds = {}
  for (const row of Object.values(out.areas)) kinds[row.kind] = (kinds[row.kind] ?? 0) + 1
  console.log(`${Object.keys(out.areas).length} areas`, kinds)
  // Check these after a game update: anything a tool needs gets a rule above.
  console.log(`left out (${skipped.length}): ${skipped.join(' ')}`)
  if (unplaced.length) {
    // Written anyway, so the other areas update; the refresh reports the step failed.
    console.error(`\nFAILED: ${unplaced.length} areas above level 1 that no rule takes (give them a kind in kindOf): ${unplaced.join(' ')}`)
    process.exitCode = 1
  }
}
