// The trade site's searches and listings: sends a search (request.ts makes it)
// and reads the listings it finds.
import { tagHeader, type TradeCallTag } from '@/web/woke/trade-allowance/type-label'
import { relativeTime } from '@/util/relative-time'
import { Host } from '@/web/background/IPC'
import { TradeResponse, Account, getTradeEndpoint, adjustRateLimits, RATE_LIMIT_RULES, preventQueueCreation, throwIfRateLimited, throwIfRestricted, isOwnAccount } from './common'
import { RateLimiter } from './RateLimiter'
import { Cache } from './Cache'
import { listingTipItem, ListingItem } from '@/web/woke/price-insight/listing-tip'
import type { PobItem } from '@/web/woke/pob-builds/widget'
import { forActiveGame, tradeApiPath } from './poe2-trade'
import { poe2ListingSeen } from '../filters/poe2-hooks'
import type { TradeRequest } from './request'

export { createTradeRequest, type TradeRequest } from './request'
export { CATEGORY_TO_TRADE_ID, VISCERA_SLOT_TRADE_ID } from './trade-ids'

export interface SearchResult {
  id: string
  result: string[]
  total: number
  inexact?: boolean
}

interface FetchResult {
  id: string
  item: ListingItem & {
    ilvl?: number
    stackSize?: number
    corrupted?: boolean
    // Set on twice-corrupted listings (seen in a 3.30 fetch), absent otherwise.
    doubleCorrupted?: boolean
    icon?: string
    identified?: boolean
    // properties[].type: 78 Corpse Level (Filled Coffin), 30 Spawns a Level %0
    // Monster when Harvested, 6 Quality, 5 Level
    note?: string
  }
  listing: {
    indexed: string
    price?: {
      amount: number
      currency: string
      type: '~price'
    }
    fee?: number
    // woke: instant buyout listings in a signed-in fetch; see woke/hideout-travel
    hideout_token?: string
    // woke: the stash tab it sits in and where (Net worth's Listed shows it)
    stash?: { name?: string, x?: number, y?: number }
    account: Account
    // woke: the trade site's ready-made whisper (a middle-click copies it)
    whisper?: string
  }
}

// PoE 2 gems list the corruption part of their level as its own nameless
// property: { name: '', values: [['+1 Level from Corruption', 1]] }.
export function corruptLevelOf (props?: Array<{ values: unknown[][] }>): number | undefined {
  for (const prop of props ?? []) {
    const m = /^\+(\d+) Levels? from Corruption$/.exec(String(prop.values?.[0]?.[0] ?? ''))
    if (m) return Number(m[1])
  }
  return undefined
}

export interface PricingResult {
  id: string
  itemLevel?: string
  stackSize?: number
  corrupted?: boolean
  twiceCorrupted?: boolean
  quality?: string
  level?: string
  // PoE 2: levels the gem got from corruption ("+1 Level from Corruption"),
  // already counted in level. The trade site has no filter for it.
  corruptLevel?: number
  relativeDate: string
  // woke: raw ISO time, used by the improved price view to spot stale listings
  indexedAt?: string
  // woke: the listed item for the hover tooltip, or null when it has no mods
  tipItem: PobItem | null
  // woke: the listing as sent, for the columns of ticked stats
  listedItem?: ListingItem
  priceAmount: number
  priceCurrency: string
  isMine: boolean
  hasNote: boolean
  // woke: the stash tab it's in, when the trade site says (x, y from the top left)
  stash?: { name: string, x?: number, y?: number }
  hasFee: boolean
  // woke: travel pass for an instant buyout listing (signed-in fetches only)
  hideoutToken?: string
  accountName: string
  accountStatus: 'offline' | 'online' | 'afk'
  ign: string
  // woke: the trade site's whisper for this listing, when it sent one
  whisper?: string
}

const cache = new Cache()

export function clearTradeCache () {
  cache.clear()
}

// woke: when the last trade search went out (Net worth's quiet listings
// refresh stays out of a price check's way).
let lastSearchAt = 0
export function lastTradeSearchAt (): number { return lastSearchAt }

