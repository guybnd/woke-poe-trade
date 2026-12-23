// The readers of poe.ninja's PoE 1 overview pages: what each asks for, how
// long an answer is good for, and how they wait when poe.ninja is busy.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const proxy = vi.fn()
vi.mock('@/web/background/IPC', () => ({ Host: { proxy: (url: string) => proxy(url), onEvent: () => {} }, MainProcess: { onEvent: () => {} } }))
vi.mock('@/web/background/Prices', () => ({ usePoeninja: () => ({}) }))

const answer = (body: unknown, status = 200) => ({ ok: status === 200, status, json: async () => body })
const MIN = 60_000
const T0 = Date.parse('2026-12-20T12:00:00Z')
const urls = () => proxy.mock.calls.map(c => c[0] as string)
const PAGE = 'poe.ninja/poe1/api/economy/stash/current/item/overview'

// poe.ninja's own lines (Covens, Dec 2026).
const CLUSTER = { lines: [{ name: 'Axes and Swords deal increased Damage', chaosValue: 12, listingCount: 20, variant: '8 passives', levelRequired: 84, baseType: 'Large Cluster Jewel' }] }
const IMBUED = { lines: [{ name: 'Fireball', chaosValue: 30 }] }

beforeEach(() => {
  // Fresh modules: each keeps its answers for as long as the app runs.
  vi.resetModules()
  proxy.mockReset()
  vi.useFakeTimers({ now: T0, toFake: ['Date', 'setTimeout', 'clearTimeout'] })
})

afterEach(() => { vi.useRealTimers() })

const READERS = [
  { name: 'cluster jewels', type: 'ClusterJewel', body: CLUSTER, open: async () => { const m = await import('@/web/woke/loot-filter/cluster-ninja'); return { load: m.loadClusterPrices, of: m.clusterPricesFor, error: m.clusterPricesError } } },
  { name: 'imbued gems', type: 'ImbuedGem', body: IMBUED, open: async () => { const m = await import('@/web/woke/soul-cores/useImbue'); return { load: m.loadImbuedPrices, of: m.pricesFor, error: m.imbuedError } } }
]

describe.each(READERS)('$name prices', ({ type, body, open }) => {
  it('one request an hour per league, the league named as it is', async () => {
    const r = await open()
    proxy.mockImplementation(async () => answer(body))
    await Promise.all([r.load('Hardcore Covens'), r.load('Hardcore Covens')])
    expect(urls()).toEqual([`${PAGE}?league=Hardcore%20Covens&type=${type}`])
    expect(r.of('Hardcore Covens')).not.toBeNull()
    expect(r.of('Standard')).toBeNull()
    vi.setSystemTime(T0 + 59 * MIN)
    await r.load('Hardcore Covens')
    expect(proxy).toHaveBeenCalledTimes(1)
    vi.setSystemTime(T0 + 61 * MIN)
    await r.load('Hardcore Covens')
    expect(proxy).toHaveBeenCalledTimes(2)
    await r.load(null)
    expect(proxy).toHaveBeenCalledTimes(2)
  })
  it('a failed read says so and waits 5 minutes, for that league only', async () => {
    const r = await open()
    proxy.mockImplementation(async () => answer({}, 503))
    await r.load('Covens')
    expect(r.error.value).toBe('poe.ninja answered 503')
    vi.setSystemTime(T0 + 4 * MIN)
    await r.load('Covens')
    expect(proxy).toHaveBeenCalledTimes(1)
    proxy.mockImplementation(async () => answer(body))
    await r.load('Standard')
    expect(r.of('Standard')).not.toBeNull()
    expect(r.error.value).toBeNull()
    vi.setSystemTime(T0 + 6 * MIN)
    await r.load('Covens')
    expect(r.of('Covens')).not.toBeNull()
  })
  it("a league left meanwhile doesn't put its late answer in", async () => {
    const r = await open()
    let late: (v: unknown) => void = () => {}
    proxy.mockImplementationOnce(() => new Promise((resolve) => { late = resolve }))
    const first = r.load('Covens')
    proxy.mockImplementation(async () => answer(body))
    await r.load('Standard')
    late(answer(body))
    await first
    expect(r.of('Standard')).not.toBeNull()
    expect(r.of('Covens')).toBeNull()
  })
})

describe('listing counts (Disenchant)', () => {
  it('asks the three unique pages, and says why when one fails', async () => {
    const m = await import('@/web/woke/disenchant/listings')
    proxy.mockImplementation(async () => answer({ lines: [{ name: 'Tabula Rasa', detailsId: 'tabula-rasa-simple-robe', listingCount: 40 }] }))
    await m.loadListingCounts('Covens')
    expect(urls()).toEqual(['UniqueWeapon', 'UniqueArmour', 'UniqueAccessory'].map(t => `${PAGE}?league=Covens&type=${t}`))
    expect(m.countsFor('Covens')?.counts.get('Tabula Rasa')).toBe(120)
    proxy.mockImplementation(async () => answer({}, 503))
    await m.loadListingCounts('Covens')
    expect(m.listingsError.value).toBe('poe.ninja answered 503')
  })
})

describe('PoE 2', () => {
  it("never asks PoE 1's poe.ninja for a PoE 2 league's cluster jewels", async () => {
    const { activeGame } = await import('@/web/woke/game')
    activeGame.value = 'poe2'
    const m = await import('@/web/woke/loot-filter/cluster-ninja')
    proxy.mockImplementation(async () => answer({}, 404))
    await m.loadClusterPrices('Runes of Aldur')
    expect(urls()).toEqual([])
    expect(m.clusterPricesError.value).toBeNull()
  })
})

describe('one pause after "too many requests"', () => {
  it('a 429 to any reader holds them all for a minute, then they ask again', async () => {
    const imbue = await import('@/web/woke/soul-cores/useImbue')
    const cluster = await import('@/web/woke/loot-filter/cluster-ninja')
    const listings = await import('@/web/woke/disenchant/listings')
    const daily = await import('@/web/woke/price-insight/ninja-daily')
    const map = await import('@/web/woke/market/map-feed')
    proxy.mockImplementation(async () => answer({}, 429))
    await imbue.loadImbuedPrices('Covens')
    expect(imbue.imbuedError.value).toBe('poe.ninja answered 429')
    expect(proxy).toHaveBeenCalledTimes(1)

    vi.setSystemTime(T0 + 30_000)
    await cluster.loadClusterPrices('Covens')
    await listings.loadListingCounts('Covens')
    await expect(daily.ninjaDailyPrices({ league: 'Covens', type: 'UniqueWeapon', id: 'starforge-infernal-sword', store: 'x' })).rejects.toThrow()
    const read = await map.loadVolumes('Covens')
    expect(proxy).toHaveBeenCalledTimes(1)
    expect(read.limited).toBe(true)
    expect(read.retryAt).toBe(T0 + 60_000)
    expect(listings.listingsError.value).toBe('poe.ninja is busy. Try again in a minute')

    vi.setSystemTime(T0 + 61_000)
    proxy.mockImplementation(async () => answer(CLUSTER))
    await cluster.loadClusterPrices('Covens')
    expect(cluster.clusterPricesFor('Covens')).not.toBeNull()
  })
  it("the Market map's 429 holds the daily prices too", async () => {
    const daily = await import('@/web/woke/price-insight/ninja-daily')
    const map = await import('@/web/woke/market/map-feed')
    proxy.mockImplementation(async () => answer({}, 429))
    await map.loadVolumes('Covens')
    expect(daily.ninjaPausedFor()).toBe(60_000)
  })
})
