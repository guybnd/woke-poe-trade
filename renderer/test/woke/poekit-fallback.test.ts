// The price window's rows are drawn by their own chunk (poe-kit.ts). When it
// fails to load the window says so instead of staying blank (poeKitFailed),
// logs it, and tries again (WOKEPOET-1015). Game-agnostic: the same loader
// runs in PoE 1 and PoE 2.
import { describe, it, expect, vi, afterEach } from 'vitest'

const trace = vi.fn()
vi.mock('@/web/woke/app/ui-trace', () => ({ uiTrace: (t: string) => trace(t) }))

/* eslint-disable import-x/first */
import { loadPoeKit, poeKit, poeKitFailed, resetPoeKitForTest } from '@/web/woke/price-insight/window-style'
/* eslint-enable import-x/first */

const KIT = { marker: true } as any

afterEach(() => { vi.useRealTimers(); trace.mockClear() })

describe('the code that draws the price window\'s rows', () => {
  it('loads, nothing failed', async () => {
    resetPoeKitForTest(async () => KIT)
    await loadPoeKit()
    expect(poeKit.value).toBe(KIT)
    expect(poeKitFailed.value).toBe(false)
  })

  it('a failed load is marked and logged, and a retry brings the rows', async () => {
    vi.useFakeTimers()
    let calls = 0
    resetPoeKitForTest(async () => {
      calls++
      if (calls === 1) throw new Error('Failed to fetch dynamically imported module')
      return KIT
    })
    await expect(loadPoeKit()).rejects.toThrow('Failed to fetch')
    expect(poeKitFailed.value).toBe(true)
    expect(trace).toHaveBeenCalledWith(expect.stringMatching(/tooltip lines code failed to load .*; trying again/))
    await vi.advanceTimersByTimeAsync(2000)
    expect(calls).toBe(2)
    expect(poeKit.value).toBe(KIT)
    expect(poeKitFailed.value).toBe(false)
  })

  it('stops retrying on its own after three tries, but a new check still loads', async () => {
    vi.useFakeTimers()
    let calls = 0
    resetPoeKitForTest(async () => { calls++; throw new Error('gone') })
    await expect(loadPoeKit()).rejects.toThrow('gone')
    await vi.advanceTimersByTimeAsync(60_000)
    expect(calls).toBe(4)
    expect(poeKitFailed.value).toBe(true)
    await expect(loadPoeKit()).rejects.toThrow('gone')
    expect(calls).toBe(5)
  })
})
