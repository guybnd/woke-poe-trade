// Prices for the seeds listed: one trade search holds about 30 of them, and
// each seed keeps its cheapest listing for a while.
import { shallowReactive } from 'vue'
import { ITEM_BY_REF } from '@/assets/data'
import { poeWebApi } from '@/web/Config'
import type { TradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { modText } from '../../price-insight/listing-tip'
import { ON_DEMAND_FRESH_MS, inLane } from '../../shared/on-demand'
import { pricesFrom, readSeed, seedQuery } from './query'
import type { Listed, SeedPrice, SeedSearch } from './query'

// Listings come ten to a request, cheapest first.
const PAGE = 10
const PAGES = 3

const known = shallowReactive(new Map<string, { at: number, price: SeedPrice }>())

export interface PriceScope extends Omit<SeedSearch, 'seeds'> { league: string, status: string }
const scopeKey = (s: PriceScope) => [s.league, s.status, s.jewel, s.conquerors.join('+'), s.maxDiv ?? ''].join('|')

export function seedPrice (scope: PriceScope, seed: number): SeedPrice | undefined {
  const got = known.get(`${scopeKey(scope)}|${seed}`)
  return got && (got.price.state === 'busy' || Date.now() - got.at < ON_DEMAND_FRESH_MS) ? got.price : undefined
}

// The search as this site takes it: a regional one has its own item names.
export function siteQuery (search: SeedSearch) {
  const q = seedQuery(search)
  if (poeWebApi() !== 'www.pathofexile.com') {
    q.name = ITEM_BY_REF('UNIQUE', q.name)?.[0]?.name ?? q.name
    q.type = ITEM_BY_REF('ITEM', q.type)?.[0]?.name ?? q.type
  }
  return q
}

export async function priceSeeds (scope: PriceScope, seeds: readonly number[]): Promise<void> {
  const put = (prices: Map<number, SeedPrice>) => { for (const [seed, price] of prices) known.set(`${scopeKey(scope)}|${seed}`, { at: Date.now(), price }) }
  const every = (price: SeedPrice) => new Map(seeds.map(s => [s, price]))
  for (const [k, v] of known) if (v.price.state !== 'busy' && Date.now() - v.at >= ON_DEMAND_FRESH_MS) known.delete(k)
  put(every({ state: 'busy' }))
  try {
    put(await inLane(async () => {
      const { requestResults, requestTradeResultList } = await import('@/web/price-check/trade/pathofexile-trade')
      const body = { query: { status: { option: scope.status }, ...siteQuery({ ...scope, seeds }) }, sort: { price: 'asc' } }
      const search = await requestTradeResultList(body as unknown as TradeRequest, scope.league)
      const read: Array<{ seed: number | null } & Listed> = []
      const missing = new Set(seeds)
      let at = 0
      for (; at < Math.min(search.result.length, PAGE * PAGES) && missing.size; at += PAGE) {
        for (const r of await requestResults(search.id, search.result.slice(at, at + PAGE), { accountName: '' })) {
          const seed = readSeed((r.listedItem?.explicitMods ?? []).map(modText), scope.jewel)
          if (seed != null) missing.delete(seed)
          read.push({ seed, amount: r.priceAmount, currency: r.priceCurrency })
        }
      }
      return pricesFrom(seeds, read, at >= search.total)
    }))
  } catch (e) {
    put(every({ state: 'error', error: e instanceof Error ? e.message : String(e) }))
  }
}
