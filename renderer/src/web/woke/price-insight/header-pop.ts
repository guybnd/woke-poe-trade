// woke: which rune tile's words are open over the price check's list (StatHeader.vue).
// A short rest opens them, so crossing the tiles doesn't flash boxes, and crossing one
// tile on the way down to the open words doesn't swap them. They close a moment after
// the pointer leaves.
import { onScopeDispose, shallowRef } from 'vue'

export const OPEN_MS = 110
export const SWAP_MS = 180
export const CLOSE_MS = 220

export function useHeaderPop () {
  const key = shallowRef<string | null>(null)
  let timer: ReturnType<typeof setTimeout> | undefined
  let next: string | null | undefined

  function cancel () {
    clearTimeout(timer)
    timer = undefined
    next = undefined
  }
  function later (to: string | null, ms: number) {
    // Moving about on the same tile doesn't start its wait again.
    if (timer != null && next === to) return
    cancel()
    next = to
    timer = setTimeout(() => { set(to) }, ms)
  }
  function set (to: string | null) {
    cancel()
    key.value = to
  }

  onScopeDispose(cancel)
  return {
    key,
    /** The pointer is on a tile with words. */
    point (k: string) {
      if (key.value === k) cancel()
      else later(k, key.value == null ? OPEN_MS : SWAP_MS)
    },
    /** The pointer is on the open words, or between tiles: nothing changes. */
    stay: cancel,
    leave () {
      cancel()
      if (key.value != null) later(null, CLOSE_MS)
    },
    open: (k: string) => { set(k) },
    close: () => { set(null) }
  }
}
