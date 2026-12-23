// woke: which stat tile's row is open over the price check's list (StatHeader.vue).
// A short rest opens it, so crossing the tiles doesn't flash rows, and crossing one
// tile on the way down to the open row doesn't swap it. It closes a moment after the
// pointer leaves, but never mid-drag or while a number is being typed.
import { onScopeDispose, shallowRef } from 'vue'

export const OPEN_MS = 110
export const SWAP_MS = 180
export const CLOSE_MS = 220

export function useHeaderPop () {
  const key = shallowRef<string | null>(null)
  const held = new Set<string>()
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
    timer = setTimeout(() => {
      cancel()
      if (!held.size) key.value = to
    }, ms)
  }

  onScopeDispose(cancel)
  return {
    key,
    /** The pointer is on a tile with a row. */
    point (k: string) {
      if (key.value === k) cancel()
      else later(k, key.value == null ? OPEN_MS : SWAP_MS)
    },
    /** The pointer is on the open row, or between tiles: nothing changes. */
    stay: cancel,
    leave () {
      cancel()
      if (key.value != null) later(null, CLOSE_MS)
    },
    open (k: string) {
      cancel()
      key.value = k
    },
    close () {
      cancel()
      held.clear()
      key.value = null
    },
    hold (why: 'typing' | 'drag', on: boolean) {
      if (on) held.add(why)
      else held.delete(why)
    }
  }
}
