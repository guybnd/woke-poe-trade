// PoE 2 1.0 before NeverSink's 1.0 filter (Guy's picks newbases, newweapons,
// safety): the written filter ranks 1.0's new rare bases by their nearest 0.5
// base, tiers swords, daggers, axes and flails beside maces, and never hides
// what poe.ninja prices over the line. On NeverSink 2 0.10.4a's real files,
// all seven strictness levels, with real PoE 2 bases; the game must take
// every file (validateFilter).
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import { validateFilter } from '@/web/woke/loot-filter/validate'
import { SAFETY_RULE_TYPE } from '@/web/woke/loot-filter/safety'
import { applyEdits2, defaultPoe2Loot, normalizePoe2Loot } from '@/web/woke/loot-filter/poe2/edits'
import { filterNames, readFilterNames } from '@/web/woke/loot-filter/poe2/filter-names'
import { matchItem2 } from '@/web/woke/loot-filter/poe2/match'
import { nsRanks } from '@/web/woke/loot-filter/poe2/gear2'
import { ESTIMATES2, addNewWeaponClasses, knowsV1, launchRanks2 } from '@/web/woke/loot-filter/poe2/launch-ranks2'
import { safetyNet2 } from '@/web/woke/loot-filter/poe2/safety2'
import type { Prices2 } from '@/web/woke/loot-filter/poe2/safety2'
import { readLists2 } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import type { Poe2DataItem } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import { facts2 } from '@/web/woke/loot-filter/poe2/shadow/sweep'
import { newRule } from '@/web/woke/loot-filter/rules'

const DATA = path.join(__dirname, '../../../public/data/poe2')
const FIX = path.join(__dirname, '../../../../testing/fixtures')
const LEVELS = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']
const names = readFilterNames(JSON.parse(fs.readFileSync(path.join(DATA, 'filter-names.json'), 'utf8')))!
const items = fs.readFileSync(path.join(DATA, 'en/items.ndjson'), 'utf8').trim().split('\n').map(l => JSON.parse(l) as Poe2DataItem)
const lists = readLists2(items)
const ns: FilterDoc[] = LEVELS.map(l => parseFilter(zlib.gunzipSync(fs.readFileSync(path.join(FIX, `filters/neversink2/${l}.filter.gz`))).toString('utf8')))
const STRICT = 3

beforeAll(() => { filterNames.value = names })
afterAll(() => { filterNames.value = null })

const rare = (base: string, itemClass: string, areaLevel = 79) =>
  facts2({ name: base, baseType: base, itemClass, rarity: 'Rare', itemLevel: 82, identified: false, corrupted: false, areaLevel })
const shown = (doc: FilterDoc, f: ReturnType<typeof rare>) => matchItem2(doc, f).visibility !== 'Hide'

