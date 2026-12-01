// Builds public/data/poe2/base-drops.json: the item level each PoE 2 gear base
// starts dropping at, from RePoE's PoE 2 export of the game's base items
// (https://repoe-fork.github.io/poe2/base_items.min.json, drop_level).
// Ctrl+Space's base cards (search/poe2/cards.ts) show it, as PoE 1's base
// tooltips do.
//
//   node scripts/build-poe2-base-drops.mjs
//
// The export is cached in .poe2-repoe-cache/; delete it to read it again.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/poe2/base-drops.json')
const CACHE = join(RENDERER, '.poe2-repoe-cache')
const URL = 'https://repoe-fork.github.io/poe2/base_items.min.json'
// Not gear a player looks up.
const SKIP = new Set(['HiddenItem', 'FishingRod'])
// The app's own PoE 2 item data: only bases it knows (the game files carry
// bases that aren't in the game yet).
const ITEMS = join(RENDERER, 'public/data/poe2/en/items.ndjson')

async function bases () {
  const file = join(CACHE, 'base_items.min.json')
  if (!existsSync(file)) {
    const res = await fetch(URL, { signal: AbortSignal.timeout(180_000) })
    if (!res.ok) throw new Error(`base items: ${res.status}`)
    mkdirSync(CACHE, { recursive: true })
    writeFileSync(file, await res.text())
  }
  return JSON.parse(readFileSync(file, 'utf8'))
}

export function readDrops (all, known) {
  const out = {}
  for (const b of Object.values(all)) {
    // "[DNT] Aged Axe": placeholders the game never drops.
    if (b.domain !== 'item' || b.release_state !== 'released' || !b.drop_level || !b.name || /^\[/.test(b.name) || SKIP.has(b.item_class) || !known.has(b.name)) continue
    // A name on two bases: the lower level.
    if (out[b.name] == null || b.drop_level < out[b.name]) out[b.name] = b.drop_level
  }
  return Object.fromEntries(Object.entries(out).sort(([a], [b]) => a.localeCompare(b)))
}

async function main () {
  const known = new Set(readFileSync(ITEMS, 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l)).filter(i => i.namespace === 'ITEM').map(i => i.name))
  const drops = readDrops(await bases(), known)
  const n = Object.keys(drops).length
  if (n < 500) throw new Error(`only ${n} bases read: has the export changed?`)
  writeFileSync(OUT, `{\n  "source": "${URL} (drop_level)",\n  "built": "${new Date().toISOString().slice(0, 10)}",\n  "drops": ${JSON.stringify(drops)}\n}\n`)
  console.log(`${n} bases -> ${OUT}`)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  main().catch(e => { console.error(e); process.exit(1) })
}
