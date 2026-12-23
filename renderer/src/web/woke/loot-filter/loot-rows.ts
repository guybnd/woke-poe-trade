// The Loot tab's rows, from the filter in use: every priced item as the
// filter lists it, held prices in, none of your edits (withEdits puts those
// on). One way in for all that shows or looks up a row, so none misses a list.
import { ITEM_BY_REF } from '@/assets/data'
import { cardFacts, loadCardFacts } from './card-facts'
import { clusterPricesFor } from './cluster-ninja'
import { CURRENCY_TYPE } from './currency-settings'
import { currencyItems } from './priced-rows'
import type { CurrencyItem } from './loot-item'
import { gemLinesOf } from './gem-classes'
import { loadOwnTables, ownTables } from './own-lists'
import { withHold } from './step-hold'
import type { LootFilterStore } from './store'

// All of them unless told a list isn't needed: `gems` (poe.ninja's bands,
// thousands of rows), `cards` (set sizes and folds), `clusters` (poe.ninja's
// cluster jewels). `unpriced`: before prices are in as well, at the guesses.
// `keep`: for lookups in a row (Ctrl+Space asks for three items a key): the
// same list while nothing it's made from has changed. Never write to its rows.
let kept: { from: unknown[], rows: CurrencyItem[] } | null = null
export function lootRows (store: Pick<LootFilterStore, 'doc' | 'prices' | 'stepHold'>, { gems = true, cards = true, clusters = true, unpriced = false, keep = false } = {}): CurrencyItem[] {
  const doc = store.doc.value
  const lookup = store.prices.lootLookup.value
  if (!doc || !(lookup || unpriced)) return []
  if (cards) loadCardFacts()
  loadOwnTables()
  const gemRows = gems ? store.prices.items.value : null
  const clusterRows = clusters ? clusterPricesFor(store.prices.currentLeague.value) : null
  // ITEM_BY_REF: replaced when newer game data is taken in.
  const from = [doc, lookup, cardFacts.value, gemRows, ownTables.value, clusterRows, ITEM_BY_REF]
  let rows = keep && kept?.from.every((x, i) => x === from[i]) ? kept.rows : null
  if (!rows) {
    const rules = { ...doc, blocks: doc.blocks.filter(b => b.type !== CURRENCY_TYPE) }
    rows = currencyItems(rules, lookup ?? null, {}, cardFacts.value, gemRows ? gemLinesOf(gemRows) : null, ownTables.value, clusterRows)
    if (keep) kept = { from, rows }
  }
  return withHold(rows, store.stepHold.value, store.prices.doubt)
}
