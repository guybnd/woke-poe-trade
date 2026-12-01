// The live run's glance with Session story off: no map history, so its maps
// come from Client.txt (they used to read 0).
import { describe, it, expect, vi } from 'vitest'
import { ref } from 'vue'
import { emptyRun } from '@/web/woke/net-worth/runs'
import type { Sale } from '@/web/woke/net-worth/sales'
import type { RunGlance } from '@/web/woke/net-worth/runs'

const T0 = Date.now() - 3_600_000
const run = emptyRun('r1', 'L', 'Strand', T0)
const sold: Sale = { id: 's1', at: T0 + 60_000, name: 'The Doctor', typeLine: 'The Doctor', baseType: 'The Doctor', frameType: 6, icon: '', stack: 1, price: { amount: 300, currency: 'chaos' } }
const docs = new Map<string, unknown>([['L-runs', { live: run, done: [] }]])

vi.mock('@/web/woke/shared/host', () => ({
  hostRequest: async (op: string, args: { key?: string, value?: unknown, league?: string }) => {
    if (op === 'doc-get' || op === 'doc-get-strict') return docs.get(args.key!) ?? null
    if (op === 'doc-put') { docs.set(args.key!, args.value); return true }
    if (op === 'trade-history') return { league: args.league, readAt: 1, sales: [sold], error: null }
    return null
  }
}))
vi.mock('@/web/woke/ui/layer', () => ({ toast: () => {} }))
vi.mock('@/web/woke/shared/map-history', async (orig) => ({ ...(await orig<object>()), readMapDay: async () => [], RECENT_MAPS_KEY: 'recent-maps', nightsCollection: () => 'session-story', dayKey: (at: number) => String(Math.floor(at / 86_400_000)) }))
vi.mock('@/web/woke/net-worth/run-time', () => ({ fightsIn: () => 0, runTimeIn: async () => ({ ms: { map: 3_000_000, play: 0, hub: 600_000, off: 0 }, fights: 0, maps: 4, lastMapAt: T0 + 1_800_000 }) }))
vi.mock('@/web/woke/net-worth/prices', () => ({ ninjaPriceOf: () => () => null }))
vi.mock('@/web/background/Prices', () => ({
  usePoeninja: () => ({ updatedAt: ref(1), xchgRate: ref(200), findPriceByQuery: () => null })
}))
vi.mock('@/web/background/IPC', () => ({ MainProcess: { onEvent: () => {} } }))

const { runMapsNow } = await import('@/web/woke/session-story/glance-run')
const { recordRunRead, stopRun, runsDoc } = await import('@/web/woke/net-worth/run-store')

describe('run maps without Session story', () => {
  const points = [{ at: T0, chaos: 1000, divine: 200, byCategory: { currency: 1000, fragments: 0, cards: 0, gear: 0, other: 0 }, netChaos: null, top: [] }]
  it('the glance counts the maps Client.txt has', async () => {
    await recordRunRead('L', null, points, 200)
    const g = docs.get('L-run-glance') as RunGlance
    expect(g.maps).toBe(4)
    // The open map, saved by Session story once it's over, isn't added again.
    expect(g.lastMapAt).toBe(T0 + 1_800_000)
    expect(runMapsNow({ ...g, startAt: g.startAt }, [{ enteredAt: T0 + 1_800_000, leftAt: T0 + 2_400_000 }])).toBe(4)
    expect(runMapsNow({ ...g, startAt: g.startAt }, [{ enteredAt: T0 + 2_500_000, leftAt: T0 + 2_900_000 }])).toBe(5)
  })
  it('Stop keeps them', async () => {
    await stopRun('L', points, 200, 'r1')
    expect(runsDoc.value.done[0]?.final?.maps).toBe(4)
  })
})
