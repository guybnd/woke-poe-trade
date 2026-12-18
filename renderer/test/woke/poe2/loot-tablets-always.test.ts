// Precursor tablets show at every strictness, in their own Loot sections
// (Precursor tablets, Unique tablets), and an item with no price now or last
// league always shows (Guy, 18 Dec). PoE 1's side: filter-loot-price-audit.test.ts
// and loot-unpriced-shows.test.ts.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import * as Data from '@/assets/data'
import { composeFilter } from '@/web/woke/loot-filter/compose'
import { DEFAULT_BUILD_RULES } from '@/web/woke/loot-filter/build-rules'
import { defaultPresets } from '@/web/woke/loot-filter/presets'
import { ALL_CATEGORIES, kindOf, sectionMode } from '@/web/woke/loot-filter/currency-weights'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { ownTables2 } from '@/web/woke/loot-filter/own-lists2'
import * as ownRules from '@/web/woke/loot-filter/own-rules'
import { lookups2 } from '@/web/woke/loot-filter/prices2'
import { matchItem } from '@/web/woke/loot-filter/match'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { keepGameNames, readFilterNames } from '@/web/woke/loot-filter/poe2/filter-names'
import type { Poe2DataItem } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import type { OwnTables } from '@/web/woke/loot-filter/own-lists'
import { fixture } from '../../helpers/game-data'

const DATA = path.join(__dirname, '../../../public/data/poe2')
const NAMES = readFilterNames(JSON.parse(fs.readFileSync(path.join(DATA, 'filter-names.json'), 'utf8')))!
const DAY1 = JSON.parse(fs.readFileSync(path.join(DATA, 'day1-prices.json'), 'utf8')) as { divineChaos: number, items: Array<[string, string, string, number]> }

let own: OwnTables
let items: Poe2DataItem[]
beforeAll(async () => {
  Data.useGameData('poe2')
  await Data.init('en')
  lootGame.value = 'poe2'
  items = [...Data.ITEMS_ITERATOR('"namespace":"')] as unknown as Poe2DataItem[]
  own = ownTables2(items, DAY1.items, ownRules)!
}, 60000)
afterAll(() => { lootGame.value = 'poe1' })

const UNIQUES = JSON.parse(fs.readFileSync(path.join(DATA, 'uniques.json'), 'utf8')) as { uniques: Record<string, { base: string, restricted?: true }> }
const restricted = (name: string) => Boolean(UNIQUES.uniques[name]?.restricted)

// Unique prices for the unique tests, in exalts (real uniques on real bases).
const UNIQUE_EX: Record<string, number> = {
  // Amethyst Ring: two cheap world uniques, a chase, and Veilpiercer (boss only).
  'Blackflame': 5,
  "Ming's Heart": 3,
  'Original Sin': 400,
  'Veilpiercer': 40,
  // Solar Amulet: world uniques and Immaculate Adherence (boss only), no chase.
  'Beacon of Azis': 4,
  'Fireflower': 6,
  'Immaculate Adherence': 30,
  // Grand Cuisses: only Ab Aeterno, the Arbiter of Ash's.
  'Ab Aeterno': 25
}

// poe.ninja as the day-one table has it, in chaos (lookups2 turns it into exalts).
function prices (uniqueEx: Record<string, number> = {}, itemEx: Record<string, number> = {}) {
  const div = new Map(DAY1.items.filter(r => !r[2]).map(r => [r[1], r[3]]))
  const chaos = (name: string) => div.has(name) ? div.get(name)! * DAY1.divineChaos : null
  const exaltDiv = div.get('Exalted Orb')!
  const exalt = exaltDiv * DAY1.divineChaos
  return lookups2({
    exalt,
    item: name => name in itemEx ? itemEx[name] * exalt : chaos(name),
    unique: name => name in uniqueEx ? uniqueEx[name] * exalt : chaos(name),
    uniquesOn: b => own.bases?.().get(b) ?? [],
    restricted
  })
}

function compose (level = '3-STRICT', uniqueEx: Record<string, number> = {}, tweak?: (p: ReturnType<typeof defaultPresets>) => void, itemEx: Record<string, number> = {}) {
  const p = defaultPresets()
  p.currency.on = true
  p.weights.on = true
  tweak?.(p)
  const l = prices(uniqueEx, itemEx)
  return composeFilter(`#TYPE: ${level}`, {
    presets: p,
    rules: [],
    edits: [],
    buildRules: { ...DEFAULT_BUILD_RULES },
    build: null,
    moves: [],
    safetyNet: { on: true, minChaos: 20 },
    prices: { lookup: l.lookup, loot: l.loot, safety: null, breakdown: null },
    dustList: null,
    heldBack: () => false,
    stackHeld: () => false,
    own,
    ownBase: true,
    game: 'poe2',
    gameNames: d => keepGameNames(d, NAMES)
  })
}


