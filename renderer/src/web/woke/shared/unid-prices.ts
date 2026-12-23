// Uniques whose value depends on what they roll, which drop unidentified:
// jewels (keystone, notable, ascendancy...), random-variant gear and the like.
// poe.ninja's one price for them misleads, so their price comes from
// unidentified listings on official trade, looked up on a click and saved.
// Shared by every window that prices them.
//
// Kept apart from the boss tables so the tooltip can read quotes without
// loading them.
import { createGlobalState } from '@/util/vue'
import { ITEM_BY_REF, isPoe2Data } from '@/assets/data'
import { forActiveGame } from '@/web/price-check/trade/poe2-trade'
import type { TradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { createTradePrices, quoteFromListings, SHOW_MS } from './trade-quotes'
import { tradeSearchUrl } from './trade-url'
import { exaltRateRaw } from '../ui/small-unit'
import { VARIABLE_UNIQUE_BASES } from './variable-uniques'
import { VARIABLE_ITEMS } from './variable-set'
import type { Stored } from './trade-quotes'

// Trade needs a base type with the name: Path of Building's, for the
// uniques on one base (variable-uniques.ts). PoE 1 only: PoE 2 finds the base
// from its own item data (uniqueBaseOf).
const UNID_BASES = (): Readonly<Record<string, string>> => isPoe2Data() ? {} : VARIABLE_UNIQUE_BASES

// Bases for other trade lookups of named uniques the item data may not know.
const OTHER_BASES: Record<string, string> = {
  'The Broken Elegy': 'Foul Staff'
}

// Per game (variable-set.ts).
export { VARIABLE_ITEMS }

// A unique's one base. Some uniques (Grand Spectrum, Precursor's Emblem) come
// on several bases: searching the first would hide the others, so none.
export function uniqueBaseOf (name: string): string | undefined {
  const bases = new Set((ITEM_BY_REF('UNIQUE', name) ?? []).map(u => u.unique?.base))
  if (bases.size !== 1) return undefined
  return [...bases][0]
}

// Instant buyout is the live market now: plain 'online' finds next to nothing
// and 'any' is full of offline bait.
export function tradeQuery (name: string, unidentified: boolean) {
  const uniqueBase = UNID_BASES()[name] ?? OTHER_BASES[name] ?? uniqueBaseOf(name)
  // A unique on several bases goes by its name alone.
  const named = VARIABLE_ITEMS.has(name) || ITEM_BY_REF('UNIQUE', name) != null || name in OTHER_BASES
  return {
    query: {
      status: { option: 'securable' as const },
      // Divination cards, keys and other named bases have only a type.
      ...(uniqueBase ? { name, type: uniqueBase } : named ? { name } : { type: name }),
      stats: [],
      filters: unidentified
        ? { misc_filters: { filters: { identified: { option: 'false' as const } } } }
        : {}
    },
    sort: { price: 'asc' as const }
  }
}

// Official trade search for unidentified copies of a unique, cheapest first.
export function unidentifiedTradeUrl (league: string, name: string): string {
  return tradeSearchUrl(league, forActiveGame(tradeQuery(name, true) as unknown as TradeRequest))
}

// Official trade search for identified copies, cheapest first: the other side
// of the price check's unid or identify read (WOKEPOET-542).
export function identifiedTradeUrl (league: string, name: string): string {
  const q = tradeQuery(name, false)
  const body = { ...q, query: { ...q.query, filters: { misc_filters: { filters: { identified: { option: 'true' as const } } } } } }
  return tradeSearchUrl(league, forActiveGame(body as unknown as TradeRequest))
}

// Kept per game: both games have a Standard league and uniques of the same name.
// The app restarts to change game, so the game holds from the first read on.
const storageKey = () => isPoe2Data() ? 'woke-trade-quotes-poe2' : 'woke-trade-quotes'
// Before that split both games wrote here. Its permanent leagues can hold either
// game's prices, so only the challenge leagues' quotes carry over.
const OLD_STORAGE_KEY = 'woke-boss-trade-prices'
const BOTH_GAMES = /^(Hardcore |Ruthless |SSF )*(Standard|Hardcore|Ruthless)$/
function storedQuotes (): Stored {
  const own = localStorage.getItem(storageKey())
  if (own != null) return JSON.parse(own) as Stored
  const old = JSON.parse(localStorage.getItem(OLD_STORAGE_KEY) ?? '{}') as Stored
  return Object.fromEntries(Object.entries(old).filter(([league]) => !BOTH_GAMES.test(league)))
}
const SAMPLE = 10
// An unidentified price replaces poe.ninja's, so it needs a few real listings.
const MIN_UNIDENTIFIED = 3

async function lookup (league: string, name: string, divine: number) {
  const { requestResults, requestTradeResultList } = await import('@/web/price-check/trade/pathofexile-trade')
  const unidentified = VARIABLE_ITEMS.has(name)
  // Read before the requests: a league switch during them changes the rate.
  const exalt = exaltRateRaw.value
  const body = tradeQuery(name, unidentified) as unknown as TradeRequest
  const search = await requestTradeResultList(body, league)
  if (!search.result.length) return { chaos: null, listings: 0 }
  const listings = await requestResults(search.id, search.result.slice(0, SAMPLE), { accountName: '' })
  // PoE 2 before poe.ninja's prices load: tried again later, rather than keeping
  // a price that leaves the exalted listings out.
  if (isPoe2Data() && !exalt && listings.some(l => l.priceCurrency === 'exalted')) throw new Error('No exalt rate yet')
  return { chaos: quoteFromListings(listings, divine, unidentified ? MIN_UNIDENTIFIED : 1, exalt), listings: search.total }
}

function pruned (data: Stored): Stored {
  const out: Stored = {}
  for (const [league, quotes] of Object.entries(data)) {
    const kept = Object.entries(quotes).filter(([, q]) => Date.now() - q.ts <= SHOW_MS)
    if (kept.length) out[league] = Object.fromEntries(kept)
  }
  return out
}

// When the picked league started, for keeping first-week quotes shorter.
// Loaded on first use, not imported: the league list pulls in the app's config,
// which this module (read by tooltips and tests) shouldn't.
let leagueStartOf: ((league: string) => number | null) | null = null
function loadLeagueStart () {
  import('@/web/background/Leagues').then(({ useLeagues }) => {
    const leagues = useLeagues()
    leagueStartOf = league => leagues.selectedId.value === league ? leagues.startedAt.value : null
  }).catch(() => {})
}

export const useTradePrices = createGlobalState(() => {
  loadLeagueStart()
  return createTradePrices({
    lookup,
    leagueStart: league => leagueStartOf?.(league) ?? null,
    read () {
      try {
        return pruned(storedQuotes())
      } catch {
        return {}
      }
    },
    write (data) {
      try {
        localStorage.setItem(storageKey(), JSON.stringify(data))
      } catch {}
    }
  })
})
