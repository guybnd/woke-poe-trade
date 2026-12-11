// Your PoE 2 sales in Ctrl+Space (search/poe2/sales.ts): PoE 1's sales answers,
// fed from the sales Net worth keeps in PoE 2, only while Net worth is on.
import { describe, it, expect, vi } from 'vitest'

const store = vi.hoisted(() => ({ reply: null as unknown }))
vi.mock('@/web/woke/net-worth/sales-store', async () => {
  const { computed } = await import('vue')
  return { salesReply: computed(() => store.reply), saleUnit: (c: string) => c, saleCurrencyNames: () => [] }
})
vi.mock('@/web/woke/net-worth/line-out-store', async () => {
  const { computed } = await import('vue')
  return {
    lineOutDoc: computed(() => new Map([['Runes of Aldur', { league: 'Runes of Aldur', sale: ['b'], listed: [] }]])),
    outIdsOf: (d: Map<string, { sale: string[] }>, league: string | null | undefined) => new Set(league ? d.get(league)?.sale ?? [] : [])
  }
})

const { provider } = await import('@/web/woke/search/poe2/sales')

const now = Date.parse('2026-11-30T18:00:00Z')
const sale = (id: string, typeLine: string, amount: number, currency: string, at = now - 3_600_000) =>
  ({ id, at, name: '', typeLine, baseType: typeLine, frameType: 5, icon: 'x.png', stack: 1, price: { amount, currency } })
const ctx = (on = true, league = 'Runes of Aldur') => ({
  price: () => null,
  items: [],
  tools: new Set(on ? ['woke-net-worth'] : []),
  divine: 200,
  now,
  league: { name: league, startedAt: null }
})

describe('PoE 2 sales in Ctrl+Space', () => {
  store.reply = { version: 1, league: 'Runes of Aldur', readAt: now, error: null, sales: [sale('a', 'Exalted Orb', 1, 'divine'), sale('b', 'Greater Iron Rune', 60, 'chaos')] }

  it('answers "sold" with today, leaving out what you left out', () => {
    const cards = provider.lookup()('sold', ctx() as never)
    expect(cards[0]).toMatchObject({ group: 'Answer', name: 'Sold today: 1 sale' })
    expect(cards[0].sections?.[0].rows?.[0]).toMatchObject({ chaos: 200 })
  })

  it("answers an item's name with your sales of it", () => {
    const cards = provider.lookup()('exalted', ctx() as never)
    expect(cards).toHaveLength(1)
    expect(cards[0]).toMatchObject({ group: 'Your sales', name: 'Sold Exalted Orb' })
  })

  it('says nothing with Net worth off or for another league', () => {
    expect(provider.lookup()('sold', ctx(false) as never)).toEqual([])
    expect(provider.lookup()('sold', ctx(true, 'Standard') as never)).toEqual([])
  })
})
