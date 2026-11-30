// The currencies the exchange view (TradeBulk.vue) shows offers in, one
// segment each. PoE 1: chaos and divines. PoE 2 pays in exalts first, then
// divines, then chaos (Guy's pick P2 A, 2026-12-01), and leads with exalts.
// Pure, no Vue.
import type { BulkMarket } from './bulk-insight'

export type BulkCurr = BulkMarket

/** The trade site's currency id for a side (exchange `have`). */
export const CURR_TAG: Record<BulkCurr, 'chaos' | 'divine' | 'exalted'> = { xchgChaos: 'chaos', xchgStable: 'divine', xchgExalt: 'exalted' }
/** A price text's unit ("12c", "3 div", "40 ex"). */
export const CURR_UNIT: Record<BulkCurr, 'c' | 'div' | 'ex'> = { xchgChaos: 'c', xchgStable: 'div', xchgExalt: 'ex' }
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
 * poe.ninja's place on a side's ladder: whole units for one item, or a round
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
