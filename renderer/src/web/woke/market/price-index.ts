// Latest collected prices for the selected league, for modules that need to
// value items (farming profit, etc.). Requires the market collector.
import { computed, shallowRef, watch } from 'vue'
import { createGlobalState } from '@vueuse/core'
import { useLeagues } from '@/web/background/Leagues'
import { AppConfig } from '@/web/Config'
import { isModuleOn } from '../modules'
import { useCollectorState, useMarketCollector } from './collector'
import { latestSnapshots } from './db'
import { itemKey } from './types'
import { countedPrices } from './parse'
import type { PriceItem, Snapshot } from './types'
import { isPoe2Data } from '@/assets/data'

const usePriceIndexState = createGlobalState(() => {
  const collector = useCollectorState()
  const leagues = useLeagues()
  const raw = shallowRef<Snapshot | null>(null)

  let seq = 0
  watch([leagues.selectedId, collector.revision], async ([league]) => {
    const mine = ++seq
    // woke: saved snapshots are PoE 1's, by league name alone (PoE 2 has a Standard too).
    if (!league || isPoe2Data()) { raw.value = null; return }
    let snap: Snapshot | null = null
    try {
      snap = (await latestSnapshots(league, 1))[0] ?? null
    } catch {}
    // A league switch while reading: keep only the newest answer.
    if (mine === seq) raw.value = snap
  }, { immediate: true })

  // Every window reads prices through here: one poe.ninja marked as fake
  // (market/parse.ts held) counts at its usual price, or not at all when it
  // has none, so a fake can't price a loot filter tier, a map's cards, a boss
  // run or a farming session. held.ninja keeps poe.ninja's number for a hover.
  const snapshot = computed<Snapshot | null>(() => {
    const snap = raw.value
    if (!snap || !snap.items.some(i => i.held)) return snap
    return { ...snap, items: countedPrices(snap.items) }
  })

  const byKey = computed(() => new Map((snapshot.value?.items ?? []).map(i => [itemKey(i), i])))

  function price (item: { type: string, name: string, variant: string }): number | null {
    return byKey.value.get(itemKey(item))?.chaos ?? null
  }

  // `only` limits the results to some items, such as the currency-type
  // items a map can cost.
  function search (query: string, limit = 8, only?: (item: PriceItem) => boolean): PriceItem[] {
    const q = query.trim().toLowerCase()
    if (q.length < 2 || !snapshot.value) return []
    const starts: PriceItem[] = []
    const contains: PriceItem[] = []
    for (const item of snapshot.value.items) {
      if (only && !only(item)) continue
      const name = item.name.toLowerCase()
      if (name.startsWith(q)) starts.push(item)
      else if (name.includes(q)) contains.push(item)
      if (starts.length >= limit) break
    }
    return [...starts, ...contains].slice(0, limit)
  }

  // `raw`: poe.ninja's prices as they are, fakes marked (Search shows those).
  return { snapshot, raw, price, search }
})

// The search boxes touch nothing until one is first opened, so an unused box
// costs nothing at startup. From then on prices keep being saved, unless the
// Market module is off: then there are no prices to show at all.
const searchStarted = shallowRef(false)
let heldForSearch = false
export function holdPricesForSearch (): void {
  searchStarted.value = true
  if (heldForSearch || !isModuleOn(AppConfig(), 'market')) return
  heldForSearch = true
  useMarketCollector()
}
export function useSearchSnapshot () {
  return computed(() => searchStarted.value && isModuleOn(AppConfig(), 'market')
    ? usePriceIndexState().raw.value
    : null)
}

// Holds the collector (saving only, no polling) while the caller is mounted.
export function usePriceIndex () {
  useMarketCollector()
  return usePriceIndexState()
}
