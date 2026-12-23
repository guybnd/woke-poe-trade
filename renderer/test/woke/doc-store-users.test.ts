// What the stores that keep a saved document do with it: what's in the file
// stays, a file that can't be read right now is never written over, and each
// game keeps its own. The same for every store, whatever reads and writes it.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { watch } from 'vue'
import { fakeDocs } from '../helpers/fake-docs'

const host = fakeDocs()
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: host.request }))
vi.mock('@/web/background/Leagues', () => ({ useLeagues: () => ({ selectedId: { value: 'Standard' } }) }))
vi.mock('@/web/background/Prices', () => ({ usePoeninja: () => ({ xchgRate: { value: 180 } }) }))

const faustus = { reads: [] as string[], done: [] as Array<() => void> }
vi.mock('@/web/woke/net-worth/faustus-read', () => ({
  readFaustus: (league: string, _since: number, now: number) => new Promise(resolve => {
    faustus.reads.push(league)
    faustus.done.push(() => { resolve({ at: now, listings: [] }) })
  })
}))

const T0 = new Date(2026, 11, 20, 21).getTime()
const GAMES = ['poe1', 'poe2'] as const
type Game = typeof GAMES[number]
const own = (name: string, g: Game) => g === 'poe2' ? `${name}-poe2` : name

// The stores of a fresh start in this game.
async function start (g: Game) {
  vi.resetModules()
  const { activeGame } = await import('@/web/woke/game')
  const { useGameData } = await import('@/assets/data')
  activeGame.value = g
  useGameData(g)
}
const settle = async () => { for (let i = 0; i < 20; i++) await Promise.resolve() }

beforeEach(() => { host.reset(); faustus.reads.length = faustus.done.length = 0; vi.useFakeTimers({ now: T0 }) })
afterEach(() => { vi.useRealTimers(); vi.unstubAllGlobals() })

const READS = {
  poe1: { league: 'Standard', name: 'Carcass Jack', tag: '6L', fair: 35, n: 8 },
  poe2: { g: 'poe2' as const, league: 'Standard', name: 'Atziri\'s Disdain', tag: 'sockets', s: 2, fair: 90, n: 6 }
}
const DOC = 'unique-premiums/reads'

describe.each(GAMES)('your searches of uniques (%s)', (g) => {
  const read = READS[g]
  it('a new one goes after the saved ones; the same version is replaced', async () => {
    const other = { ...READS[g === 'poe1' ? 'poe2' : 'poe1'], ts: T0 - 5000 }
    host.set(DOC, [other, { ...read, ts: T0 - 9000, fair: 1 }])
    await start(g)
    const m = await import('@/web/woke/price-insight/unique-reads')
    await m.loadUniqueReads()
    m.addUniqueRead({ ...read, ts: T0 } as never)
    await settle()
    expect(host.get(DOC)).toEqual([other, { ...read, ts: T0 }])
    m.addUniqueRead({ ...read, ts: T0 } as never)
    await settle()
    expect(host.puts).toHaveLength(1)
    expect(m.readsOf(read.name, 'Standard', g)).toEqual([{ ...read, ts: T0 }])
  })
  it('one added before the file was asked for keeps the saved ones; over 14 days old go', async () => {
    const day = 86_400_000
    host.set(DOC, [{ ...read, tag: 'foil', ts: T0 - 15 * day }, { ...read, tag: 'corrupted', ts: T0 - 13 * day }])
    await start(g)
    const m = await import('@/web/woke/price-insight/unique-reads')
    m.addUniqueRead({ ...read, ts: T0 } as never)
    await settle()
    expect(host.get<Array<{ tag: string }>>(DOC).map(r => r.tag)).toEqual(['corrupted', read.tag])
  })
})

describe.each(GAMES)('your searches of uniques, file locked at the first read (%s)', (g) => {
  const read = READS[g]
  it('the saved ones stay, and the new one joins them once the file reads', async () => {
    const saved = [{ ...read, tag: 'corrupted', ts: T0 - 9000 }]
    host.set(DOC, saved)
    host.state.locked = true
    await start(g)
    const m = await import('@/web/woke/price-insight/unique-reads')
    await m.loadUniqueReads()
    m.addUniqueRead({ ...read, ts: T0 } as never)
    await settle()
    expect(host.get(DOC)).toEqual(saved)
    host.state.locked = false
    await vi.advanceTimersByTimeAsync(60_000)
    expect(host.get(DOC)).toEqual([...saved, { ...read, ts: T0 }])
  })
})

