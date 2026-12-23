// Builds public/data/poe2/waystone-mods.json: every PoE 2 waystone mod and
// precursor tablet mod. In PoE 2 each waystone mod also adds a fixed reward
// (more rarity, pack size, waystones, magic and rare monsters or monster
// effectiveness). Map mods (PoE 2) rates mods by family and shows those
// rewards on each row.
//
// From the game's own tables (scripts/game-data/poe2-waystone.mjs).
//
//   node scripts/build-poe2-waystone-mods.mjs
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/poe2/waystone-mods.json')

// Old first lines the game words differently now (its singular for a mod that
// only rolls 1, "an additional"): ratings saved under them move by
// RENAMED_KEYS in map-mods/poe2/waystone-rules.ts, so list them for a check.
function renamed (old, out) {
  const norm = l => l.toLowerCase().replace(/\ban additional\b/, '# additional').replace(/s\b/g, '')
  const lines = []
  for (const kind of ['waystone', 'tablet']) {
    const now = out[kind].map(r => r.lines[0])
    for (const r of old?.[kind] ?? []) {
      const was = r.lines[0]
      if (now.includes(was)) continue
      const to = now.filter(l => norm(l) === norm(was))
      lines.push(`${kind}: ${was} -> ${to.length ? to.join(' | ') : '(gone)'}`)
    }
  }
  return lines
}

async function main () {
  const old = existsSync(OUT) ? JSON.parse(readFileSync(OUT, 'utf8')) : null
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const { poe2WaystoneMods } = await import('../../scripts/game-data/poe2-waystone.mjs')
  const game = await openGame('poe2')
  const mods = await poe2WaystoneMods(game, old)
  if (mods.waystone.length < 30 || mods.tablet.length < 30) throw new Error(`only ${mods.waystone.length} waystone and ${mods.tablet.length} tablet mods read: has the game data changed?`)
  const out = { v: 1, source: `the game's tables (${game.version})`, built: new Date().toISOString().slice(0, 10), ...mods }
  writeFileSync(OUT, JSON.stringify(out) + '\n')
  console.log(`${out.waystone.length} waystone families, ${out.tablet.length} tablet mods -> ${OUT}`)
  const moved = renamed(old, out)
  if (moved.length) console.log(`first lines no longer in the file (check RENAMED_KEYS in map-mods/poe2/waystone-rules.ts) (${moved.length}):\n  ${moved.join('\n  ')}`)
}

main().catch(e => { console.error(e); process.exit(1) })
