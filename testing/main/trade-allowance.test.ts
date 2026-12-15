// The trade allowance store (main/src/woke/trade-allowance.ts): the PoE 2
// trade site's real rate headers (searches and fetches, read 2026-12-08),
// the fullest window, expiry when no reply comes, a 429, and what's ignored.
import { describe, it, expect } from 'vitest'
import { TradeAllowance } from '../../main/src/woke/trade-allowance'

const SEARCH = {
  'x-rate-limit-policy': 'trade-search-request-limit',
  'x-rate-limit-rules': 'Account,Ip',
  'x-rate-limit-account': '3:5:60',
  'x-rate-limit-account-state': '1:5:0',
  'x-rate-limit-ip': '8:10:60,15:60:120,60:300:1800,600:10800:3600',
  'x-rate-limit-ip-state': '1:10:0,4:60:0,12:300:0,48:10800:0'
}
const FETCH = {
  'x-rate-limit-policy': 'trade-fetch-request-limit',
  'x-rate-limit-rules': 'Account,Ip',
  'x-rate-limit-account': '6:4:10',
  'x-rate-limit-account-state': '2:4:0',
  'x-rate-limit-ip': '12:4:60,16:12:60,100:300:300,1000:10800:1800',
  'x-rate-limit-ip-state': '2:4:0,3:12:0,70:300:0,90:10800:0'
}

function setup () {
  let t = 1_800_000_000_000
  const a = new TradeAllowance(() => t)
  const sent: unknown[] = []
  a.listen(s => sent.push(s))
  return { a, sent, advance: (ms: number) => { t += ms }, now: () => t }
}

describe('trade allowance', () => {
  it('reads every window of a search reply and names the fullest', () => {
    const { a, sent } = setup()
    a.record('search', 200, SEARCH)
    const s = a.snapshot().search!
    expect(s.policy).toBe('trade-search-request-limit')
    expect(s.windows).toHaveLength(5)
    expect(s.windows[0]).toMatchObject({ rule: 'Account', max: 3, period: 5, hits: 1 })
    // 1 of 3 in 5 s is the fullest (33%).
    expect(s.fullest).toMatchObject({ rule: 'Account', period: 5 })
    expect(s.fullest!.share).toBeCloseTo(1 / 3)
    expect(s.blockedUntil).toBeNull()
    expect(a.snapshot().fetch).toBeNull()
    expect(sent).toHaveLength(1)
  })

  it('keeps searches and fetches apart', () => {
    const { a } = setup()
    a.record('search', 200, SEARCH)
    a.record('fetch', 200, FETCH)
    const f = a.snapshot().fetch!
    expect(f.policy).toBe('trade-fetch-request-limit')
    // 70 of 100 in 5 minutes.
    expect(f.fullest).toMatchObject({ rule: 'Ip', max: 100, period: 300, hits: 70 })
    expect(a.snapshot().search!.fullest!.period).toBe(5)
  })

  it('counts a window as empty once its period passes with no reply', () => {
    const { a, advance } = setup()
    a.record('fetch', 200, FETCH)
    advance(13_000)
    const f = a.snapshot().fetch!
    expect(f.windows.find(w => w.period === 4)!.hits).toBe(0)
    expect(f.windows.find(w => w.period === 12)!.hits).toBe(0)
    expect(f.windows.find(w => w.period === 300)!.hits).toBe(70)
    advance(300_000)
    expect(a.snapshot().fetch!.fullest).toMatchObject({ period: 10800, hits: 90 })
  })

  it('a 429 blocks until Retry-After, then clears', () => {
    const { a, advance } = setup()
    a.record('search', 429, { ...SEARCH, 'retry-after': '60', 'x-rate-limit-ip-state': '9:10:60,4:60:0,12:300:0,48:10800:0' })
    const s = a.snapshot().search!
    expect(s.blockedUntil).not.toBeNull()
    expect(s.windows.find(w => w.period === 10)!.hits).toBe(9)
    advance(61_000)
    expect(a.snapshot().search!.blockedUntil).toBeNull()
  })

  it('ignores replies without rate headers, and exchange calls', () => {
    const { a, sent } = setup()
    a.record('search', 200, {})
    a.record('other', 200, SEARCH)
    expect(a.snapshot()).toMatchObject({ search: null, fetch: null })
    expect(sent).toHaveLength(0)
  })

  it('the PoE 1 trade site sends the same headers (one store for both games)', () => {
    const { a } = setup()
    a.record('fetch', 200, { 'X-Rate-Limit-Rules': 'Ip', 'X-Rate-Limit-Ip': '12:4:10,16:12:300', 'X-Rate-Limit-Ip-State': '6:4:0,6:12:0' })
    expect(a.snapshot().fetch!.fullest).toMatchObject({ max: 12, hits: 6, period: 4 })
  })

  it('counts our own calls over each current window, by who made them and by item type', () => {
    const { a, advance } = setup()
    a.record('search', 200, SEARCH)
    a.record('fetch', 200, FETCH)
    a.record('search', 200, SEARCH, { source: 'stash-sync', category: 'gem' })
    a.record('fetch', 200, FETCH, { source: 'stash-sync', category: 'gem' })
    a.record('fetch', 200, FETCH, { source: 'stash-sync', category: 'currency' })
    advance(6000)
    a.record('search', 200, SEARCH, { source: 'stash-sync' })
    const u = a.snapshot().usage
    // Every window length either kind announced, shortest first.
    expect(u.map(w => w.period)).toEqual([4, 5, 10, 12, 60, 300, 10800])
    const five = u.find(w => w.period === 5)!
    // Only the last search is inside 5 s.
    expect(five.bySource).toEqual({ overlay: { searches: 0, fetches: 0 }, 'stash-sync': { searches: 1, fetches: 0 } })
    expect(five.byCategory).toEqual({ all: { searches: 1, fetches: 0 } })
    const hour = u.find(w => w.period === 300)!
    expect(hour.bySource.overlay).toEqual({ searches: 1, fetches: 1 })
    expect(hour.bySource['stash-sync']).toEqual({ searches: 2, fetches: 2 })
    expect(hour.byCategory).toEqual({ gem: { searches: 1, fetches: 1 }, currency: { searches: 0, fetches: 1 }, all: { searches: 1, fetches: 0 } })
    // Three hours on, all gone.
    advance(3 * 60 * 60 * 1000)
    expect(a.snapshot().usage.every(w => w.bySource.overlay.searches === 0 && w.bySource['stash-sync'].fetches === 0)).toBe(true)
  })
})

