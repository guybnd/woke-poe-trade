// The prices Ctrl+Space has right now, in either game, and what it says about
// them: how old, still loading, or none.
import { computed, shallowRef } from 'vue'
import { isPoe2Data } from '@/assets/data'
import { useLeagues } from '@/web/background/Leagues'
import { usePoeninja } from '@/web/background/Prices'
import { useSearchSnapshot } from '../market/price-index'
import type { CorruptedFilter } from '../market/types'
import { usePriceText } from '../shared/price'
import { NO_PRICE, agoPhrase, formatChaos, freshness } from '../ui/format'
import { NO_LEAGUE_PRICES, PRICES_LOADING, loadedSnapshot, namesInPriceList, poe2ItemSub, poe2Prices } from './game-snapshot'

export function useSearchPrices () {
  const leagues = useLeagues()
  const ninja = usePoeninja()
  const saved = useSearchSnapshot()
  // woke: PoE 2's prices are the ones loaded this session (game-snapshot.ts):
  // the saved snapshots are PoE 1's. Reads updatedAt to follow each load.
  const snapshot = computed(() => isPoe2Data() ? (ninja.updatedAt.value != null ? loadedSnapshot(undefined, leagues.selectedId.value) : null) : saved.value)
  const items = computed(() => snapshot.value?.items ?? [])
  // The tooltip's divine rate, else the saved prices'.
  const { divine } = usePriceText(snapshot)
  // woke: PoE 2 on a new league's first days has only stand-ins (no snapshot).
  const poe2State = computed(() => poe2Prices(snapshot.value != null, ninja.updatedAt.value != null))
  const standIns = () => isPoe2Data() && poe2State.value === 'stand-ins'
  const none = computed(() => isPoe2Data() ? (standIns() ? NO_LEAGUE_PRICES : PRICES_LOADING) : 'No saved prices yet')

  // An item row with no price row: in PoE 2 (its item cards still loading, or
  // failed) its loaded price, a stand-in marked as an estimate.
  function itemSub (info: { namespace: string, refName: string }): string {
    if (!isPoe2Data()) return snapshot.value ? NO_PRICE : none.value
    const row = ninja.findPriceByQuery({ ns: info.namespace, name: info.refName, variant: undefined })
    return poe2ItemSub(row, poe2State.value, c => formatChaos(c, divine.value))
  }

  // The footer's dot (Guy's pick B, Ctrl+Space polish 19 Dec): pulsing while
  // prices load, dim while fresh or aging, amber once 2 h old or when PoE 2's
  // new league has only stand-ins. `none`: no saved prices and none loading.
  const state = computed<'loading' | 'fresh' | 'aging' | 'stale' | 'stand-ins' | 'none'>(() => {
    const snap = snapshot.value
    if (snap) return freshness(snap.ts)
    if (standIns()) return 'stand-ins'
    return ninja.updatedAt.value == null ? 'loading' : 'none'
  })
  const note = computed(() => {
    const snap = snapshot.value
    if (!snap) return state.value === 'loading' ? PRICES_LOADING : none.value
    return `poe.ninja · ${snap.league} · ${agoPhrase(snap.ts)}`
  })
  const title = computed(() => {
    const snap = snapshot.value
    if (!snap) return state.value === 'loading' ? 'Loading poe.ninja prices' : none.value
    const at = new Date(snap.ts).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short', hourCycle: 'h23' })
    return `poe.ninja prices for ${snap.league}, from ${at}${state.value === 'stale' ? '. Over 2 hours old.' : ''}`
  })

  return {
    snapshot,
    items,
    divine,
    // The palette's corrupted gems filter.
    corrupted: shallowRef<CorruptedFilter>('any'),
    // Names with any price at all, whatever the filter or the list's limit.
    names: computed(() => namesInPriceList(items.value, isPoe2Data())),
    // Unique names with any poe.ninja row, whatever the filter.
    uniqueNames: computed(() => new Set(items.value.filter(i => /^Unique/.test(i.type)).map(i => i.name))),
    itemSub,
    standIns,
    // What it says without prices.
    none,
    state,
    note,
    title
  }
}
export type SearchPrices = ReturnType<typeof useSearchPrices>
