/* eslint-disable @typescript-eslint/no-explicit-any -- the component's own setup state */
// Many price checks in a row, against a stand-in trade site that keeps the real
// one's rules (read off its replies, 24 Dec 2026) and takes as long to answer.
// Once the allowance runs out the player must see the wait, the wait must be the
// site's own, and nothing may be spent on an item already checked past.
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import { nextTick } from 'vue'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { mountSetup, stubPage } from '../helpers/mount-setup'

const RULES = {
  search: { ms: 700, rows: [[5, 10], [15, 60], [30, 300], [600, 21600]] },
  fetch: { ms: 350, rows: [[12, 4], [16, 12], [50, 300], [1000, 21600]] }
}
const site = {
  sent: { search: [] as number[], fetch: [] as number[] },
  refused: 0,
  fetches: [] as Array<{ query: string, at: number }>,
  // When each search came in, by its id. Ids go on counting, so no answer kept from another test fits.
  searchedAt: new Map<string, { at: number, league: string }>(),
  // Sellers per page: 10 fills the table in two pages, 1 loads all ten.
  sellers: 10,
  currency: 'chaos'
}
async function askSite (url: string): Promise<Response> {
  const kind = url.includes('/fetch/') ? 'fetch' : 'search'
  const now = performance.now()
  const { ms, rows } = RULES[kind]
  const hits = site.sent[kind]
  const q = `q${site.searchedAt.size + 1}`
  if (kind === 'search') site.searchedAt.set(q, { at: now, league: url.split('/').pop()! })
  else site.fetches.push({ query: /query=(\w+)/.exec(url)![1], at: now })
  const used = rows.map(([, s]) => hits.filter(at => now - at < s * 1000).length)
  const over = rows.some(([max], i) => used[i] >= max)
  hits.push(now)
  await new Promise(resolve => setTimeout(resolve, ms))
  const headers = {
    'x-rate-limit-rules': 'Ip',
    'x-rate-limit-ip': rows.map(([max, s]) => `${max}:${s}:60`).join(','),
    'x-rate-limit-ip-state': rows.map(([, s], i) => `${used[i] + 1}:${s}:0`).join(',')
  }
  if (over) { site.refused++; return new Response('{}', { status: 429, headers: { ...headers, 'retry-after': '60' } }) }
  if (kind === 'search') {
    return new Response(JSON.stringify({ id: q, total: 500, result: Array.from({ length: 100 }, (_, i) => `${q}x${i}`) }), { headers })
  }
  const ids = url.split('/fetch/')[1].split('?')[0].split(',')
  return new Response(JSON.stringify({
    result: ids.map((id, i) => ({
      id,
      item: { ilvl: 80 },
      listing: { indexed: new Date().toISOString(), price: { amount: 5, currency: site.currency, type: '~price' }, account: { name: site.sellers === 1 ? 'one' : `s${id}${i}`, lastCharacterName: 'c' } }
    }))
  }), { headers })
}
vi.mock('@/web/background/IPC', async (original) => {
  const real = await original<typeof import('@/web/background/IPC')>()
  real.Host.proxy = askSite as any
  return real
})

