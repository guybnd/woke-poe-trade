/* eslint-disable @typescript-eslint/no-explicit-any -- the components' own setup state */
// The trade listing's pages when a search is refused while something still
// loads: the rows put back are never fetched a second time.
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { mountSetup, settle, stubPage } from '../helpers/mount-setup'

const site = vi.hoisted(() => ({
  search: (() => Promise.reject(new Error('no search expected'))) as (body: any) => Promise<any>,
  page: (() => Promise.resolve()) as (ids: string[]) => Promise<void>,
  asked: [] as string[][],
  currency: 'chaos'
}))
vi.mock('@/web/price-check/trade/pathofexile-trade', async (original) => ({
  ...await original<typeof import('@/web/price-check/trade/pathofexile-trade')>(),
  requestTradeResultList: (body: any) => site.search(body),
  requestResults: async (_q: string, ids: string[]) => {
    site.asked.push(ids)
    await site.page(ids)
    return ids.map(id => ({ id, accountName: `seller ${id}`, priceCurrency: site.currency, priceAmount: Number(id.slice(1)) + 1, listedItem: {} }))
  }
}))
// Pages come as fast as they are asked for here.
vi.mock('@/web/price-check/trade/common', async (original) => ({ ...await original<typeof import('@/web/price-check/trade/common')>(), preventQueueCreation: () => {} }))

const REFUSED = 'Retry after 30 seconds'
const ids = (from: string, n: number) => Array.from({ length: n }, (_, i) => `${from}${i}`)
const list = (from: string, n: number, total = n) => ({ id: from, result: ids(from, n), total })
const later = <T>() => { let done!: (v: T) => void; const promise = new Promise<T>(resolve => { done = resolve }); return { promise, done } }

describe.each([['poe1', 'items/rare-body-armour-es.txt'], ['poe2', 'poe2/NormalItem.txt']] as const)('%s: a refused search over loaded listings', (game, file) => {
  let TradeListing: any
  let props: Record<string, unknown>
  let mounted: ReturnType<typeof mountSetup>
  beforeAll(async () => {
    stubPage()
    Data.useGameData(game)
    await Data.init('en')
    useGameReader(game === 'poe2' ? (await import('@/parser/poe2/steps')).POE2_READER : null)
    const C = await import('@/web/Config')
    await import('@/web/background/Prices')
    C.updateConfig(C.defaultConfig())
    TradeListing = (await import('@/web/price-check/trade/TradeListing.vue')).default
    const { createPresets } = await import('@/web/price-check/filters/create-presets')
    const item = parseItem(fixture(file))
    const { presets } = createPresets(item, { league: 'Standard', merchantOnly: false, currency: null, collapseListings: 'api', activateStockFilter: false, searchStatRange: 10 } as any)
    props = { item, filters: presets[0].filters, stats: presets[0].stats }
  }, 60_000)
  beforeEach(() => { site.asked = []; site.currency = game === 'poe2' ? 'exalted' : 'chaos'; site.page = () => Promise.resolve(); mounted = mountSetup(TradeListing, props) })
  afterEach(() => { mounted.unmount() })
  const rows = () => mounted.state.rows.map((r: any) => r.lead.id)
  const twice = () => { const all = site.asked.flat(); return all.filter((id, i) => all.indexOf(id) !== i) }

  it('while Pricier searches: Load more goes on after the rows on screen', async () => {
    site.search = async () => list('a', 40, 500)
    mounted.state.execSearch()
    await settle()
    expect(site.asked.flat()).toEqual(ids('a', 20))
    const pricier = later<any>()
    let searches = 0
    site.search = () => { searches++; return pricier.promise }
    mounted.state.pricier().catch(() => {})
    await settle()
    expect(searches).toBe(1)
    site.search = () => Promise.reject(new Error(REFUSED))
    mounted.state.execSearch()
    await settle()
    pricier.done(list('b', 40))
    await settle()
    await mounted.state.loadMoreRows()
    await settle()
    expect(twice()).toEqual([])
    expect(site.asked.flat()).toEqual(ids('a', 40))
  })

  it('while the second page loads: it does not join the rows put back, and Load more asks for it', async () => {
    site.search = async () => list('a', 40, 500)
    const second = later<void>()
    site.page = asked => asked[0] === 'a10' ? second.promise : Promise.resolve()
    mounted.state.execSearch()
    await settle()
    site.page = () => Promise.resolve()
    site.search = () => Promise.reject(new Error(REFUSED))
    mounted.state.execSearch()
    await settle()
    second.done()
    await settle()
    expect(rows()).toEqual(ids('a', 10))
    await mounted.state.loadMoreRows()
    await settle()
    expect(rows()).toEqual(ids('a', 30))
  })
})
