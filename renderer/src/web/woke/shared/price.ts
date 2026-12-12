// One answer to "what is this item worth", for every window: which price row
// an item takes when several match, the unidentified price of rolled uniques,
// and one divine rate to show it with.
//
// Rows come from live poe.ninja (usePoeninja) or the Market module's saved
// snapshot (usePriceIndex): both are poe.ninja's rows, and both go through
// pickRow, so a list row and its tooltip agree.
import { computed } from 'vue'
import type { Ref } from 'vue'
import { usePoeninja } from '@/web/background/Prices'
import { useLeagues } from '@/web/background/Leagues'
import { formatChaos } from '../ui/format'
import { VARIABLE_ITEMS, useTradePrices } from './unid-prices'
import { pickRow, divineRate, withoutRunicBases } from './price-row'
import { rewardPrice } from './reward-price'
import type { RewardPrice } from './reward-price'
import { heldPrice } from './price-trust'
import { STACKED_DECK, cardChance, withDropRate } from './card-cap'
import type { Category } from './price-trust'
import { lastWokePrices } from '../market/hook'
import { feedDays } from '../market/parse'

// APT's lookup namespaces as price-trust categories.
function categoryOfNs (ns: string): Category {
  if (ns === 'DIVINATION_CARD') return 'cards'
  if (ns === 'UNIQUE' || ns === 'GEM') return 'gear'
  return 'other'
}

export { pickRow, divineRate }
export type { PriceRowLike } from './price-row'

// A rolled unique (Watcher's Eye, Forbidden Flame...): its price is the
// unidentified one, from a trade quote already on hand. Never searches: a
// search runs only on a click (the price check, Search, Boss runs).
export function useUnidPrice () {
  const trade = useTradePrices()
  const league = useLeagues().selectedId
  return (name: string): { chaos: number, listings: number, at?: number } | null => {
    if (!VARIABLE_ITEMS.has(name) || !league.value) return null
    return trade.get(league.value, name)
  }
}

// Price text for a window: chaos, or divines from one divine, with the
// divine rate the tooltip uses. `snapshot`: the window's saved prices, for
// their divine when live prices haven't loaded.
export function usePriceText (snapshot?: Ref<{ divine: number | null } | null | undefined>) {
  const ninja = usePoeninja()
  const divine = computed(() => divineRate(ninja.xchgRate.value, snapshot?.value?.divine))
  return {
    divine,
    fmt: (chaos: number) => formatChaos(chaos, divine.value)
  }
}

// An item's live poe.ninja row by name (`ns`: UNIQUE, GEM, DIVINATION_CARD,
// ITEM, CAPTURED_BEAST), picked as every window picks it, and a rolled
// unique's unidentified price when a quote is on hand.
export function usePrice () {
  const ninja = usePoeninja()
  const unidOf = useUnidPrice()
  function priceOf (name: string, opts: { ns: string, variant?: string }) {
    ninja.queuePricesFetch()
    const row = ninja.findPriceByQuery({ ns: opts.ns, name, variant: opts.variant || undefined }) ??
      (opts.variant ? null : pickRow(ninja.findPricesByName(opts.ns, name)))
    if (!row) return null
    // A price that looks fake (price-trust.ts) counts at the usual price, or
    // as none; `row` keeps poe.ninja's, for the tooltip's line about it.
    const loaded = lastWokePrices()
    let held = heldPrice(row.chaos, row.graph, loaded ? feedDays(loaded.chunks) : undefined, categoryOfNs(opts.ns))
    // A card priced far over what its drop rate allows (card-cap.ts).
    if (opts.ns === 'DIVINATION_CARD') {
      held = withDropRate(row.chaos, held, cardChance(name), ninja.findPriceByQuery({ ns: 'ITEM', name: STACKED_DECK, variant: undefined })?.chaos ?? null)
    }
    return { row, chaos: held ? held.chaos : row.chaos, held, unid: opts.ns === 'UNIQUE' ? unidOf(name) : null }
  }
  // A divination card's reward (reward-price.ts): a unique at a random roll, or
  // corrupted, is an estimate; anything else is priceOf's price.
  function rewardOf (name: string, ns: string, corrupted = false): RewardPrice | null {
    if (ns !== 'UNIQUE') {
      const p = priceOf(name, { ns })
      return p?.chaos != null && p.chaos > 0 ? { chaos: p.chaos } : null
    }
    // A rolled unique (Watcher's Eye) is priced unidentified, which a card's isn't.
    if (VARIABLE_ITEMS.has(name)) return null
    ninja.queuePricesFetch()
    const loaded = lastWokePrices()
    const days = loaded ? feedDays(loaded.chunks) : undefined
    // The plain row (findPricesByName only finds rows with a variant) and every variant.
    const plain = ninja.findPriceByQuery({ ns, name, variant: undefined })
    const rows: Array<{ variant?: string | null, chaos: number }> = []
    for (const r of [...(plain ? [plain] : []), ...withoutRunicBases(ninja.findPricesByName(ns, name))]) {
      // A price that looks fake counts at the usual price, or not at all (price-trust.ts).
      const held = heldPrice(r.chaos, r.graph, days, 'gear')
      const chaos = held ? held.chaos : r.chaos
      if (chaos != null) rows.push({ variant: r.variant, chaos })
    }
    return rewardPrice(rows, corrupted)
  }
  return { priceOf, rewardOf, unidOf, isVariable: (name: string) => VARIABLE_ITEMS.has(name), divine: computed(() => ninja.xchgRate.value ?? null) }
}
