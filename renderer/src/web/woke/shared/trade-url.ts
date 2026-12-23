// The one place Woke builds a pathofexile.com trade page's address: the game's
// own path (PoE 1 /trade/search/<league>, PoE 2 /trade2/search/poe2/<league>),
// with the league and the query always encoded.
import { isPoe2Data } from '@/assets/data'
import { tradeSitePath } from '@/web/price-check/trade/poe2-trade'

const INTL_SITE = 'www.pathofexile.com'

export interface TradeUrlOptions {
  // The trade host in use (getTradeEndpoint); the international site unless given.
  host?: string
  // The game on screen unless given.
  poe2?: boolean
}

function searchPage (league: string, { host = INTL_SITE, poe2 = isPoe2Data() }: TradeUrlOptions): string {
  return `https://${host}${tradeSitePath('search', encodeURIComponent(league), poe2)}`
}

// A search by its body ({ query, sort }), sent as given: a PoE 1-shaped one
// goes through forActiveGame first.
export function tradeSearchUrl (league: string, body: object, opts: TradeUrlOptions = {}): string {
  return `${searchPage(league, opts)}?q=${encodeURIComponent(JSON.stringify(body))}`
}

// A search the trade site already ran, by the id it gave.
export function tradeResultUrl (league: string, id: string, opts: TradeUrlOptions = {}): string {
  return `${searchPage(league, opts)}/${id}`
}
