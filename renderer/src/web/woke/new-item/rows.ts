// The new item search's listing rows (Guy's polish pick A, 2026-12-20): the
// price with its coin, the price in your unit dim beside it when the seller
// asked in another, and a short age ("5m", "2h") like the listings table.
import { shortAge } from '../price-insight/listing-rows'
import type { CoinUnit } from '../ui/coins'

const COINS: Record<string, CoinUnit> = { chaos: 'chaos', divine: 'div', exalted: 'ex' }
// A short word after the coin, so an exalt never reads as a divine (as the listings table does).
const COIN_WORD: Record<string, string> = { chaos: 'c', divine: 'div', exalted: 'ex' }

// The coin a listing's currency draws with, or null for one without art here.
export function listingCoin (currency: string): CoinUnit | null {
  return COINS[currency] ?? null
}

// "c", "div", "ex", or the trade site's own word for any other currency.
export function listingUnitWord (currency: string): string {
  return COIN_WORD[currency] ?? currency
}

// "5m" from the listing's time; the trade site's own words when it has none.
export function listingAge (row: { indexedAt?: string, relativeDate: string }, now: number): string {
  const t = row.indexedAt ? Date.parse(row.indexedAt) : NaN
  return Number.isNaN(t) ? row.relativeDate : shortAge(Math.max(0, now - t))
}