describe('newbases: 1.0 rare bases at their nearest 0.5 base\'s rank', () => {
  it('estimates every new gear base with a ranked 0.5 peer (not just 10)', () => {
    expect(ESTIMATES2.size).toBeGreaterThan(60)
    // Since NeverSink 2 1.0.0: his own 1.0 rank (scripts/poe2-seed-base-ranks.mjs).
    expect(ESTIMATES2.get('Archon Crown')).toMatchObject({ rank: 3, from: 'NeverSink 2 1.0.0' })
    expect(ESTIMATES2.get('Abyssal Cuirass')?.rank).toBe(2)
    expect(ESTIMATES2.get('Aureate Targe')?.rank).toBe(4)
  })

  it('an item level 82 rare Archon Crown in a T11 waystone shows at Strict, like its 0.5 peer', () => {
    const doc = applyEdits2(ns[STRICT], defaultPoe2Loot())
    expect(shown(doc, rare('Archon Crown', 'Helmets'))).toBe(true)
    expect(shown(doc, rare('Inquisitor Crown', 'Helmets'))).toBe(true)
    expect(nsRanks(doc).get('Archon Crown')).toBe(3)
    // Every level: the new base does what its peer does.
    for (const [i, src] of ns.entries()) {
      const d = applyEdits2(src, defaultPoe2Loot())
      expect(shown(d, rare('Archon Crown', 'Helmets')), LEVELS[i]).toBe(shown(d, rare('Inquisitor Crown', 'Helmets')))
    }
  })

  it('your Gear page rank wins over the estimate', () => {
    const doc = applyEdits2(ns[STRICT], { ...defaultPoe2Loot(), gearRanks: { 'Archon Crown': 5 } })
    expect(shown(doc, rare('Archon Crown', 'Helmets'))).toBe(false)
  })

  it('NeverSink\'s own rank wins once it ranks a base', () => {
    const src = parseFilter(zlib.gunzipSync(fs.readFileSync(path.join(FIX, 'filters/neversink2/3-STRICT.filter.gz'))).toString('utf8'))
    const t1 = src.blocks.find(b => b.type === 'rr' && b.tier?.startsWith('t1'))!
    t1.conditions.find(c => c.key === 'BaseType')!.values.push('Archon Crown')
    expect(launchRanks2(src).has('Archon Crown')).toBe(false)
    expect(nsRanks(applyEdits2(src, defaultPoe2Loot())).get('Archon Crown')).toBe(1)
    // A base 0.10.4a already ranks (Roaring Talisman, in a T4 list) keeps its rank.
    expect(launchRanks2(ns[STRICT]).has('Roaring Talisman')).toBe(false)
  })

  it('a NeverSink file that knows 1.0 gets no estimates and no extra classes', () => {
    const src = parseFilter('Show # $type->rr $tier->t5_other\n\tRarity Rare\n\tClass == "Tower Shields" "One Hand Maces"\n\tSetFontSize 35\n')
    expect(knowsV1(src)).toBe(true)
    expect(knowsV1(ns[STRICT])).toBe(false)
    expect(launchRanks2(src).size).toBe(0)
    expect(addNewWeaponClasses(src, () => true)).toBe(0)
  })
})

describe('newweapons: swords, daggers, axes and flails follow Strictness like maces', () => {
  // A rare one-hand mace and a two-hand mace NeverSink names nowhere (its rest).
  const named = new Set(ns.flatMap(d => d.blocks.flatMap(b => b.conditions.flatMap(c => c.key === 'BaseType' ? c.values : []))))
  const maceOf = (cls: string) => lists.gear.get(cls)!.find(b => !named.has(b))!
  const cases: Array<[string, string, string]> = [
    ['Broadsword', 'One Hand Swords', 'One Hand Maces'],
    ['Arcane Dirk', 'Daggers', 'One Hand Maces'],
    ['Battle Axe', 'One Hand Axes', 'One Hand Maces'],
    ['Abyssal Flail', 'Flails', 'One Hand Maces'],
    // A base NeverSink 1.0 doesn't rank (Ancestral Sword is his r1 now).
    ['Claymore', 'Two Hand Swords', 'Two Hand Maces'],
    ['Arched Greataxe', 'Two Hand Axes', 'Two Hand Maces']
  ]

  it('NeverSink 0.10.4a alone shows them as unknown items at every level', () => {
    for (const [i, src] of ns.entries()) {
      const m = matchItem2(src, rare('Broadsword', 'One Hand Swords'))
      expect(m.final?.block.type, LEVELS[i]).toBe('anyremaining')
    }
  })

  it.each(cases)('a rare %s (%s) does what a rare %s does, at every level and area', (base, cls, mace) => {
    const m = maceOf(mace)
    for (const [i, src] of ns.entries()) {
      const doc = applyEdits2(src, defaultPoe2Loot())
      for (const area of [30, 70, 79]) {
        const got = matchItem2(doc, rare(base, cls, area))
        expect(got.final?.block.type, `${LEVELS[i]} area ${area}`).not.toBe('anyremaining')
        expect(got.visibility, `${LEVELS[i]} area ${area}`).toBe(matchItem2(doc, rare(m, mace, area)).visibility)
      }
    }
  })

  it('a magic sword hides in maps at Strict, as a magic mace does', () => {
    const magic = (base: string, itemClass: string) => ({ ...rare(base, itemClass), rarity: 'Magic' as const })
    const doc = applyEdits2(ns[STRICT], defaultPoe2Loot())
    expect(matchItem2(doc, magic('Broadsword', 'One Hand Swords')).visibility).toBe(matchItem2(doc, magic(maceOf('One Hand Maces'), 'One Hand Maces')).visibility)
  })

  it('without the game\'s class list nothing is added (a class it lacks would fail the file)', () => {
    filterNames.value = null
    try {
      const doc = applyEdits2(ns[STRICT], defaultPoe2Loot())
      expect(matchItem2(doc, rare('Broadsword', 'One Hand Swords')).final?.block.type).toBe('anyremaining')
    } finally { filterNames.value = names }
  })
})

