// PoE 2 Net worth: a big stash is read over several syncs ("1,000 of 1,500
// read, the rest on the next sync"). The items the second sync gets to were
// there all along, so they aren't profit.
import { describe, it, expect, vi } from 'vitest'
import { effectScope, nextTick, reactive, ref } from 'vue'
import type { Poe2HistoryPoint } from '@/web/woke/net-worth/poe2-ledger'

const saved: Poe2HistoryPoint[] = []
let stash: unknown = null
let locked = false
vi.mock('@/web/background/IPC', () => ({ Host: { isElectron: true }, MainProcess: { onEvent: () => {} } }))
vi.mock('@/web/background/Prices', () => ({ usePoeninja: () => ({ updatedAt: ref(1), xchgRate: ref(300), findPriceByQuery: () => null }) }))
vi.mock('@/web/woke/shared/rate-time-now', () => ({ rateTime: () => 'all' }))
vi.mock('@/web/woke/net-worth/sales-store', () => ({ ninjaWithGraph: (s: { typeLine: string }) => s.typeLine === 'Divine Orb' ? { chaos: 300 } : null }))
vi.mock('@/web/woke/shared/host', () => ({
  hostRequest: async (op: string, args: { point?: Poe2HistoryPoint }) => {
    if (op === 'poe2-stash-history') {
      if (locked) throw new Error('EBUSY')
      if (args.point) saved.push(JSON.parse(JSON.stringify(args.point)))
      return { points: [...saved] }
    }
    if (op === 'poe2-stash') return stash
    return { path: null, lines: [] }
  }
}))
const { loadPoe2Stash } = await import('@/web/woke/net-worth/poe2-stash-store')
const { scopeOf } = await import('@/web/woke/net-worth/poe2-stash')
const { usePoe2Ledger } = await import('@/web/woke/net-worth/poe2-ledger-store')
const { gainFrom, gainToday, poe2Ledger, pointOf, readPointsOf, seriesOf, sinceLastSync } = await import('@/web/woke/net-worth/poe2-ledger')

const div = (id: number) => ({ id: `d${id}`, name: '', typeLine: 'Divine Orb', baseType: 'Divine Orb', frameType: 5, icon: '', stack: 10, ilvl: 0, tab: `T${id}`, x: 0, y: 0, ask: null, indexed: 0, readAt: 1, category: 'currency' })
const reply = (readAt: number, n: number, waiting: number) => ({
  version: 1,
  league: 'L',
  account: 'a',
  items: Array.from({ length: n }, (_, i) => div(i)),
  listedAt: readAt,
  listed: n + waiting,
  readAt,
  running: false,
  phase: null,
  progress: null,
  waiting,
  unseen: 0,
  error: null,
  requests: {},
  nextSyncAt: null,
  excluded: []
})
const settle = async () => { for (let i = 0; i < 10; i++) { await nextTick(); await new Promise(resolve => setTimeout(resolve, 0)) } }

describe('PoE 2 Net worth: a stash read over two syncs', () => {
  it('the rest of the stash is not a gain', async () => {
    const at = Date.now() - 3_600_000
    const scope = effectScope()
    const l = scope.run(() => usePoe2Ledger({} as never, ref('L'), ref(true)))!
    await settle()
    stash = reply(at, 10, 5)
    await loadPoe2Stash('L')
    await settle()
    stash = reply(at + 1_800_000, 15, 0)
    await loadPoe2Stash('L')
    await settle()
    l.stop()
    const got = { since: l.since.value?.chaos ?? 0, perHour: readPointsOf(l.points.value)[1]?.netChaos ?? 0 }
    scope.stop()
    // Both syncs were seen.
    expect(saved.length).toBe(2)
    // Nothing was picked up between them: 0, or not told.
    expect(got).toEqual({ since: 0, perHour: 0 })
  })
  it('your own price for an item you had all along is not a gain', async () => {
    saved.length = 0
    const at = Date.now() - 3_600_000
    const rare = { ...div(99), id: 'rare', typeLine: 'Gold Ring', baseType: 'Gold Ring', name: 'Doom Loop', frameType: 2, stack: 1, category: 'accessory' }
    const config = reactive({}) as never
    const scope = effectScope()
    const l = scope.run(() => usePoe2Ledger(config, ref('M'), ref(true)))!
    await settle()
    stash = { ...reply(at, 1, 0), league: 'M', items: [div(1), rare] }
    await loadPoe2Stash('M')
    await settle()
    l.setPrice('id|rare', 3000)
    await settle()
    stash = { ...reply(at + 1_800_000, 1, 0), league: 'M', items: [div(1), rare] }
    await loadPoe2Stash('M')
    await settle()
    l.stop()
    const got = l.since.value
    scope.stop()
    expect(saved.length).toBe(2)
    expect(got?.changes ?? []).toEqual([])
    expect(got?.chaos ?? 0).toBe(0)
  })
})