const CHECKS = {
  poe1: { key: 'k1', league: 'Standard', label: 'Mageblood', fair: 200, low: 180, high: 220, n: 9 },
  poe2: { key: 'k2', league: 'Standard', label: 'Headhunter', fair: 300, low: 280, high: 320, n: 7, game: 'poe2' as const }
}
const LOG = 'price-log/checks'

describe.each(GAMES)('price check history (%s)', (g) => {
  const check = CHECKS[g]
  const saved = { ...CHECKS[g === 'poe1' ? 'poe2' : 'poe1'], ts: T0 - 5000 }
  it('a check goes after the saved ones, one made again within 10 min replaces it', async () => {
    host.set(LOG, [saved])
    await start(g)
    const m = await import('@/web/woke/price-insight/price-log')
    await settle()
    expect(m.priceLog.value).toEqual([saved])
    m.logPriceCheck({ ...check, ts: T0 })
    m.logPriceCheck({ ...check, ts: T0 + 60_000, fair: 5 })
    await settle()
    expect(host.get(LOG)).toEqual([saved, { ...check, ts: T0, fair: 5 }])
  })
  it('locked: checks show at once, and go after the saved ones a minute later', async () => {
    host.set(LOG, [saved])
    host.state.locked = true
    await start(g)
    const m = await import('@/web/woke/price-insight/price-log')
    await settle()
    m.logPriceCheck({ ...check, ts: T0 })
    await settle()
    expect(m.priceLog.value).toEqual([{ ...check, ts: T0 }])
    expect(host.puts).toEqual([])
    host.state.locked = false
    await vi.advanceTimersByTimeAsync(60_000)
    expect(host.get(LOG)).toEqual([saved, { ...check, ts: T0 }])
    expect(m.priceLog.value).toHaveLength(2)
  })
  it('the copy an old version kept in the overlay is brought over once', async () => {
    const old = { ...check, ts: T0 - 9000 }
    const store = new Map([['woke.priceLog', JSON.stringify([old, saved])]])
    vi.stubGlobal('localStorage', { getItem: (k: string) => store.get(k) ?? null, removeItem: (k: string) => { store.delete(k) } })
    host.set(LOG, [saved])
    host.state.locked = true
    await start(g)
    await import('@/web/woke/price-insight/price-log')
    await settle()
    expect(store.size).toBe(1)
    host.state.locked = false
    await vi.advanceTimersByTimeAsync(60_000)
    expect(host.get(LOG)).toEqual([old, saved])
    expect(store.size).toBe(0)
  })
})

const CHECK = { at: T0, rank: 2, total: 10, asks: [1, 2, 3], mine: 2 }

describe.each(GAMES)('Still cheapest checks (%s)', (g) => {
  const id = `${own('net-worth', g)}/Standard-cheapest`
  it('a check and a new price go in beside the saved ones, in this game\'s file', async () => {
    host.set(id, { league: 'Standard', checks: { a: CHECK } })
    await start(g)
    const m = await import('@/web/woke/net-worth/cheapest-store')
    await m.saveCheck('Standard', 'b', CHECK as never)
    await m.setTarget('Standard', 'b', { amount: 5, currency: 'divine', at: T0 } as never)
    const doc = host.get<{ checks: object, targets: object }>(id)
    expect(Object.keys(doc.checks)).toEqual(['a', 'b'])
    expect(Object.keys(doc.targets)).toEqual(['b'])
    expect(m.cheapestDoc.value).toEqual(doc)
    expect([...host.docs.keys()]).toEqual([id])
  })
  it('locked: nothing is saved over it; read again on the next one', async () => {
    host.set(id, { league: 'Standard', checks: { a: CHECK } })
    host.state.locked = true
    await start(g)
    const m = await import('@/web/woke/net-worth/cheapest-store')
    await m.saveCheck('Standard', 'b', CHECK as never)
    expect(host.puts).toEqual([])
    host.state.locked = false
    await m.saveCheck('Standard', 'c', CHECK as never)
    expect(Object.keys(host.get<{ checks: object }>(id).checks)).toEqual(expect.arrayContaining(['a', 'c']))
  })
})

const LISTING = { poe1: { id: 'x', typeLine: 'Leather Belt', name: 'Headhunter' }, poe2: { id: 'x', typeLine: 'Heavy Belt', name: 'Headhunter' } }

