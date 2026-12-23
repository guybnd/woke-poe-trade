// Builds public/data/poe2/expedition-mods.json: PoE 2's Expedition remnant mods
// and the modifiers a Logbook can give the islands it reveals. In 0.5 a Logbook
// is plain stackable currency ("Reveals an Ocean Biome on the Atlas"): it has
// no mods of its own, so Map mods rates the remnant mods you meet in the run,
// and the price check shows the ones you marked.
//
//   node scripts/build-poe2-expedition-mods.mjs
//
// From the game's own tables (scripts/game-data/poe2-expedition.mjs).
// The build lists remnant mods whose lines left the file: a rating saved
// under one moves only if RENAMED_REMNANT_KEYS (map-mods/poe2/expedition.ts)
// names its new lines.
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/poe2/expedition-mods.json')

async function main () {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const { poe2Expedition } = await import('../../scripts/game-data/poe2-expedition.mjs')
  const game = await openGame('poe2')
  const out = { v: 1, source: `the game's tables (${game.version})`, built: new Date().toISOString().slice(0, 10), ...await poe2Expedition(game) }
  if (out.remnant.length < 40 || out.island.length < 15) throw new Error(`too few mods: ${out.remnant.length} remnant, ${out.island.length} island: has the game data changed?`)
  const old = existsSync(OUT) ? JSON.parse(readFileSync(OUT, 'utf8')) : null
  writeFileSync(OUT, JSON.stringify(out) + '\n')
  console.log(`${out.remnant.length} remnant mods, ${out.island.length} island mods -> ${OUT}`)
  // A remnant mod's rating is saved under its lines (remnantKey).
  const now = new Set(out.remnant.map(r => r.lines.join('\n')))
  const gone = (old?.remnant ?? []).map(r => r.lines.join('\n')).filter(k => !now.has(k))
  if (gone.length) console.log(`remnant mods no longer in the file (check RENAMED_REMNANT_KEYS in map-mods/poe2/expedition.ts) (${gone.length}):\n  ${gone.join('\n  ')}`)
}

main().catch(e => { console.error(e); process.exit(1) })
