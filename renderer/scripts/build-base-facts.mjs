// PoE 1's gear base facts (drop level and size) and full stack sizes for the
// loot filter, from the game's own files (scripts/game-data):
//
//   node scripts/build-base-facts.mjs
//
// Rewrites the tables in src/web/woke/loot-filter/base-facts.ts and
// stack-sizes.ts; rerun when a league adds bases or currency. The bases are
// the item data's (public/data/en/items.ndjson) of the item classes the table
// has; a name the game or the item data no longer has keeps its row, for rules
// and old copies that still name it. Divination cards' sets come from their own
// table, and a stack of 10 is the default, so neither is listed.
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = path.join(path.dirname(fileURLToPath(import.meta.url)), '..')
const FILTER = path.join(RENDERER, 'src/web/woke/loot-filter')

// DEFAULT_STACK in stack-sizes.ts (a test holds them equal).
export const DEFAULT_STACK = 10

// Copies of a base that doesn't drop: a retired version that kept its name
// (four quivers), and the Royale mode's.
const isSpare = b => b.tags.some(t => t === 'trade_market_legacy_item' || t === 'not_for_sale') || /Royale/.test(b.id)

/**
 * @param {Array<{ id: string, name: string, cls: string, tags: string[], level: number, w: number, h: number }>} bases
 * @param {Record<string, [number, number, number]>} old the table now
 * @param {Set<string>} known the base names the item data has
 * @returns {Record<string, [number, number, number]>}
 */
export function baseFactRows (bases, old, known) {
  const best = new Map()
  for (const b of bases) {
    const was = best.get(b.name)
    // Of a name's live copies the highest level one (tinctures have two).
    if (!was || (isSpare(was) && !isSpare(b)) || (isSpare(was) === isSpare(b) && b.level > was.level)) best.set(b.name, b)
  }
  const classes = new Set(Object.keys(old).map(n => best.get(n)?.cls).filter(Boolean))
  const out = { ...old }
  for (const [name, b] of best) {
    if (known.has(name) && (name in old || (classes.has(b.cls) && !isSpare(b)))) out[name] = [b.level, b.w, b.h]
  }
  return out
}

/** Every stackable item's full stack but the default's, a retired name's as it was. */
export function stackRows (currency, old) {
  const out = { ...old }
  const size = new Map()
  for (const { name, stack } of currency) {
    if (!name || /\[|DNT|UNUSED/i.test(name) || !(stack > 0)) continue
    size.set(name, Math.max(size.get(name) ?? 0, stack))
  }
  for (const [name, stack] of size) out[name] = stack
  return Object.fromEntries(Object.entries(out).filter(([, stack]) => stack !== DEFAULT_STACK))
}

const byName = (a, b) => a < b ? -1 : a > b ? 1 : 0
const quote = s => s.includes("'") ? JSON.stringify(s) : `'${s}'`

function replaceTable (file, head, body) {
  const at = path.join(FILTER, file)
  const text = fs.readFileSync(at, 'utf8')
  const eol = text.includes('\r\n') ? '\r\n' : '\n'
  const from = text.indexOf(head)
  const to = text.indexOf(`${eol}}`, from)
  if (from < 0 || to < 0) throw new Error(`${file}: no table to replace`)
  fs.writeFileSync(at, text.slice(0, from + head.length) + eol + body.join(`,${eol}`) + text.slice(to))
}

if (process.argv[1] && fileURLToPath(import.meta.url) === path.resolve(process.argv[1])) {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const game = await openGame('poe1')
  const [items, classes, tags, currency] = await Promise.all([
    game.table('BaseItemTypes', ['Id', 'Name', 'ItemClassesKey', 'TagsKeys', 'DropLevel', 'Width', 'Height']),
    game.table('ItemClasses', ['Id']),
    game.table('Tags', ['Id']),
    game.table('CurrencyItems', ['BaseItemTypesKey', 'StackSize'])
  ])
  const bases = items.filter(b => b.Name).map(b => ({
    id: b.Id, name: b.Name.trim(), cls: classes[b.ItemClassesKey]?.Id, tags: b.TagsKeys.map(t => tags[t]?.Id), level: b.DropLevel, w: b.Width, h: b.Height
  }))
  const known = new Set(fs.readFileSync(path.join(RENDERER, 'public/data/en/items.ndjson'), 'utf8').split(/\r?\n/).filter(Boolean).map(l => JSON.parse(l)).filter(i => i.namespace === 'ITEM').map(i => i.refName))

  const factsText = fs.readFileSync(path.join(FILTER, 'base-facts.ts'), 'utf8')
  const factsHead = 'export const BASE_FACTS: Readonly<Record<string, readonly [number, number, number]>> = {'
  const oldFacts = Object.fromEntries([...factsText.slice(factsText.indexOf(factsHead)).matchAll(/^ {2}(?:'([^']+)'|"([^"]+)"): \[(\d+), (\d+), (\d+)\]/gm)].map(m => [m[1] ?? m[2], [Number(m[3]), Number(m[4]), Number(m[5])]]))
  const facts = baseFactRows(bases, oldFacts, known)
  replaceTable('base-facts.ts', factsHead, Object.keys(facts).sort(byName).map(n => `  ${quote(n)}: [${facts[n].join(', ')}]`))

  const stackText = fs.readFileSync(path.join(FILTER, 'stack-sizes.ts'), 'utf8')
  const stackHead = 'const BY_SIZE: Record<number, string[]> = {'
  const oldStacks = {}
  for (const m of stackText.matchAll(/^ {2}(\d+): \[(.*)\]/gm)) for (const n of m[2].matchAll(/'([^']+)'|"([^"]+)"/g)) oldStacks[n[1] ?? n[2]] = Number(m[1])
  const stacks = stackRows(currency.map(c => ({ item: items[c.BaseItemTypesKey], stack: c.StackSize })).filter(c => c.item && classes[c.item.ItemClassesKey]?.Id !== 'DivinationCard')
    .map(c => ({ name: c.item.Name.trim(), stack: c.stack })), oldStacks)
  const sizes = new Map()
  for (const n of Object.keys(stacks).sort(byName)) sizes.set(stacks[n], [...sizes.get(stacks[n]) ?? [], n])
  replaceTable('stack-sizes.ts', stackHead, [...sizes.keys()].sort((a, b) => a - b).map(s => `  ${s}: [${sizes.get(s).map(quote).join(', ')}]`))

  console.log(`patch ${game.version}: ${Object.keys(facts).length} bases (${Object.keys(oldFacts).length} before), ${Object.keys(stacks).length} stack sizes (${Object.keys(oldStacks).length} before)`)
  for (const n of Object.keys(facts)) if (String(facts[n]) !== String(oldFacts[n])) console.log(`  ${n}: ${oldFacts[n] ?? 'new'} -> ${facts[n]}`)
  const moved = Object.keys(oldStacks).filter(n => (stacks[n] ?? DEFAULT_STACK) !== oldStacks[n])
  console.log(`  stacks changed (${moved.length}): ${moved.map(n => `${n} ${oldStacks[n]}->${stacks[n] ?? DEFAULT_STACK}`).join(', ')}`)
  const added = Object.keys(stacks).filter(n => !(n in oldStacks))
  console.log(`  stacks new (${added.length}): ${added.map(n => `${n} ${stacks[n]}`).join(', ')}`)
}
