// The Alt+F card's By strictness grid: the item at each level, from that
// level's own NeverSink file (store.levelMatch). A new item, or the grid
// opened, reads at once; edits (a drag, a key, typing a rule) wait until they
// settle, so each one doesn't re-run seven filters.
import { onScopeDispose, shallowRef, watch } from 'vue'
import type { MatchResult } from '../match'
import type { ItemFacts2 } from './match'
import { LEVEL_NAMES } from './levels'
import type { Loot2Store } from './store'
import type { Poe2LootState } from './edits'

type Store = Pick<Loot2Store, 'doc' | 'editsKey' | 'leagueStart' | 'levelMatch'>

export const GRID_SETTLE_MS = 300

export function useLevelGrid2 (store: Store, state: () => Poe2LootState, facts: () => ItemFacts2, open: () => boolean, settleMs = GRID_SETTLE_MS) {
  // undefined: not read yet; null: couldn't read that level.
  const matches = shallowRef<Array<MatchResult | null | undefined>>([])
  let run = 0
  let timer: ReturnType<typeof setTimeout> | undefined
  async function read () {
    clearTimeout(timer)
    if (!open() || !store.doc.value || !state().ns.version) return
    const mine = ++run
    const f = facts()
    const got = await Promise.all(LEVEL_NAMES.map((_, l) => store.levelMatch(l, f)))
    if (mine === run) matches.value = got
  }
  watch(() => [open(), facts(), state().ns.version, state().ns.style, state().ns.level], () => {
    matches.value = []
    read().catch(() => {})
  }, { immediate: true })
  watch(() => [store.doc.value, store.editsKey.value, store.leagueStart.value], () => {
    clearTimeout(timer)
    // Nothing read yet (the filter just loaded): no edit to wait for.
    if (!matches.value.length) { read().catch(() => {}); return }
    timer = setTimeout(() => { read().catch(() => {}) }, settleMs)
  })
  onScopeDispose(() => clearTimeout(timer))
  return matches
}