describe.each(GAMES)('your Faustus listings (%s)', (g) => {
  const col = own('net-worth', g)
  const listing = { ...LISTING[g], at: T0 - 1000, stack: 1, price: { amount: 5, currency: 'divine' } }
  const read = (at: number) => ({ at, listings: [listing] }) as never
  it('a read keeps the first time each was seen; the same read again writes nothing', async () => {
    host.set(`${col}/Standard-pending`, { league: 'Standard', readAt: 1, listings: [listing], firstSeen: { x: 77 } })
    await start(g)
    const m = await import('@/web/woke/net-worth/pending-store')
    await m.notePendingRead('Standard', read(T0))
    expect(host.get(`${col}/Standard-pending`)).toMatchObject({ readAt: T0, firstSeen: { x: 77 } })
    // The dock's glance is PoE 1's.
    expect(host.docs.has(`${col}/Standard-pending-glance`)).toBe(g === 'poe1')
    const n = host.puts.length
    await m.notePendingRead('Standard', read(T0))
    expect(host.puts).toHaveLength(n)
  })
  it('a read that ends after the league switched is saved in its own league', async () => {
    host.set(`${col}/Standard-pending`, { league: 'Standard', readAt: 1, listings: [listing], firstSeen: { x: 77 } })
    await start(g)
    const m = await import('@/web/woke/net-worth/pending-store')
    await m.loadPending('Covens')
    await m.notePendingRead('Standard', read(T0))
    expect(host.get(`${col}/Standard-pending`)).toMatchObject({ league: 'Standard', readAt: T0, firstSeen: { x: 77 } })
    expect(m.pendingDoc.value).toBeNull()
    expect(host.docs.has(`${col}/Covens-pending`)).toBe(false)
  })
})

describe.each(GAMES)('your Faustus listings, file held for a moment (%s)', (g) => {
  const col = own('net-worth', g)
  const listing = { ...LISTING[g], at: T0 - 1000, stack: 1, price: { amount: 5, currency: 'divine' } }
  it.each(['locked', 'putFails'] as const)('%s: the listings and PoE 1\'s dock glance both follow the read', async (how) => {
    const old = { league: 'Standard', readAt: 1, listings: [listing], firstSeen: { x: 77 } }
    host.set(`${col}/Standard-pending`, old)
    await start(g)
    const m = await import('@/web/woke/net-worth/pending-store')
    const { listedGlance } = await import('@/web/woke/net-worth/pending-glance')
    if (how === 'putFails') await m.loadPending('Standard')
    host.state[how] = true
    await m.notePendingRead('Standard', { at: T0, listings: [listing] } as never)
    expect(host.get(`${col}/Standard-pending`)).toEqual(old)
    // Read but not written: the dock has it at once.
    if (how === 'putFails') expect(listedGlance.value?.readAt).toBe(g === 'poe1' ? T0 : undefined)
    host.state[how] = false
    await vi.advanceTimersByTimeAsync(60_000)
    expect(host.get(`${col}/Standard-pending`)).toMatchObject({ readAt: T0, firstSeen: { x: 77 } })
    expect(listedGlance.value).toEqual(g === 'poe1' ? { league: 'Standard', readAt: T0, items: [['x', 77, 5, 'divine']] } : null)
    expect(host.get(`${col}/Standard-pending-glance`) ?? null).toEqual(listedGlance.value)
  })
})

describe.each(GAMES)('Refresh listings (%s)', (g) => {
  const col = own('net-worth', g)
  it('a second Refresh of the same league while it reads makes no second search', async () => {
    await start(g)
    const m = await import('@/web/woke/net-worth/pending-store')
    const a = m.refreshPending('Standard')
    m.refreshPending('Standard').catch(() => {})
    await vi.waitFor(() => { expect(faustus.done).toHaveLength(1) })
    expect(m.pendingReading.value.has('Standard')).toBe(true)
    faustus.done[0]()
    await a
    await settle()
    expect(faustus.reads).toEqual(['Standard'])
    expect(m.pendingReading.value.size).toBe(0)
  })
  it('the league switched while it reads: the new league is read after it', async () => {
    await start(g)
    const m = await import('@/web/woke/net-worth/pending-store')
    await m.loadPending('Standard')
    const a = m.refreshPending('Standard')
    await vi.waitFor(() => { expect(faustus.done).toHaveLength(1) })
    await m.loadPending('Covens')
    const b = m.refreshPending('Covens')
    faustus.done[0]()
    await a
    await vi.waitFor(() => { expect(faustus.reads).toEqual(['Standard', 'Covens']) })
    expect([...m.pendingReading.value]).toEqual(['Covens'])
    faustus.done[1]()
    await b
    expect(m.pendingReading.value.size).toBe(0)
    expect(m.pendingDoc.value).toMatchObject({ league: 'Covens' })
    expect(host.get(`${col}/Standard-pending`)).toMatchObject({ league: 'Standard' })
    expect(host.get(`${col}/Covens-pending`)).toMatchObject({ league: 'Covens' })
  })
})

