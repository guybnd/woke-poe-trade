// The Loot tab's rows, from the filter in use: every priced item as the
// filter lists it, held prices in, none of your edits (withEdits puts those
// on). One way in for all that shows or looks up a row, so none misses a list.
import { cardFacts, loadCardFacts } from './card-facts'
import { clusterPricesFor } from './cluster-ninja'
import { CURRENCY_TYPE, currencyItems } from './currency-weights'
import type { CurrencyItem } from './currency-weights'
import { gemLinesOf } from './gem-classes'
import { loadOwnTables, ownTables } from './own-lists'
import { withHold } from './step-hold'
import type { LootFilterStore } from './store'

// All of them unless told a list isn't needed: `gems` (poe.ninja's bands,
// thousands of rows), `cards` (set sizes and folds), `clusters` (poe.ninja's
// cluster jewels). `unpriced`: before prices are in as well, at the guesses.
export function lootRows (store: Pick<LootFilterStore, 'doc' | 'prices' | 'stepHold'>, { gems = true, cards = true, clusters = true, unpriced = false } = {}): CurrencyItem[] {
  const doc = store.doc.value
  const lookup = store.prices.lootLookup.value
  if (!doc || !(lookup || unpriced)) return []
  if (cards) loadCardFacts()
  loadOwnTables()
  const rules = { ...doc, blocks: doc.blocks.filter(b => b.type !== CURRENCY_TYPE) }
  const rows = currencyItems(rules, lookup ?? null, {}, cardFacts.value, gems ? gemLinesOf(store.prices.items.value) : null, ownTables.value, clusters ? clusterPricesFor(store.prices.currentLeague.value) : null)
  return withHold(rows, store.stepHold.value, store.prices.doubt)
}