// Who used the allowance (WOKEPOET-942): by tool and by item type, inside each
// window length. Price checks name their item type through the proxy's tag.
describe('trade allowance by tool and item type', () => {
  it('counts price checks, the stash sync and other tools apart, per window', () => {
    const { a, advance } = setup()
    a.record('search', 200, SEARCH, { source: 'overlay', tool: 'price-check', category: 'Rare belts' })
    for (let i = 0; i < 4; i++) a.record('fetch', 200, FETCH, { source: 'overlay', tool: 'price-check', category: 'Rare belts' })
    a.record('search', 200, SEARCH, { source: 'stash-sync', category: 'all' })
    for (let i = 0; i < 3; i++) a.record('fetch', 200, FETCH, { source: 'stash-sync', category: 'gem' })
    a.record('fetch', 200, FETCH, { source: 'stash-sync', category: 'currency' })
    a.record('fetch', 200, FETCH, { source: 'overlay', tool: 'other' })
    const five = a.snapshot().usage.find(u => u.period === 300)!
    expect(five.byTool['price-check']).toEqual({ searches: 1, fetches: 4 })
    expect(five.byTool['stash-sync']).toEqual({ searches: 1, fetches: 4 })
    expect(five.byTool.other).toEqual({ searches: 0, fetches: 1 })
    // Most first; the sync's search over everything and untagged calls aren't types.
    expect(five.byType.map(t => `${t.tool}:${t.key}:${t.fetches}`)).toEqual(['price-check:Rare belts:4', 'stash-sync:gem:3', 'stash-sync:currency:1'])
    // byCategory stays the sync's own, as PR 1447 left it.
    expect(five.byCategory.gem).toEqual({ searches: 0, fetches: 3 })
    // Ten seconds on, the 4 s windows hold none of it; 5 minutes still does.
    advance(10_000)
    a.record('fetch', 200, FETCH, { source: 'overlay', tool: 'price-check', category: '=Mageblood' })
    const usage = a.snapshot().usage
    expect(usage.find(u => u.period === 4)!.byType).toEqual([{ tool: 'price-check', key: '=Mageblood', searches: 0, fetches: 1 }])
    expect(usage.find(u => u.period === 300)!.byTool['price-check'].fetches).toBe(5)
  })
})
