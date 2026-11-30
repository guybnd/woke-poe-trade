// Trades in PoE 2: what a price is worth, from poe.ninja's PoE 2 prices
// (background/poe2-ninja.ts turns them into chaos). PoE 1 values offers from
// the market collector's snapshots, which PoE 2 doesn't keep.
import { usePoeninja } from '@/web/background/Prices'
import type { PriceLookup } from '../value'

// Read inside a computed, so values follow new prices.
export function poe2PriceLookup (): PriceLookup {
  const ninja = usePoeninja()
  return {
    // PoE 2's rows are all exchange items, with no variant.
    price: (name: string) => name === 'Chaos Orb' ? 1 : ninja.findPriceByQuery({ ns: 'ITEM', name, variant: undefined })?.chaos ?? null
  }
}

// poe.ninja's prices load and refresh only while something asks for them.
// The tool asks at start, so a trade done before any window opened is priced,
// and every 10 minutes after, so values don't go stale. Returns the stop.
const ASK_EVERY_MS = 10 * 60_000
export function keepPoe2Prices (): () => void {
  const ninja = usePoeninja()
  ninja.queuePricesFetch()
  const timer = setInterval(() => ninja.queuePricesFetch(), ASK_EVERY_MS)
  return () => clearInterval(timer)
}
