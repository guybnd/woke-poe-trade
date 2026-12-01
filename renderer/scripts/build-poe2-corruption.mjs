// Builds public/data/poe2/corruption.json: every enchantment a Vaal Orb can
// add to a PoE 2 item, with the item tags it rolls on, from RePoE's PoE 2
// export of the game's mods (https://repoe-fork.github.io/poe2/mods.min.json,
// generation type "corrupted"). Ctrl+Space's Vaal Orb answers
// (search/poe2/corruption.ts) read it.
//
//   node scripts/build-poe2-corruption.mjs
//
// The export is cached in .poe2-corruption-cache/; delete it to read it again.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/poe2/corruption.json')
const CACHE = join(RENDERER, '.poe2-corruption-cache')
const URL = 'https://repoe-fork.github.io/poe2/mods.min.json'

async function mods () {
  const file = join(CACHE, 'mods.min.json')
  if (!existsSync(file)) {
    const res = await fetch(URL, { signal: AbortSignal.timeout(180_000) })
    if (!res.ok) throw new Error(`mods: ${res.status}`)
    mkdirSync(CACHE, { recursive: true })
    writeFileSync(file, await res.text())
  }
  return JSON.parse(readFileSync(file, 'utf8'))
}

// "[Resistances|Fire Resistance]" -> "Fire Resistance", "[Attack]" -> "Attack",
// "(20-10)% reduced" -> "(10-20)% reduced".
export function cleanText (text) {
  return text
    .replace(/\[([^\]|]+)\|([^\]]+)\]/g, '$2')
    .replace(/\[([^\]]+)\]/g, '$1')
    .replace(/\((\d+(?:\.\d+)?)-(\d+(?:\.\d+)?)\)/g, (m, a, b) => Number(a) > Number(b) ? `(${b}-${a})` : m)
}

export function readEnchants (all) {
  const byText = new Map()
  for (const [id, m] of Object.entries(all)) {
    if (m.generation_type !== 'corrupted' || m.domain !== 'item' || !m.text) continue
    const tags = (m.spawn_weights ?? []).filter(w => w.weight > 0 && w.tag !== 'default').map(w => w.tag)
    // A few are in the data with no item to roll on.
    if (!tags.length) continue
    // One line per mod: a two-line mod reads as one.
    const text = cleanText(m.text).split('\n').join(', ')
    const e = byText.get(text) ?? { text, tags: [], ids: [] }
    for (const t of tags) if (!e.tags.includes(t)) e.tags.push(t)
    e.ids.push(id)
    byText.set(text, e)
  }
  return [...byText.values()].map(e => ({ text: e.text, tags: e.tags.sort() })).sort((a, b) => a.text.localeCompare(b.text))
}

async function main () {
  const list = readEnchants(await mods())
  if (list.length < 60) throw new Error(`only ${list.length} enchantments read: has the export changed?`)
  const body = list.map(e => JSON.stringify(e)).join(',\n    ')
  writeFileSync(OUT, `{\n  "source": "${URL} (generation_type corrupted)",\n  "built": "${new Date().toISOString().slice(0, 10)}",\n  "enchants": [\n    ${body}\n  ]\n}\n`)
  console.log(`${list.length} enchantments -> ${OUT}`)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  main().catch(e => { console.error(e); process.exit(1) })
}
