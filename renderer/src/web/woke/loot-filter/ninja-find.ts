// The loot filter's poe.ninja row for an item known by name, for the price
// review's doubt and week (price-review.ts), in the build and on the Prices
// tab alike: Prices.ts findRowByName (the plain row, else a variant not on a
// runic base), with the days the league has prices for, as every other
// window passes price-trust.ts.
import type { usePoeninja } from '@/web/background/Prices'
import { lastWokePrices } from '../market/hook'
import { feedDays } from '../market/parse'
import type { NinjaFind } from './price-review'

export function lootNinjaFind (ninja: Pick<ReturnType<typeof usePoeninja>, 'findRowByName' | 'findPriceByQuery'>): NinjaFind {
  // feedDays reads the Divine Orb's line: once per price load.
  let seen: unknown = {}
  let days: number | undefined
  return (ns, name, variant) => {
    try {
      const row = variant ? ninja.findPriceByQuery({ ns, name, variant }) : ninja.findRowByName(ns, name)
      if (!row) return null
      const chunks = lastWokePrices()?.chunks ?? null
      if (chunks !== seen) {
        seen = chunks
        days = chunks ? feedDays(chunks) : undefined
      }
      return { ...row, days }
    } catch { return null }
  }
}
