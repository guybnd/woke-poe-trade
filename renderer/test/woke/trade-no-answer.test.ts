/* eslint-disable @typescript-eslint/no-explicit-any -- the components' own setup state */
// The trade site takes a request and never answers it: loading stops after a
// while, the window says so, and only a press on Try again asks once more.
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import { nextTick } from 'vue'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { mountSetup, stubPage } from '../helpers/mount-setup'

type Kind = 'search' | 'fetch' | 'exchange'
interface Asked { kind: Kind, url: string, signal: AbortSignal, answer: () => void }
const site = {
  asked: [] as Asked[],
  // Which requests it leaves without an answer.
  silent: (() => false) as (asked: Asked, nth: number) => boolean,
  found: 100,
  currency: 'chaos',
  // Offers a bulk search finds: with more than it sends, the other currencies load on a click.
  offers: 1,
  searches: 0
}
const count = (kind: Kind) => site.asked.filter(a => a.kind === kind).length

function body (kind: Kind, url: string): unknown {
  const seller = (id: string) => ({ name: `s${id}`, lastCharacterName: 'c', online: {} })
  if (kind === 'search') {
    const q = `q${++site.searches}`
    return { id: q, total: site.found, result: Array.from({ length: site.found }, (_, i) => `${q}x${i}`) }
  }
  if (kind === 'exchange') {
    return { id: 'b', total: site.offers, result: { a: { id: 'a', listing: { indexed: new Date().toISOString(), offers: [{ exchange: { currency: site.currency, amount: 5 }, item: { amount: 1, stock: 9 } }], account: seller('a') } } } }
  }
  return {
    result: url.split('/fetch/')[1].split('?')[0].split(',').map(id => ({
      id, item: { ilvl: 80 }, listing: { indexed: new Date().toISOString(), price: { amount: 5, currency: site.currency, type: '~price' }, account: seller(id) }
    }))
  }
}
function askSite (url: string, init: RequestInit): Promise<Response> {
  const kind = /\/(search|fetch|exchange)\//.exec(url)![1] as Kind
  return new Promise((resolve) => {
    const asked: Asked = {
      kind,
      url,
      signal: init.signal!,
      answer: () => {
        const used = count(kind)
        resolve(new Response(JSON.stringify(body(kind, url)), { headers: { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '50:300:60', 'x-rate-limit-ip-state': `${used}:300:0` } }))
      }
    }
    site.asked.push(asked)
    // Ignores the signal on purpose: an answer can cross with giving up.
    if (!site.silent(asked, count(kind))) setTimeout(asked.answer, 500)
  })
}
vi.mock('@/web/background/IPC', async (original) => {
  const real = await original<typeof import('@/web/background/IPC')>()
  real.Host.proxy = askSite as any
  return real
})

const pass = async (seconds: number) => { await vi.advanceTimersByTimeAsync(seconds * 1000); await nextTick() }

// Shared by both games: no kept answer of one fits the other.
let league = 0
let days = 0

