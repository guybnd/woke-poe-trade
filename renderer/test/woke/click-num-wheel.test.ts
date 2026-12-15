// The wheel over a clicked-into ClickNum (the loot filter's points and prices)
// saves on its own: a burst of notches is one `set`, no Enter needed.
import fs from 'fs'
import path from 'path'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { wheelNext, wheelSaver, WHEEL_SAVE_MS } from '@/web/woke/loot-filter/click-num-wheel'

describe('ClickNum wheel', () => {
  beforeEach(() => { vi.useFakeTimers() })
  afterEach(() => { vi.useRealTimers() })

  it('up adds a step, down takes one away; points go below zero, prices stay above it', () => {
    // Item level 65 to 74 at -2 (Guy's screenshot): up is -1, down is -3.
    expect(wheelNext(-2, -100, { step: 1, min: 0.01, signed: true })).toBe(-1)
    expect(wheelNext(-2, 100, { step: 1, min: 0.01, signed: true })).toBe(-3)
    expect(wheelNext(1, 100, { step: 1, min: 1, signed: false })).toBe(1)
    // A price in chaos ('any'): steps by 1, never to zero or below.
    expect(wheelNext(0.35, -100, { step: 'any', min: 0.01, signed: false })).toBe(1.35)
    expect(wheelNext(0.35, 100, { step: 'any', min: 0.01, signed: false })).toBe(0.01)
    expect(wheelNext(5, 0, { step: 1, min: 0.01, signed: true })).toBeNull()
  })

  it('a burst of notches saves once, the last number, after the wheel rests', () => {
    const save = vi.fn()
    const s = wheelSaver(save)
    s.schedule(-1)
    vi.advanceTimersByTime(WHEEL_SAVE_MS - 50)
    s.schedule(0)
    vi.advanceTimersByTime(WHEEL_SAVE_MS - 50)
    s.schedule(1)
    expect(save).not.toHaveBeenCalled()
    vi.advanceTimersByTime(WHEEL_SAVE_MS)
    expect(save).toHaveBeenCalledTimes(1)
    expect(save).toHaveBeenCalledWith(1)
    expect(s.pending).toBe(false)
  })

  it('flush saves now, cancel (Esc or typing) drops it', () => {
    const save = vi.fn()
    const s = wheelSaver(save)
    s.schedule(3)
    s.flush()
    expect(save).toHaveBeenCalledWith(3)
    s.schedule(4)
    s.cancel()
    vi.advanceTimersByTime(WHEEL_SAVE_MS * 2)
    expect(save).toHaveBeenCalledTimes(1)
  })

  it('ClickNum takes the wheel and saves through set', () => {
    // No DOM in these tests: the fake-game spec (loot-filter-weights) wheels a real row.
    const src = fs.readFileSync(path.resolve(__dirname, '../../src/web/woke/loot-filter/ClickNum.vue'), 'utf8')
    expect(src).toMatch(/@wheel="wheel"/)
    expect(src).toMatch(/wheelSaver\(n => \{[\s\S]*?emit\('set', n\)/)
  })
})
