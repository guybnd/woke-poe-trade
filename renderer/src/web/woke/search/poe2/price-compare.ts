// PoE 2's "xp 92 t15", "dps 45-87 1.5", "divine orb history" and "a vs b" in
// Ctrl+Space (lookups/dps-xp.ts, lookups/price-compare.ts). A provider of registry.ts.
import { dpsLookup, xpLookup } from '../lookups/dps-xp'
import { compareLookup, priceHistoryLookup } from '../lookups/price-compare'
import { loadCompareData } from '../lookups/compare-data'
import type { Lookup } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

const xp = xpLookup('poe2')

function makeLookup (): Lookup {
  // Only a "vs" search fetches the unique data.
  return (query, ctx) => {
    const vs = / (?:vs\.?|versus) /i.test(query)
    const data = vs ? loadCompareData() : null
    return [
      ...dpsLookup(query, ctx),
      ...xp(query, ctx),
      ...priceHistoryLookup(query, ctx),
      ...vs ? compareLookup(n => data?.facts(n) ?? null, t => data?.name(t) ?? null)(query, ctx) : []
    ]
  }
}

export const provider: Poe2SearchProvider = { id: 'price-compare', order: 63, lookup: makeLookup }
