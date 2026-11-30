// Trades in PoE 2: what a price is worth, from poe.ninja's PoE 2 prices
// (background/poe2-ninja.ts turns them into chaos). PoE 1 values offers from
// the market collector's snapshots, which PoE 2 doesn't keep.
import { usePoeninja } from '@/web/background/Prices'
import type { PriceLookup } from '../value'

let askedAt = 0

// Read inside a computed, so values follow new prices.
export function poe2PriceLookup (): PriceLookup {
  const ninja = usePoeninja()
  // poe.ninja's prices load on demand: ask at most once a minute, and not
  // while the computed is being worked out.
  if (ninja.updatedAt.value == null && Date.now() - askedAt > 60_000) {
    askedAt = Date.now()
    setTimeout(ninja.queuePricesFetch, 0)
  }
  return {
    // PoE 2's rows are all exchange items, with no variant.
    price: (name: string) => name === 'Chaos Orb' ? 1 : ninja.findPriceByQuery({ ns: 'ITEM', name, variant: undefined })?.chaos ?? null
  }
}
