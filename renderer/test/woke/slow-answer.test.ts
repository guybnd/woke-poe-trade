// "Trade site slow to answer": when it shows, what it counts, and when it starts over.
import { afterEach, describe, expect, it, vi } from 'vitest'
import { effectScope, nextTick, shallowRef } from 'vue'
import { AskAgain } from '@/web/price-check/trade/ask-again'
import SlowAnswer from '@/web/price-check/trade/SlowAnswer.vue'
import { useSlowAnswer } from '@/web/price-check/trade/slow-answer'
import { mountSetup } from '../helpers/mount-setup'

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

describe('its Try again button', () => {
  it('counts down a full rate limit, and only for the question it was refused for', async () => {
    vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout', 'setInterval', 'clearInterval', 'performance'] })
    const again = new AskAgain()
    const { state, unmount } = mountSetup(SlowAnswer, { asked: {}, again })
    const refuse = () => { throw new Error('Retry after 60 seconds') }
    const search = again.add(refuse)
    await vi.advanceTimersByTimeAsync(5000)
    state.press()
    await nextTick()
    expect(state.retryIn).toBe(60)
    await vi.advanceTimersByTimeAsync(2000)
    expect(state.retryIn).toBe(58)

    // The search is answered; its listings are slow too.
    again.remove(search)
    let asked = 0
    const page = again.add(() => { asked += 1 })
    await vi.advanceTimersByTimeAsync(5000)
    expect([again.isReady, state.retryIn]).toEqual([true, 0])
    state.press()
    state.press()
    expect([asked, again.isAskedAgain]).toEqual([1, true])
    again.remove(page)
    unmount()
    expect(vi.getTimerCount()).toBe(0)
  })
})
