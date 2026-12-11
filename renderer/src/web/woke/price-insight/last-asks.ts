// The price check's loaded listings as asks: other sellers' prices in chaos
// each, cheapest first. Net worth's Listed bar (ListedPriceBar.vue) suggests
// a price from them, with no search of its own.
import { exaltRateRaw } from '../ui/small-unit'
import { shallowRef } from 'vue'

export interface LastAsks {
  // Chaos each, cheapest first; your own listings left out.
  chaos: number[]
  divine: number | null
  // The checked item they're for (the listings can outlive it until the next search).
  for: unknown
  // Your own listings among the loaded ones.
  mine: number
  // The search's count of listings (yours too), and whether all of them loaded.
  total: number | null
  all: boolean
  // Listings loaded so far (none yet: the search's count alone).
  loaded: number
  // The cheapest other ask as its seller listed it (amount, currency, stack):
  // a suggestion copies it, with no rate in between.
  cheapest: { amount: number, currency: string, stack: number } | null
}

export const lastAsks = shallowRef<LastAsks | null>(null)

export interface AskListing { id?: string, priceAmount: number, priceCurrency: string, stackSize?: number, isMine: boolean }

// Asks the price check's verdict set aside as not a real price: bait from a
// price fixer, a wall or dump, a ghost listing. A suggestion never undercuts
// them (Guy, 2026-12-02: a 15c bait under 15 div asks gave "Set 14c").
const NOT_REAL = new Set(['fixer', 'underbuy', 'wall', 'dump', 'stale'])

// `exalt`: PoE 2's Exalted Orb in chaos (small-unit.ts), so asks in exalts count (PoE 1: none).
export function asksOf (list: readonly AskListing[], divine: number | null, item: unknown, total: number | null = null, all = false, loaded = list.length, dropped?: ReadonlyMap<string, string>, exalt = exaltRateRaw.value): LastAsks {
  // Chaos per unit of each currency an ask can be valued in.
  const rate = new Map([['chaos', 1], ['divine', divine], ['exalted', exalt]])
  const chaos: number[] = []
  let mine = 0
  let cheapest: LastAsks['cheapest'] = null
  let cheapestEach = Infinity
  for (const r of list) {
    if (r.isMine) mine++
    if (r.isMine || !(r.priceAmount > 0)) continue
    const why = r.id != null ? dropped?.get(r.id) : undefined
    if (why && NOT_REAL.has(why)) continue
    const k = rate.get(r.priceCurrency)
    const c = k ? r.priceAmount * k : null
    if (c == null) continue
    const stack = Math.max(1, r.stackSize ?? 1)
    chaos.push(c / stack)
    if (c / stack < cheapestEach) { cheapestEach = c / stack; cheapest = { amount: r.priceAmount, currency: r.priceCurrency, stack } }
  }
  return { chaos: chaos.sort((a, b) => a - b), divine, for: item, mine, total, all, loaded, cheapest }
}
