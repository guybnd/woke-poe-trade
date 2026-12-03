// A verdict for bulk goods on the exchange: what sellers with enough stock ask
// per item. Pure functions, no Vue or IO.

import type { Confidence } from './insight'
import { median } from '../shared/numbers'

export interface BulkListing {
  exchangeAmount: number
  itemAmount: number
  stock: number
  accountName: string
  isMine: boolean
}

export interface BulkInsight {
  /** Price per item, in the listings' own currency. */
  low: number
  fair: number
  high: number
  /** Where the market really starts, past offers far under the rest. */
  floor: number
  confidence: Confidence
  /** Offers left out because the seller holds fewer than the amount asked about. */
  lowStock: number
  /** Too few sellers hold that amount, so smaller offers count after all. */
  fewWithStock: boolean
  sellers: number
  /** What sellers ask, each seller's best offer once: the range without the priciest tenth, and the price most ask. */
  spread: BulkSpread
}

export interface BulkSpread {
  low: number
  high: number
  /** The price the most sellers ask, rounded as shown; null under 4 sellers or when no price repeats. */
  most: number | null
}

const WINDOW = 6
const MIN_WITH_STOCK = 3
const FAR_UNDER = 0.5
const MAX_BELOW_FLOOR = 2

export function buildBulkInsight (listings: readonly BulkListing[], need: number): BulkInsight | null {
  // An offer whose stock can't fill one trade isn't really for sale.
  const real = listings.filter(l => !l.isMine && l.itemAmount > 0 && l.exchangeAmount > 0 && l.stock >= l.itemAmount)
  const withStock = real.filter(l => l.stock >= need)
  const fewWithStock = new Set(withStock.map(l => l.accountName)).size < MIN_WITH_STOCK
  const used = fewWithStock ? real : withStock
  if (!used.length) return null

  // Each seller's best offer: more rows from one seller add no opinion.
  const best = new Map<string, number>()
  for (const l of used) {
    const unit = l.exchangeAmount / l.itemAmount
    const known = best.get(l.accountName)
    if (known == null || unit < known) best.set(l.accountName, unit)
  }
  const units = Array.from(best.values()).sort((a, b) => a - b)

  let floorIdx = 0
  const maxBelow = Math.min(MAX_BELOW_FLOOR, Math.floor(units.length / 3))
  while (floorIdx < maxBelow) {
    if (units[floorIdx] >= median(units.slice(floorIdx + 1, floorIdx + 1 + WINDOW)) * FAR_UNDER) break
    floorIdx++
  }

  const window = units.slice(floorIdx, floorIdx + WINDOW)
  const low = units[0]
  const floor = window[0]
  const high = window[window.length - 1]
  const spread = high / floor

  let confidence: Confidence
  if (units.length >= 5 && spread <= 1.5) confidence = 'high'
  else if (units.length >= 3 && spread <= 3) confidence = 'medium'
  else confidence = 'low'

  return {
    low,
    fair: median(window),
    high,
    floor,
    confidence,
    lowStock: fewWithStock ? 0 : real.length - withStock.length,
    fewWithStock,
    sellers: units.length,
    spread: bulkSpread(units)
  }
}

const SPREAD_MIN_SELLERS = 4
// The priciest tenth is left out of the range: one silly ask would swamp it.
const SPREAD_TOP_CUT = 0.9

/** Sellers' prices (one each, cheapest first) as a range and the price most ask. */
export function bulkSpread (units: readonly number[]): BulkSpread {
  const n = units.length
  const low = units[0]
  const high = units[Math.max(0, Math.ceil(n * SPREAD_TOP_CUT) - 1)]
  let most: number | null = null
  if (n >= SPREAD_MIN_SELLERS) {
    // Counted as shown, so 9.96 and 10 are one price.
    const counts = new Map<string, { value: number, count: number }>()
    for (const u of units) {
      const k = bulkAmount(u)
      const c = counts.get(k)
      if (c) c.count++
      else counts.set(k, { value: u, count: 1 })
    }
    let best: { value: number, count: number } | null = null
    for (const c of counts.values()) if (!best || c.count > best.count) best = c
    if (best && best.count >= 2) most = best.value
  }
  return { low, high, most }
}

/** "Sellers ask 1 to 15c, most ask 10c". null with one seller. `fmt` writes an amount with its unit. */
export function spreadText (s: BulkSpread, sellers: number, fmt: (v: number) => string): string | null {
  if (sellers < 2) return null
  if (bulkAmount(s.low) === bulkAmount(s.high)) return `Sellers ask ${fmt(s.low)}`
  const range = `Sellers ask ${fmt(s.low).replace(/[^\d.,]+$/, '')} to ${fmt(s.high)}`
  return s.most != null ? `${range}, most ask ${fmt(s.most)}` : range
}

