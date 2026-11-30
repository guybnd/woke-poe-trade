// Net worth: the map tab's special maps (3.30) through the real poe.ninja
// lookup. Conqueror and Elder guardian maps come as "Map (Tier 16)" with the
// boss only in a mod line; Valdo Maps are priced by their own name.
import { describe, it, expect, vi } from 'vitest'
import { ref } from 'vue'

const ROWS: Record<string, Array<{ name: string, variant: string, chaos: number }>> = {
  'Drox Map (Tier 16)': [{ name: 'Drox Map (Tier 16)', variant: 'T0, Gen-24', chaos: 24 }],
  'The Purifier Map (Tier 16)': [{ name: 'The Purifier Map (Tier 16)', variant: 'T0, Gen-24', chaos: 5 }],
  'Map (Tier 16)': [{ name: 'Map (Tier 16)', variant: 'T0, Gen-24', chaos: 2 }],
  'Tempting Vine': [{ name: 'Tempting Vine', variant: 'T0', chaos: 156 }],
  // An area that is also a base type: the Valdo row and a base type row.
  'Torture Cage': [{ name: 'Torture Cage', variant: 'T0', chaos: 40 }, { name: 'Torture Cage', variant: '86', chaos: 3 }]
}
vi.mock('@/web/background/Prices', () => ({
  usePoeninja: () => ({
    updatedAt: ref(1),
    xchgRate: ref(200),
    findPriceByQuery: (q: { ns: string, name: string, variant?: string }) => q.ns === 'ITEM' && q.variant ? ROWS[q.name]?.find(r => r.variant === q.variant) ?? null : null,
    findPricesByName: (ns: string, name: string) => ns === 'ITEM' ? ROWS[name] ?? [] : []
  })
}))
vi.mock('@/web/woke/market/hook', () => ({ lastWokePrices: () => null }))
vi.mock('@/web/woke/shared/price', () => ({ useUnidPrice: () => () => null }))
vi.mock('@/web/woke/shared/unid-art', () => ({ uniqueFromArt: () => null }))
const { ninjaPriceOf } = await import('@/web/woke/net-worth/prices')
const { valueStash } = await import('@/web/woke/net-worth/valuation')

const t16 = (mods: string[], name = '') => ({ name, typeLine: 'Map (Tier 16)', baseType: 'Map (Tier 16)', frame: 2, stack: 1, icon: '', mods })
const valdo = (name: string) => ({ name, typeLine: 'Valdo Map', baseType: 'Valdo Map', frame: 10, stack: 1, icon: '' })

describe('special maps from the map tab', () => {
  it('conqueror, Elder guardian, plain T16 and Valdo maps all have a price', () => {
    const read = valueStash([{ name: 'Maps', items: [
      t16(["Map contains Drox's Citadel"]),
      t16(['Area is influenced by The Elder', 'Map is occupied by The Purifier'], 'Anguish Progression'),
      t16([], 'Grim Path'),
      valdo('Tempting Vine'),
      valdo('Nowhere Known'),
      valdo('Torture Cage'),
      { name: '', typeLine: 'Torture Cage', baseType: 'Torture Cage', frame: 0, stack: 1, icon: '' }
    ] }], ninjaPriceOf())
    expect(read.lines.map(l => [l.name, l.chaos])).toEqual([
      ['Tempting Vine', 156], ['Torture Cage', 40], ['Drox Map (Tier 16) (rare)', 24], ['The Purifier Map (Tier 16) (rare)', 5], ['Map (Tier 16) (rare)', 2]
    ])
    // A Valdo Map poe.ninja doesn't list stays unpriced, under its own name.
    // A white Torture Cage never takes the Valdo Map's price.
    expect(read.unpricedLines.map(l => l.name).sort()).toEqual(['Nowhere Known', 'Torture Cage'])
  })
})

describe('poe.ninja download', () => {
  it('keeps the Valdo Map category, though it is too big for an unlisted one', async () => {
    const { overviewKind, namespaceForType } = await import('@/web/woke/market/types')
    expect(overviewKind('ValdoMap', () => 1300)).toBe('lookup')
    expect(namespaceForType('ValdoMap')).toBe('ITEM')
    // Other big unlisted categories are still dropped.
    expect(overviewKind('HelmetEnchant', () => 1300)).toBeNull()
    expect(overviewKind('Map', () => 1300)).toBe('listed')
  })
})