const copy = (lines: string[]) => lines.join('\n')
const facts = (text: string, areaLevel = 80) => ({ ...itemFacts(text, null), areaLevel })
const LEVELS = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']
const plain = (cls: string, base: string) => copy([`Item Class: ${cls}`, 'Rarity: Normal', base, '--------', 'Item Level: 80'])
const TABLETS = ['Abyss Tablet', 'Breach Tablet', 'Delirium Tablet', 'Expedition Tablet', 'Irradiated Tablet', 'Overseer Tablet', 'Ritual Tablet', 'Temple Tablet']
const CALAMITY = ['Primary Calamity Fragment', 'Secondary Calamity Fragment', 'Tertiary Calamity Fragment']

describe('Precursor tablets: their own section, always shown (PoE 2)', () => {
  it('lists every plain tablet in Precursor tablets, Always show by default', () => {
    for (const t of TABLETS) expect(own.lists.find(r => r[0] === t)?.[2], t).toBe('p2->tablets2')
    expect(ALL_CATEGORIES.find(c => c.id === 'tablets2')?.name).toBe('Precursor tablets')
    expect(kindOf('tablets2')).toBe('fragments')
    expect(sectionMode(defaultCurrency(), 'tablets2')).toBe('always')
    expect(kindOf('uniqtablet2')).toBe('uniques')
    expect(sectionMode(defaultCurrency(), 'uniqtablet2')).toBe('always')
  })

  // Guy 18 Dec: an Irradiated Tablet at 0.3 ex hid with Small off.
  it('shows tablets at every strictness, priced cheap and with Small and Normal off', () => {
    const hidden: string[] = []
    for (const level of LEVELS) {
      const doc = compose(level, {}, p => { p.currency.offBy = { all: [1, 2] } }, { 'Irradiated Tablet': 0.3 }).doc
      for (const t of TABLETS) {
        const m = matchItem(doc, facts(plain('Tablet', t)))
        if (m.visibility !== 'Show') hidden.push(`${t} @ ${level}: ${m.visibility} ${m.final?.block.type}`)
      }
      for (const f of ['TabletMagic.txt', 'TabletRareRemnant.txt', 'TabletCorruptedFiveMods.txt']) {
        const m = matchItem(doc, facts(fixture(`poe2/${f}`)))
        if (m.visibility !== 'Show') hidden.push(`${f} @ ${level}: ${m.visibility}`)
      }
    }
    expect(hidden).toEqual([])
  })

  it('gives unique tablets their own rows in Unique tablets, shown at every strictness', () => {
    const unique = copy(['Item Class: Tablet', 'Rarity: Unique', 'Visions of Paradise', 'Irradiated Tablet', '--------', 'Item Level: 80'])
    const hidden: string[] = []
    for (const level of LEVELS) {
      const c = compose(level, { 'Visions of Paradise': 0.2 }, p => { p.currency.offBy = { all: [1, 2] } })
      const row = c.currencyItems.find(i => i.name === 'Unique Irradiated Tablet')
      expect(row?.cat, level).toBe('uniqtablet2')
      // The plain tablet keeps its own row.
      expect(c.currencyItems.find(i => i.name === 'Irradiated Tablet')?.cat, level).toBe('tablets2')
      const m = matchItem(c.doc, facts(unique))
      if (m.visibility !== 'Show' || !/uniqtablet2$/.test(m.final?.block.comment ?? '')) hidden.push(`${level}: ${m.visibility} ${m.final?.block.comment}`)
    }
    expect(hidden).toEqual([])
  })
})

// Guy 18 Dec: "we should show if we do not know price" (Calamity fragments hid).
describe('an item with no price now or last league shows (PoE 2)', () => {
  it('Calamity fragments show at every strictness, with Small off', () => {
    const hidden: string[] = []
    for (const level of LEVELS) {
      const c = compose(level, {}, p => { p.currency.offBy = { all: [1] } })
      for (const n of CALAMITY) {
        expect(c.currencyItems.find(i => i.name === n)?.none, n).toBe(true)
        const m = matchItem(c.doc, facts(plain('Pinnacle Keys', n)))
        if (m.visibility !== 'Show') hidden.push(`${n} @ ${level}: ${m.visibility}`)
      }
    }
    expect(hidden).toEqual([])
  })

  it('still hides one in a section you set to Always hide', () => {
    const doc = compose('3-STRICT', {}, p => { p.currency.catMode = { frag2: 'off' } }).doc
    expect(matchItem(doc, facts(plain('Pinnacle Keys', 'Primary Calamity Fragment'))).visibility).toBe('Hide')
  })
})
