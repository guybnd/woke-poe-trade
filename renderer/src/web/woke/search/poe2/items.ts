// PoE 2's item answers (WOKEPOET-803), a Ctrl+Space provider (registry.ts):
// reads PoE 2's item data, poe.ninja's PoE 2 prices and the trade site's league.
import { ITEMS_ITERATOR } from '@/assets/data'
import { usePoeninja } from '@/web/background/Prices'
import { useLeagues } from '@/web/background/Leagues'
import { poeWebApi } from '@/web/Config'
import { tradeSitePath } from '@/web/price-check/trade/poe2-trade'
import { buildPoe2Index, poe2Lookup } from './cards'
import type { Poe2Index, Poe2Item } from './cards'
import type { Lookup } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

let index: Poe2Index | null = null
export function readIndex (): Poe2Index | null {
  if (!index) {
    const built = buildPoe2Index(ITEMS_ITERATOR('"namespace":"') as Iterable<Poe2Item>)
    // The data isn't loaded yet: try again on the next search.
    if (built.entries.length) index = built
  }
  return index
}

// Asks for prices at most once a minute; Prices.ts holds off repeats itself too.
let askedAt = 0
function askForPrices (ask: () => void) {
  if (Date.now() - askedAt < 60_000) return
  askedAt = Date.now()
  // Not while the palette's results are being worked out.
  setTimeout(ask, 0)
}

function makeLookup (): Lookup {
  const ninja = usePoeninja()
  const leagues = useLeagues()
  askForPrices(ninja.queuePricesFetch)
  // Read here, so the results follow new prices and a league switch.
  const prices = ninja.updatedAt.value != null ? 'loaded' : ninja.isLoading.value ? 'loading' : 'none'
  const divine = ninja.xchgRate.value ?? null
  const league = leagues.selectedId.value
  const data = readIndex()
  if (!data) return () => []
  // A unique's rows are by base (background/poe2/ninja.ts): its cheapest, the
  // plain base's (Runeforged and Runemastered ones cost more), as Net worth
  // counts it. Other rows have no variant. One look per name for this lookup:
  // it's made again when prices change.
  const seen = new Map<string, number | null>()
  const priceIn = (ns: string, name: string) => {
    const key = `${ns}|${name}`
    let chaos = seen.get(key)
    if (chaos === undefined) {
      // A unique flask's row has no base, so no variant.
      const byBase = ns === 'UNIQUE'
        ? ninja.findPricesByName(ns, name).reduce<number | null>((m, r) => r.chaos > 0 && (m == null || r.chaos < m) ? r.chaos : m, null)
        : null
      chaos = byBase ?? ninja.findPriceByQuery({ ns, name, variant: undefined })?.chaos ?? null
      seen.set(key, chaos)
    }
    return chaos
  }
  return poe2Lookup(data, {
    price: (name, ns) => name === 'Chaos Orb' ? 1 : priceIn(ns, name) ?? (ns !== 'ITEM' ? priceIn('ITEM', name) : null),
    divine,
    prices,
    tradeUrl: (query) => {
      if (!league) return null
      const q = { query: { status: { option: 'online' }, ...query }, sort: { price: 'asc' } }
      return `https://${poeWebApi()}${tradeSitePath('search', encodeURIComponent(league), true)}?q=${encodeURIComponent(JSON.stringify(q))}`
    }
  })
}

export const provider: Poe2SearchProvider = { id: 'items', lists: 'items', lookup: makeLookup }
