// Builds public/data/poe2/corruption.json: every enchantment a Vaal Orb can
// add to a PoE 2 item, with the item tags it rolls on, from the game's mods
// (generation type "corrupted") and base items (which item classes roll each),
// read by scripts/game-data/poe2-sources.mjs; with --repoe from RePoE's PoE 2
// export of them (https://repoe-fork.github.io/poe2/mods.min.json). Ctrl+Space's Vaal Orb answers
// (search/poe2/corruption.ts) read it.
//
//   node scripts/build-poe2-corruption.mjs [--repoe]
//
// RePoE's export is cached in .poe2-repoe-cache/; delete it to read it again.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { openPoe2Sources } from '../../scripts/game-data/poe2-sources.mjs'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/poe2/corruption.json')
const CACHE = join(RENDERER, '.poe2-repoe-cache')
const URL = 'https://repoe-fork.github.io/poe2/mods.min.json'
const BASES = 'https://repoe-fork.github.io/poe2/base_items.min.json'
const ITEMS = join(RENDERER, 'public/data/poe2/en/items.ndjson')
// The item classes a Vaal Orb's enchantments go on.
const GEAR = new Set(['One Hand Sword', 'Two Hand Sword', 'One Hand Axe', 'Two Hand Axe', 'One Hand Mace', 'Two Hand Mace', 'Spear', 'Dagger', 'Claw', 'Warstaff', 'Flail', 'Wand', 'Staff', 'Bow', 'Crossbow', 'Sceptre', 'Talisman', 'TrapTool', 'Body Armour', 'Helmet', 'Gloves', 'Boots', 'Shield', 'Buckler', 'Focus', 'Quiver', 'Amulet', 'Ring', 'Belt', 'Jewel'])
// Jewels are their own mod domain (the game's 11, "other_11" in poe2-sources;
// RePoE calls it "misc"): their Vaal enchants (attributes, resistances, Immune
// to Maim...) roll only there, and gear's only on gear.
const JEWEL_DOMAINS = new Set(['other_11', 'misc'])
export const domainOk = (domain, cls) => cls === 'Jewel' ? JEWEL_DOMAINS.has(domain) : domain === 'item'
// 1.0 split Shield into three classes; the app keeps them one Shield (as the
// item data's category does: poe2-item-build.mjs).
export const CLASS_OF = { TowerShield: 'Shield', CrestShield: 'Shield', Targe: 'Shield' }
export const gearClass = (itemClass) => {
  const cls = CLASS_OF[itemClass] ?? itemClass
  return GEAR.has(cls) ? cls : null
}

async function cached (url) {
  const file = join(CACHE, url.slice(url.lastIndexOf('/') + 1))
  if (!existsSync(file)) {
    const res = await fetch(url, { signal: AbortSignal.timeout(180_000) })
    if (!res.ok) throw new Error(`${url}: ${res.status}`)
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

// The game rolls a mod on a base by the first of the mod's spawn weights whose
// tag the base has: weight 0 there means never, whatever comes later.
export function rollsOn (mod, tags) {
  for (const w of mod.spawn_weights ?? []) if (w.tag === 'default' || tags.includes(w.tag)) return w.weight > 0 ? w.tag : null
  return null
}

// Each enchantment with the item classes that roll it. `on`: class -> null
// when every base of the class rolls it, else the tag that lets some bases
// ("dex_armour": its Evasion bases).
export function readEnchants (all, bases) {
  const byText = new Map()
  for (const m of Object.values(all)) {
    if (m.generation_type !== 'corrupted' || !m.text) continue
    const on = {}
    for (const [cls, list] of bases) {
      if (!domainOk(m.domain, cls)) continue
      const tags = new Set()
      let n = 0
      for (const b of list) {
        const t = rollsOn(m, b)
        if (t) { n++; tags.add(t) }
      }
      if (n) on[cls] = n === list.length ? null : [...tags].sort().join(',')
    }
    // A few are in the data with no item to roll on.
    if (!Object.keys(on).length) continue
    // One line per mod: a two-line mod reads as one.
    const text = cleanText(m.text).split('\n').join(', ')
    const e = byText.get(text) ?? { text, on: {} }
    for (const [cls, only] of Object.entries(on)) {
      // Two mods with one text: all bases if either says so.
      if (!(cls in e.on) || only === null) e.on[cls] = only
    }
    byText.set(text, e)
  }
  return [...byText.values()]
    .map(e => ({ text: e.text, on: Object.fromEntries(Object.entries(e.on).sort(([a], [b]) => a.localeCompare(b))) }))
    .sort((a, b) => a.text.localeCompare(b.text))
}

// Gear bases by item class, each base its tag list: only bases the app's item
// data has (the game files carry ones not in the game).
function gearBases (all) {
  const known = new Set(readFileSync(ITEMS, 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l)).filter(i => i.namespace === 'ITEM').map(i => i.name))
  const out = new Map()
  for (const b of Object.values(all)) {
    const cls = gearClass(b.item_class)
    if (!cls || !domainOk(b.domain, cls) || b.release_state !== 'released' || !known.has(b.name)) continue
    out.set(cls, [...out.get(cls) ?? [], b.tags])
  }
  return out
}

async function main () {
  const repoe = process.argv.includes('--repoe')
  const game = repoe ? null : await openPoe2Sources()
  const list = readEnchants(repoe ? await cached(URL) : game.mods, gearBases(repoe ? await cached(BASES) : game.baseItems))
  if (list.length < 60) throw new Error(`only ${list.length} enchantments read: has the export changed?`)
  const body = list.map(e => JSON.stringify(e)).join(',\n    ')
  writeFileSync(OUT, `{\n  "source": "${repoe ? `${URL} (generation_type corrupted), ${BASES} (item classes)` : "the game's Mods (corrupted) and BaseItemTypes (item classes)"}",\n  "built": "${new Date().toISOString().slice(0, 10)}",\n  "enchants": [\n    ${body}\n  ]\n}\n`)
  console.log(`${list.length} enchantments -> ${OUT}`)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  main().catch(e => { console.error(e); process.exit(1) })
}
