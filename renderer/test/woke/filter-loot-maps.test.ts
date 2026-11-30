// Maps on the Loot tab (Guy's Maps A, 2026-11-27): normal maps under the
// tier slider hide; special maps keep NeverSink's rules above.
import { describe, it, expect } from 'vitest'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { matchItem } from '@/web/woke/loot-filter/match'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { validateFilter } from '@/web/woke/loot-filter/validate'
import { applyMapFloor, applyMapLooks } from '@/web/woke/loot-filter/map-floor'
import { defaultCurrency, normalMapOn, normalizeCurrency } from '@/web/woke/loot-filter/currency-weights'
import { neverSink } from '../helpers/neversink'

const REGULAR = neverSink('1-REGULAR')
const map = (tier: number, more: Partial<ItemFacts> = {}): ItemFacts => ({
  name: 'Strand Map',
  baseType: 'Strand Map',
  itemClass: 'Maps',
  rarity: 'Normal',
  mapTier: tier,
  areaLevel: 83,
  influences: [],
  explicitModNames: [],
  corrupted: false,
  blightedMap: false,
  uberBlightedMap: false,
  ...more
} as ItemFacts)

describe('maps on the Loot tab', () => {
  it('hides normal maps under the slider, keeps special maps', () => {
    const cfg = { ...defaultCurrency(), on: true, mapFrom: 14 }
    const doc = parseFilter(REGULAR)
    expect(applyMapFloor(doc, cfg)).not.toBeNull()
    expect(matchItem(doc, map(10)).visibility).toBe('Hide')
    expect(matchItem(doc, map(16)).visibility).toBe('Show')
    expect(matchItem(doc, map(10, { blightedMap: true } as Partial<ItemFacts>)).visibility).toBe('Show')
    expect(matchItem(doc, map(10, { rarity: 'Unique' })).visibility).toBe('Show')
    expect(validateFilter(parseFilter(serializeFilter(doc))).map(p => p.message)).toEqual([])
  })

  it('does nothing at tier 1 or when off', () => {
    const doc = parseFilter(REGULAR)
    expect(applyMapFloor(doc, { ...defaultCurrency(), on: true })).toBeNull()
    expect(applyMapFloor(doc, { ...defaultCurrency(), mapFrom: 10 })).toBeNull()
    expect(normalizeCurrency({ mapFrom: 12 } as never).mapFrom).toBe(12)
    expect(normalizeCurrency({ mapFrom: 40 } as never).mapFrom).toBe(1)
  })

  // Guy's P1: a normal map row of your own beats the slider either way.
  it('a tier row set to Always show or Always hide wins over the slider', () => {
    const items = { 'Map (Tier 10)': { supply: 1 }, 'Map (Tier 15)': { step: 0 as const } }
    const doc = parseFilter(REGULAR)
    expect(applyMapFloor(doc, { ...defaultCurrency(), on: true, mapFrom: 14, items })).not.toBeNull()
    expect(matchItem(doc, map(10)).visibility).toBe('Show')
    expect(matchItem(doc, map(11)).visibility).toBe('Hide')
    expect(matchItem(doc, map(15)).visibility).toBe('Hide')
    expect(matchItem(doc, map(16)).visibility).toBe('Show')
    // At tier 1 (every tier shows) a hidden row still hides.
    const all = parseFilter(REGULAR)
    expect(applyMapFloor(all, { ...defaultCurrency(), on: true, items })).not.toBeNull()
    expect(matchItem(all, map(15)).visibility).toBe('Hide')
    expect(matchItem(all, map(3)).visibility).toBe('Show')
    expect(validateFilter(parseFilter(serializeFilter(doc))).map(p => p.message)).toEqual([])
  })

  it('a normal map row shows by the slider', () => {
    const c = { ...defaultCurrency(), mapFrom: 12 }
    expect(normalMapOn('Map (Tier 12)', c)).toBe(true)
    expect(normalMapOn('Map (Tier 11)', c)).toBe(false)
    expect(normalMapOn('Map (Tier 11)', { ...c, items: { 'Map (Tier 11)': { supply: 1 } } })).toBe(true)
    expect(normalMapOn('Map (Tier 16)', { ...c, mapFrom: 17 })).toBe(false)
  })
})

describe('normal map looks', () => {
  it('restyles NeverSink\'s plain tiers black on white with a white square icon, only when the Loot tab is on', () => {
    const doc = parseFilter(neverSink('4-VERY-STRICT'))
    expect(applyMapLooks(doc, { on: false })).toBe(0)
    expect(applyMapLooks(doc, { on: true })).toBeGreaterThan(10)
    const t16 = doc.blocks.find(b => b.tier === 'maps_a_t16')!
    const act = (k: string) => t16.actions.find(a => a.key === k)?.args
    expect(act('SetBackgroundColor')?.slice(0, 3)).toEqual(['255', '255', '255'])
    // Grey, not gold: a coloured edge or card means a special map.
    expect(act('SetBorderColor')?.slice(0, 3)).toEqual(['150', '150', '150'])
    expect(act('MinimapIcon')).toEqual(['1', 'White', 'Square'])
  })
})
