// Session analytics in PoE 2: profit from your trade site sales, as PoE 2 has
// no stash reads (analytics/poe2/sales-income.ts), and its Ctrl+Space answer.
import { describe, it, expect, vi } from 'vitest'
import { ref } from 'vue'
import type { Sale, SalesReply } from '@/web/woke/net-worth/sales'
import type { NightStory } from '@/web/woke/session-story/story'
import type { MapRecord } from '@/web/woke/session-story/map-log'

vi.mock('@/web/background/Prices', () => ({
  usePoeninja: () => ({ updatedAt: ref(1), xchgRate: ref(100), findPriceByQuery: () => null })
}))
vi.mock('@/web/background/IPC', () => ({ MainProcess: { onEvent: () => {} }, Host: { isElectron: false } }))
vi.mock('@/web/woke/ui', () => ({ toast: () => {} }))
vi.mock('@/web/woke/shared/rate-time-now', () => ({ rateTime: () => 'play' }))
vi.mock('@/web/woke/session-story/store', () => ({ useNights: () => ({ live: ref(null), nights: ref([]), load: async () => {} }) }))
vi.mock('@/web/background/Leagues', () => ({ useLeagues: () => ({ selectedId: ref('Dawn') }) }))
const replies = new Map<string, SalesReply>()
vi.mock('@/web/woke/shared/host', () => ({
  hostRequest: async (op: string, args: { league: string }) => op === 'trade-history' ? replies.get(args.league) ?? null : null
}))

const MIN = 60_000
const sale = (id: string, at: number, amount: number, currency = 'chaos'): Sale => ({
  id, at, name: '', typeLine: 'Exalted Orb', baseType: 'Exalted Orb', frameType: 5, stack: 1, icon: '', price: { amount, currency }
})
replies.set('Dawn', {
  league: 'Dawn',
  readAt: 1,
  error: null,
  sales: [sale('a', 10 * MIN, 30), sale('b', 50 * MIN, 1, 'divine'), sale('c', 55 * MIN, 5, 'mirror-of-nothing'), sale('d', 200 * MIN, 7)]
})

const { leagueMaps, nightWindow, salesProfit, salesRows, useSalesIncome } = await import('@/web/woke/analytics/poe2/sales-income')
const { sessionProfitLookup, wanted } = await import('@/web/woke/search/poe2/session-profit')

const night = (over: Partial<NightStory> = {}): NightStory => ({
  id: 'n', startedAt: 0, endedAt: 60 * MIN, maps: [], strip: [], mapMs: 0, otherMs: 0, deathsAt: [], profitChaos: null, divine: 100, best: null, ...over
})
const map = (enteredAt: number, leftAt: number) => ({ enteredAt, leftAt }) as MapRecord

