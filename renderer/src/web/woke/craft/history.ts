// The steps of a craft and where you are in them: undo, redo and the edits that
// count as one step while they come in a row (dragging the item level, a roll).
import { computed, shallowRef } from 'vue'
import type { SimItem, Step } from './sim'

export function useSteps () {
  const steps = shallowRef<Step[]>([])
  const pos = shallowRef(0)
  // The step just made, for the card: it marks what changed.
  const fresh = shallowRef(false)
  const tick = shallowRef(0)
  const item = computed<SimItem | null>(() => steps.value[pos.value]?.item ?? null)
  const prevItem = computed(() => fresh.value && pos.value > 0 ? steps.value[pos.value - 1].item : null)

  /** A new first step. */
  function start (step: Step) {
    steps.value = [step]
    pos.value = 0
    fresh.value = false
  }
  /** A press or an edit: what was undone before it is gone. */
  function add (step: Step) {
    steps.value = [...steps.value.slice(0, pos.value + 1), step]
    pos.value = steps.value.length - 1
    fresh.value = true
    tick.value++
  }
  /** To a step; false when there is none. */
  function to (i: number): boolean {
    if (i < 0 || i >= steps.value.length) return false
    pos.value = i
    fresh.value = false
    return true
  }
  /** The item before the last step, when that step is the same kind of edit and
   *  nothing came after it: the next one replaces it, and one Undo takes both back. */
  const runFrom = (same: (last: Step) => boolean): SimItem | null =>
    pos.value > 0 && pos.value === steps.value.length - 1 && same(steps.value[pos.value]) ? steps.value[pos.value - 1].item : null
  function replaceLast (step: Step) { steps.value = [...steps.value.slice(0, pos.value), step] }
  function dropLast () {
    if (to(pos.value - 1)) steps.value = steps.value.slice(0, pos.value + 1)
  }
  return { steps, pos, fresh, tick, item, prevItem, start, add, to, runFrom, replaceLast, dropLast }
}
