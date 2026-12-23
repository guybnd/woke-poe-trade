// The currencies the exchange view (TradeBulk.vue) shows offers in, one
// segment each. PoE 1: chaos and divines. PoE 2 pays in exalts first, then
// divines, then chaos (Guy's pick P2 A, 2026-12-01), and leads with exalts.
// Pure, no Vue.
import { median } from '../shared/numbers'

export type BulkCurr = 'xchgChaos' | 'xchgStable' | 'xchgExalt'

/** The trade site's currency id for a side (exchange `have`). */
export const CURR_TAG: Record<BulkCurr, 'chaos' | 'divine' | 'exalted'> = { xchgChaos: 'chaos', xchgStable: 'divine', xchgExalt: 'exalted' }
export const CURR_LABEL: Record<BulkCurr, string> = { xchgChaos: 'Chaos', xchgStable: 'Divine', xchgExalt: 'Exalted' }
/** "Offers asking …". */
export const CURR_WHAT: Record<BulkCurr, string> = { xchgChaos: 'chaos', xchgStable: 'divines', xchgExalt: 'exalts' }
/** The item each side's currency is (its own exchange has no side for it). */
const CURR_ITEM: Record<BulkCurr, string> = { xchgChaos: 'Chaos Orb', xchgStable: 'Divine Orb', xchgExalt: 'Exalted Orb' }

/** The segments, in the order they show. */
export function bulkSides (poe2: boolean): BulkCurr[] {
  return poe2 ? ['xchgExalt', 'xchgStable', 'xchgChaos'] : ['xchgChaos', 'xchgStable']
}

/** The side shown before the offers say which is cheaper. */
export function defaultBulkCurr (poe2: boolean): BulkCurr {
  return poe2 ? 'xchgExalt' : 'xchgChaos'
}

/**
 * The currencies the first search asks for, in trade ids: every side but the
 * item's own currency (a Divine Orb isn't bought with divines). PoE 1 asks
 * divines first, as it always has; the first one is never held back.
 */
export function bulkHave (itemName: string, poe2: boolean): string[] {
  const order: BulkCurr[] = poe2 ? ['xchgExalt', 'xchgStable', 'xchgChaos'] : ['xchgStable', 'xchgChaos']
  return order.filter(c => CURR_ITEM[c] !== itemName).map(c => CURR_TAG[c])
}

/**
 * poe.ninja's place in a side's list: whole units for one item, or a round
 * 10 or 20 (1 or 2 for divines) of the currency for that many items.
 * `each`: one item in the side's currency.
 */
export function ninjaRatio (each: number, curr: BulkCurr): { exchangeAmount: number, itemAmount: number } {
  if (curr === 'xchgStable') {
    if (each > 0.94) return { exchangeAmount: each, itemAmount: 1 }
    const price = each > 0.2 ? 2 : 1
    return { exchangeAmount: price, itemAmount: price / each }
  }
  if (each > 4) return { exchangeAmount: each, itemAmount: 1 }
  const price = each > 1 ? 20 : 10
  return { exchangeAmount: price, itemAmount: price / each }
}

export interface BulkOffer {
  exchangeAmount: number
  itemAmount: number
  stock: number
  accountName: string
  isMine: boolean
}

const eachOf = (o: Pick<BulkOffer, 'exchangeAmount' | 'itemAmount'>) => o.exchangeAmount / o.itemAmount

/** An offer that can fill at least one of its lots, from someone else. */
export function buyable (o: BulkOffer): boolean {
  return !o.isMine && o.itemAmount > 0 && o.exchangeAmount > 0 && o.stock >= o.itemAmount
}

/** Offers by the price of one item, cheapest first. */
export function cheapestFirst<T extends BulkOffer> (offers: readonly T[]): T[] {
  return offers.filter(o => o.itemAmount > 0).sort((a, b) => eachOf(a) - eachOf(b))
}

