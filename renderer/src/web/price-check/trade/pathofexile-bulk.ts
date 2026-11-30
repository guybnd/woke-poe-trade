import { DateTime } from 'luxon'
import { Host } from '@/web/background/IPC'
import { TradeResponse, Account, getTradeEndpoint, RATE_LIMIT_RULES, adjustRateLimits, tradeTag, preventQueueCreation, throwIfRateLimited, throwIfRestricted, isOwnAccount } from './common'
import { RateLimiter } from './RateLimiter'
import { ItemFilters } from '../filters/interfaces'
import { ParsedItem } from '@/parser'
import { Cache } from './Cache'
import { tradeApiPath } from './poe2-trade'

interface TradeRequest {
  engine: 'new'
  query: {
    status: { option: 'online' | 'onlineleague' | 'any' }
    have: string[]
    want: string[]
    minimum?: number
    fulfillable?: null
  }
  sort: { have: 'asc' }
}

interface SearchResult {
  id: string
  result: Record<string, FetchResult>
  total: number
}

interface FetchResult {
  id: string
  listing: {
    indexed: string
    offers: Array<{
      exchange: {
        currency: string
        amount: number
        whisper?: string
      }
      item: {
        amount: number
        stock: number
        whisper?: string
      }
    }>
    account: Account
    whisper?: string
  }
}

export interface PricingResult {
  id: string
  relativeDate: string
  /** When the offer was listed (ISO), for the age colour. */
  indexedAt?: string
  exchangeAmount: number
  itemAmount: number
  stock: number
  accountStatus: 'offline' | 'online' | 'afk'
  isMine: boolean
  accountName: string
  ign: string
  /** woke: the trade site's whisper, filled in by bulkWhisper (WOKEPOET-523). */
  whisper?: { text: string, item: string, pay: string }
}

/** woke: the whisper for `units` lots of an offer: "@seller ... 10 Map ... for 50 Chaos Orb ...". */
export function bulkWhisper (r: PricingResult, units: number): string | null {
  if (!r.whisper) return null
  const fill = (tpl: string, n: number) => tpl.replace('{0}', String(Number((n).toFixed(4))))
  return r.whisper.text
    .replace('{0}', fill(r.whisper.item, r.itemAmount * units))
    .replace('{1}', fill(r.whisper.pay, r.exchangeAmount * units))
}

const cache = new Cache()

/** woke: thrown, without sending, when a search's turn comes after a newer search replaced it. */
export const BULK_SEARCH_STALE = 'Bulk search replaced by a newer one'

export async function requestTradeResultList (
  body: TradeRequest,
  leagueId: string,
  wait = false,
  isCurrent?: () => boolean
): Promise<SearchResult> {
  let data = cache.get<SearchResult>([body, leagueId])

  if (!data) {
    // woke: a search the app makes by itself (wait) takes its turn instead of failing.
    if (!wait) {
      preventQueueCreation([
        { count: 1, limiters: RATE_LIMIT_RULES.EXCHANGE }
      ])
    }

    await RateLimiter.waitMulti(RATE_LIMIT_RULES.EXCHANGE)
    // woke: the player checked another item while this waited its turn: don't spend a search on it.
    if (isCurrent && !isCurrent()) throw new Error(BULK_SEARCH_STALE)
    // A penalty can start while this request waits for its slot.
    throwIfRestricted(RATE_LIMIT_RULES.EXCHANGE)

    const response = await Host.proxy(`${getTradeEndpoint()}${tradeApiPath('exchange', leagueId)}`, {
      method: 'POST',
      headers: {
        'Accept': 'application/json',
        'Content-Type': 'application/json'
      },
      body: JSON.stringify(body)
    })
    adjustRateLimits(RATE_LIMIT_RULES.EXCHANGE, response.headers)
    throwIfRateLimited(RATE_LIMIT_RULES.EXCHANGE, response)

    const _data = await response.json() as TradeResponse<SearchResult>
    if (_data.error) {
      throw new Error(_data.error.message)
    } else {
      data = _data
    }

    cache.set<SearchResult>([body, leagueId], data, Cache.deriveTtl(...RATE_LIMIT_RULES.EXCHANGE))
  }

  return data
}

