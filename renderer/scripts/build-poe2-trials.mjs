// Builds public/data/poe2/trials.json: the Trial of Chaos modifiers (each
// tier's line) and the Trial of the Sekhemas afflictions (Minor or Major).
// Ctrl+Space's trial guide (search/poe2/trials.ts) rates them. Inscribed
// Ultimatums carry no modifiers on the item: the trial offers them round by
// round, so the guide is where they're looked up.
//
//   node scripts/build-poe2-trials.mjs
//
// From the game's own tables (scripts/game-data/poe2-trials.mjs).
import { writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/poe2/trials.json')

async function main () {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const { poe2Trials } = await import('../../scripts/game-data/poe2-trials.mjs')
  const game = await openGame('poe2')
  const data = { source: `the game's tables (${game.version}): UltimatumModifiers and SanctumPersistentEffects`, fetched: new Date().toISOString().slice(0, 10), ...await poe2Trials(game) }
  if (data.chaos.length < 50 || data.afflictions.length < 20) throw new Error(`too few rows: ${data.chaos.length} modifiers, ${data.afflictions.length} afflictions: has the game data changed?`)
  writeFileSync(OUT, JSON.stringify(data, null, 1) + '\n')
  console.log(`${OUT}: ${data.chaos.length} Trial of Chaos modifiers, ${data.afflictions.length} afflictions`)
}

main().catch(e => { console.error(e); process.exit(1) })
