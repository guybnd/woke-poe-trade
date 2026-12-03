import { describe, it, expect } from 'vitest'
import { bestFlip, busiest, exchangeLookup, pairValues, ratioText, readPairs } from '@/web/woke/search/poe2/exchange-flips'
import type { ExchangeItem } from '@/web/woke/search/poe2/exchange-flips'
import type { LookupContext } from '@/web/woke/search/lookups/types'

// 1 div = 400 ex = 50 c.
const values = pairValues({ exalted: 400, chaos: 50 })!
const items: ExchangeItem[] = [
  // Bought at 10 ex (0.025 div), sold for 0.03 div: +20%.
  { name: 'Orb of Annulment', pairs: [{ id: 'exalted', rate: 10, volume: 30 }, { id: 'divine', rate: 0.03, volume: 50 }, { id: 'chaos', rate: 1.3, volume: 0.2 }] },
  // Agrees within 2%.
  { name: 'Orb of Alchemy', pairs: [{ id: 'exalted', rate: 0.4, volume: 5 }, { id: 'divine', rate: 0.00102, volume: 5 }] },
  // One pair only.
  { name: 'Vaal Orb', pairs: [{ id: 'exalted', rate: 2, volume: 9 }] }
]
const PRICES: Record<string, number> = { 'Orb of Annulment': 1.4, 'Divine Orb': 50 }
const ctx: LookupContext = { price: n => PRICES[n] ?? null, items: [], tools: new Set(), divine: 50, now: 0, league: null }

describe('PoE 2 Currency Exchange helper', () => {
  it('reads poe.ninja rates as divines a pair currency', () => {
    expect(values).toEqual({ divine: 1, exalted: 1 / 400, chaos: 1 / 50 })
    expect(pairValues({ exalted: 0, chaos: 50 })).toBeNull()
  })
  it('finds the best round trip over pairs with enough trade', () => {
    const f = bestFlip(items[0], values)!
    expect([f.buy.id, f.sell.id]).toEqual(['exalted', 'divine'])
    expect(f.gain).toBeCloseTo(0.2, 5)
    // The thin chaos pair (0.2 div traded) doesn't count, though it reads priciest.
    expect(bestFlip(items[2], values)).toBeNull()
  })
  it('writes ratios as the exchange window does', () => {
    expect(ratioText(10, 'exalted')).toBe('10 ex each')
    expect(ratioText(0.25, 'chaos')).toBe('4 per c')
  })
  it('"flip" lists the flips worth a look, biggest first, each row the item', () => {
    const [card] = exchangeLookup({ items, values })('flip', ctx)
    expect(card.name).toBe('Currency Exchange flips')
    const rows = card.sections[0].rows!
    expect(rows.map(r => r.label)).toEqual(['Orb of Annulment'])
    expect(rows[0]).toMatchObject({ item: { name: 'Orb of Annulment' }, note: '+20%' })
    expect(card.sections[1].text![0]).toBe('Orb of Annulment: buy at 10 ex each, sell at 33 per div (+20%)')
  })
  it('"exchange annul" shows its pairs, each priced through the pair', () => {
    const [card] = exchangeLookup({ items, values })('exchange annul', ctx)
    expect(card.name).toBe('Orb of Annulment on the exchange')
    const rows = card.sections[0].rows!
    expect(rows.map(r => r.label)).toEqual(['Exalted Orb', 'Divine Orb', 'Chaos Orb'])
    expect(rows[0].chaos).toBeCloseTo(10 / 400 * 50, 5)
    expect(rows[2].note).toContain('thin')
  })
  it('says it is reading while the pairs load, and stays quiet otherwise', () => {
    expect(exchangeLookup(null)('flips', ctx)[0].sub).toMatch(/Reading/)
    expect(exchangeLookup(null)('exchange annul', ctx)[0].sub).toMatch(/Reading/)
    expect(exchangeLookup(null)('currency exchange', ctx)[0].sub).toMatch(/Reading/)
    expect(exchangeLookup({ items, values })('fireball', ctx)).toEqual([])
    expect(exchangeLookup({ items, values })('exchange', ctx)[0].name).toBe('Currency Exchange flips')
  })
  it('picks the busiest currencies from the overview, Divine left out', () => {
    const o = {
      items: [{ id: 'divine', name: 'Divine Orb', detailsId: 'divine-orb' }, { id: 'alch', name: 'Orb of Alchemy', detailsId: 'orb-of-alchemy' }, { id: 'vaal', name: 'Vaal Orb', detailsId: 'vaal-orb' }],
      lines: [{ id: 'alch', volumePrimaryValue: 3 }, { id: 'divine', volumePrimaryValue: 900 }, { id: 'vaal', volumePrimaryValue: 40 }]
    }
    expect(busiest(o).map(i => i.detailsId)).toEqual(['vaal-orb', 'orb-of-alchemy'])
    expect(readPairs({ pairs: [{ id: 'divine', rate: 0.02, volumePrimaryValue: 1 }, { id: 'chaos', rate: 0 }] })).toEqual([{ id: 'divine', rate: 0.02, volume: 1 }])
  })
})
