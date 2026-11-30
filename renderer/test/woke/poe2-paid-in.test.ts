// PoE 2 offers Exalted, Divine and Chaos everywhere a price check asks which
// currency (Guy's pick P2 A, 2026-12-01). PoE 1 keeps Chaos and Divine.
import { describe, expect, it } from 'vitest'
import { currencySteps, currencyCoins, currencyTitle, currencyWhat, hasCurrencyChoice, nextCurrencyView, inCurrency } from '@/web/woke/price-insight/price-currency'
import { bulkHave, bulkSides, defaultBulkCurr, ninjaRatio } from '@/web/woke/price-insight/bulk-sides'
import { pickBulkMarket, pickCheapestMarket, buildBulkInsight } from '@/web/woke/price-insight/bulk-insight'

describe('results bar currency chip', () => {
  it('steps All, Exalted, Divine, Chaos in PoE 2', () => {
    expect(currencySteps(true).map(s => s.label)).toEqual(['All', 'Exalted', 'Divine', 'Chaos'])
    expect(currencyCoins(true)).toEqual(['exalted', 'divine', 'chaos'])
    expect(nextCurrencyView('all', true)).toBe('exalted')
    expect(nextCurrencyView('chaos', true)).toBe('all')
    expect(currencyWhat('exalted', true)).toBe('exalts')
    expect(inCurrency({ priceCurrency: 'exalted' }, 'exalted')).toBe(true)
  })

  it('keeps PoE 1 as it was', () => {
    expect(currencySteps(false).map(s => s.label)).toEqual(['All', 'Chaos', 'Divine'])
    expect(currencyCoins(false)).toEqual(['chaos', 'divine'])
    expect(nextCurrencyView('divine', false)).toBe('all')
    expect(hasCurrencyChoice('exalted_divine', false)).toBe(false)
    expect(currencyTitle('all', 'chaos_divine', false)).toBe('Showing listings in chaos and divines. Click to change: All, Chaos, Divine. Filters the listings already loaded, without a new search.')
  })

  it('has a choice for PoE 2 searches in any currency or in exalts and divines', () => {
    expect(hasCurrencyChoice(null, true)).toBe(true)
    expect(hasCurrencyChoice('chaos_divine', true)).toBe(true)
    expect(hasCurrencyChoice('exalted_divine', true)).toBe(true)
    expect(hasCurrencyChoice('exalted', true)).toBe(false)
    // PoE 1's default means any currency in PoE 2 (poe2-trade.ts).
    expect(currencyTitle('all', 'chaos_divine', true)).toMatch(/^Showing listings in every currency\. Click to change: All, Exalted, Divine, Chaos\./)
    expect(currencyTitle('exalted', null, true)).toMatch(/^Showing only listings priced in exalts\./)
  })
})

describe('exchange sides', () => {
  it('asks exalts first in PoE 2, never the item\'s own currency', () => {
    expect(bulkSides(true)).toEqual(['xchgExalt', 'xchgStable', 'xchgChaos'])
    expect(defaultBulkCurr(true)).toBe('xchgExalt')
    expect(bulkHave('Orb of Alchemy', true)).toEqual(['exalted', 'divine', 'chaos'])
    expect(bulkHave('Divine Orb', true)).toEqual(['exalted', 'chaos'])
    expect(bulkHave('Exalted Orb', true)).toEqual(['divine', 'chaos'])
  })

  it('keeps PoE 1\'s divine-then-chaos search', () => {
    expect(bulkSides(false)).toEqual(['xchgChaos', 'xchgStable'])
    expect(defaultBulkCurr(false)).toBe('xchgChaos')
    expect(bulkHave('Orb of Alchemy', false)).toEqual(['divine', 'chaos'])
    expect(bulkHave('Chaos Orb', false)).toEqual(['divine'])
    expect(bulkHave('Divine Orb', false)).toEqual(['chaos'])
  })

  it('places poe.ninja on the ladder in exalts as it does in chaos', () => {
    // 0.3 exalt each: 10 ex for 33 items.
    expect(ninjaRatio(0.3, 'xchgExalt')).toEqual({ exchangeAmount: 10, itemAmount: 10 / 0.3 })
    expect(ninjaRatio(46, 'xchgExalt')).toEqual({ exchangeAmount: 46, itemAmount: 1 })
    expect(ninjaRatio(0.5, 'xchgStable')).toEqual({ exchangeAmount: 2, itemAmount: 4 })
  })
})

describe('the cheaper market, three ways', () => {
  const offers = (each: number, sellers: number) => Array.from({ length: sellers }, (_, i) => ({ id: String(i), exchangeAmount: each, itemAmount: 1, stock: 100, accountName: `a${i}`, ign: `a${i}` }))
  const side = (each: number, sellers: number) => ({ insight: buildBulkInsight(offers(each, sellers) as never, 1), total: sellers })
  // 1 div = 13.36 chaos = 411.9 exalted.
  const EX = 13.36 / 411.9

  it('leads with the cheapest in chaos', () => {
    expect(pickCheapestMarket([
      { market: 'xchgExalt', ...side(40, 5), inChaos: EX },
      { market: 'xchgStable', ...side(0.2, 5), inChaos: 13.36 },
      { market: 'xchgChaos', ...side(2, 5), inChaos: 1 }
    ])).toBe('xchgExalt')
    expect(pickCheapestMarket([
      { market: 'xchgExalt', ...side(80, 5), inChaos: EX },
      { market: 'xchgStable', ...side(0.1, 5), inChaos: 13.36 },
      { market: 'xchgChaos', ...side(2, 5), inChaos: 1 }
    ])).toBe('xchgStable')
  })

  it('a thin cheapest side loses to a busy one within 3×', () => {
    expect(pickCheapestMarket([
      { market: 'xchgExalt', ...side(40, 5), inChaos: EX },
      { market: 'xchgStable', ...side(0.09, 1), inChaos: 13.36 },
      { market: 'xchgChaos', ...side(2, 5), inChaos: 1 }
    ])).toBe('xchgExalt')
  })

  it('without an exalt rate goes by offer count', () => {
    expect(pickCheapestMarket([
      { market: 'xchgExalt', ...side(40, 9), inChaos: undefined },
      { market: 'xchgStable', ...side(0.2, 5), inChaos: 13.36 }
    ])).toBe('xchgExalt')
  })

  it('two sides read as pickBulkMarket always did', () => {
    expect(pickBulkMarket(side(30, 5), side(0.1, 5), 200)).toBe('xchgStable')
    expect(pickBulkMarket(side(10, 5), side(0.1, 5), 200)).toBe('xchgChaos')
    expect(pickBulkMarket({ insight: null, total: 4 }, { insight: null, total: 4 }, 200)).toBe('xchgChaos')
  })
})