describe.each([
  ['poe1', 'items/rare-body-armour-es.txt', 'items/currency-divine.txt'],
  ['poe2', 'poe2/NormalItem.txt', null]
] as const)('%s: a trade site that never answers', (game, file, bulkFile) => {
  let TradeListing: any
  let TradeBulk: any
  let props: Record<string, any>
  let bulkProps: Record<string, any>
  let limits: typeof import('@/web/price-check/trade/rate-limits')
  let clearTradeCache: () => void
  let mounted: ReturnType<typeof mountSetup>
  const held = (kind: 'FETCH' | 'SEARCH' | 'EXCHANGE') => Math.max(...[...limits.RATE_LIMIT_RULES[kind]].map(r => r.stack.length))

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
    TradeBulk = (await import('@/web/price-check/trade/TradeBulk.vue')).default
    const { createPresets } = await import('@/web/price-check/filters/create-presets')
    const made = (item: any) => {
      const { presets } = createPresets(item, { league: 'Standard', merchantOnly: false, currency: null, collapseListings: 'api', activateStockFilter: false, searchStatRange: 10 } as any)
      return { item, filters: presets[0].filters, stats: presets[0].stats }
    }
    props = made(parseItem(fixture(file)))
    const orb = bulkFile ? parseItem(fixture(bulkFile)) : { ...props.item, info: { ...props.item.info, refName: 'Divine Orb', tradeTag: 'divine' } }
    bulkProps = { ...props, item: orb }
  }, 60_000)
  beforeEach(() => {
    vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout', 'setInterval', 'clearInterval', 'Date', 'performance'] })
    vi.advanceTimersByTime(++days * 86_400_000)
    Object.assign(site, { asked: [], silent: () => false, found: 100, offers: 1, currency: game === 'poe2' ? 'exalted' : 'chaos' })
    // The site's rules are known, and nothing of them is used.
    for (const rules of Object.values(limits.RATE_LIMIT_RULES)) {
      rules.clear()
      limits.adjustRateLimits(rules, new Headers({ 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '50:300:60', 'x-rate-limit-ip-state': '0:300:0' }))
    }
    clearTradeCache()
  })
  afterEach(async () => {
    mounted.unmount()
    await pass(30)
    vi.useRealTimers()
  })
  /** Another league each time: another question, that no kept answer covers. */
  const inNewLeague = (given: Record<string, any>) => ({ ...given, filters: { ...given.filters, trade: { ...given.filters.trade, league: `N${++league}` } } })
  async function search () {
    mounted = mountSetup(TradeListing, inNewLeague(props))
    mounted.state.execSearch()
    await nextTick()
  }

  it('listings: loading stops after 10 s, nothing is asked again by itself, and Try again keeps the search', async () => {
    site.silent = ({ kind }) => kind === 'fetch'
    await search()
    await pass(10)
    expect(mounted.state.tableLoading).toBe(true)
    await pass(1)
    expect(mounted.state).toMatchObject({ noAnswer: true, tableLoading: false, fetching: false, error: null, limitWait: null, unanswered: null })
    expect([count('search'), count('fetch')]).toEqual([1, 2])
    expect(site.asked.filter(a => a.kind === 'fetch').every(a => a.signal.aborted)).toBe(true)
    // The site may have counted both: they hold their places.
    expect(held('FETCH')).toBe(2)
    await pass(60)
    expect(site.asked.length).toBe(3)

    // Still silent: one press, one request.
    mounted.state.tryAgain()
    await pass(1)
    expect(mounted.state).toMatchObject({ noAnswer: false, tableLoading: true })
    await pass(10)
    expect(mounted.state.noAnswer).toBe(true)
    expect([count('search'), count('fetch')]).toEqual([1, 3])
    expect(held('FETCH')).toBe(3)

    site.silent = () => false
    mounted.state.tryAgain()
    await pass(3)
    expect(mounted.state).toMatchObject({ noAnswer: false, fetching: false })
    expect(mounted.state.loadedCount).toBe(20)
    expect([count('search'), count('fetch')]).toEqual([1, 5])
    expect(held('FETCH')).toBe(5)
  })

  it('a search known for too long to be kept is sent again', async () => {
    site.silent = ({ kind }) => kind === 'fetch'
    await search()
    await pass(320)
    site.silent = () => false
    mounted.state.tryAgain()
    await pass(3)
    expect(mounted.state.loadedCount).toBe(20)
    expect(count('search')).toBe(2)
  })

  it('the search itself: the same, and Try again sends it once', async () => {
    site.silent = ({ kind }) => kind === 'search'
    await search()
    await pass(11)
    expect(mounted.state).toMatchObject({ noAnswer: true, tableLoading: false })
    expect(held('SEARCH')).toBe(1)
    site.silent = () => false
    mounted.state.tryAgain()
    await pass(3)
    expect(mounted.state).toMatchObject({ noAnswer: false, loadedCount: 20 })
    expect(count('search')).toBe(2)
    // The answer of the first, after all: nothing on screen changes.
    const shown = mounted.state.list
    site.asked[0].answer()
    await pass(1)
    expect(mounted.state.list).toBe(shown)
    expect(held('SEARCH')).toBe(2)
  })

  it('a later page: the listings stay, and Load more asks for that page again', async () => {
    site.silent = ({ kind }, nth) => kind === 'fetch' && nth === 2
    await search()
    await pass(12)
    expect(mounted.state).toMatchObject({ noAnswer: false, fetching: false, loadedCount: 10, moreRow: true, moreFailed: "Trade site didn't answer" })
    mounted.state.loadMoreRows()
    await pass(3)
    expect(mounted.state).toMatchObject({ loadedCount: 30, moreFailed: null })
    expect(count('search')).toBe(1)
    const ids = site.asked.filter(a => a.kind === 'fetch').map(a => a.url.split('/fetch/')[1])
    expect(ids[2]).toBe(ids[1])
  })

  it('Search bulk: nothing more is asked after giving up, and Try again keeps Bulk on', async () => {
    site.silent = ({ kind }) => kind === 'fetch'
    mounted = mountSetup(TradeListing, inNewLeague(props))
    mounted.state.execSearch(true)
    await pass(30)
    expect(mounted.state).toMatchObject({ noAnswer: true, bulk: true, fetching: false })
    expect(count('fetch')).toBe(2)
    site.silent = () => false
    mounted.state.tryAgain()
    await pass(10)
    expect(mounted.state).toMatchObject({ noAnswer: false, bulk: true, fetching: false })
    // No seller here has two copies, so Bulk looks through all of them.
    expect(mounted.state.loadedCount).toBe(100)
    expect(count('search')).toBe(1)
  })

  it('Try again with Bulk on: a page given up on is the last one asked, and leaving stops it', async () => {
    site.silent = ({ kind }) => kind === 'fetch'
    mounted = mountSetup(TradeListing, inNewLeague(props))
    mounted.state.execSearch(true)
    await pass(30)
    site.silent = ({ kind }, nth) => kind === 'fetch' && nth >= 4
    mounted.state.tryAgain()
    await pass(60)
    expect(mounted.state).toMatchObject({ loadedCount: 10, moreFailed: "Trade site didn't answer", fetching: false })
    expect(count('fetch')).toBe(4)

    site.silent = () => false
    mounted.state.tryAgain()
    await pass(0.2)
    mounted.unmount()
    const sent = site.asked.length
    await pass(10)
    expect(site.asked.length).toBe(sent)
    mounted = mountSetup(TradeListing, inNewLeague(props))
  })

  it('Try again that has to wait for the rate limit loads nothing more of the older listings', async () => {
    await search()
    await pass(3)
    const { RateLimiter } = await import('@/web/price-check/trade/RateLimiter')
    mounted.state.toggleBulk()
    await pass(0.1)
    site.silent = () => true
    mounted.props.filters = inNewLeague(props).filters
    await nextTick()
    mounted.state.execSearch(true)
    await pass(11)
    expect(mounted.state).toMatchObject({ noAnswer: true, limitOld: true })
    const full = new RateLimiter(1, 60)
    full.take()
    limits.RATE_LIMIT_RULES.SEARCH.add(full)
    site.silent = () => false
    const sent = site.asked.length
    mounted.state.tryAgain()
    await pass(10)
    expect(mounted.state.limitWait).not.toBeNull()
    expect(site.asked.length).toBe(sent)
  })

  it('a page of the search before, given up on, leaves the new search and its Bulk alone', async () => {
    site.silent = ({ kind }, nth) => kind === 'fetch' && nth === 2
    await search()
    await pass(9.3)
    mounted.props.filters = inNewLeague(props).filters
    await nextTick()
    mounted.state.execSearch(true)
    await pass(15)
    expect(mounted.state).toMatchObject({ bulk: true, loadedCount: 100, noAnswer: false, moreFailed: null })
  })

  it('Pricier given up on: Bulk pressed meanwhile sends nothing after it', async () => {
    await search()
    await pass(3)
    mounted.state.list.total = 500
    site.silent = ({ kind }) => kind === 'search'
    mounted.state.pricier()
    await pass(1)
    mounted.state.toggleBulk()
    const sent = site.asked.length
    await pass(40)
    expect(site.asked.length).toBe(sent)
    // Bulk hides them all: the row under the table says why.
    expect(mounted.state).toMatchObject({ fetching: false, moreRow: true, moreFailed: "Trade site didn't answer" })
  })

  it('a chip pressed while a page is on its way sends nothing once that page is given up on; the row under the table says why', async () => {
    site.silent = ({ kind }, nth) => kind === 'fetch' && nth === 2
    await search()
    await pass(5)
    mounted.state.toggleBulk()
    await pass(25)
    expect(count('fetch')).toBe(2)
    // Bulk hides all ten.
    expect(mounted.state.rows).toHaveLength(0)
    expect(mounted.state).toMatchObject({ moreRow: true, moreFailed: "Trade site didn't answer" })
    // Pressed again, it loads them, and the note goes.
    mounted.state.toggleBulk()
    mounted.state.toggleBulk()
    await pass(10)
    expect(mounted.state).toMatchObject({ loadedCount: 100, moreFailed: null })
  })

  it('older listings under the strip can load more, and the strip stays', async () => {
    await search()
    await pass(3)
    site.silent = ({ kind }) => kind === 'search'
    mounted.props.filters = inNewLeague(props).filters
    await nextTick()
    mounted.state.execSearch()
    await pass(11)
    expect(mounted.state).toMatchObject({ noAnswer: true, limitOld: true, loadedCount: 20 })
    mounted.state.loadMoreRows()
    await pass(3)
    expect(mounted.state).toMatchObject({ noAnswer: true, limitOld: true, loadedCount: 40 })
  })

  it('a refresh with Bulk on, given up on: Try again keeps Bulk on', async () => {
    await search()
    await pass(3)
    mounted.state.toggleBulk()
    await pass(10)
    site.silent = () => true
    mounted.state.refresh()
    await pass(11)
    expect(mounted.state).toMatchObject({ noAnswer: true, bulk: true })
    site.silent = () => false
    mounted.state.tryAgain()
    await pass(10)
    expect(mounted.state).toMatchObject({ noAnswer: false, bulk: true })
  })

  it('Pricier given up on, then finding nothing new: the note goes', async () => {
    await search()
    await pass(3)
    const { list } = mounted.state
    list.total = 500
    site.silent = ({ kind }) => kind === 'search'
    mounted.state.pricier()
    await pass(25)
    expect(mounted.state.moreFailed).toBe("Trade site didn't answer")
    site.silent = () => false
    // The next search hands back only what is shown already.
    site.found = 20
    site.searches -= 1
    mounted.state.pricier()
    await pass(2)
    expect(mounted.state.pricierNote).toContain('none new')
    expect(mounted.state).toMatchObject({ loadedCount: 20, moreFailed: null })
  })

  it('Load more given up on under the strip of a newer search: the note goes once Bulk brings the page', async () => {
    await search()
    await pass(3)
    site.silent = () => true
    mounted.props.filters = inNewLeague(props).filters
    await nextTick()
    mounted.state.execSearch()
    await pass(25)
    expect(mounted.state).toMatchObject({ noAnswer: true, limitOld: true, loadedCount: 20 })
    mounted.state.loadMoreRows()
    await pass(25)
    expect(mounted.state).toMatchObject({ noAnswer: true, moreFailed: "Trade site didn't answer" })
    site.silent = () => false
    mounted.state.toggleBulk()
    await pass(10)
    // The strip is about the newer search, so it stays.
    expect(mounted.state).toMatchObject({ noAnswer: true, loadedCount: 100, moreFailed: null })
  })

  it('a refresh that gets no answer keeps the listings it had', async () => {
    await search()
    await pass(3)
    site.silent = () => true
    mounted.state.refresh()
    await pass(11)
    expect(mounted.state).toMatchObject({ noAnswer: true, loadedCount: 20 })
  })

  it('an item checked meanwhile is left alone, by giving up and by a late answer', async () => {
    site.silent = ({ kind }, nth) => kind === 'search' && nth === 1
    await search()
    await pass(5)
    mounted.props.item = { ...props.item }
    mounted.props.filters = inNewLeague(props).filters
    await nextTick()
    mounted.state.execSearch()
    await pass(3)
    const shown = mounted.state.list
    expect(mounted.state.loadedCount).toBe(20)
    await pass(4)
    expect(mounted.state.noAnswer).toBe(false)
    site.asked[0].answer()
    await pass(2)
    expect(mounted.state).toMatchObject({ noAnswer: false, loadedCount: 20 })
    expect(mounted.state.list).toBe(shown)
  })

  it('standing in our own line is not counted', async () => {
    const { RateLimiter } = await import('@/web/price-check/trade/RateLimiter')
    const { askTradeSite } = await import('@/web/price-check/trade/ask-site')
    site.silent = () => true
    mounted = mountSetup(TradeListing, inNewLeague(props))
    const rule = new RateLimiter(1, 30)
    rule.take()
    let failed = ''
    askTradeSite('/api/trade/fetch/x', { limits: new Set([rule]) }).catch(err => { failed = err.message })
    await pass(39)
    expect([failed, site.asked.length]).toEqual(['', 1])
    await pass(2)
    expect(failed).toBe("Trade site didn't answer")
  })

  it('bulk: the same, and Try again loads the offers', async () => {
    site.silent = () => true
    mounted = mountSetup(TradeBulk, inNewLeague(bulkProps))
    mounted.state.execSearch()
    // The first look starts the short hold every result gets.
    expect(mounted.state.tableLoading).toBe(true)
    await pass(11)
    const { noAnswer, tableLoading, error, thinNote } = mounted.state
    expect({ noAnswer, tableLoading, error, thinNote }).toEqual({ noAnswer: true, tableLoading: false, error: null, thinNote: null })
    expect([count('exchange'), held('EXCHANGE')]).toEqual([1, 1])
    await pass(60)
    expect(count('exchange')).toBe(1)
    site.silent = () => false
    mounted.state.execSearch()
    await pass(2)
    expect(mounted.state.noAnswer).toBe(false)
    expect(mounted.state.result).not.toBeNull()
    expect([count('exchange'), held('EXCHANGE')]).toEqual([2, 2])
  })

  it('bulk, one more currency: the offers already there stay', async () => {
    site.offers = 300
    mounted = mountSetup(TradeBulk, inNewLeague(bulkProps))
    mounted.state.execSearch()
    await pass(3)
    const first = mounted.state.result
    const had = mounted.state.selectedCurr
    expect(first[had].listed.value.listed).toHaveLength(1)
    site.silent = () => true
    mounted.state.pickCurr('xchgStable')
    await pass(11)
    expect([mounted.state.selectedFailed, mounted.state.selectedUnanswered, mounted.state.error]).toEqual([true, true, null])
    expect(mounted.state.result).toBe(first)
    expect(first[had].listed.value.listed).toHaveLength(1)
    site.silent = () => false
    mounted.state.retrySide()
    await pass(2)
    expect(mounted.state.selectedFailed).toBe(false)
    expect(count('exchange')).toBe(3)
  })

  describe('asked again while it is awaited', () => {
    const again = () => mounted.state.again

    it.each(['search', 'fetch'] as const)('%s: the button comes at 5 s; left alone, a late answer still shows', async (kind) => {
      site.silent = (a, nth) => a.kind === kind && nth === 1
      site.found = 10
      await search()
      const sent = kind === 'search' ? 0 : 0.5
      await pass(4.9 + sent)
      expect(again().isReady).toBe(false)
      await pass(0.2)
      expect(again().isReady).toBe(true)
      await pass(3)
      site.asked.find(a => a.kind === kind)!.answer()
      await pass(2)
      expect(mounted.state).toMatchObject({ noAnswer: false, fetching: false, loadedCount: 10 })
      expect([count('search'), count('fetch')]).toEqual([1, 1])
    })

    it.each([['the first', 0], ['the second', 1]] as const)('search: one press, one request; the answer to %s shows, the other changes nothing', async (_which, wins) => {
      site.silent = ({ kind }) => kind === 'search'
      await search()
      await pass(6)
      expect(again().press()).toBeNull()
      // Pressed over and over: still the one.
      again().press()
      again().press()
      await pass(1)
      expect([again().isReady, again().isAskedAgain]).toEqual([false, true])
      expect([count('search'), held('SEARCH')]).toEqual([2, 2])
      const [won, lost] = [site.asked[wins], site.asked[1 - wins]]
      won.answer()
      await pass(3)
      expect(mounted.state).toMatchObject({ noAnswer: false, loadedCount: 20 })
      expect(lost.signal.aborted).toBe(true)
      const { list } = mounted.state
      lost.answer()
      await pass(15)
      expect(mounted.state).toMatchObject({ noAnswer: false, loadedCount: 20, fetching: false })
      expect(mounted.state.list).toBe(list)
      expect([count('search'), count('fetch'), held('SEARCH')]).toEqual([2, 2, 2])
    })

    it('listings: only the first page is asked again, and no listing shows twice', async () => {
      site.silent = ({ kind }) => kind === 'fetch'
      await search()
      await pass(6)
      again().press()
      await pass(1)
      const pages = site.asked.filter(a => a.kind === 'fetch')
      expect(pages.map(p => pages.findIndex(q => q.url === p.url))).toEqual([0, 1, 0])
      for (const page of pages) page.answer()
      await pass(3)
      expect(mounted.state).toMatchObject({ loadedCount: 20, fetching: false })
      expect([count('search'), count('fetch'), held('FETCH')]).toEqual([1, 3, 3])
    })

    it('gives up 10 s after the second request', async () => {
      site.silent = ({ kind }) => kind === 'search'
      await search()
      await pass(8)
      again().press()
      await pass(9.8)
      expect(mounted.state).toMatchObject({ noAnswer: false, tableLoading: true })
      // The first is still open: its answer would count.
      expect(site.asked[0].signal.aborted).toBe(false)
      await pass(0.4)
      expect(mounted.state).toMatchObject({ noAnswer: true, tableLoading: false })
      expect(site.asked.every(a => a.signal.aborted)).toBe(true)
      expect(held('SEARCH')).toBe(2)
    })

    it('a full rate limit: nothing is sent, the wait is told, and the first answer still counts', async () => {
      const { RateLimiter } = await import('@/web/price-check/trade/RateLimiter')
      site.silent = ({ kind }) => kind === 'search'
      await search()
      await pass(6)
      const full = new RateLimiter(1, 60)
      full.take()
      limits.RATE_LIMIT_RULES.SEARCH.add(full)
      expect(again().press()).toBe('Retry after 60 seconds')
      await pass(1)
      expect([count('search'), again().isReady]).toEqual([1, true])
      site.asked[0].answer()
      await pass(3)
      expect(mounted.state.loadedCount).toBe(20)
    })

    it('another item checked: neither request changes it, and its button is its own', async () => {
      site.silent = ({ kind }, nth) => kind === 'search' && nth <= 2
      await search()
      await pass(6)
      const old = again()
      old.press()
      await pass(0.2)
      mounted.props.item = { ...props.item }
      mounted.props.filters = inNewLeague(props).filters
      await nextTick()
      mounted.state.execSearch()
      await nextTick()
      expect(again()).not.toBe(old)
      await pass(3)
      const { list } = mounted.state
      site.asked[0].answer()
      site.asked[1].answer()
      await pass(12)
      expect(mounted.state).toMatchObject({ noAnswer: false, loadedCount: 20 })
      expect(mounted.state.list).toBe(list)
      expect(count('search')).toBe(3)
    })

    it('bulk, and one more currency in it', async () => {
      site.offers = 300
      site.silent = () => true
      mounted = mountSetup(TradeBulk, inNewLeague(bulkProps))
      mounted.state.execSearch()
      await pass(6)
      expect(again().isReady).toBe(true)
      site.silent = () => false
      again().press()
      again().press()
      await pass(2)
      expect(mounted.state).toMatchObject({ noAnswer: false, unanswered: null })
      expect([count('exchange'), held('EXCHANGE')]).toEqual([2, 2])

      site.silent = () => true
      mounted.state.pickCurr('xchgStable')
      await pass(6)
      expect(mounted.state.unanswered).not.toBeNull()
      expect(again().isReady).toBe(true)
      site.silent = () => false
      again().press()
      await pass(2)
      expect([mounted.state.selectedFailed, mounted.state.unanswered]).toEqual([false, null])
      expect(mounted.state.result.xchgStable.listed.value).not.toBeNull()
      expect([count('exchange'), held('EXCHANGE')]).toEqual([4, 4])
    })
  })
})
