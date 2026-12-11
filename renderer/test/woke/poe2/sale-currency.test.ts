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
const host = vi.hoisted(() => ({ reply: null as unknown }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async () => host.reply }))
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

// MONEY-3 (bug hunt 2026-12-12): Ctrl+Space's "sold" and sale rows priced only
// PoE 1's tags, so a PoE 2 sale in a Greater Exalted Orb showed no value and
// was left out of Today and Last 7 days, while Net worth counted it.
describe('PoE 2 sales in Ctrl+Space', () => {
  const NOW = Date.parse('2026-12-12T10:00:00Z')
  const sale = (id: string, amount: number, currency: string) => ({
    id, at: NOW - 3600e3, name: 'Honour Grasp', typeLine: 'Ornate Gauntlets', baseType: 'Ornate Gauntlets', frameType: 3, icon: '', stack: 1,
    price: { amount, currency }
  })
  const ctx = (game: string) => ({
    price: (name: string) => name === 'Chaos Orb' ? 1 : chaosOf(name),
    items: [], tools: new Set(['woke-net-worth']), divine: table.divineChaos, now: NOW,
    league: { name: game === 'poe2' ? 'Conquerors of Wraeclast' : 'Mirage', startedAt: null }
  })
  const todayRow = (cards: Array<{ sections: Array<{ rows: Array<{ label: string, chaos?: number }> }> }>) => cards[0].sections[0].rows[0]

  it('values a sale in a Greater Exalted Orb, in the totals and on its row', async () => {
    vi.resetModules()
    ;(await import('@/assets/data')).useGameData('poe2')
    host.reply = { league: 'Conquerors of Wraeclast', readAt: NOW, error: null, sales: [sale('a', 2, 'greater-exalted-orb'), sale('b', 4, 'exalted')] }
    const store = await import('@/web/woke/net-worth/sales-store')
    await store.loadSales('Conquerors of Wraeclast')
    await store.loadPoe2SaleTags()
    const { poe2SalesLookup } = await import('@/web/woke/search/poe2/sales')
    const cards = poe2SalesLookup()('sold', ctx('poe2') as never) as never
    expect(todayRow(cards).label).toBe('Today · 2')
    expect(todayRow(cards).chaos).toBeCloseTo(2 * chaosOf('Greater Exalted Orb')! + 4 * chaosOf('Exalted Orb')!, 5)
    const rows = (cards as Array<{ sections: Array<{ rows: Array<{ label: string, chaos?: number }> }> }>)[0].sections[1].rows
    expect(rows[0].chaos).toBeCloseTo(2 * chaosOf('Greater Exalted Orb')!, 5)
  })

  it('PoE 1 sales as before: its tags only', async () => {
    host.reply = null
    vi.resetModules()
    ;(await import('@/assets/data')).useGameData('poe1')
    const { salesLookup } = await import('@/web/woke/search/lookups/sales')
    const cards = salesLookup([sale('a', 2, 'greater-exalted-orb'), sale('b', 4, 'exalted')])('sold', ctx('poe1') as never) as never
    // The PoE 2 tag has no rate in PoE 1: only the exalted sale counts.
    expect(todayRow(cards).chaos).toBeCloseTo(4 * chaosOf('Exalted Orb')!, 5)
  })
})