// woke: `fresh` skips the cache (Net worth's Faustus read: your listings change).
// asIs: the body is already in this game's own layout (the Claude link's searches).
// tag: which tool asks, for the trade allowance card (woke/trade-allowance).
export async function requestTradeResultList (body: TradeRequest, leagueId: string, fresh = false, asIs = false, tag?: TradeCallTag): Promise<SearchResult> {
  let data = fresh ? undefined : cache.get<SearchResult>([body, leagueId])

  if (!data) {
    lastSearchAt = Date.now()
    preventQueueCreation([
      { count: 1, limiters: RATE_LIMIT_RULES.SEARCH },
      { count: 1, limiters: RATE_LIMIT_RULES.FETCH }
    ])

    await RateLimiter.waitMulti(RATE_LIMIT_RULES.SEARCH)
    // A penalty can start while this request waits for its slot.
    throwIfRestricted(RATE_LIMIT_RULES.SEARCH)

    // woke: PoE 2's site at /trade2, with its own filter layout (poe2-trade.ts).
    const response = await Host.proxy(`${getTradeEndpoint()}${tradeApiPath('search', leagueId)}`, {
      method: 'POST',
      headers: {
        'Accept': 'application/json',
        'Content-Type': 'application/json',
        ...tagHeader(tag)
      },
      body: JSON.stringify(asIs ? body : forActiveGame(body))
    })
    adjustRateLimits(RATE_LIMIT_RULES.SEARCH, response.headers)
    throwIfRateLimited(RATE_LIMIT_RULES.SEARCH, response)

    const _data = await response.json() as TradeResponse<SearchResult>
    if (_data.error) {
      throw new Error(_data.error.message)
    } else {
      data = _data
    }

    cache.set<SearchResult>([body, leagueId], data, Cache.deriveTtl(...RATE_LIMIT_RULES.SEARCH, ...RATE_LIMIT_RULES.FETCH))
  }

  return data
}

export async function requestResults (
  queryId: string,
  resultIds: string[],
  opts: { accountName: string, fresh?: boolean, tag?: TradeCallTag }
): Promise<PricingResult[]> {
  let data = opts.fresh ? undefined : cache.get<FetchResult[]>(resultIds)

  if (!data) {
    throwIfRestricted(RATE_LIMIT_RULES.FETCH)
    await RateLimiter.waitMulti(RATE_LIMIT_RULES.FETCH)
    // A penalty can start while this request waits for its slot.
    throwIfRestricted(RATE_LIMIT_RULES.FETCH)

    const response = await Host.proxy(`${getTradeEndpoint()}${tradeApiPath('fetch')}/${resultIds.join(',')}?query=${queryId}`, { headers: tagHeader(opts.tag) })
    adjustRateLimits(RATE_LIMIT_RULES.FETCH, response.headers)
    throwIfRateLimited(RATE_LIMIT_RULES.FETCH, response)

    const _data = await response.json() as TradeResponse<{ result: Array<FetchResult | null> }>
    if (_data.error) {
      throw new Error(_data.error.message)
    } else {
      data = _data.result.filter(res => res != null)
    }

    cache.set<FetchResult[]>(resultIds, data, Cache.deriveTtl(...RATE_LIMIT_RULES.SEARCH, ...RATE_LIMIT_RULES.FETCH))
  }

  // PoE 2: a picture for an item the data has none for yet (ui/poe2/listed-art.ts).
  const seen = poe2ListingSeen()
  if (seen) for (const result of data) seen(result.item)

  return data.map<PricingResult>(result => {
    return {
      id: result.id,
      itemLevel: result.item.properties?.find(prop => prop.type === 78)?.values[0][0] ?? String(result.item.ilvl),
      stackSize: result.item.stackSize,
      corrupted: result.item.corrupted,
      twiceCorrupted: result.item.doubleCorrupted === true,
      quality: result.item.properties?.find(prop => prop.type === 6)?.values[0][0],
      level: result.item.properties?.find(prop => prop.type === 5)?.values[0][0],
      corruptLevel: corruptLevelOf(result.item.properties),
      relativeDate: relativeTime(result.listing.indexed, 'short') ?? '',
      indexedAt: result.listing.indexed,
      tipItem: listingTipItem(result.item),
      listedItem: result.item,
      priceAmount: result.listing.price?.amount ?? 0,
      priceCurrency: result.listing.price?.currency ?? 'no price',
      hasNote: result.item.note != null,
      hasFee: result.listing.fee != null,
      ...(result.listing.stash?.name ? { stash: { name: result.listing.stash.name, x: result.listing.stash.x, y: result.listing.stash.y } } : {}),
      hideoutToken: result.listing.fee != null ? result.listing.hideout_token : undefined,
      isMine: isOwnAccount(result.listing.account.name, opts.accountName),
      ign: result.listing.account.lastCharacterName,
      whisper: result.listing.whisper,
      accountName: result.listing.account.name,
      accountStatus: (result.listing.fee != null)
        ? 'online'
        : result.listing.account.online
          ? (result.listing.account.online.status === 'afk' ? 'afk' : 'online')
          : 'offline'
    }
  })
}
