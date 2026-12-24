import { onScopeDispose, shallowRef, watch } from 'vue'

/** An answer usually takes about a second: this many without one is worth a word. */
export const SLOW_AFTER_SECONDS = 4

/** Seconds waited for the trade site's answer, once that's long; 0 before then and when nothing is asked.
 *  `asked` is what an answer is awaited for, null for nothing: another one starts the count over. */
export function useSlowAnswer (asked: () => object | null) {
  const waited = shallowRef(0)
  let timer: ReturnType<typeof setInterval> | undefined

  function stop () {
    clearInterval(timer)
    waited.value = 0
  }

  watch(asked, (question) => {
    stop()
    if (!question) return
    // Not by the PC's clock, which can be put back or forward.
    const since = performance.now()
    timer = setInterval(() => {
      const seconds = Math.floor((performance.now() - since) / 1000)
      waited.value = seconds >= SLOW_AFTER_SECONDS ? seconds : 0
    }, 1000)
  }, { immediate: true })
  onScopeDispose(stop)

  return waited
}
