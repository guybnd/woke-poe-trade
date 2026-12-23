// Which stat tile's row is open over the price check's list (header-pop.ts).
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { effectScope } from 'vue'
import { CLOSE_MS, OPEN_MS, SWAP_MS, useHeaderPop } from '@/web/woke/price-insight/header-pop'

describe('stat tile row', () => {
  beforeEach(() => { vi.useFakeTimers() })
  afterEach(() => { vi.useRealTimers() })
  const make = () => effectScope().run(useHeaderPop)!

  it('opens after a short rest, not on a pass over', () => {
    const p = make()
    p.point('dps')
    vi.advanceTimersByTime(OPEN_MS - 10)
    p.leave()
    vi.advanceTimersByTime(1000)
    expect(p.key.value).toBeNull()
    p.point('dps')
    vi.advanceTimersByTime(OPEN_MS)
    expect(p.key.value).toBe('dps')
  })

  it('moving about on the tile does not start its wait again', () => {
    const p = make()
    p.point('dps')
    vi.advanceTimersByTime(OPEN_MS - 10)
    p.point('dps')
    vi.advanceTimersByTime(10)
    expect(p.key.value).toBe('dps')
  })

  it('crossing another tile on the way to the open row keeps it', () => {
    const p = make()
    p.open('dps')
    p.point('aps')
    vi.advanceTimersByTime(SWAP_MS - 20)
    p.stay()
    vi.advanceTimersByTime(1000)
    expect(p.key.value).toBe('dps')
    p.point('aps')
    vi.advanceTimersByTime(SWAP_MS)
    expect(p.key.value).toBe('aps')
  })

  it('stays through a drag and typing, and closes after', () => {
    const p = make()
    p.open('dps')
    for (const why of ['drag', 'typing'] as const) {
      p.hold(why, true)
      p.leave()
      vi.advanceTimersByTime(1000)
      expect(p.key.value).toBe('dps')
      p.hold(why, false)
    }
    p.leave()
    vi.advanceTimersByTime(CLOSE_MS)
    expect(p.key.value).toBeNull()
  })
})
