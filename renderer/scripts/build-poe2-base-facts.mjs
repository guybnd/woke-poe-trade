// Builds src/web/woke/loot-filter/poe2/base-facts2.json: PoE 2's answer to
// PoE 1's base-facts.ts, [drop level, width, height] for every gear base,
// flask and charm, from public/data/poe2/base-drops.json (the game's drop
// levels) and the app's PoE 2 item data (sizes). The loot filter's Gear tab,
// levelling rules and matcher read it in PoE 2 (base-facts.ts baseFacts).
//
//   node scripts/build-poe2-base-facts.mjs
import { readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const DATA = join(RENDERER, 'public/data/poe2')
const OUT = join(RENDERER, 'src/web/woke/loot-filter/poe2/base-facts2.json')
// Item categories that are gear, flasks or charms (the rest has no base facts).
const KINDS = new Set(['Amulet', 'Ring', 'Belt', 'Body Armour', 'Boots', 'Gloves', 'Helmet', 'Buckler', 'Shield', 'Focus', 'Quiver',
  'Bow', 'Crossbow', 'Dagger', 'Flail', 'One Hand Axe', 'One Hand Mace', 'One Hand Sword', 'Sceptre', 'Spear', 'Staff', 'Talisman',
  'TrapTool', 'Two Hand Axe', 'Two Hand Mace', 'Two Hand Sword', 'Wand', 'Warstaff', 'Flask', 'Charm'])

export function buildFacts (items, drops) {
  const out = {}
  for (const i of items) {
    if (i.namespace !== 'ITEM' || !KINDS.has(i.craftable?.category) || /^\[/.test(i.name)) continue
    const drop = drops[i.name]
    if (drop == null) continue
    out[i.name] = [drop, i.w ?? 1, i.h ?? 1]
  }
  return Object.fromEntries(Object.entries(out).sort(([a], [b]) => a.localeCompare(b)))
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const items = readFileSync(join(DATA, 'en/items.ndjson'), 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l))
  const drops = JSON.parse(readFileSync(join(DATA, 'base-drops.json'), 'utf8')).drops
  const facts = buildFacts(items, drops)
  writeFileSync(OUT, JSON.stringify(facts).replace(/\],"/g, '],\n"') + '\n')
  console.log(`${Object.keys(facts).length} bases -> ${OUT}`)
}
