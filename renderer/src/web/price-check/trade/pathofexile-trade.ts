// The trade site's searches and listings: sends a search (request.ts makes it)
// and reads the listings it finds.
import type { TradeCallTag } from '@/web/woke/trade-allowance/type-label'
import { relativeTime } from '@/util/relative-time'
import { listingTipItem, type ListingItem } from '@/web/woke/price-insight/listing-tip'
import type { PobItem } from '@/web/woke/pob-builds/widget'
import { poe2ListingSeen } from '../filters/poe2-hooks'
import type { AskAgain } from './ask-again'
import { ANSWER_SECONDS, askTradeSite } from './ask-site'
import { Cache } from './Cache'
import { isOwnAccount, statusOf, type Account, type AccountStatus } from './common'
import { forActiveGame, tradeApiPath } from './poe2-trade'
import { RATE_LIMIT_RULES, preventQueueCreation, throwIfRestricted } from './rate-limits'
import type { TradeRequest } from './request'

export { createTradeRequest, type TradeRequest } from './request'
export { CATEGORY_TO_TRADE_ID, VISCERA_SLOT_TRADE_ID } from './trade-ids'

/** What a search finds: the ids of its listings, cheapest first, to be read with `requestResults`. */
export interface SearchResult {
  id: string
  result: string[]
  total: number
  inexact?: boolean
}

// The numbers the site gives the lines at the top of an item.
const PROPERTY = { LEVEL: 5, QUALITY: 6, CORPSE_LEVEL: 78 }

interface Listing {
  id: string
  item: ListingItem & {
    ilvl?: number
    stackSize?: number
    corrupted?: boolean
    // Set on twice-corrupted listings (seen in a 3.30 fetch), absent otherwise.
    doubleCorrupted?: boolean
    icon?: string
    identified?: boolean
    note?: string
  }
  listing: {
    indexed: string
    price?: { amount: number, currency: string, type: '~price' }
    // The gold an instant buyout costs; in-person trades have none.
    fee?: number
    // Instant buyout listings in a signed-in fetch; see woke/hideout-travel.
    hideout_token?: string
    // The stash tab it sits in and where (Net worth's Listed shows it).
    stash?: { name?: string, x?: number, y?: number }
    account: Account
    // The site's ready-made whisper (a middle-click copies it).
    whisper?: string
  }
}

export interface PricingResult {
  id: string
  itemLevel?: string
  stackSize?: number
  corrupted?: boolean
  twiceCorrupted?: boolean
  quality?: string
  level?: string
  /** PoE 2: levels the gem got from corruption, already counted in `level`. The site has no filter for it. */
  corruptLevel?: number
  relativeDate: string
  /** When it was listed (ISO), to spot stale listings. */
  indexedAt?: string
  /** The listed item for the hover tooltip, or null when it has no mods. */
  tipItem: PobItem | null
  /** The item as sent, for the columns of ticked stats. */
  listedItem?: ListingItem
  priceAmount: number
  priceCurrency: string
  isMine: boolean
  hasNote: boolean
  /** The stash tab it's in, when the site says (x, y from the top left). */
  stash?: { name: string, x?: number, y?: number }
  hasFee: boolean
  /** Travel pass for an instant buyout listing (signed-in fetches only). */
  hideoutToken?: string
  accountName: string
  accountStatus: AccountStatus
  ign: string
  whisper?: string
}

// PoE 2 gems list the corruption part of their level as its own nameless
// property: { name: '', values: [['+1 Level from Corruption', 1]] }.
export function corruptLevelOf (props?: Array<{ values: unknown[][] }>): number | undefined {
  for (const { values } of props ?? []) {
    const levels = /^\+(\d+) Levels? from Corruption$/.exec(String(values?.[0]?.[0] ?? ''))?.[1]
    if (levels) return Number(levels)
  }
  return undefined
}

const answers = new Cache()

export function clearTradeCache () {
  answers.clear()
}

// When the last search went out: Net worth's quiet listings refresh stays out
// of a price check's way.
let lastSearchAt = 0
export function lastTradeSearchAt (): number { return lastSearchAt }

/** Leaves a search or a page unsent when its turn comes after another item was checked. */
function throwIfStale (isCurrent?: () => boolean): void {
  if (isCurrent && !isCurrent()) throw new Error('Search replaced by a newer one')
}

/**
 * @param fresh asks again even when the answer is known (Net worth's Faustus read: your listings change)
 * @param asIs the body is already in this game's own layout (the Claude link's searches)
 * @param tag which tool asks, for the trade allowance card (woke/trade-allowance)
 * @param isCurrent false once another item is checked: a search still waiting its turn isn't sent
 * @param again lets the player ask once more while it's awaited
 */
