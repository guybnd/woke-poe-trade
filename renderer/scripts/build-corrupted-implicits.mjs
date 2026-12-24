// Builds public/data/corrupted-implicits.json: every implicit a Vaal Orb can
// give a PoE 1 item, with the item level it needs and the game's own spawn
// weight, per item class. The Craft tool (web/woke/craft/implicits.ts) reads it.
//
//   node scripts/build-corrupted-implicits.mjs        (game files from GGG's patch servers)
//   node scripts/build-corrupted-implicits.mjs <dir>  (RePoE-shaped files, as build-craft-mods.mjs)
//
// Writes { v, source, built, texts, classes }:
//   texts: the lines with their ranges, two-line ones joined by "\n".
//   classes[item class] ("Two Hand Sword"): [text, level, weight], best chance first.
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { CLASSES, JEWEL_KINDS, load, modText, sources } from './build-mod-tiers.mjs'

const OUT = join(dirname(fileURLToPath(import.meta.url)), '../public/data/corrupted-implicits.json')

// The first of the mod's spawn tags the base has decides.
const spawn = (m, tags) => { for (const w of m.spawn_weights ?? []) if (w.tag === 'default' || tags.includes(w.tag)) return Number(w.weight) || 0; return 0 }

export function buildCorruptedImplicits (src) {
  const domains = new Map()
  for (const [cls] of Object.values(CLASSES)) domains.set(cls, 'item')
  for (const [cls, , domain] of Object.values(JEWEL_KINDS)) domains.set(cls, domain)
  const mods = Object.values(src.mods).filter(m => m.generation_type === 'corrupted')
  const texts = []
  const classes = {}
  for (const [cls, domain] of domains) {
    const bases = Object.values(src.base_items).filter(b => b.item_class === cls && b.release_state === 'released' && b.domain === domain)
    // The class's own tag too ("rune_dagger"), as build-mod-tiers.mjs.
    const own = cls.toLowerCase().replace(/ /g, '_')
    const rows = new Map()
    for (const m of mods) {
      if (m.domain !== domain) continue
      const weight = Math.max(0, ...bases.map(b => spawn(m, [...b.tags, own])))
      if (!weight) continue
      const text = modText(src, m.stats ?? [], m.grants_effects)
      if (!text) throw new Error(`a ${cls} corrupted implicit has no text`)
      if (!texts.includes(text)) texts.push(text)
      const key = `${text}|${m.required_level || 1}`
      const had = rows.get(key)
      if (had) had[2] += weight
      else rows.set(key, [texts.indexOf(text), m.required_level || 1, weight])
    }
    classes[cls] = [...rows.values()].sort((a, b) => b[2] - a[2] || a[0] - b[0])
  }
  return { texts, classes }
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const dir = process.argv[2]
  let version = ''
  if (!dir) version = (await (await import('../../scripts/game-data/game-data.mjs')).openGame('poe1')).version
  const built = buildCorruptedImplicits(sources(await load(dir)))
  const empty = Object.entries(built.classes).filter(([, r]) => r.length < 5).map(([c]) => c)
  if (empty.length) throw new Error(`hardly any corrupted implicits for ${empty.join(', ')}: the game data changed shape?`)
  const rows = Object.values(built.classes).reduce((n, r) => n + r.length, 0)
  if (existsSync(OUT)) console.log(`rows before: ${Object.values(JSON.parse(readFileSync(OUT, 'utf8')).classes).reduce((n, r) => n + r.length, 0)}`)
  writeFileSync(OUT, JSON.stringify({ v: 1, source: dir ? `files in ${dir}` : `game files ${version} (scripts/game-data)`, built: new Date().toISOString().slice(0, 10), ...built }))
  console.log(`${rows} rows, ${built.texts.length} texts -> ${OUT}`)
}
