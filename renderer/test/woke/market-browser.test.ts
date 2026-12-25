// The Market window: categories from poe.ninja's dense overview, rows with a
// 7-day line, sorting, and filtering.
import { describe, it, expect } from 'vitest'
import { pastOf } from '@/web/woke/market/past'
import { categoryGroups, categoryLabel, filterRows, parseCategory, sortRows } from '@/web/woke/market/browser'
import type { DenseChunk } from '@/web/woke/market/parse'
import { slugForType } from '@/web/woke/market/types'

function chunk (url: string, entries: object[]): DenseChunk {
  return { ns: 'ITEM', url, lines: `{"type":"x","lines":[${entries.map(e => JSON.stringify(e)).join(',')}]}` }
}

const currency = chunk('currency', [
  { name: 'Divine Orb', chaos: 112, graph: [null, null, null, null, null, 0, 115.4] },
  { name: 'Mirror Shard', chaos: 1763, graph: [null, null, null, null, null, 0, 74.66] },
  { name: 'Mirror of Kalandra', chaos: 18093, graph: [null, null, null, null, null, null, 18.24] },
  { name: 'Mirror Shard', chaos: 1700, graph: [] }
])

describe('market browser', () => {
  it('groups categories like poe.ninja and skips empty and base types', () => {
    const groups = categoryGroups([
      currency,
      chunk('scarabs', []),
      chunk('unique-armours', [{ name: 'Kaom\'s Heart', variant: 'Glorious Plate', chaos: 50, graph: [] }]),
      chunk('base-types', [{ name: 'Vaal Regalia', chaos: 1, graph: [] }]),
      // A category APT learned when prices loaded, not in the known list.
      chunk(slugForType('Wombgift'), [{ name: 'Mysterious Wombgift', chaos: 2, graph: [] }])
    ])
    expect(groups.map(g => g.label)).toEqual(['General', 'Equipment & gems'])
    expect(groups[0].categories.map(c => [c.type, c.count])).toEqual([['Currency', 4], ['Wombgift', 1]])
    expect(groups[1].categories[0].label).toBe('Unique Armours')
    expect(groups[1].categories[0].sample).toEqual(["Kaom's Heart"])
  })

  it('lists Viscera, which is too big for an unknown category, under General', () => {
    const groups = categoryGroups([currency, chunk('viscera', [{ name: "Greater Sirus' Head", variant: 'Area Skills have #% chance to deal Double Damage', chaos: 900, graph: [] }])])
    expect(groups[0].categories.map(c => [c.type, c.label])).toEqual([['Currency', 'Currency'], ['Viscera', 'Viscera']])
  })

  it('names categories', () => {
    expect(categoryLabel('UniqueWeapon')).toBe('Unique Weapons')
    expect(categoryLabel('DivinationCard')).toBe('Divination Cards')
    expect(categoryLabel('Essence')).toBe('Essences')
  })

  it('reads rows, keeps the first of a repeated name, and works out the change', () => {
    const rows = parseCategory('Currency', currency)
    expect(rows.map(r => r.name)).toEqual(['Divine Orb', 'Mirror Shard', 'Mirror of Kalandra'])
    const shard = rows[1]
    expect(shard.trend).toHaveLength(2)
    expect(shard.trend[1]).toBeCloseTo(1763)
    expect(shard.change).toBeCloseTo(74.66, 1)
    expect(shard.dayChange).toBeCloseTo(74.66, 1)
    expect(rows[2].dayChange).toBeNull()
    // One priced day: no line, but poe.ninja's change still shows.
    expect(rows[2].trend).toHaveLength(1)
    expect(rows[2].change).toBeCloseTo(18.24)
    // Only zeros: not enough data.
    expect(parseCategory('Currency', chunk('currency', [{ name: 'Soul Core of Might', chaos: 560, graph: [null, null, null, null, null, null, 0] }]))[0].change).toBeNull()
  })

  it('makes no line from a broken graph', () => {
    expect(pastOf(10, { graph: null }).days).toEqual([])
    expect(pastOf(10, { graph: [1, 2, null] }).days).toEqual([])
    expect(pastOf(10, { graph: [-100, 0] }).days).toEqual([{ ago: 0, chaos: 10 }])
  })

  it('sorts by value, name and change, with no change last', () => {
    const rows = parseCategory('Currency', currency)
    expect(sortRows(rows, 'value', true).map(r => r.name)).toEqual(['Mirror of Kalandra', 'Mirror Shard', 'Divine Orb'])
    expect(sortRows(rows, 'name', false).map(r => r.name)).toEqual(['Divine Orb', 'Mirror of Kalandra', 'Mirror Shard'])
    expect(sortRows(rows, 'change', true).map(r => r.name)).toEqual(['Divine Orb', 'Mirror Shard', 'Mirror of Kalandra'])
    expect(sortRows(rows, 'change', false).map(r => r.name)).toEqual(['Mirror of Kalandra', 'Mirror Shard', 'Divine Orb'])
  })

  it('filters by words in any order, in the name or the variant', () => {
    const rows = parseCategory('UniqueArmour', chunk('unique-armours', [
      { name: 'Kaom\'s Heart', variant: 'Glorious Plate', chaos: 50, graph: [] },
      { name: 'Tabula Rasa', variant: 'Simple Robe', chaos: 10, graph: [] }
    ]))
    expect(filterRows(rows, 'plate kaom').map(r => r.name)).toEqual(['Kaom\'s Heart'])
    expect(filterRows(rows, '  ')).toHaveLength(2)
  })
})

