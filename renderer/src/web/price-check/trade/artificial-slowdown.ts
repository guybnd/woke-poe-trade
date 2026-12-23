import { computed, shallowRef, triggerRef } from 'vue'

/** Says a result is ready only `ms` after it is first asked for, so results
 *  that come at once don't flash by. `reset` starts over for new results; the
 *  same `key` again keeps going. */
export function artificialSlowdown (ms: number) {
  const done = shallowRef(false)
  let timer: ReturnType<typeof setTimeout> | undefined
  let current: unknown

  // Read while the results are on screen: the wait starts at the first look.
  const isReady = computed(() => {
    timer ??= setTimeout(() => { done.value = true }, ms)
    return done.value
  })

  function reset (key: unknown = Symbol('new')) {
    if (key === current) return
    current = key
    clearTimeout(timer)
    timer = undefined
    done.value = false
    // Also when it already was false: `isReady` has to run again to start the wait.
    triggerRef(done)
  }

  return { isReady, reset }
}
