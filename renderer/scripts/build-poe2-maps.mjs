// Builds public/data/poe2/maps.json: every PoE 2 endgame map (and unique map)
// with its boss fights, its special rules, its island rumour and its flavour
// line, from the game's own tables (scripts/game-data): WorldAreas for the
// bosses and area mods, EndgameMaps for the flavour and the rumour. Ctrl+Space's
// map cards (search/poe2/maps.ts) read it. The area ids are the ones Client.txt
// logs ("MapBurialBog"), so a map joins your runs from Session story.
//
//   node scripts/build-poe2-maps.mjs
//
// Which areas are maps, and their names, come from areas.json: a patch renames
// maps (1.0.0.5.3 renamed 18 areas), so this stops until build-poe2-areas.mjs
// has made that file from the same patch.
import { readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/poe2/maps.json')
const AREAS = join(RENDERER, 'public/data/poe2/areas.json')

// The kinds of area (build-poe2-areas.mjs) you run as a map.
const KINDS = new Set(['map', 'unique-map', 'boss', 'pinnacle', 'vault'])

// "<i>{Sons from foreign shores}\n- Ezomyte Folklore" -> its words on one line,
// "[LimitedRespawn|Revivals]" -> "Revivals".
export const words = (text) => String(text ?? '')
  .replace(/<[^>]*>\{([^}]*)\}/g, '$1')
  .replace(/\[([^\]|]+)\|([^\]]+)\]/g, '$2')
  .replace(/\[([^\]]+)\]/g, '$1')
  .replace(/[—–]/g, '-')
  .replace(/\s+/g, ' ')
  .trim()

// "[DNT-UNUSED] Dog Trader": the game's placeholders, never met or shown.
const placeholder = (text) => /^\s*\[(DNT|UNUSED)/i.test(text ?? '')

/**
 * @param areaKinds areas.json's areas: { id: { kind, name, tower? } }
 * @param areas WorldAreas rows: { id, name, bosses: [names], rules: [lines] }
 * @param endgame EndgameMaps by area id: Map(id -> { flavour, rumour })
 */
export function mapList (areaKinds, areas, endgame) {
  const byName = new Map()
  for (const a of areas) {
    const known = areaKinds[a.id]
    // The league's castles (Conquerors_*) count as maps in your runs, but have
    // no card; hideouts and the endgame towns aren't maps.
    if (!known || !/^Map/.test(a.id) || !KINDS.has(known.kind)) continue
    // A unique map with no place on the atlas isn't in the game (Freight).
    if (known.kind === 'unique-map' && !endgame.has(a.id)) continue
    byName.set(known.name, [...byName.get(known.name) ?? [], a])
  }
  return [...byName].map(([name, copies]) => {
    // One card per name. The area the map is named after leads: a second one
    // is a biome copy (Precursor Towers) or an old area the game now gives
    // another map's name (MapSuburb is a second Necropolis).
    const own = `map${name.replace(/[^a-z]/gi, '')}`.toLowerCase()
    const [main, ...rest] = [...copies].sort((a, b) => Number(b.id.toLowerCase() === own) - Number(a.id.toLowerCase() === own))
    const list = [main, ...rest]
    const first = (pick) => list.map(pick).find(v => v?.length)
    const text = (key) => first(a => placeholder(endgame.get(a.id)?.[key]) ? '' : words(endgame.get(a.id)?.[key]))
    const real = (a) => a.bosses.filter(b => !placeholder(b)).map(words).filter(Boolean)
    // A one-off version of the map (the first Precursor Tower) has its own boss.
    const bosses = [...new Set([...first(real) ?? [], ...rest.filter(a => areaKinds[a.id].kind === 'unique-map').flatMap(real)])]
    const rules = first(a => a.rules.filter(r => !placeholder(r)).map(words).filter(Boolean))
    const rumour = text('rumour')
    const flavour = text('flavour')
    return {
      id: main.id,
      name,
      ...(bosses.length ? { bosses } : {}),
      ...(rules ? { rules } : {}),
      ...(rumour ? { rumour } : {}),
      ...(flavour ? { flavour } : {}),
      ...(/^MapUnique/.test(main.id) ? { unique: true } : {}),
      ...(list.some(a => areaKinds[a.id].tower) ? { tower: true } : {}),
      ...(rest.length ? { alt: rest.map(a => a.id) } : {})
    }
  }).sort((a, b) => a.name.localeCompare(b.name))
}

async function main () {
  // Loaded here: the tests import this file without the game reader's packages.
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const { statText } = await import('../../scripts/game-data/stat-text.mjs')
  const STATS = [1, 2, 3, 4, 5, 6, 7, 8]
  const game = await openGame('poe2')
  const [worldAreas, monsters, mods, stats, endgameMaps, text] = await Promise.all([
    game.table('WorldAreas', ['Id', 'Bosses_MonsterVarietiesKeys', 'AreaMods']),
    game.table('MonsterVarieties', ['Name']),
    game.table('Mods', ['Id', ...STATS.flatMap(k => [`Stat${k}`, `Stat${k}Value`])]),
    game.table('Stats', ['Id']),
    game.table('EndgameMaps', ['WorldArea', 'FlavourText', 'IslandRumour']),
    statText(game, 'map_stat_descriptions')
  ])
  const ruleOf = (mod) => text.lines(Object.fromEntries(STATS.filter(k => mod[`Stat${k}`] != null).map(k => [stats[mod[`Stat${k}`]].Id, mod[`Stat${k}Value`]])))
  const { areas: kinds, version } = JSON.parse(readFileSync(AREAS, 'utf8'))
  if (version !== game.version) throw new Error(`areas.json is from ${version}, the game is at ${game.version}: run build-poe2-areas.mjs first`)
  const maps = mapList(
    kinds,
    worldAreas.filter(a => kinds[a.Id]).map(a => ({
      id: a.Id,
      bosses: a.Bosses_MonsterVarietiesKeys.map(k => monsters[k].Name),
      rules: /^Map/.test(a.Id) ? a.AreaMods.flatMap(k => ruleOf(mods[k])) : []
    })),
    new Map(endgameMaps.filter(e => e.WorldArea != null).map(e => [worldAreas[e.WorldArea].Id, { flavour: e.FlavourText, rumour: e.IslandRumour }]))
  )
  const withBoss = maps.filter(m => m.bosses).length
  if (maps.length < 100 || withBoss < maps.length / 2) throw new Error(`only ${maps.length} maps read, ${withBoss} with a boss: has the table changed?`)
  const body = maps.map(m => JSON.stringify(m)).join(',\n    ')
  writeFileSync(OUT, `{\n  "source": "the game's WorldAreas and EndgameMaps tables (${game.version})",\n  "built": "${new Date().toISOString().slice(0, 10)}",\n  "maps": [\n    ${body}\n  ]\n}\n`)
  console.log(`${maps.length} maps, ${maps.filter(m => m.unique).length} unique, ${withBoss} with a boss -> ${OUT}`)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  main().catch(e => { console.error(e); process.exit(1) })
}