describe('PoE 2 Net worth: saved history that could not be read', () => {
  it('is asked for again with the next sync, which is then saved', async () => {
    saved.length = 0
    locked = true
    const scope = effectScope()
    const l = scope.run(() => usePoe2Ledger({} as never, ref('N'), ref(true)))!
    await settle()
    locked = false
    const at = Date.now() - 60_000
    stash = { ...reply(at, 1, 0), league: 'N' }
    await loadPoe2Stash('N')
    await settle()
    l.stop()
    const got = l.points.value.map(p => p.at)
    scope.stop()
    expect(got).toEqual([at])
  })
})

describe("PoE 2 Net worth: what counts as a sync's gain", () => {
  const rare = { ...div(99), id: 'rare', typeLine: 'Gold Ring', baseType: 'Gold Ring', name: 'Doom Loop', frameType: 2, stack: 1, category: 'accessory' }
  const at = (t: number, items: unknown[], price: number, prefs = {}, scope: string | null = '') =>
    pointOf(t, poe2Ledger(items as never, i => i.typeLine === 'Divine Orb' ? { chaos: price } : null, prefs), 300, scope)
  const KEY = '5||Divine Orb'

  it('loot, and price moves of what you had', () => {
    expect(gainFrom(at(1, [div(1)], 300), at(2, [div(1), div(2)], 300))).toBe(3000)
    expect(gainFrom(at(1, [div(1)], 300), at(2, [div(1)], 310))).toBe(100)
  })
  it('not your own price set, changed or taken back, nor a line left out or counted again', () => {
    const plain = at(1, [div(1), rare], 300)
    const mine = at(2, [div(1), rare], 300, { mine: { 'id|rare': 3000 } })
    const other = at(3, [div(1), rare], 300, { mine: { 'id|rare': 4000 } })
    const out = at(4, [div(1), rare], 300, { ignored: [KEY] })
    for (const [a, b] of [[plain, mine], [mine, other], [other, plain], [plain, out], [out, plain]]) expect(gainFrom(a, b)).toBe(0)
    expect(sinceLastSync([out, { ...plain, at: 9, gain: 0 }], poe2Ledger([div(1), rare] as never, () => ({ chaos: 300 })), 9)).toEqual({ chaos: 0, changes: [] })
    // One you got since at your own price is.
    expect(gainFrom(at(1, [div(1)], 300), mine)).toBe(3000)
  })
  it("can't be told over a stash not read whole yet, or other categories", () => {
    expect(gainFrom(at(1, [div(1)], 300, {}, null), at(2, [div(1), div(2)], 300))).toBeNull()
    expect(gainFrom(at(1, [div(1)], 300, {}, 'gem'), at(2, [div(1), div(2)], 300))).toBeNull()
  })
  it('what a sync covers, from its reply', () => {
    const r = { waiting: 0, error: null, excluded: ['nonunique', 'gem'] }
    expect(scopeOf({ ...r, readOnce: ['gem'] })).toBe('gem,nonunique')
    // Gems weren't counted when everything was read, now they are.
    expect(scopeOf({ ...r, excluded: [], readOnce: ['gem'] })).toBeNull()
    expect(scopeOf({ ...r, readOnce: null })).toBeNull()
    // A file from before this was kept.
    expect(scopeOf(r)).toBeUndefined()
    expect(scopeOf({ ...r, waiting: 5 })).toBeNull()
  })
  it('points saved by older versions read as they did', () => {
    const old = [{ at: 1, chaos: 3000, divine: 300, byKind: {} }, { at: 2, chaos: 3300, divine: 300, byKind: {}, counts: { [KEY]: 11 } }, { at: 3, chaos: 3600, divine: 300, byKind: {}, counts: { [KEY]: 12 } }]
    expect(readPointsOf(old).map(p => p.netChaos)).toEqual([null, 300, 300])
    expect(seriesOf(old, 300).map(p => p.netDiv)).toEqual([null, 1, 1])
    // The first sync after the update, against the last old one.
    const now = { ...at(4, [div(1), div(2)], 300), gain: undefined }
    expect(gainFrom(old[2], now)).toBe(2400)
    expect(gainToday(old, at(5, [div(1), div(2)], 300), 2)).toBe(300 + 300 + 2400)
  })
  it('Today adds up the syncs and leaves out the one that was still reading', () => {
    const a = at(10, [div(1)], 300, {}, null)
    const b = { ...at(20, [div(1), div(2)], 300), gain: null }
    const c = { ...at(30, [div(1), div(2), div(3)], 300), gain: 3000 }
    expect(gainToday([a, b, c], at(40, [div(1), div(2), div(3)], 310), 5)).toBe(3000 + 300)
    expect(gainToday([], a, 5)).toBeNull()
  })
})