function whisperParts (result: FetchResult, offer: number): PricingResult['whisper'] {
  const { item, exchange } = result.listing.offers[offer]
  const text = result.listing.whisper
  return (text && item.whisper && exchange.whisper) ? { text, item: item.whisper, pay: exchange.whisper } : undefined
}

function toPricingResult (
  result: FetchResult,
  opts: { accountName: string },
  offer: number
): PricingResult {
  return {
    id: result.id,
    relativeDate: DateTime.fromISO(result.listing.indexed).toRelative({ style: 'short' }) ?? '',
    indexedAt: result.listing.indexed,
    exchangeAmount: result.listing.offers[offer].exchange.amount,
    itemAmount: result.listing.offers[offer].item.amount,
    stock: result.listing.offers[offer].item.stock,
    isMine: isOwnAccount(result.listing.account.name, opts.accountName),
    ign: result.listing.account.lastCharacterName,
    accountName: result.listing.account.name,
    whisper: whisperParts(result, offer),
    accountStatus: result.listing.account.online
      ? (result.listing.account.online.status === 'afk' ? 'afk' : 'online')
      : 'offline'
  }
}

export interface BulkSearch {
  queryId: string
  haveTag: string
  total: number
  /** The trade site's count for the whole search, every currency asked for. */
  queryTotal: number
  listed: PricingResult[]
}

export function createTradeRequest (filters: ItemFilters, item: ParsedItem, have: string[]): TradeRequest {
  return {
    engine: 'new',
    query: {
      have: have,
      want: [tradeTag(item)!],
      status: {
        option: filters.trade.offline
          ? 'any'
          : (filters.trade.onlineInLeague ? 'onlineleague' : 'online')
      },
      minimum: (filters.stackSize && !filters.stackSize.disabled) ? filters.stackSize.value : undefined
      // fulfillable: null
    },
    sort: { have: 'asc' }
  }
}

const SHOW_RESULTS = 20
const API_FETCH_LIMIT = 100

export async function execBulkSearch (
  item: ParsedItem,
  filters: ItemFilters,
  have: string[],
  opts: { accountName: string, wait?: boolean, isCurrent?: () => boolean }
): Promise<Array<BulkSearch | null>> {
  const query = await requestTradeResultList(
    createTradeRequest(filters, item, have),
    filters.trade.league,
    opts.wait,
    opts.isCurrent
  )

  const offer = 0
  const results = Object.values(query.result)
    .filter(result => result.listing.offers.length === 1)

  const resultByHave = have.map(tradeTag => {
    const resultsTag = results.filter(result => result.listing.offers[offer].exchange.currency === tradeTag)

    // Only held back when divines shared the search: a chaos-only search has nothing else to show.
    // woke: any currency after the first one asked (PoE 1: chaos after divines; PoE 2:
    // divines and chaos after exalts, bulk-sides.ts).
    const loadedOnDemand = (
      tradeTag !== have[0] &&
      have.length > 1 &&
      resultsTag.length < SHOW_RESULTS &&
      query.total > API_FETCH_LIMIT
    )
    if (loadedOnDemand) return null

    const listed = resultsTag
      .sort((a, b) =>
        (a.listing.offers[offer].exchange.amount / a.listing.offers[offer].item.amount) -
        (b.listing.offers[offer].exchange.amount / b.listing.offers[offer].item.amount))
      .slice(0, SHOW_RESULTS)
      .map(result => toPricingResult(result, opts, offer))

    const chaosIsLoaded = (
      tradeTag === have[0] &&
      resultsTag.length < results.length &&
      ((results.length - resultsTag.length) >= SHOW_RESULTS || query.total <= API_FETCH_LIMIT)
    )

    return {
      queryId: query.id,
      haveTag: tradeTag,
      queryTotal: query.total,
      // this is a best guess when making request with multiple `have` currencies
      total: (chaosIsLoaded)
        ? resultsTag.length
        : (query.total - (results.length - resultsTag.length)),
      listed: listed
    }
  })

  return resultByHave
}