describe('PoE 2 session profit from sales', () => {
  it('counts a finished night until the quiet gap after it, or the next night', () => {
    expect(nightWindow({ startedAt: 0, endedAt: 60 * MIN }, null, false)).toEqual([0, 75 * MIN])
    expect(nightWindow({ startedAt: 0, endedAt: 60 * MIN }, 70 * MIN, false)).toEqual([0, 70 * MIN])
    // The live night: up to its last log line, the span its per hour uses.
    expect(nightWindow({ startedAt: 0, endedAt: 60 * MIN }, null, true)).toEqual([0, 60 * MIN + 1])
  })

  it('adds up the priced sales and counts the ones without a price apart', () => {
    const p = salesProfit([{ at: 1, chaos: 30 }, { at: 2, chaos: null }, { at: 99, chaos: 5 }], 0, 50)
    expect(p).toMatchObject({ chaos: 30, sessions: 1, unpriced: 1, perMap: true })
    expect(p!.from).toMatch(/trade site/)
    expect(salesProfit([{ at: 99, chaos: 5 }], 0, 50)).toBeNull()
  })

  it('makes one Map history row per stretch between maps', () => {
    const list = [{ at: 0, chaos: 99 }, { at: 5, chaos: 10 }, { at: 25, chaos: 3 }, { at: 28, chaos: 4 }, { at: 29, chaos: null }, { at: 41, chaos: null }]
    const rows = salesRows(list, [map(20, 24), map(1, 4), map(40, 45)])
    // Newest first, as incomeRows gives them. The sale before the first map
    // listed is left out; a stretch with only unpriced sales still shows.
    expect(rows.map(r => [r.at, r.chaos, r.sales, r.unpriced ?? 0, r.since, r.maps])).toEqual([
      [41, 0, 1, 1, 29, 0],
      [29, 7, 3, 1, 5, 1],
      [5, 10, 1, 0, null, 0]
    ])
    expect(salesRows(list, [])).toEqual([])
    expect(rows.every(r => r.perHour == null && !r.purchase)).toBe(true)
  })

  it('reads the league\'s sales file and prices it with poe.ninja\'s rates', async () => {
    const income = useSalesIncome()
    await vi.waitFor(() => expect(income.list.value.length).toBe(4))
    // a (30c) + b (1 div = 100c); c has no rate; d is after the night.
    expect(income.nightProfit(night(), null)).toMatchObject({ chaos: 130, sessions: 2, unpriced: 1 })
    // a (10 min) is before the one map listed: left out of Map history.
    expect(income.rows([map(20 * MIN, 40 * MIN)]).map(r => r.chaos)).toEqual([107])
    // All range: another league's map neither splits the rows nor counts.
    const other = { ...map(25 * MIN, 30 * MIN), league: 'Standard' }
    expect(income.rows([map(20 * MIN, 40 * MIN), other]).map(r => [r.chaos, r.maps])).toEqual([[107, 0]])
  })

  it("keeps this league's maps and maps saved before leagues were noted", () => {
    const ms = [{ league: 'Dawn' }, { league: 'Standard' }, {}]
    expect(leagueMaps(ms, 'Dawn')).toEqual([{ league: 'Dawn' }, {}])
    // Another league's map between two sales: not counted on the later row.
    const all = [{ ...map(1, 4), league: 'Dawn' }, { ...map(6, 8), league: 'Standard' }, { ...map(10, 12), league: 'Dawn' }]
    const rows = salesRows([{ at: 5, chaos: 1 }, { at: 13, chaos: 2 }], leagueMaps(all, 'Dawn'))
    expect(rows.map(r => [r.at, r.maps])).toEqual([[13, 1], [5, 0]])
  })
})

describe('PoE 2 Ctrl+Space: session profit', () => {
  const ctx = { now: 60 * MIN, divine: null, tools: new Set(['woke-session-analytics']) } as unknown as Parameters<ReturnType<typeof sessionProfitLookup>>[1]

  it('answers profit, per hour and per map, not a short prefix', () => {
    expect(wanted('pro')).toBe(false)
    expect(wanted('profit')).toBe(true)
    expect(wanted('per hour')).toBe(true)
    expect(wanted('per map')).toBe(true)
  })

  it('shows sold, per hour and per map for the live session', () => {
    const live = night({ maps: [{ name: 'A', level: 70, enteredAt: 0, mapMs: 1, otherMs: 0, deaths: 0 }, { name: 'B', level: 70, enteredAt: 1, mapMs: 1, otherMs: 0, deaths: 0 }] as NightStory['maps'] })
    const cards = sessionProfitLookup(live, null, () => ({ chaos: 120, sessions: 3, unpriced: 0, from: '', perMap: true }))('profit', ctx)
    expect(cards).toHaveLength(1)
    const rows = cards[0].sections![0].rows!
    expect(rows.find(r => r.label === 'Sold')?.chaos).toBe(120)
    expect(rows.find(r => r.label === 'Per hour')?.chaos).toBe(120)
    expect(rows.find(r => r.label === 'Per map')?.chaos).toBe(60)
    expect(cards[0].actions?.[0]).toMatchObject({ open: { tool: 'woke-session-analytics', id: 'history' } })
  })

  it('says nothing sold yet when there are no sales', () => {
    const cards = sessionProfitLookup(night(), null, () => null)('per hour', ctx)
    expect(cards[0].sub).toBe('Nothing sold yet')
  })
})