describe('League mechanics: Covens Viscera', () => {
  it('fills each slot from poe.ninja Viscera, every tier, at its cheapest effect', async () => {
    const { MECHANICS, priceGroup } = await import('@/web/woke/mechanics/data')
    const covens = MECHANICS.find(m => m.id === 'covens')!
    const head = covens.groups.find(g => g.label === 'Head Viscera')!
    const v = (name: string, variant: string, chaos: number) => ({ type: 'Viscera', name, variant, chaos })
    const rows = priceGroup(head, [
      v("Greater Sirus' Head", 'Enemies you Kill have a #% chance to Explode', 3000),
      v("Sirus' Head", 'Transfiguration of Soul', 916),
      v("Sirus' Head", 'Transfiguration of Body', 218),
      v("Warden's Arm", 'Something', 50),
      { type: 'Currency', name: "Sirus' Head", variant: '', chaos: 1 }
    ])
    expect(rows.map(r => [r.item.name, r.chaos])).toEqual([["Greater Sirus' Head", 3000], ["Sirus' Head", 218]])
  })
})

describe('a category poe.ninja just started tracking', () => {
  it("doesn't call a row thin just because it has no history yet", async () => {
    const { parseDenseChunks } = await import('@/web/woke/market/parse')
    const items = parseDenseChunks([
      chunk('currency', [
        { name: 'Divine Orb', chaos: 112, graph: [0, 1, 2, 3, 4, 5, 6] },
        { name: 'Rare Orb', chaos: 5, graph: [] }
      ]),
      chunk('viscera', [
        { name: "Sirus' Head", variant: 'Transfiguration of Soul', chaos: 900, graph: [] },
        // Tracked for two days: priced on both is full, priced on one is thin.
        { name: "Shaper's Head", variant: 'x', chaos: 90, graph: [null, null, null, null, null, 0, 5] },
        { name: "Elder's Head", variant: 'x', chaos: 80, graph: [null, null, null, null, null, null, 5] }
      ])
    ])
    const gaps = Object.fromEntries(items.map(i => [i.name, i.gaps]))
    expect(gaps['Rare Orb']).toBe(7)
    expect(gaps["Sirus' Head"]).toBe(0)
    expect(gaps["Shaper's Head"]).toBe(0)
    expect(gaps["Elder's Head"]).toBe(4)
    expect(parseCategory('Viscera', chunk('viscera', [{ name: "Sirus' Head", variant: 'x', chaos: 900, graph: [] }]), 7)[0].gaps).toBe(0)
  })
})

describe('Wickerman: the version for your area level', () => {
  it('picks Lesser in the acts, plain in low maps, Greater from 78, or the closest one', async () => {
    const { levelTier, levelTierLabel } = await import('@/web/woke/wickerman/viscera')
    const v = { tiers: [{ label: 'Low', text: 'a' }, { label: 'Med', text: 'b' }, { label: 'High', text: 'c' }] }
    expect([45, 70, 81, null].map(l => v.tiers[levelTier(v as never, l)].label)).toEqual(['Low', 'Med', 'High', 'Med'])
    expect(levelTierLabel(77)).toBe('Med')
    // Bat's Wings has only Low and High.
    const w = { tiers: [{ label: 'Low', text: 'a' }, { label: 'High', text: 'c' }] }
    expect(w.tiers[levelTier(w as never, 70)].label).toBe('High')
  })
})