/** A readable per-item amount: bulk prices are often well under one. */
export function bulkAmount (value: number): string {
  if (value >= 100) return String(Math.round(value))
  if (value >= 10) return String(Number(value.toFixed(1)))
  return String(Number(value.toPrecision(2)))
}

// xchgExalt: PoE 2's Exalted Orb offers (Guy's pick P2 A, 2026-12-01).
export type BulkMarket = 'xchgChaos' | 'xchgStable' | 'xchgExalt'

export interface BulkMarketSide {
  insight: BulkInsight | null
  /** Offers the trade site counts, or null when this side isn't loaded. */
  total: number | null
}

/** Fewer sellers than this is too thin to beat a busier market on price alone. */
const MIN_MARKET_SELLERS = 3
/** Past this price gap, the cheaper side wins however thin. */
const MAX_THIN_GAP = 3

/**
 * Which currency's offers to lead with: the cheaper one, compared in chaos.
 * Sellers on the divine side often ask "1 div" for items worth a few chaos, so
 * the side with more offers isn't the price (WOKEPOET-487). A side with only a
 * seller or two loses to a busier one when the prices are within 3×. Without a divine rate, or without offers
 * on either side, the side with more offers wins, as before.
 */
export function pickBulkMarket (chaos: BulkMarketSide, stable: BulkMarketSide, divineInChaos: number | null | undefined): BulkMarket {
  return pickCheapestMarket([
    { market: 'xchgChaos', ...chaos, inChaos: 1 },
    { market: 'xchgStable', ...stable, inChaos: divineInChaos }
  ])
}

export interface PricedMarketSide extends BulkMarketSide {
  market: BulkMarket
  /** One of this side's currency in chaos (unknown: null). */
  inChaos: number | null | undefined
}

/**
 * pickBulkMarket for any number of sides (PoE 2: exalts, divines and chaos).
 * Ties go to the side listed first.
 */
export function pickCheapestMarket (sides: readonly PricedMarketSide[]): BulkMarket {
  const byCount = (): BulkMarket => {
    let best: PricedMarketSide | null = null
    for (const s of sides) if (s.total != null && (best == null || s.total > best.total!)) best = s
    return (best ?? sides[0]).market
  }
  const priced = sides.filter(s => s.insight)
  if (priced.length === 1) return priced[0].market
  if (!priced.length || priced.some(s => !s.inChaos)) return byCount()
  const fair = (s: PricedMarketSide) => s.insight!.fair * s.inChaos!
  const thin = (s: PricedMarketSide) => s.insight!.sellers < MIN_MARKET_SELLERS
  let cheapest = priced[0]
  for (const s of priced) if (fair(s) < fair(cheapest)) cheapest = s
  // A thin side only loses when the prices are close: a few sellers far
  // under the rest still are the price.
  if (!thin(cheapest)) return cheapest.market
  let busy: PricedMarketSide | null = null
  for (const s of priced) {
    if (thin(s) || fair(s) / fair(cheapest) >= MAX_THIN_GAP) continue
    if (busy == null || fair(s) < fair(busy)) busy = s
  }
  return (busy ?? cheapest).market
}

export interface BulkSideState {
  /** The side's offers are in, from the first search or its own. */
  loaded: boolean
  failed: boolean
  /** The side's own search is running (it only starts from a click). */
  loading: boolean
}

/**
 * Whether the offers table and verdict wait for this side, showing placeholders.
 * Only while its search runs: a side the first search held back loads on a click,
 * never by itself, so waiting for it otherwise would wait forever.
 */
export function bulkSideWaiting (side: BulkSideState): boolean {
  return !side.loaded && !side.failed && side.loading
}

/** Asks this many times poe.ninja's price are stray notes nobody fills ("1 div per chaos"). */
export const JUNK_OVER_NINJA = 20

/**
 * Offers without the junk asks (Guy's pick Z, WOKEPOET-768): a currency tab's
 * leftover note asks 1 div for one chaos, and a few of those outvote the real
 * market. Without a poe.ninja price nothing is dropped.
 */
export function dropJunkAsks<T extends { exchangeAmount: number, itemAmount: number }> (listed: readonly T[], ninjaEach: number | null | undefined): { kept: readonly T[], dropped: number } {
  if (!ninjaEach || !(ninjaEach > 0)) return { kept: listed, dropped: 0 }
  const cap = ninjaEach * JUNK_OVER_NINJA
  const kept = listed.filter(l => !(l.itemAmount > 0 && l.exchangeAmount / l.itemAmount > cap))
  return { kept: kept.length === listed.length ? listed : kept, dropped: listed.length - kept.length }
}
