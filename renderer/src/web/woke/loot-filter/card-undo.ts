// An Alt+F card's own Undo and Redo: they take back only what was changed
// while the card is open for this item, never older steps of the editor's
// list (Guy 2026-11-29: switching Show it away and back left an Undo that
// stepped through the day before's rare weights). Each change is kept as the
// settings from before it, so Undo puts back exactly that, whether the change
// made a new step or itself undid or redid an older one. Game-neutral: PoE 1's
// store is the host as it is; PoE 2's store gives its own (poe2/store.ts
// cardUndoHost), the edits it keeps and History's words for a change.
import { computed, onScopeDispose, shallowRef, watch } from 'vue'

// What the card needs from the editor it edits through.
export interface CardUndoHost<S> {
  // A change still being gathered into one step: take it now.
  settleSteps: () => void
  // The settings now, as a copy.
  settingsNow: () => S
  // Moves on every change that becomes a step.
  timeline: { readonly value: unknown }
  // Moves on every change, settled or not.
  settingsRev: { readonly value: unknown }
  restoreSettings: (to: S) => void
  describeChange: (before: S, after: S) => string
}

interface Mark<S> { before: S, beforeKey: string, after: S, label: string }

// Key order doesn't count: an item's own edit taken out and put back moves to
// the end of its list, and it's still the same settings.
const sorted = (_k: string, v: unknown) => v && typeof v === 'object' && !Array.isArray(v)
  ? Object.fromEntries(Object.entries(v).sort(([a], [b]) => a < b ? -1 : a > b ? 1 : 0))
  : v
const key = (s: unknown) => JSON.stringify(s, sorted)

// `item` names what the card is for (the item, and the config it edits): when
// it changes the list starts over, so a config swapped in from another window
// is never written back over.
export function useCardUndo<S> (store: CardUndoHost<S>, item: () => unknown) {
  const done = shallowRef<Array<Mark<S>>>([])
  const undone = shallowRef<Array<Mark<S>>>([])
  let seen: S | null = null
  let seenKey = ''

  function look () {
    seen = store.settingsNow()
    seenKey = key(seen)
  }
  function start () {
    // A change made just before the card opened becomes its step first.
    store.settleSteps()
    look()
    done.value = []
    undone.value = []
  }
  start()
  watch(item, start)

  // A change becomes a step of the editor's list; the card keeps it too.
  function check () {
    if (!seen) return
    const now = store.settingsNow()
    const nowKey = key(now)
    if (nowKey === seenKey) return
    // Back to how it was before an earlier change: those changes cancel out,
    // so switching Show it away and back leaves nothing to undo.
    const back = done.value.findIndex(m => m.beforeKey === nowKey)
    done.value = back >= 0 ? done.value.slice(0, back) : [...done.value, { before: seen, beforeKey: seenKey, after: now, label: store.describeChange(seen, now) }]
    undone.value = []
    seen = now
    seenKey = nowKey
  }
  const stop = watch(() => store.timeline.value, check, { flush: 'sync' })
  onScopeDispose(stop)
  // A change put back before the editor's step settled (a bias dragged, then
  // reset): the next change, made within that half second, would be gathered
  // into the same step, so the two never cancel out and the card counted
  // changes that aren't there. Back where an earlier change started, that
  // step is taken now.
  const stopBack = watch(() => store.settingsRev.value, () => {
    if (!seen || !done.value.length) return
    const nowKey = key(store.settingsNow())
    if (nowKey === seenKey || !done.value.some(m => m.beforeKey === nowKey)) return
    store.settleSteps()
    check()
  })
  onScopeDispose(stopBack)

  function move (from: typeof done, to: typeof done, back: boolean) {
    // A change still being gathered (a key pressed straight after it) is
    // taken in first, so Undo takes back that one.
    store.settleSteps()
    check()
    const m = from.value.at(-1)
    if (!m) return
    from.value = from.value.slice(0, -1)
    to.value = [...to.value, m]
    // What the card puts back isn't a change of its own.
    seen = null
    try { store.restoreSettings(back ? m.before : m.after) } finally { look() }
  }

  const last = computed(() => done.value.at(-1)?.label ?? '')
  return {
    canUndo: computed(() => done.value.length > 0),
    // The card's own changes, oldest first (the footer's count and hover list).
    steps: computed(() => done.value.map(m => m.label)),
    canRedo: computed(() => undone.value.length > 0),
    // The change Undo takes back, named in the footer.
    last,
    undo: () => move(done, undone, true),
    redo: () => move(undone, done, false)
  }
}
