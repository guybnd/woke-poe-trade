// Ticked rows in a list you review in bulk (the Prices tab's lists): pick all
// or none, pick where, and shift + click to set a run of rows like a file list.
import { computed, reactive, watch } from 'vue'
import { runOf } from '../shared/picks'

// A tick box that is an <input> has its own checked state; a role="checkbox"
// button has none.
const box = (t: EventTarget | null | undefined) => t != null && typeof (t as { checked?: unknown }).checked === 'boolean' ? t as unknown as { checked: boolean } : null

export function usePicks<T> (list: () => T[], key: (t: T) => string, initial: (t: T) => boolean = () => false) {
  const ticked = reactive(new Map<string, boolean>())
  // The row shift + click counts from; cleared when the list changes under it.
  let last: number | null = null
  watch(list, (rows) => {
    last = null
    for (const t of rows) if (!ticked.has(key(t))) ticked.set(key(t), initial(t))
  }, { immediate: true })

  const isPicked = (t: T) => ticked.get(key(t)) === true
  const picked = computed(() => list().filter(isPicked))
  const all = computed(() => list().length > 0 && picked.value.length === list().length)
  const some = computed(() => picked.value.length > 0 && !all.value)

  function where (want: (t: T) => boolean) {
    for (const t of list()) ticked.set(key(t), want(t))
    last = null
  }

  // Read once: `all` changes as the loop ticks rows.
  function allOrNone (e?: Event) {
    const on = !all.value
    where(() => on)
    const el = box(e?.target)
    if (el) el.checked = on
  }

  // Shift + click sets every row from the last box clicked to this one to this
  // box's new state. A box that isn't an <input> (a role="checkbox" button)
  // flips its row.
  function click (e: MouseEvent, n: number) {
    const rows = list()
    if (n >= rows.length) return
    const el = box(e.target)
    const on = el ? el.checked : !isPicked(rows[n])
    const run = e.shiftKey && last != null && last < rows.length ? runOf(rows, rows[last], rows[n]) : null
    for (const t of run ?? [rows[n]]) ticked.set(key(t), on)
    last = n
  }

  // A fold's own tick box: all, some or none of its rows ticked, and a click
  // that ticks them all (or clears them when all are ticked).
  const stateOf = (rows: readonly T[]): 'all' | 'some' | 'none' => {
    const n = rows.filter(isPicked).length
    return n === 0 ? 'none' : n === rows.length ? 'all' : 'some'
  }
  function toggleRows (rows: readonly T[]) {
    const on = stateOf(rows) !== 'all'
    for (const t of rows) ticked.set(key(t), on)
    last = null
  }

  // Rows that left the list (acted on) start fresh if they come back.
  function forget (rows: T[]) {
    for (const t of rows) ticked.delete(key(t))
  }

  return { isPicked, picked, all, some, where, allOrNone, click, forget, stateOf, toggleRows }
}
