// woke: the currency chip in the price check results (beside Bulk): show only the
// listings priced in chaos, or only those priced in divines. It filters what the
// search already loaded; it never searches. Pure functions, no Vue.

import { isPoe2Data } from '@/assets/data'

export type CurrencyView = 'all' | 'chaos' | 'divine' | 'exalted'

export const CURRENCY_STEPS: ReadonlyArray<{ value: CurrencyView, label: string, what: string }> = [
  { value: 'all', label: 'All', what: 'every currency' },
  { value: 'chaos', label: 'Chaos', what: 'chaos' },
  { value: 'divine', label: 'Divine', what: 'divines' }
]

// PoE 2 pays in exalts first, then divines, and some in chaos (Guy's pick P2 A, 2026-12-01).
export const POE2_CURRENCY_STEPS: ReadonlyArray<{ value: CurrencyView, label: string, what: string }> = [
  { value: 'all', label: 'All', what: 'every currency' },
  { value: 'exalted', label: 'Exalted', what: 'exalts' },
  { value: 'divine', label: 'Divine', what: 'divines' },
  { value: 'chaos', label: 'Chaos', what: 'chaos' }
]

/** The chip's steps; a PoE 2 search for exalts or divines (`searched`) has no Chaos step, always empty. */
export function currencySteps (poe2 = isPoe2Data(), searched?: string | null) {
  if (!poe2) return CURRENCY_STEPS
  return searched === 'exalted_divine' ? POE2_CURRENCY_STEPS.filter(s => s.value !== 'chaos') : POE2_CURRENCY_STEPS
}

/** The chip's coins, in step order (trade currency ids). */
export function currencyCoins (poe2 = isPoe2Data(), searched?: string | null): CurrencyView[] {
  return currencySteps(poe2, searched).filter(s => s.value !== 'all').map(s => s.value)
}

/** "divines", "chaos", "exalts": listings priced in that currency. */
export function currencyWhat (view: CurrencyView, poe2 = isPoe2Data()): string {
  return currencySteps(poe2).find(s => s.value === view)?.what ?? view
}

/** Enough listings in the picked currency to stop loading pages. */
export const CURRENCY_ENOUGH = 10

/**
 * Whether the chip has a choice to offer: the search's price filter (filters.trade.currency)
 * must let more than one currency through. A search for one currency only has none. In PoE 2
 * "chaos_divine" is any currency (poe2-trade.ts), and "exalted_divine" lets two through.
 */
export function hasCurrencyChoice (searched: string | null | undefined, poe2 = isPoe2Data()): boolean {
  return searched == null || searched === 'chaos_divine' || (poe2 && searched === 'exalted_divine')
}

export function nextCurrencyView (now: CurrencyView, poe2 = isPoe2Data(), searched?: string | null): CurrencyView {
  const steps = currencySteps(poe2, searched)
  const at = steps.findIndex(step => step.value === now)
  return steps[(at + 1) % steps.length].value
}

export function inCurrency (listing: { priceCurrency: string }, view: CurrencyView): boolean {
  return view === 'all' || listing.priceCurrency === view
}

export function currencyTitle (view: CurrencyView, searched: string | null | undefined, poe2 = isPoe2Data()): string {
  const steps = currencySteps(poe2, searched)
  const step = steps.find(s => s.value === view) ?? steps[0]
  const now = view === 'all'
    ? (searched == null || (poe2 && searched === 'chaos_divine') ? 'Showing listings in every currency.'
        : searched === 'exalted_divine' ? 'Showing listings in exalts and divines.' : 'Showing listings in chaos and divines.')
    : `Showing only listings priced in ${step.what}.`
  return `${now} Click to change: ${steps.map(s => s.label).join(', ')}. Filters the listings already loaded, without a new search.`
}

/** How far the opening fetch goes looking for chaos listings behind divine ones. */
export const CHAOS_HUNT_LIMIT = 50
/** Above this many divines, nobody lists in chaos anyway: no hunt (a Mageblood stays at two pages). */
export const CHAOS_HUNT_MAX_DIV = 10

/**
 * The trade site sorts a mixed chaos and divine search by its own divine rate, which
 * lags the market: when it's far under poe.ninja's, divine listings sort ahead of
 * cheaper chaos ones (2 div before 337c with a divine at 410c), and the first pages may
 * hold no chaos listing at all. While that's so, the opening fetch loads further pages
 * of the same search until a chaos listing shows; the site sorts chaos listings among
 * themselves by amount, so the first one seen is the cheapest. (The other way round, a
 * site rate over the market's, hides cheaper divine listings; that's rare and not handled.)
 */
export function chaosMayHide (listings: ReadonlyArray<{ priceCurrency: string, priceAmount: number } | null | undefined>, searched: string | null | undefined): boolean {
  // PoE 2 prices in exalts and divines; few list in chaos, so a hunt for one
  // would only load pages.
  if (isPoe2Data() || !hasCurrencyChoice(searched)) return false
  let cheapestDiv = Infinity
  for (const l of listings) {
    if (l == null) continue
    if (l.priceCurrency === 'chaos') return false
    if (l.priceCurrency === 'divine') cheapestDiv = Math.min(cheapestDiv, l.priceAmount)
  }
  return cheapestDiv <= CHAOS_HUNT_MAX_DIV
}

/**
 * A listing's amount is struck through when its currency is one nobody pays in:
 * PoE 1's Exalted Orb asks (a 3.x leftover). In PoE 2 exalts are the everyday
 * currency, so nothing is struck.
 */
export function strikesAsk (currency: string | null | undefined): boolean {
  return currency === 'exalted' && !isPoe2Data()
}