const draft = (g: Game, startedAt: number) => {
  const name = g === 'poe1' ? 'Strand' : 'Alpine Ridge'
  const areaId = g === 'poe1' ? 'MapWorldsStrand' : 'MapAlpineRidge'
  return { startedAt, lastAt: startedAt + 600_000, segs: [{ name, areaId, seed: '11', level: 80, kind: 'map', enteredAt: startedAt, leftAt: startedAt + 600_000, at: startedAt, ms: 600_000 }], deaths: [], levels: [], npcs: [] }
}
const mapRec = (g: Game, key: string, enteredAt: number) => ({
  key, name: g === 'poe1' ? 'Strand' : 'Alpine Ridge', areaLevel: 80, enteredAt, leftAt: enteredAt + 60_000, mapMs: 60_000, deaths: 0, npcs: [], char: null, className: null, charLevel: null, levelsGained: 0
})

describe.each(GAMES)('Session story (%s)', (g) => {
  const nightsId = `${own('session-story', g)}/nights`
  const recentId = `${own('session-story', g)}/recent-maps`
  const dayId = `${own('map-history', g)}/2026-12-20`
  async function nights () {
    await start(g)
    return (await import('@/web/woke/session-story/store')).useNights()
  }
  it('a finished night goes in with the saved ones', async () => {
    const a = await nights()
    await a.finish(draft(g, T0 - 9e7) as never)
    const b = await nights()
    await b.finish(draft(g, T0) as never)
    expect(host.get<Array<{ startedAt: number }>>(nightsId).map(n => n.startedAt).sort()).toEqual([T0 - 9e7, T0])
    expect(b.nights.value).toHaveLength(2)
  })
  it('locked: nights finished meanwhile are kept, and saved with the file\'s once it reads', async () => {
    const a = await nights()
    await a.finish(draft(g, T0 - 9e7) as never)
    host.puts.length = 0
    host.state.locked = true
    const b = await nights()
    await b.finish(draft(g, T0) as never)
    expect(b.loadError.value).toBe('EBUSY')
    expect(host.puts).toEqual([])
    host.state.locked = false
    await b.load()
    await settle()
    expect(b.loadError.value).toBe('')
    expect(host.get<unknown[]>(nightsId)).toHaveLength(2)
  })
  it('a map goes in the recent list and its day', async () => {
    host.set(recentId, [mapRec(g, 'a:1', T0 - 500_000)])
    host.set(dayId, [mapRec(g, 'a:1', T0 - 500_000)])
    const s = await nights()
    await s.addMap(mapRec(g, 'b:2', T0) as never)
    expect(host.get<Array<{ key: string }>>(recentId).map(m => m.key)).toEqual(['b:2', 'a:1'])
    expect(host.get<Array<{ key: string }>>(dayId).map(m => m.key)).toEqual(['b:2', 'a:1'])
    expect(s.lastSaved.value?.key).toBe('b:2')
  })
  it('a map another page saved in the same day stays', async () => {
    const s = await nights()
    await s.addMap(mapRec(g, 'a:1', T0) as never)
    host.set(dayId, [mapRec(g, 'other:9', T0 + 100_000), ...host.get<object[]>(dayId)])
    await s.addMap(mapRec(g, 'b:2', T0 + 200_000) as never)
    expect(host.get<Array<{ key: string }>>(dayId).map(m => m.key)).toEqual(['b:2', 'other:9', 'a:1'])
  })
  it('locked: the maps waiting reach the open Map history once their day saves', async () => {
    host.set(dayId, [mapRec(g, 'a:1', T0 - 500_000)])
    host.state.locked = true
    const s = await nights()
    const shown: string[] = []
    watch(s.lastSaved, (m) => { if (m) shown.push(m.key) }, { flush: 'sync' })
    await s.addMap(mapRec(g, 'b:2', T0) as never)
    await s.addMap(mapRec(g, 'c:3', T0 + 100_000) as never)
    expect(shown).toEqual([])
    host.state.locked = false
    await vi.advanceTimersByTimeAsync(60_000)
    expect(host.get<Array<{ key: string }>>(dayId).map(m => m.key)).toEqual(['c:3', 'b:2', 'a:1'])
    expect(shown).toEqual(['b:2', 'c:3'])
    expect(s.mapsError.value).toBe('')
  })
  it('locked: a map writes over neither', async () => {
    host.set(recentId, [mapRec(g, 'a:1', T0 - 500_000)])
    host.set(dayId, [mapRec(g, 'a:1', T0 - 500_000)])
    host.state.locked = true
    const s = await nights()
    await s.addMap(mapRec(g, 'b:2', T0) as never)
    expect(host.puts).toEqual([])
    expect(s.mapsError.value).toBe('EBUSY')
  })
})
