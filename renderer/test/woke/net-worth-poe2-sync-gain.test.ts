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
const { gainToday, movePointsOf, poe2Ledger, pointOf, readPointsOf, seriesOf, sinceLastSync, splitFrom } = await import('@/web/woke/net-worth/poe2-ledger')

const gainFrom = (a: Poe2HistoryPoint, b: Poe2HistoryPoint) => splitFrom(a, b)?.gain ?? null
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

  it('loot only: price moves of what you had are apart, as in PoE 1', () => {
    expect(splitFrom(at(1, [div(1)], 300), at(2, [div(1), div(2)], 300))).toEqual({ gain: 3000, held: { was: 3000, now: 3000 } })
    expect(splitFrom(at(1, [div(1)], 300), at(2, [div(1)], 310))).toEqual({ gain: 0, held: { was: 3000, now: 3100 } })
    // Both at once: what came in counts at the new price.
    expect(splitFrom(at(1, [div(1)], 300), at(2, [div(1), div(2)], 310))).toEqual({ gain: 3100, held: { was: 3000, now: 3100 } })
    // Spent, over a price that fell: gone at the new price, and the fall on all 20 (3,100 less in all).
    expect(splitFrom(at(1, [div(1), div(2)], 300), at(2, [div(1)], 290))).toEqual({ gain: -2900, held: { was: 6000, now: 5800 } })
    // All gone: at the last price it had.
    expect(splitFrom(at(1, [div(1)], 300), at(2, [rare], 290))).toMatchObject({ gain: -3000 })
  })
  it('loot and price moves add up to the change in worth', () => {
    const lot = (name: string, stack: number) => ({ ...div(1), id: name, typeLine: name, baseType: name, stack })
    const sync = (t: number, items: unknown[], prices: Record<string, number>) => pointOf(t, poe2Ledger(items as never, i => i.typeLine in prices ? { chaos: prices[i.typeLine] } : null), 300, '')
    // Kept, partly spent, more of, all gone, new.
    const a = sync(1, [lot('Kept', 7), lot('Spent', 40), lot('More', 3), lot('Gone', 5)], { Kept: 10, Spent: 300, More: 20, Gone: 50 })
    for (const up of [0.5, 1, 1.4]) {
      const b = sync(2, [lot('Kept', 7), lot('Spent', 12), lot('More', 9), lot('New', 2)], { Kept: 10 * up, Spent: 300 * up, More: 20 * up, New: 80 })
      const s = splitFrom(a, b)!
      expect(s.gain + s.held.now - s.held.was).toBeCloseTo(b.chaos - a.chaos)
    }
  })
  it('a price that came or went with poe.ninja is neither', () => {
    const none = (t: number, items: unknown[]) => pointOf(t, poe2Ledger(items as never, () => null), 300, '')
    expect(splitFrom(none(1, [div(1)]), at(2, [div(1)], 300))).toEqual({ gain: 0, held: { was: 0, now: 0 } })
    expect(splitFrom(at(1, [div(1)], 300), none(2, [div(1)]))).toEqual({ gain: 0, held: { was: 0, now: 0 } })
  })
  it("the option's example: 40 Divine Orbs up from 300 to 310 exalted while 150 exalted drops", () => {
    // An exalt at 2 chaos before, 3 after: prices in chaos moved a lot more.
    const lot = { ...div(1), stack: 40 }
    const ex = (n: number) => ({ ...div(2), id: 'ex', typeLine: 'Exalted Orb', baseType: 'Exalted Orb', stack: n })
    const sync = (t: number, items: unknown[], divEx: number, exalt: number) => pointOf(t, poe2Ledger(items as never, i => ({ chaos: i.typeLine === 'Exalted Orb' ? exalt : divEx * exalt })), divEx * exalt, '', exalt)
    const pts = [sync(1, [lot, ex(100)], 300, 2), sync(2, [lot, ex(250)], 310, 3)]
    expect(readPointsOf(pts)[1].netChaos! / 3).toBeCloseTo(150)
    expect(movePointsOf(pts, 'ex', 3)[1].netChaos! / 3).toBeCloseTo(400)
    // Read in divines, the divines you hold didn't move; the exalts fell.
    expect(movePointsOf(pts, 'div', 930)[1].netChaos! / 930).toBeCloseTo(100 / 310 - 100 / 300)
    // Holding exalts alone moves nothing in exalts.
    expect(movePointsOf([sync(1, [ex(100)], 300, 2), sync(2, [ex(100)], 300, 3)], 'ex', 3)[1].netChaos).toBeCloseTo(0)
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
  it('points saved by older versions keep the line but show no gain or loss', () => {
    const old = [{ at: 1, chaos: 3000, divine: 300, byKind: {} }, { at: 2, chaos: 3300, divine: 300, byKind: {}, counts: { [KEY]: 11 } }, { at: 3, chaos: 3600, divine: 300, byKind: {}, counts: { [KEY]: 12 } }]
    expect(seriesOf(old, 300).map(p => p.div)).toEqual([10, 11, 12])
    expect(readPointsOf(old).map(p => p.netChaos)).toEqual([null, null, null])
    expect(seriesOf(old, 300).map(p => p.netDiv)).toEqual([null, null, null])
    expect(movePointsOf(old, 'chaos', null).map(p => p.netChaos)).toEqual([null, null, null])
    // The first sync after the update, against the last old one.
    const now = { ...at(4, [div(1), div(2)], 300), gain: undefined }
    expect(gainFrom(old[2], now)).toBeNull()
    expect(gainToday(old, at(5, [div(1), div(2)], 300), 2)).toBeNull()
    // The sync just saved, held against itself, is no news either.
    const saved = at(5, [div(1), div(2)], 300)
    expect(gainToday([...old, saved], saved, 2)).toBeNull()
    expect(gainToday([saved], saved, 2)).toBe(0)
    // What came is still listed, without a total.
    expect(sinceLastSync([...old, now], poe2Ledger([div(1), div(2)] as never, () => ({ chaos: 300 })), 4)).toMatchObject({ chaos: null, changes: [{ delta: 8 }] })
    // The next sync on, it's told.
    const next = at(6, [div(1), div(2), div(3)], 310)
    expect(readPointsOf([...old, now, next]).map(p => p.netChaos)).toEqual([null, null, null, null, 3100])
    expect(gainToday([...old, now, next], next, 2)).toBe(3100)
  })
  it('Today adds up the syncs and leaves out the one that was still reading', () => {
    const a = at(10, [div(1)], 300, {}, null)
    const b = { ...at(20, [div(1), div(2)], 300), gain: null, held: null }
    const c = { ...at(30, [div(1), div(2), div(3)], 300), gain: 3000, held: { was: 6000, now: 6000 } }
    expect(gainToday([a, b, c], at(40, [div(1), div(2), div(3)], 310), 5)).toBe(3000)
    // One more since the last sync.
    expect(gainToday([a, b, c], at(40, [div(1), div(2), div(3), div(4)], 310), 5)).toBe(3000 + 3100)
    expect(gainToday([], a, 5)).toBeNull()
  })
})
