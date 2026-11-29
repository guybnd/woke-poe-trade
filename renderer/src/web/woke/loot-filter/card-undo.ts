// An Alt+F card's own Undo and Redo: they take back only what was changed
// while the card is open for this item, never older steps of the editor's
// list (Guy 2026-11-29: switching Show it away and back left an Undo that
// stepped through the day before's rare weights). Each change is kept as the
// settings from before it, so Undo puts back exactly that, whether the change
// made a new step or itself undid or redid an older one.
import { computed, onScopeDispose, shallowRef, watch } from 'vue'
import type { LootFilterStore } from './store'
import type { Settings } from './timeline'

interface Mark { before: Settings, after: Settings, label: string }

// Key order doesn't count: an item's own edit taken out and put back moves to
// the end of its list, and it's still the same settings.
const sorted = (_k: string, v: unknown) => v && typeof v === 'object' && !Array.isArray(v)
  ? Object.fromEntries(Object.entries(v).sort(([a], [b]) => a < b ? -1 : a > b ? 1 : 0))
  : v
const same = (a: unknown, b: unknown) => JSON.stringify(a, sorted) === JSON.stringify(b, sorted)

export function useCardUndo (store: LootFilterStore, item: () => unknown) {
  const done = shallowRef<Mark[]>([])
  const undone = shallowRef<Mark[]>([])
  let seen: Settings | null = null
  // Set while the card puts settings back, so that isn't a change of its own.
  let restoring = false

  function start () {
    // A change made just before the card opened becomes its step first.
    store.settleSteps()
    seen = store.settingsNow()
    done.value = []
    undone.value = []
  }
  start()
  watch(item, start)

  const stop = watch(() => store.timeline.value, () => {
    if (restoring || !seen) return
    const now = store.settingsNow()
    if (same(now, seen)) return
    // Back to how it was before an earlier change: those changes cancel out,
    // so switching Show it away and back leaves nothing to undo.
    const back = done.value.findIndex(m => same(m.before, now))
    done.value = back >= 0 ? done.value.slice(0, back) : [...done.value, { before: seen, after: now, label: store.describeChange(seen, now) }]
    undone.value = []
    seen = now
  })
  onScopeDispose(stop)

  function move (from: typeof done, to: typeof done, back: boolean) {
    store.settleSteps()
    const m = from.value.at(-1)
    if (!m) return
    from.value = from.value.slice(0, -1)
    to.value = [...to.value, m]
    restoring = true
    try { store.restoreSettings(back ? m.before : m.after) } finally { restoring = false }
    seen = store.settingsNow()
  }

  const last = computed(() => done.value.at(-1)?.label ?? '')
  return {
    canUndo: computed(() => done.value.length > 0),
    canRedo: computed(() => undone.value.length > 0),
    // The change Undo takes back, named in the footer.
    last,
    undo: () => move(done, undone, true),
    redo: () => move(undone, done, false)
  }
}
