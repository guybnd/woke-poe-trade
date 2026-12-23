import { computed, onUnmounted, Ref, shallowRef, watch } from 'vue'

const RETRY_AFTER = /Retry after (\d+) seconds/

/** A rate limit error: the trade site (or the limiter's own estimate) named a wait. */
export function isRateLimitError (text: string | null | undefined): boolean {
  return RETRY_AFTER.test(text ?? '')
}

/** "0:14", "1:05": the wait left, as the trade wait strip shows it. */
export function waitClock (seconds: number): string {
  const s = Math.max(0, Math.ceil(seconds))
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`
}

/** Counts down the wait named in a rate limit error, so Retry stays off until it ends. */
export function useRetryCountdown (error: Ref<string | null>) {
  const left = shallowRef(0)
  // The wait as first named, so a bar can drain from full.
  const from = shallowRef(0)
  let timer: ReturnType<typeof setInterval> | undefined

  function stop () {
    clearInterval(timer)
    timer = undefined
  }

  watch(error, (text) => {
    stop()
    const match = RETRY_AFTER.exec(text ?? '')
    left.value = match ? Number(match[1]) : 0
    from.value = left.value
    if (left.value <= 0) return
    // From a deadline, because a hidden window's timers run late. Not by the PC's
    // clock, which can be put back or forward.
    const deadline = performance.now() + left.value * 1000
    timer = setInterval(() => {
      left.value = Math.max(Math.ceil((deadline - performance.now()) / 1000), 0)
      if (left.value <= 0) stop()
    }, 1000)
  }, { immediate: true })

  onUnmounted(stop)

  return {
    retryIn: left,
    retryFrom: from,
    rateLimited: computed(() => isRateLimitError(error.value))
  }
}
