// The Loot tab's rows and the filter file they stand for, built from the same
// frozen prices, for tests that hold one against the other. Both games: PoE 1
// on our own skeleton or the reference filter's text, PoE 2 on its own.
import { computed, reactive, ref, shallowRef } from 'vue'
import { composeFilter } from '@/web/woke/loot-filter/compose'
import type { ComposeInput } from '@/web/woke/loot-filter/compose'
import { DEFAULT_BUILD_RULES } from '@/web/woke/loot-filter/build-rules'
import { defaultPresets, normalizePresets } from '@/web/woke/loot-filter/presets'
import { loadOwnTables, ownTables } from '@/web/woke/loot-filter/own-lists'
import type { OwnTables } from '@/web/woke/loot-filter/own-lists'
import { cardFacts, loadCardFacts } from '@/web/woke/loot-filter/card-facts'
import { loadBaseRanks } from '@/web/woke/loot-filter/base-ranks'
import { gemLinesOf } from '@/web/woke/loot-filter/gem-classes'
import { clusterPrices } from '@/web/woke/loot-filter/cluster-ninja'
import { readClusterLines } from '@/web/woke/loot-filter/cluster-prices'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import type { CurrencySettings, ItemEdit } from '@/web/woke/loot-filter/currency-settings'
import type { StepHold } from '@/web/woke/loot-filter/step-hold'
import type { LootFilterStore } from '@/web/woke/loot-filter/store'
import type { LootFilterWidget } from '@/web/woke/loot-filter/widget'
import { loadGameData } from './game-data'
import { neverSink } from './neversink'
import { fixedPrices } from './drop-corpus'
import { useFilterPrices } from './fixed-prices-mock'
import { NAMES, lootPrices2, poe2, setupPoe2Filter, teardownPoe2Filter } from './poe2/poe2-filter'
import { keepGameNames } from '@/web/woke/loot-filter/poe2/filter-names'

export const BASES = ['poe1', 'poe1-ref', 'poe2'] as const
export type Base = typeof BASES[number]
export const LEVEL_TEXT = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT'] as const

// The app loads PoE 1's lists once: kept here, so a second base gets them too.
let lists1: OwnTables | null = null
export async function setupRows (base: Base) {
  if (base === 'poe2') {
    await setupPoe2Filter()
    ownTables.value = poe2.own
    return
  }
  await loadGameData()
  lootGame.value = 'poe1'
  await Promise.all([loadOwnTables(), loadCardFacts(), loadBaseRanks()])
  lists1 ??= ownTables.value
  ownTables.value = lists1
  const p = fixedPrices()
  clusterPrices.value = { league: p.league, ts: Date.now() + 365 * 24 * 3600e3, prices: readClusterLines(p.clusters) }
}
export function teardownRows (base: Base) {
  if (base === 'poe2') teardownPoe2Filter()
  ownTables.value = null
  clusterPrices.value = null
}

export interface RowsCase { level?: number, items?: Record<string, ItemEdit>, tweak?: (c: CurrencySettings) => void, hold?: StepHold | null }

// The filter as the store composes it, and a store and settings the Loot
// tab's pages can read it from.
export function rowsCase (base: Base, { level = 3, items = {}, tweak, hold }: RowsCase = {}) {
  const two = base === 'poe2'
  const presets = defaultPresets()
  presets.currency.on = true
  presets.weights.on = true
  presets.currency.items = items
  tweak?.(presets.currency)
  const p1 = two ? null : useFilterPrices(() => 'max')
  const p2 = two ? lootPrices2() : null
  const league = two ? 'Test' : p1!.currentLeague.value
  const input = {
    presets: normalizePresets(presets),
    rules: [],
    edits: [],
    buildRules: { ...DEFAULT_BUILD_RULES },
    build: null,
    moves: [],
    safetyNet: { on: true, minChaos: 20 },
    prices: two ? { lookup: p2!.lookup, loot: p2!.loot, safety: null, breakdown: null } : { lookup: p1!.lookup.value, loot: p1!.lootLookup.value, safety: p1!.safety.value, breakdown: null, pricedTypes: p1!.pricedTypes.value },
    dustList: null,
    heldBack: () => false,
    stackHeld: () => false,
    own: two ? poe2.own : ownTables.value,
    cards: cardFacts.value,
    gems: two ? null : gemLinesOf(p1!.items.value),
    clusterPrices: two ? null : clusterPrices.value!.prices,
    ownBase: base !== 'poe1-ref',
    ...(hold !== undefined ? { stepHold: { hold, league, now: 1_800_000_000_000, review: false } } : {}),
    ...(two ? { game: 'poe2', gameNames: (d: Parameters<typeof keepGameNames>[0]) => keepGameNames(d, NAMES) } : {})
  } as unknown as ComposeInput
  const out = composeFilter(base === 'poe1-ref' ? neverSink(LEVEL_TEXT[level]) : `#TYPE: ${LEVEL_TEXT[level]}`, input)
  const config = reactive({ presets: input.presets, safetyNet: input.safetyNet }) as unknown as LootFilterWidget
  const store = {
    doc: shallowRef(out.doc),
    prices: { lootLookup: shallowRef(two ? p2!.loot : p1!.lootLookup.value), items: shallowRef(two ? [] : p1!.items.value), currentLeague: ref(league), doubt: () => false, breakdown: shallowRef(null) },
    stepHold: shallowRef(out.stepHold ?? null),
    liveCurrency: computed(() => config.presets.currency)
  } as unknown as LootFilterStore
  return { out, store, config }
}
