// The price window's Tooltip lines code (poe-kit.ts) is its own chunk. When it
// fails to load the window draws Rows instead of staying blank (poeKitFailed),
// logs it, and tries again (WOKEPOET-1015). Game-agnostic: the same loader
// runs in PoE 1 and PoE 2.
import { describe, it, expect, vi, afterEach } from 'vitest'

const trace = vi.fn()
vi.mock('@/web/woke/app/ui-trace', () => ({ uiTrace: (t: string) => trace(t) }))
vi.mock('@/web/Config', () => ({ AppConfig: () => ({}) }))

/* eslint-disable import-x/first */
import { loadPoeKit, poeKit, poeKitFailed, poeOn, resetPoeKitForTest } from '@/web/woke/price-insight/window-style'
/* eslint-enable import-x/first */

const KIT = { marker: true } as any

afterEach(() => { vi.useRealTimers(); trace.mockClear() })

describe('price window Tooltip lines code', () => {
  it('loads: poeOn with the kit, nothing failed', async () => {
    resetPoeKitForTest(async () => KIT)
    await loadPoeKit()
    expect(poeKit.value).toBe(KIT)
    expect(poeKitFailed.value).toBe(false)
    expect(poeOn.value).toBe(true)
  })

  it('a failed load shows Rows, logs it, and a retry brings Tooltip lines back', async () => {
    vi.useFakeTimers()
    let calls = 0
    resetPoeKitForTest(async () => {
      calls++
      if (calls === 1) throw new Error('Failed to fetch dynamically imported module')
      return KIT
    })
    await expect(loadPoeKit()).rejects.toThrow('Failed to fetch')
    expect(poeKitFailed.value).toBe(true)
    expect(poeOn.value).toBe(false)
    expect(trace).toHaveBeenCalledWith(expect.stringMatching(/Tooltip lines code failed to load .*showing Rows; trying again/))
    await vi.advanceTimersByTimeAsync(2000)
    expect(calls).toBe(2)
    expect(poeKit.value).toBe(KIT)
    expect(poeKitFailed.value).toBe(false)
    expect(poeOn.value).toBe(true)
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