describe.each([['poe1', 'items/rare-body-armour-es.txt'], ['poe2', 'poe2/NormalItem.txt']] as const)('%s: many price checks in a row', (game, file) => {
  let TradeListing: any
  let props: Record<string, any>
  let clearTradeCache: () => void
  let limits: typeof import('@/web/price-check/trade/rate-limits')
  let mounted: ReturnType<typeof mountSetup>
  let league = 0
  let days = 0
  beforeAll(async () => {
    stubPage()
    Data.useGameData(game)
    await Data.init()
    useGameReader(game === 'poe2' ? (await import('@/parser/poe2/steps')).POE2_READER : null)
    const C = await import('@/web/Config')
    await import('@/web/background/Prices')
    limits = await import('@/web/price-check/trade/rate-limits')
    clearTradeCache = (await import('@/web/price-check/trade/pathofexile-trade')).clearTradeCache
    C.updateConfig(C.defaultConfig())
    TradeListing = (await import('@/web/price-check/trade/TradeListing.vue')).default
    const { createPresets } = await import('@/web/price-check/filters/create-presets')
    const item = parseItem(fixture(file))
    const { presets } = createPresets(item, { league: 'Standard', merchantOnly: false, currency: null, collapseListings: 'api', activateStockFilter: false, searchStatRange: 10 } as any)
    props = { item, filters: presets[0].filters, stats: presets[0].stats }
  }, 60_000)
  beforeEach(() => {
    // Each test well after the last one's calls and any time the site shut it out for.
    vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout', 'setInterval', 'clearInterval', 'Date', 'performance'] })
    vi.advanceTimersByTime(++days * 86_400_000)
    Object.assign(site, { sent: { search: [], fetch: [] }, refused: 0, fetches: [], sellers: 10, currency: game === 'poe2' ? 'exalted' : 'chaos' })
    for (const rules of Object.values(limits.RATE_LIMIT_RULES)) rules.clear()
    clearTradeCache()
    mounted = mountSetup(TradeListing, props)
  })
  afterEach(async () => {
    mounted.unmount()
    // What is still on its way comes in, so that the next test starts with nothing under way.
    await vi.advanceTimersByTimeAsync(20_000)
    vi.useRealTimers()
  })

  /** Checks a new item, then lets `seconds` pass. How long it showed neither listings nor a reason. */
  async function check (seconds: number, inLeague?: string) {
    // Another league each time: another item, that no kept answer covers.
    mounted.props.item = { ...props.item }
    mounted.props.filters = { ...props.filters, trade: { ...props.filters.trade, league: inLeague ?? `L${++league}` } }
    await nextTick()
    mounted.state.execSearch()
    let blank = 0
    for (let ms = 0; ms < seconds * 1000; ms += 100) {
      await vi.advanceTimersByTimeAsync(100)
      const s = mounted.state
      const told = s.limitWait || s.error
      if (s.tableLoading && !told) blank += 100
    }
    return { blank, wait: mounted.state.limitWait as string | null }
  }

  it.each([[10, 'two pages fill the table'], [1, 'one seller holds every page']])('%i sellers a page (%s): every check shows listings or the wait, and spends nothing on the item before', async (sellers) => {
    site.sellers = sellers
    const checks: Array<Awaited<ReturnType<typeof check>>> = []
    for (let i = 0; i < 60; i++) checks.push(await check(8))
    // More than the site allows: some had to wait, and said so.
    expect(checks.some(c => c.wait)).toBe(true)
    expect(Math.max(...checks.map(c => c.blank))).toBeLessThanOrEqual(1500)
    expect(site.refused).toBe(0)
    const forOldItem = site.fetches.filter(f => site.sent.search.some(t => t > site.searchedAt.get(f.query)!.at && t < f.at))
    expect(forOldItem).toEqual([])
  })

  it('an app started again after a busy few minutes waits no longer than the site asks', async () => {
    const now = performance.now()
    // 28 of the 30 searches and 44 of the 50 pages in five minutes, the last of them minutes ago.
    site.sent.search = Array.from({ length: 28 }, (_, i) => now - 290_000 + i * 2000)
    site.sent.fetch = Array.from({ length: 44 }, (_, i) => now - 290_000 + i * 2000)
    await check(40)
    for (let i = 0; i < 12; i++) expect((await check(15)).wait, `check ${i}`).toBeNull()
    expect(site.fetches.length).toBeGreaterThan(20)
    expect(site.refused).toBe(0)
  })

  it('a first page that has to wait says so at once, and waits once', async () => {
    await check(20)
    // Left before its search was answered: the search is known on return, its pages aren't.
    await check(0.3)
    const known = `L${league}`
    // Two items that load many pages fill the pages' allowance.
    site.sellers = 1
    await check(4)
    await check(5)
    site.sellers = 10
    const shown = await check(1, known)
    const told = Number(/\d+/.exec(shown.wait ?? '')?.[0])
    expect(told).toBeGreaterThan(1)
    expect(shown.blank).toBeLessThanOrEqual(300)
    await vi.advanceTimersByTimeAsync((told + 2) * 1000)
    expect(mounted.state.limitWait).toBeNull()
    expect(mounted.state.rows.length).toBeGreaterThan(0)
    expect(site.refused).toBe(0)
  })

  it('a second page that would wait minutes behind the first is left to Load more', async () => {
    await check(5)
    // One page from now and 49 from later: the five minutes' pages are all used, and
    // one comes free just after the next search, the rest minutes later.
    const rules = [...limits.RATE_LIMIT_RULES.FETCH]
    for (const rule of rules) rule.giveBack(1)
    const [, first] = site.sent.fetch.splice(0, 2)
    site.sent.fetch.push(first)
    await vi.advanceTimersByTimeAsync(150_000)
    for (let i = 0; i < 49; i++) {
      for (const rule of rules) if (rule.window > 100) rule.take()
      site.sent.fetch.push(performance.now())
    }
    await vi.advanceTimersByTimeAsync(rules[2].stack[0].until - 1200 - performance.now())
    const shown = await check(6)
    expect(mounted.state.rows.length).toBeGreaterThan(0)
    expect(shown.wait).toBeNull()
    expect(mounted.state.fetching).toBe(false)
    expect(mounted.state.morePages).toBe(true)
    expect(site.refused).toBe(0)
  })

  it('items checked past while their search waits its turn are never searched for', async () => {
    for (let i = 0; i < 7; i++) await check(2.2)
    const before = site.searchedAt.size
    await check(0.3)
    await check(0.3)
    const last = await check(6)
    const sent = [...site.searchedAt.values()].slice(before).map(s => decodeURIComponent(s.league))
    expect(sent.filter(l => l !== `L${league}`).length).toBeLessThanOrEqual(1)
    expect(last.wait ?? mounted.state.rows.length).toBeTruthy()
    expect(site.refused).toBe(0)
  })
})
