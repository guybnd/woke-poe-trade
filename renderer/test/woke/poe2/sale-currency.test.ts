// PoE 2 sales paid in PoE 2's own orbs (greater-exalted-orb, artificers...)
// are valued at poe.ninja's price for that orb, and labelled in PoE 2's unit.
// Before, only PoE 1's trade tags had a rate, so such a sale counted 0 in Net
// worth's totals and in Session analytics' profit.
import { afterAll, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'

// Real prices: PoE 2's day-one table (public/data/poe2/day1-prices.json),
// in divines, at its own divine rate.
const table = JSON.parse(readFileSync(join(__dirname, '../../../public/data/poe2/day1-prices.json'), 'utf8')) as { divineChaos: number, items: Array<[string, string, string, number, number]> }
const chaosOf = (name: string) => {
  const row = table.items.find(i => i[0] === 'Currency' && i[1] === name)
  return row ? row[3] * table.divineChaos : null
}

vi.mock('@/web/background/Prices', () => ({
  usePoeninja: () => ({
    updatedAt: ref(1),
    xchgRate: ref(table.divineChaos),
    findPriceByQuery: ({ name }: { name: string }) => { const chaos = chaosOf(name); return chaos ? { chaos } : null }
  })
}))
vi.mock('@/web/background/IPC', () => ({ MainProcess: { onEvent: () => {} }, Host: { isElectron: false } }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async () => null }))
vi.mock('@/web/woke/ui', () => ({ toast: () => {} }))
vi.mock('@/web/woke/net-worth/prices', () => ({ ninjaPriceOf: () => () => null }))

afterAll(() => Data.useGameData('poe1'))

describe('PoE 2 sale currencies', () => {
  it('prices a sale in a Greater or Perfect Exalted Orb, an Artificer\'s Orb', async () => {
    vi.resetModules()
    ;(await import('@/assets/data')).useGameData('poe2')
    const store = await import('@/web/woke/net-worth/sales-store')
    const { saleChaos } = await import('@/web/woke/net-worth/sales')
    // Opening the sales (Net worth, Session analytics, Ctrl+Space) is all it takes.
    await store.loadSales('Conquerors of Wraeclast')
    await vi.waitFor(() => expect(saleChaos({ price: { amount: 2, currency: 'greater-exalted-orb' } }, store.rates.value)).toBeCloseTo(2 * chaosOf('Greater Exalted Orb')!, 5))
    const r = store.rates.value
    expect(saleChaos({ price: { amount: 1, currency: 'perfect-exalted-orb' } }, r)).toBeCloseTo(chaosOf('Perfect Exalted Orb')!, 5)
    expect(saleChaos({ price: { amount: 3, currency: 'artificers' } }, r)).toBeCloseTo(3 * chaosOf("Artificer's Orb")!, 5)
    // The usual ones as before.
    expect(saleChaos({ price: { amount: 5, currency: 'exalted' } }, r)).toBeCloseTo(5 * chaosOf('Exalted Orb')!, 5)
    expect(saleChaos({ price: { amount: 1, currency: 'divine' } }, r)).toBe(table.divineChaos)
    expect(saleChaos({ price: { amount: 7, currency: 'chaos' } }, r)).toBe(7)
  })

  it('labels the price in PoE 2\'s unit', async () => {
    const store = await import('@/web/woke/net-worth/sales-store')
    await store.loadPoe2SaleTags()
    expect(store.saleUnit('exalted')).toBe('ex')
    expect(store.saleUnit('divine')).toBe('div')
    expect(store.saleUnit('chaos')).toBe('c')
    expect(store.saleUnit('greater-exalted-orb')).toBe('Greater Exalted Orb')
    expect(store.saleUnit('artificers')).toBe('artificers')
  })

  it('leaves PoE 1 as it was: its tags, no PoE 2 orbs', async () => {
    vi.resetModules()
    ;(await import('@/assets/data')).useGameData('poe1')
    const store = await import('@/web/woke/net-worth/sales-store')
    const { saleChaos } = await import('@/web/woke/net-worth/sales')
    await store.loadSales('Mirage')
    await store.loadPoe2SaleTags?.()
    expect(saleChaos({ price: { amount: 2, currency: 'greater-exalted-orb' } }, store.rates.value)).toBeNull()
    expect(saleChaos({ price: { amount: 5, currency: 'exalted' } }, store.rates.value)).toBeCloseTo(5 * chaosOf('Exalted Orb')!, 5)
    expect(store.saleUnit('exalted')).toBe('exalted')
  })
})