// poe.ninja's PoE 2 prices: a divine is 100 chaos here.
const DIV = 100
function pricesWith (items: Record<string, number>, uniques: Record<string, number> = {}): Prices2 {
  return { divine: DIV, item: n => items[n] ?? null, unique: n => uniques[n] ?? null }
}
const net = (prices: Prices2 | null, line = 0.1) => prices ? { lists, prices, line: { on: true, minDiv: line } } : null
const stack1 = (name: string, itemClass: string | undefined, stackSize = 1) =>
  facts2({ name, baseType: name, itemClass, rarity: 'Normal', stackSize, identified: true, corrupted: false, areaLevel: 82 })

describe('safety: never hide what poe.ninja prices over the line', () => {
  const uberPlus = ns[6]
  // The first omen and currency NeverSink hides at Uber plus strict.
  const hiddenOmen = lists.omens.find(n => matchItem2(uberPlus, stack1(n, 'Omen')).visibility === 'Hide')!
  const hiddenCurrency = lists.currency.find(n => matchItem2(uberPlus, stack1(n, 'Stackable Currency')).visibility === 'Hide')!
  const hiddenUniqueBase = [...lists.uniquesOn.keys()].find(b => matchItem2(uberPlus, facts2({ name: b, baseType: b, rarity: 'Unique', identified: false, corrupted: false, itemLevel: 82, areaLevel: 82 })).visibility === 'Hide')!

  it('finds what NeverSink hides to try it on', () => {
    expect(hiddenOmen).toBeTruthy()
    expect(hiddenCurrency).toBeTruthy()
    expect(hiddenUniqueBase).toBeTruthy()
  })

  it('a 2 divine omen NeverSink hides shows at every level, with the net\'s look', () => {
    const p = net(pricesWith({ [hiddenOmen]: 2 * DIV }))
    for (const [i, src] of ns.entries()) {
      const doc = applyEdits2(src, defaultPoe2Loot(), [], p)
      const m = matchItem2(doc, stack1(hiddenOmen, 'Omen'))
      expect(m.visibility, LEVELS[i]).toBe('Show')
      if (i === 6) expect(m.final?.block.type).toBe(SAFETY_RULE_TYPE)
    }
  })

  it('a hidden unique base worth it shows as a unique only', () => {
    const u = lists.uniquesOn.get(hiddenUniqueBase)![0]
    const doc = applyEdits2(uberPlus, defaultPoe2Loot(), [], net(pricesWith({}, { [u]: 5 * DIV })))
    const f = facts2({ name: hiddenUniqueBase, baseType: hiddenUniqueBase, rarity: 'Unique', identified: false, corrupted: false, itemLevel: 82, areaLevel: 82 })
    expect(matchItem2(doc, f).final?.block.type).toBe(SAFETY_RULE_TYPE)
    const netBlock = doc.blocks.find(b => b.type === SAFETY_RULE_TYPE && b.tier === 'uniques')!
    expect(netBlock.conditions.find(c => c.key === 'Rarity')?.values).toEqual(['Unique'])
  })

  it('a cheap item hidden one at a time shows as a stack worth the line', () => {
    const doc = applyEdits2(uberPlus, defaultPoe2Loot(), [], net(pricesWith({ [hiddenCurrency]: 0.025 * DIV })))
    expect(matchItem2(doc, stack1(hiddenCurrency, 'Stackable Currency', 1)).visibility).toBe('Hide')
    const at = matchItem2(doc, stack1(hiddenCurrency, 'Stackable Currency', 5))
    expect(at.visibility).toBe('Show')
    expect(at.final?.block.tier).toBe('stacks5')
  })

  it('under the line, with no prices, or switched off: nothing is written', () => {
    expect(safetyNet2(uberPlus, net(pricesWith({ [hiddenOmen]: 0.002 * DIV })))).toEqual({ plain: [], unique: [] })
    expect(safetyNet2(uberPlus, net(null))).toEqual({ plain: [], unique: [] })
    expect(safetyNet2(uberPlus, { lists, prices: { ...pricesWith({ [hiddenOmen]: 2 * DIV }), divine: null }, line: { on: true, minDiv: 0.1 } })).toEqual({ plain: [], unique: [] })
    expect(safetyNet2(uberPlus, { lists, prices: pricesWith({ [hiddenOmen]: 2 * DIV }), line: { on: false, minDiv: 0.1 } })).toEqual({ plain: [], unique: [] })
    const doc = applyEdits2(uberPlus, defaultPoe2Loot(), [], null)
    expect(doc.blocks.some(b => b.type === SAFETY_RULE_TYPE)).toBe(false)
  })

  it('what your own rule hides stays hidden', () => {
    const rule = { ...newRule(1, 1), name: 'no omen', visibility: 'Hide' as const, conditions: [{ key: 'BaseType', op: '==', count: null, values: [hiddenOmen] }] }
    const doc = applyEdits2(uberPlus, { ...defaultPoe2Loot(), rules: [rule] }, [], net(pricesWith({ [hiddenOmen]: 2 * DIV })))
    expect(matchItem2(doc, stack1(hiddenOmen, 'Omen')).visibility).toBe('Hide')
  })

  it('is on by default at a tenth of a divine, and kept as set', () => {
    expect(defaultPoe2Loot().safety).toEqual({ on: true, minDiv: 0.1 })
    expect(normalizePoe2Loot({ safety: { on: false, minDiv: 0.5 } }).safety).toEqual({ on: false, minDiv: 0.5 })
    expect(normalizePoe2Loot({ safety: { on: 'x', minDiv: -1 } }).safety).toEqual({ on: true, minDiv: 0.1 })
  })
})

