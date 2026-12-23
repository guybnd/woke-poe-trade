// Unidentified price quotes: PoE 2 listings ask in exalts, which were skipped,
// and both games' Standard leagues shared one saved price.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { quoteFromListings } from '@/web/woke/shared/trade-quotes'

const store = new Map<string, string>()
beforeEach(() => {
  store.clear()
  vi.stubGlobal('localStorage', { getItem: (k: string) => store.get(k) ?? null, setItem: (k: string, v: string) => { store.set(k, v) }, removeItem: (k: string) => { store.delete(k) } })
})
afterEach(() => { vi.unstubAllGlobals(); vi.resetModules(); vi.doUnmock('@/assets/data') })

const ask = (priceAmount: number, priceCurrency: string) => ({ priceAmount, priceCurrency })

describe('a quote from listings', () => {
  it('counts exalted listings at the exalt rate', () => {
    const list = [ask(10, 'exalted'), ask(20, 'exalted'), ask(1, 'divine')]
    expect(quoteFromListings(list, 100, 3, 0.5)).toBe(10)
    // Without a rate (PoE 1) they still don't count.
    expect(quoteFromListings(list, 100, 3)).toBeNull()
    expect(quoteFromListings([ask(3, 'chaos'), ask(9, 'exalted')], 100, 1)).toBe(3)
  })
})

async function quotesIn (poe2: boolean, exalt?: number) {
  vi.resetModules()
  vi.doMock('@/assets/data', () => ({ isPoe2Data: () => poe2, ITEM_BY_REF: () => undefined }))
  vi.doMock('@/web/background/Leagues', () => ({ useLeagues: () => ({ selectedId: { value: null }, startedAt: { value: null } }) }))
  vi.doMock('@/web/price-check/trade/pathofexile-trade', () => ({
    requestTradeResultList: async () => ({ id: 'q', total: 3, result: ['a', 'b', 'c'] }),
    requestResults: async () => [ask(10, 'exalted'), ask(20, 'exalted'), ask(1, 'divine')]
  }))
  ;(await import('@/web/woke/ui/small-unit')).setExaltRate(exalt)
  return (await import('@/web/woke/shared/unid-prices')).useTradePrices()
}
const saved = (chaos: number) => ({ chaos, listings: 5, ts: Date.now() })

describe('a PoE 2 lookup', () => {
  const look = async (exalt?: number) => {
    const q = await quotesIn(true, exalt)
    q.ask('Standard', 100, 'Grand Spectrum')
    await new Promise(resolve => setTimeout(resolve, 200))
    return q
  }

  it('prices exalted listings', async () => {
    expect((await look(0.5)).get('Standard', 'Grand Spectrum')?.chaos).toBe(10)
  })

  it('saves nothing while the exalt rate is unknown', async () => {
    const q = await look()
    expect(q.get('Standard', 'Grand Spectrum')).toBeNull()
    expect(q.noneListed('Standard', 'Grand Spectrum')).toBe(false)
    expect(store.size).toBe(0)
  })
})

describe('saved quotes', () => {
  it("one game's Standard price is not the other's", async () => {
    store.set('woke-trade-quotes', JSON.stringify({ Standard: { 'Grand Spectrum': saved(7) } }))
    expect((await quotesIn(false)).get('Standard', 'Grand Spectrum')?.chaos).toBe(7)
    expect((await quotesIn(true)).get('Standard', 'Grand Spectrum')).toBeNull()
  })

  it('carries over the challenge leagues from before the split, not the shared ones', async () => {
    store.set('woke-boss-trade-prices', JSON.stringify({ 'Standard': { A: saved(1) }, 'Hardcore': { A: saved(2) }, 'Mirage': { A: saved(3) }, 'Hardcore Mirage': { A: saved(4) } }))
    const q = await quotesIn(false)
    expect(['Standard', 'Hardcore', 'Mirage', 'Hardcore Mirage'].map(l => q.get(l, 'A')?.chaos ?? null)).toEqual([null, null, 3, 4])
  })
})
