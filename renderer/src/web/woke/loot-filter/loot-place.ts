// Which Loot tab section and row a step rule (tier s0-s5) holds an item in.
// One step rule covers many sections, so the price check's filter chip names
// it by the item's section ("Loot › Early league, Decent") and Go to rule
// opens the item's row, as Alt+F's card does. Loaded only when needed: it
// pulls in the whole Loot tab item list.
import { watch } from 'vue'
import { ALL_CATEGORIES } from './loot-sections'
import { CSTEP_NAMES, CURRENCY_TYPE } from './currency-settings'
import type { CurrencyItem } from './loot-item'
import { lootRows } from './loot-rows'
import { gemItemFor, itemFor, notItsRarity } from './loot-focus'
import { evalCondition } from './match'
import type { ItemFacts } from './item-facts'
import { ruleLabel } from './parse'
import type { FilterBlock } from './parse'
import { OWN_REST_TYPE, PLAIN_GEAR } from './own-base'
import type { LootFilterStore } from './store'

// The rows have prices, or `ms` passed: right after start a jump would find no
// row yet, and prices are a moment away. Where none come (a private league,
// offline) only the first jump waits.
const without = new WeakSet<object>()
export function pricesIn (store: Pick<LootFilterStore, 'prices'>, ms = 5000): Promise<void> {
  const lookup = store.prices.lootLookup
  if (lookup.value || without.has(lookup)) return Promise.resolve()
  return new Promise(resolve => {
    const done = () => { stop(); clearTimeout(timer); resolve() }
    const stop = watch(lookup, v => { if (v) done() })
    const timer = setTimeout(() => { without.add(lookup); done() }, ms)
  })
}

export interface LootPlace { cat: string, catName: string, name: string, label: string }

export function lootPlaceOf (store: LootFilterStore, facts: ItemFacts, block: FilterBlock): LootPlace | null {
  const step = block.type === CURRENCY_TYPE ? /^s([0-5])$/.exec(block.tier ?? '') : null
  // One of the filter's plain rules (Everything else): named as that, on the item's row.
  if (!step && (block.type !== OWN_REST_TYPE || PLAIN_GEAR.test(block.tier ?? ''))) return null
  const name = facts.baseType ?? facts.name
  const gem = / Gems$/.test(facts.itemClass ?? '') ? { level: facts.gemLevel ?? 1, quality: facts.quality ?? 0, corrupted: !!facts.corrupted } : null
  const all = lootRows(store, { gems: gem != null, keep: true })
  const it: CurrencyItem | null | undefined = gem
    ? gemItemFor(all, name, gem, block.conditions)
    : [itemFor(all, name, block.conditions)].find(i => i && !notItsRarity(i, facts.rarity)) ?? all
        .filter(i => !notItsRarity(i, facts.rarity) && (i.bts?.length === 0 ? i.cls === facts.itemClass : (i.bts ?? [i.bt ?? i.name]).includes(name)) && (i.conds ?? []).every(x => evalCondition(x, facts) !== false))
        .sort((a, b) => b.chaos - a.chaos)[0]
  if (!it) return null
  const catName = ALL_CATEGORIES.find(x => x.id === it.cat)?.name ?? 'Other'
  return { cat: it.cat, catName, name: it.name, label: step ? `Loot › ${catName}, ${CSTEP_NAMES[Number(step[1])]}` : ruleLabel(block.type, block.tier) }
}
