// Cheap cards NeverSink keeps loud for their stack (Guy 2026-12-01, the
// NeverSink diff's pick page): one of each shows at least Small up to Very
// strict, however low its price; past it the price decides.
import { describe, it, expect, beforeAll } from 'vitest'
import { matchItem } from '@/web/woke/loot-filter/match'
import { loadOwnTables } from '@/web/woke/loot-filter/own-lists'
import { STACK_CARDS, STACK_SINGLES } from '@/web/woke/loot-filter/currency-weights'
import type { PriceLookup } from '@/web/woke/loot-filter/economy'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { loadGameData } from '../helpers/game-data'
import { ownFilter } from '../helpers/own-filter'

beforeAll(async () => { await loadGameData(); await loadOwnTables() }, 60000)

// Today's poe.ninja prices for them: all under 0.1c.
const PRICES: Record<string, number> = { 'Clear Oil': 0.05, 'Wild Crystallised Lifeforce': 0.03, 'Divine Orb': 160, 'Chaos Orb': 1, 'Rain of Chaos': 0.09, 'The Catalyst': 0.05, 'Loyalty': 0.002, "The Flora's Gift": 0.006, "The Saint's Treasure": 0.05, 'Glimmer of Hope': 0.05, 'Jack in the Box': 0.08, 'The Lover': 0.01 }
const lookup: PriceLookup = (_g, base) => PRICES[base] != null ? { chaos: PRICES[base], thin: false } : null
const card = (name: string) => ({ name, baseType: name, itemClass: 'Divination Cards', rarity: 'Normal', stackSize: 1, areaLevel: 83, influences: [], explicitModNames: [] } as unknown as ItemFacts)

const single = (name: string) => ({ name, baseType: name, itemClass: 'Stackable Currency', rarity: 'Normal', stackSize: 1, areaLevel: 83, influences: [], explicitModNames: [] } as unknown as ItemFacts)

describe('stack cards and singles', () => {
  it('one of each cheap stackable shows up to Very strict, and hides past it', () => {
    for (const level of ['1-REGULAR', '4-VERY-STRICT']) {
      const doc = ownFilter(level, lookup)
      for (const n of STACK_SINGLES) expect(matchItem(doc, single(n)).visibility, `${n} at ${level}`).toBe('Show')
    }
    const uber = ownFilter('5-UBER-STRICT', lookup)
    expect(matchItem(uber, single('Clear Oil')).visibility).toBe('Hide')
  })

  it('one of each shows up to Very strict', () => {
    for (const level of ['1-REGULAR', '4-VERY-STRICT']) {
      const doc = ownFilter(level, lookup)
      for (const n of STACK_CARDS) expect(matchItem(doc, card(n)).visibility, `${n} at ${level}`).toBe('Show')
    }
  })

  it('past Very strict, and for other cheap cards, the price decides', () => {
    const uber = ownFilter('5-UBER-STRICT', lookup)
    for (const n of STACK_CARDS) expect(matchItem(uber, card(n)).visibility, n).toBe('Hide')
    expect(matchItem(ownFilter('1-REGULAR', lookup), card('The Lover')).visibility).toBe('Hide')
  })
})
