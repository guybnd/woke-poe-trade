// Your PoE 2 sales in Ctrl+Space (WOKEPOET-805), a provider (registry.ts):
// "sold" for today's and the week's totals, an item's name for when and for
// how much you sold it. The same answers as PoE 1's (lookups/sales.ts), from
// the sales Net worth keeps in PoE 2 (the PoE 2 trade site's history).
import { salesLookup } from '../lookups/sales'
import { saleCurrencyNames, saleUnit, salesReply } from '../../net-worth/sales-store'
import { lineOutDoc, outIdsOf } from '../../net-worth/line-out-store'
import { NET_WORTH_TYPE } from '../../net-worth/widget'
import type { Lookup } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

// Net worth's window loads the league's sales file at start; with the tool
// off (or the stash reader off), there's none and nothing is answered.
export function poe2SalesLookup (): Lookup {
  const reply = salesReply.value
  const out = outIdsOf(lineOutDoc.value, reply?.league, 'sale')
  const inner = salesLookup(reply?.sales ?? null, out, saleUnit, saleCurrencyNames)
  return (query, ctx) => {
    if (!ctx.tools.has(NET_WORTH_TYPE)) return []
    // Another league's file (the league just changed) isn't this one's.
    if (reply && ctx.league && reply.league !== ctx.league.name) return []
    return inner(query, ctx)
  }
}

export const provider: Poe2SearchProvider = {
  id: 'sales',
  order: 50,
  lookup: poe2SalesLookup
}