/** A readable per-item amount: bulk prices are often well under one. */
export function bulkAmount (value: number): string {
  if (value >= 100) return String(Math.round(value))
  if (value >= 10) return String(Number(value.toFixed(1)))
  return String(Number(value.toPrecision(2)))
}

/** Asks this many times poe.ninja's price are stray notes nobody fills ("1 div per chaos"). */
const JUNK_OVER_NINJA = 20

/**
 * Offers without the junk asks (Guy's pick Z, WOKEPOET-768): a currency tab's
 * leftover note asks 1 div for one chaos, and a few of those outvote the real
 * market. Without a poe.ninja price nothing is dropped.
 */
export function dropJunkAsks<T extends Pick<BulkOffer, 'exchangeAmount' | 'itemAmount'>> (listed: readonly T[], ninjaEach: number | null | undefined): readonly T[] {
  if (!ninjaEach || !(ninjaEach > 0)) return listed
  return listed.filter(o => !(o.itemAmount > 0 && eachOf(o) > ninjaEach * JUNK_OVER_NINJA))
}

export interface BulkSideOffers {
  curr: BulkCurr
  /** null: this side isn't loaded. */
  offers: readonly BulkOffer[] | null
  /** Offers the trade site counts, or null when this side isn't loaded. */
  total: number | null
  /** One of this side's currency in chaos (unknown: null). */
  inChaos: number | null | undefined
}

/** Prices compared per side: enough that one odd offer doesn't decide it. */
const COMPARED = 6
/** Up to this many offers under half the ones after them are bait, not the price. */
const MAX_BAIT = 2
const BAIT_UNDER = 0.5
/** Fewer sellers than this only win when they're this many times cheaper. */
const FEW_SELLERS = 3
const FAR_CHEAPER = 3

/** What a side's sellers ask for one item, each seller's best offer once: from those who hold `need`, when enough do. */
function sidePrice (offers: readonly BulkOffer[], need: number): { sellers: number, each: number } | null {
  const real = offers.filter(buyable)
  const holding = real.filter(o => o.stock >= need)
  const best = new Map<string, number>()
  for (const o of new Set(holding.map(o => o.accountName)).size >= FEW_SELLERS ? holding : real) {
    best.set(o.accountName, Math.min(best.get(o.accountName) ?? Infinity, eachOf(o)))
  }
  if (!best.size) return null
  const asks = [...best.values()].sort((a, b) => a - b)
  let from = 0
  while (from < Math.min(MAX_BAIT, Math.floor(asks.length / 3)) &&
    asks[from] < median(asks.slice(from + 1, from + 1 + COMPARED)) * BAIT_UNDER) from++
  return { sellers: best.size, each: median(asks.slice(from, from + COMPARED)) }
}

/**
 * Which currency's offers to show first: the cheaper, compared in chaos.
 * Sellers asking divines often want "1 div" for items worth a few chaos, so the
 * side with more offers isn't the price (WOKEPOET-487). Without a rate, or
 * without offers, the side with more offers. Ties go to the side listed first.
 * `need`: how many you hold, so sellers with a handful don't set the price of a stack.
 */
export function cheapestSide (sides: readonly BulkSideOffers[], need = 1): BulkCurr {
  const priced = sides.flatMap(s => {
    const price = sidePrice(s.offers ?? [], need)
    return price ? [{ curr: s.curr, sellers: price.sellers, chaos: s.inChaos ? price.each * s.inChaos : null }] : []
  })
  if (priced.length === 1) return priced[0].curr
  if (!priced.length || priced.some(p => p.chaos == null)) {
    return sides.reduce((a, b) => (b.total ?? -1) > (a.total ?? -1) ? b : a).curr
  }
  const least = (list: typeof priced) => list.reduce((a, b) => b.chaos! < a.chaos! ? b : a)
  const cheapest = least(priced)
  if (cheapest.sellers >= FEW_SELLERS) return cheapest.curr
  const busy = priced.filter(p => p.sellers >= FEW_SELLERS && p.chaos! < cheapest.chaos! * FAR_CHEAPER)
  return (busy.length ? least(busy) : cheapest).curr
}