export async function requestTradeResultList (body: TradeRequest, leagueId: string, fresh = false, asIs = false, tag?: TradeCallTag, isCurrent?: () => boolean, again?: AskAgain): Promise<SearchResult> {
  const question = [body, leagueId]
  const known = fresh ? undefined : answers.get<SearchResult>(question)
  if (known) return known

  lastSearchAt = Date.now()
  // A search is no use without reading its first listings.
  preventQueueCreation([
    { count: 1, limiters: RATE_LIMIT_RULES.SEARCH },
    { count: 1, limiters: RATE_LIMIT_RULES.FETCH }
  ])
  const found = await askTradeSite<SearchResult>(tradeApiPath('search', leagueId), {
    limits: RATE_LIMIT_RULES.SEARCH,
    // PoE 2's site has its own filter layout (poe2-trade.ts).
    body: asIs ? body : forActiveGame(body),
    tag,
    again,
    beforeSending () { throwIfStale(isCurrent) }
  })
  answers.set(question, found, ANSWER_SECONDS)
  return found
}

/**
 * @param opts.isCurrent false once nobody looks at this search any more: its pages aren't sent
 * @param opts.mostWait throws the wait instead of standing in line this many milliseconds or longer
 * @param opts.afterWaiting counts the requests already in line towards that wait
 */
export async function requestResults (
  queryId: string,
  resultIds: string[],
  opts: { accountName: string, fresh?: boolean, tag?: TradeCallTag, isCurrent?: () => boolean, mostWait?: number, afterWaiting?: boolean, again?: AskAgain }
): Promise<PricingResult[]> {
  let listings = opts.fresh ? undefined : answers.get<Listing[]>(resultIds)
  if (!listings) {
    throwIfRestricted(RATE_LIMIT_RULES.FETCH)
    const ahead = opts.afterWaiting ? Math.max(0, ...Array.from(RATE_LIMIT_RULES.FETCH, rule => rule.queue.value)) : 0
    if (opts.mostWait != null) preventQueueCreation([{ count: 1 + ahead, limiters: RATE_LIMIT_RULES.FETCH }], opts.mostWait)
    const { result } = await askTradeSite<{ result: Array<Listing | null> }>(
      `${tradeApiPath('fetch')}/${resultIds.join(',')}?query=${queryId}`,
      {
        limits: RATE_LIMIT_RULES.FETCH,
        tag: opts.tag,
        again: opts.again,
        beforeSending () { throwIfStale(opts.isCurrent) }
      })
    // Null: sold or taken down since the search.
    listings = result.filter(listing => listing != null)
    answers.set(resultIds, listings, ANSWER_SECONDS)
  }

  // PoE 2: a picture for an item the data has none for yet (ui/poe2/listed-art.ts).
  const seen = poe2ListingSeen()
  if (seen) for (const { item } of listings) seen(item)

  return listings.map(listing => readListing(listing, opts.accountName))
}

function readListing ({ id, item, listing }: Listing, ownAccount: string): PricingResult {
  const property = (type: number) => item.properties?.find(prop => prop.type === type)?.values[0][0]
  const { account, price, stash } = listing
  const isInstant = listing.fee != null

  return {
    id,
    itemLevel: property(PROPERTY.CORPSE_LEVEL) ?? (item.ilvl == null ? undefined : String(item.ilvl)),
    stackSize: item.stackSize,
    corrupted: item.corrupted,
    twiceCorrupted: item.doubleCorrupted === true,
    quality: property(PROPERTY.QUALITY),
    level: property(PROPERTY.LEVEL),
    corruptLevel: corruptLevelOf(item.properties),
    tipItem: listingTipItem(item),
    listedItem: item,
    hasNote: item.note != null,
    relativeDate: relativeTime(listing.indexed, 'short') ?? '',
    indexedAt: listing.indexed,
    priceAmount: price?.amount ?? 0,
    priceCurrency: price?.currency ?? 'no price',
    hasFee: isInstant,
    hideoutToken: isInstant ? listing.hideout_token : undefined,
    ...(stash?.name ? { stash: { name: stash.name, x: stash.x, y: stash.y } } : {}),
    whisper: listing.whisper,
    isMine: isOwnAccount(account.name, ownAccount),
    ign: account.lastCharacterName,
    accountName: account.name,
    // An instant buyout needs no seller, so it counts as online.
    accountStatus: isInstant ? 'online' : statusOf(account)
  }
}
