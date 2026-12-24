// The trade site's bulk exchange: what sellers ask for one currency, essence,
// fragment and so on, per currency they take for it.
import type { ParsedItem } from '@/parser'
import { relativeTime } from '@/util/relative-time'
import type { ItemFilters } from '../filters/interfaces'
import type { AskAgain } from './ask-again'
import { ANSWER_SECONDS, askTradeSite } from './ask-site'
import { Cache } from './Cache'
import { isOwnAccount, statusOf, tradeTag, type Account, type AccountStatus } from './common'
import { tradeApiPath } from './poe2-trade'
import { RATE_LIMIT_RULES, preventQueueCreation } from './rate-limits'

interface TradeRequest {
  engine: 'new'
  query: {
    status: { option: 'online' | 'onlineleague' | 'any' }
    have: string[]
    want: string[]
    minimum?: number
  }
  sort: { have: 'asc' }
}

// One side of an offer; its whisper is a template ("{0} Chaos Orb").
interface Side { amount: number, whisper?: string }

interface Listing {
  id: string
  listing: {
    indexed: string
    offers: Array<{
      exchange: Side & { currency: string }
      item: Side & { stock: number }
    }>
    account: Account
    whisper?: string
  }
}

interface SearchResult {
  id: string
  result: Record<string, Listing>
  total: number
}

export interface PricingResult {
  id: string
  relativeDate: string
  /** When the offer was listed (ISO), for the age colour. */
  indexedAt?: string
  exchangeAmount: number
  itemAmount: number
  stock: number
  accountStatus: AccountStatus
  isMine: boolean
  accountName: string
  ign: string
  /** The site's whisper and its two templates, filled in by `bulkWhisper`. */
  whisper?: { text: string, item: string, pay: string }
}

/** The offers of one search that ask for one currency. */
export interface BulkSearch {
  queryId: string
  haveTag: string
  total: number
  /** The trade site's count for the whole search, every currency asked for. */
  queryTotal: number
  listed: PricingResult[]
}

/** The whisper for `units` lots of an offer: "@seller ... 10 Map ... for 50 Chaos Orb ...". */
export function bulkWhisper ({ whisper, itemAmount, exchangeAmount }: PricingResult, units: number): string | null {
  if (!whisper) return null
  const amount = (template: string, each: number) => template.replace('{0}', String(Number((each * units).toFixed(4))))
  return whisper.text
    .replace('{0}', amount(whisper.item, itemAmount))
    .replace('{1}', amount(whisper.pay, exchangeAmount))
}

/** Thrown, without sending, when a search's turn comes after a newer search replaced it. */
export const BULK_SEARCH_STALE = 'Bulk search replaced by a newer one'

const answers = new Cache()

/**
 * @param wait a search the app makes by itself takes its turn instead of failing
 * @param isCurrent false once the player has checked another item: a search is not spent on the old one
 * @param again lets the player ask once more while it's awaited
 */
export async function requestTradeResultList (
  body: TradeRequest,
  leagueId: string,
  wait = false,
  isCurrent?: () => boolean,
  again?: AskAgain
): Promise<SearchResult> {
  const question = [body, leagueId]
  const known = answers.get<SearchResult>(question)
  if (known) return known

  if (!wait) preventQueueCreation([{ count: 1, limiters: RATE_LIMIT_RULES.EXCHANGE }])
  const found = await askTradeSite<SearchResult>(tradeApiPath('exchange', leagueId), {
    limits: RATE_LIMIT_RULES.EXCHANGE,
    body,
    again,
    beforeSending () {
      if (isCurrent && !isCurrent()) throw new Error(BULK_SEARCH_STALE)
    }
  })
  answers.set(question, found, ANSWER_SECONDS)
  return found
}

export function createTradeRequest (filters: ItemFilters, item: ParsedItem, have: string[]): TradeRequest {
  const { trade, stackSize } = filters
  return {
    engine: 'new',
    query: {
      have,
      want: [tradeTag(item)!],
      status: { option: trade.offline ? 'any' : trade.onlineInLeague ? 'onlineleague' : 'online' },
      minimum: (stackSize && !stackSize.disabled) ? stackSize.value : undefined
    },
    sort: { have: 'asc' }
  }
}

const SHOWN = 20
// The site sends at most this many offers, whatever the search finds.
const SENT_AT_MOST = 100

/**
 * One search for every currency in `have`. The first is the one the player sees
 * at once; another comes back null when the offers sent hold too few of it to
 * show, and is then searched for by itself.
 */
export async function execBulkSearch (
  item: ParsedItem,
  filters: ItemFilters,
  have: string[],
  opts: { accountName: string, wait?: boolean, isCurrent?: () => boolean, again?: AskAgain }
): Promise<Array<BulkSearch | null>> {
  const found = await requestTradeResultList(createTradeRequest(filters, item, have), filters.trade.league, opts.wait, opts.isCurrent, opts.again)

  // An entry with several offers has no single price to show.
  const single = Object.values(found.result).filter(({ listing }) => listing.offers.length === 1)
  const isAllSent = found.total <= SENT_AT_MOST

  return have.map((haveTag, i) => {
    const own = single.filter(({ listing }) => listing.offers[0].exchange.currency === haveTag)
    const others = single.length - own.length
    if (i > 0 && own.length < SHOWN && !isAllSent) return null

    // The site counts the whole search only, so with several currencies asked
    // for this is a best guess.
    const isWhole = i === 0 && others > 0 && (others >= SHOWN || isAllSent)
    return {
      queryId: found.id,
      haveTag,
      queryTotal: found.total,
      total: isWhole ? own.length : found.total - others,
      listed: own
        .sort((a, b) => priceEach(a) - priceEach(b))
        .slice(0, SHOWN)
        .map(offer => readOffer(offer, opts.accountName))
    }
  })
}

function priceEach ({ listing: { offers: [offer] } }: Listing): number {
  return offer.exchange.amount / offer.item.amount
}

function readOffer ({ id, listing }: Listing, ownAccount: string): PricingResult {
  const { account, offers: [{ exchange, item }], whisper: text } = listing
  return {
    id,
    relativeDate: relativeTime(listing.indexed, 'short') ?? '',
    indexedAt: listing.indexed,
    exchangeAmount: exchange.amount,
    itemAmount: item.amount,
    stock: item.stock,
    isMine: isOwnAccount(account.name, ownAccount),
    ign: account.lastCharacterName,
    accountName: account.name,
    accountStatus: statusOf(account),
    whisper: (text && item.whisper && exchange.whisper) ? { text, item: item.whisper, pay: exchange.whisper } : undefined
  }
}
