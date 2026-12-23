// The trade wait strip's countdown (Guy's pick A, 2026-12-19): which errors are a
// wait, the clock it shows, and the wait it drains from. The strip itself, in PoE 1
// and PoE 2, is testing/e2e/price-check-trade-wait.spec.ts.
import { describe, it, expect, vi, afterEach } from 'vitest'
import { effectScope, nextTick, shallowRef } from 'vue'
import { isRateLimitError, useRetryCountdown, waitClock } from '@/web/price-check/trade/retry-countdown'

afterEach(() => { vi.useRealTimers() })

describe('trade wait', () => {
  it('knows a wait from other errors', () => {
    expect(isRateLimitError('Retry after 14 seconds')).toBe(true)
    expect(isRateLimitError('Error: 500 Internal Server Error')).toBe(false)
    expect(isRateLimitError(null)).toBe(false)
  })

  it('shows the wait as a clock', () => {
    expect(waitClock(14)).toBe('0:14')
    expect(waitClock(65)).toBe('1:05')
    expect(waitClock(0)).toBe('0:00')
    expect(waitClock(-3)).toBe('0:00')
  })

  it('counts down from the wait it was given, keeping that wait to drain from', async () => {
    vi.useFakeTimers({ toFake: ['Date', 'performance', 'setInterval', 'clearInterval'] })
    const scope = effectScope()
    const error = shallowRef<string | null>(null)
    const countdown = scope.run(() => useRetryCountdown(error))!
    error.value = 'Retry after 3 seconds'
    await nextTick()
    expect(countdown.retryIn.value).toBe(3)
    expect(countdown.retryFrom.value).toBe(3)
    vi.advanceTimersByTime(2000)
    expect(countdown.retryIn.value).toBe(1)
    expect(countdown.retryFrom.value).toBe(3)
    vi.advanceTimersByTime(1000)
    expect(countdown.retryIn.value).toBe(0)
    scope.stop()
  })

  it('keeps its pace when the PC clock moves', async () => {
    vi.useFakeTimers({ toFake: ['Date', 'performance', 'setInterval', 'clearInterval'] })
    const scope = effectScope()
    const error = shallowRef<string | null>('Retry after 60 seconds')
    const countdown = scope.run(() => useRetryCountdown(error))!
    for (const by of [3_600_000, -7_200_000]) vi.setSystemTime(Date.now() + by)
    vi.advanceTimersByTime(20_000)
    expect(countdown.retryIn.value).toBe(40)
    vi.setSystemTime(Date.now() + 7_200_000)
    vi.advanceTimersByTime(1000)
    expect(countdown.retryIn.value).toBe(39)
    scope.stop()
  })
})
