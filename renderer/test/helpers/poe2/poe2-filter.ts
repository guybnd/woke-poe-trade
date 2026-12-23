// Our PoE 2 filter as a new player gets it, for tests that run PoE 2 items
// through it: the PoE 2 skeleton, Loot rules priced from the day-one table,
// the base facts and ranks the store loads with the filter. Call
// setupPoe2Filter() in beforeAll and teardownPoe2Filter() in afterAll.
import fs from 'fs'
import path from 'path'
import * as Data from '@/assets/data'
import { composeFilter } from '@/web/woke/loot-filter/compose'
import { DEFAULT_BUILD_RULES } from '@/web/woke/loot-filter/build-rules'
import { defaultPresets } from '@/web/woke/loot-filter/presets'
import { ownTables2 } from '@/web/woke/loot-filter/own-lists2'
import * as ownRules from '@/web/woke/loot-filter/own-rules'
import { lookups2 } from '@/web/woke/loot-filter/prices2'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { matchItem, settleDoc } from '@/web/woke/loot-filter/match'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { setBaseFacts2 } from '@/web/woke/loot-filter/base-facts'
import { ranks2, setBaseRanks2 } from '@/web/woke/loot-filter/base-ranks'
import { filterNames, keepGameNames, readFilterNames } from '@/web/woke/loot-filter/poe2/filter-names'
import type { Poe2DataItem } from '@/web/woke/loot-filter/item-lists2'
import type { OwnTables } from '@/web/woke/loot-filter/own-lists'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'

const DATA = path.join(__dirname, '../../../public/data/poe2')
const SRC = path.join(__dirname, '../../../src/web/woke/loot-filter/poe2')
export const NAMES = readFilterNames(JSON.parse(fs.readFileSync(path.join(DATA, 'filter-names.json'), 'utf8')))!
const DAY1 = JSON.parse(fs.readFileSync(path.join(DATA, 'day1-prices.json'), 'utf8')) as { divineChaos: number, items: Array<[string, string, string, number]> }
const UNIQUES = JSON.parse(fs.readFileSync(path.join(DATA, 'uniques.json'), 'utf8')) as { uniques: Record<string, { base: string, restricted?: true }> }

export const poe2 = { items: [] as Poe2DataItem[], own: null as OwnTables | null }

export async function setupPoe2Filter () {
  Data.useGameData('poe2')
  await Data.init('en')
  lootGame.value = 'poe2'
  // As the app has them once the filter loads (filter-names.ts loadFilterNames).
  filterNames.value = NAMES
  poe2.items = [...Data.ITEMS_ITERATOR('"namespace":"')] as unknown as Poe2DataItem[]
  poe2.own = ownTables2(poe2.items, DAY1.items, ownRules, DAY1.divineChaos)!
  setBaseFacts2(JSON.parse(fs.readFileSync(path.join(SRC, 'base-facts2.json'), 'utf8')))
  setBaseRanks2(ranks2(JSON.parse(fs.readFileSync(path.join(SRC, 'shadow/base-ranks2.json'), 'utf8')), JSON.parse(fs.readFileSync(path.join(SRC, 'shadow/new-bases10.json'), 'utf8')).bases))
}
export function teardownPoe2Filter () {
  lootGame.value = 'poe1'
  filterNames.value = null
}

export function poe2Prices () {
  const div = new Map(DAY1.items.filter(r => !r[2]).map(r => [r[1], r[3]]))
  const chaos = (name: string) => div.has(name) ? div.get(name)! * DAY1.divineChaos : null
  return lookups2({ exalt: 1, item: chaos, unique: chaos, uniquesOn: b => poe2.own?.bases?.().get(b) ?? [], restricted: n => Boolean(UNIQUES.uniques[n]?.restricted) })
}

export type Presets = ReturnType<typeof defaultPresets>
export function poe2Filter (level = '3-STRICT', tweak?: (p: Presets) => void, build: Parameters<typeof composeFilter>[1]['build'] = null): FilterDoc {
  return poe2Composed(level, tweak, build).doc
}
export function poe2Composed (level = '3-STRICT', tweak?: (p: Presets) => void, build: Parameters<typeof composeFilter>[1]['build'] = null, net2: Parameters<typeof composeFilter>[1]['prices']['net2'] = null, more: Partial<Parameters<typeof composeFilter>[1]> = {}) {
  const p = defaultPresets()
  p.currency.on = true
  p.weights.on = true
  tweak?.(p)
  const l = poe2Prices()
  // Settled, as the store does with a finished filter.
  const out = composeFilter(`#TYPE: ${level}`, {
    presets: p,
    rules: [],
    edits: [],
    buildRules: { ...DEFAULT_BUILD_RULES },
    build,
    moves: [],
    safetyNet: { on: true, minChaos: 20 },
    prices: { lookup: l.lookup, loot: l.loot, safety: null, breakdown: null, net2 },
    dustList: null,
    heldBack: () => false,
    stackHeld: () => false,
    own: poe2.own,
    ownBase: true,
    game: 'poe2',
    gameNames: d => keepGameNames(d, NAMES),
    ...more
  })
  settleDoc(out.doc)
  return out
}

// The same on a league's first day: nothing has a price.
export function poe2Unpriced (level: string): FilterDoc {
  const l = lookups2({ exalt: 1, item: () => null, unique: () => null, uniquesOn: b => poe2.own?.bases?.().get(b) ?? [], restricted: n => Boolean(UNIQUES.uniques[n]?.restricted) })
  return poe2Composed(level, undefined, null, null, { prices: { lookup: l.lookup, loot: l.loot, safety: null, breakdown: null, net2: null } }).doc
}

// An item copied in PoE 2 ("Item Class: Boots" ...), as the matcher reads it.
export function drop (lines: string[], areaLevel: number) {
  return { ...itemFacts(lines.join('\n'), null), areaLevel }
}
export function verdict (doc: FilterDoc, lines: string[], areaLevel: number) {
  const m = matchItem(doc, drop(lines, areaLevel))
  const b = m.final?.block
  return { visibility: m.visibility, type: b?.type ?? null, tier: b?.tier ?? null, note: (b?.comment ?? '').replace(/^.*?woke: [^,]+, /, ''), block: b }
}
