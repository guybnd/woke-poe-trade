// "Trade site slow to answer": when it shows, what it counts, and when it starts over.
import { afterEach, describe, expect, it, vi } from 'vitest'
import { effectScope, nextTick, shallowRef } from 'vue'
import { useSlowAnswer } from '@/web/price-check/trade/slow-answer'

afterEach(() => { vi.useRealTimers() })

describe('slow answer', () => {
  it('stays quiet for a usual answer, then counts; a new search starts over', async () => {
    vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval', 'performance'] })
    const scope = effectScope()
    const asked = shallowRef<object | null>(null)
    const waited = scope.run(() => useSlowAnswer(() => asked.value))!
    vi.advanceTimersByTime(10_000)
    expect(waited.value).toBe(0)

    asked.value = {}
    await nextTick()
    vi.advanceTimersByTime(3000)
    expect(waited.value).toBe(0)
    vi.advanceTimersByTime(1000)
    expect(waited.value).toBe(4)
    vi.advanceTimersByTime(61_000)
    expect(waited.value).toBe(65)

    asked.value = {}
    await nextTick()
    expect(waited.value).toBe(0)
    vi.advanceTimersByTime(4000)
    expect(waited.value).toBe(4)

    asked.value = null
    await nextTick()
    expect(waited.value).toBe(0)
    scope.stop()
    expect(vi.getTimerCount()).toBe(0)
  })
})