describe('the game takes every written file', () => {
  // Real PoE 2 poe.ninja prices for currency and runes (divines), everything
  // over the line, plus a pricey unique on every base: as much net as it gets.
  const real: Record<string, number> = {}
  for (const f of ['Currency', 'Runes']) {
    const j = JSON.parse(fs.readFileSync(path.join(FIX, `poe2-ninja/${f}.json`), 'utf8')) as { items: Array<{ id: string, name: string }>, lines: Array<{ id: string, primaryValue: number }> }
    for (const it of j.items) { const l = j.lines.find(x => x.id === it.id); if (l) real[it.name] = l.primaryValue * DIV }
  }
  const lots = pricesWith(Object.fromEntries([...lists.omens, ...lists.currency, ...lists.augments, ...lists.fragments, ...lists.essences].map(n => [n, real[n] ?? DIV])), Object.fromEntries([...lists.uniquesOn.values()].flat().map(n => [n, DIV])))

  it.each(LEVELS.map((l, i) => [l, i] as const))('%s with estimates, new weapon classes and the safety net', (_l, i) => {
    const doc = applyEdits2(ns[i], { ...defaultPoe2Loot(), gearRanks: { 'Archon Crown': 1 } }, [], net(lots, 0.01))
    // Soft and Regular hide no currency: nothing for the net there.
    if (i >= STRICT) expect(doc.blocks.some(b => b.type === SAFETY_RULE_TYPE)).toBe(true)
    expect(doc.blocks.some(b => !b.disabled && b.conditions.some(c => c.key === 'Class' && c.values.includes('One Hand Swords')))).toBe(true)
    expect(validateFilter(doc)).toEqual([])
  })
})
