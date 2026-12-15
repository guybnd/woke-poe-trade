// The wheel over a clicked-into ClickNum (the loot filter's points and prices)
// saves on its own: a burst of notches is one `set`, no Enter needed.
import fs from 'fs'
import path from 'path'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { wheelNext, wheelNotches, wheelSaver, WHEEL_SAVE_MS } from '@/web/woke/loot-filter/click-num-wheel'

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

  it('a price wheeled down to its smallest goes back up on whole steps (1, not 1.01)', () => {
    const price = { step: 'any' as const, min: 0.01, signed: false }
    expect(wheelNext(1, 100, price)).toBe(0.01)
    expect(wheelNext(0.01, -100, price)).toBe(1)
    expect(wheelNext(1, -100, price)).toBe(2)
    // A step under 1 (half steps) lands on its grid too.
    expect(wheelNext(0.01, -100, { step: 0.5, min: 0.01, signed: false })).toBe(0.5)
    // A number with its own fraction keeps it (0.35 up is 1.35), and points
    // (signed) have no smallest.
    expect(wheelNext(0.35, -100, price)).toBe(1.35)
    expect(wheelNext(0, -100, { step: 1, min: 0.01, signed: true })).toBe(1)
  })

  it('one step a mouse notch; a touchpad swipe of small deltas adds up instead of a step each', () => {
    const notch = wheelNotches()
    // Mouse: 100 a notch, each one step, both ways.
    expect([notch(-100, 0, 0), notch(-100, 0, 10), notch(100, 0, 20)]).toEqual([-1, -1, 1])
    // A big notch (fast wheel, 300) is still one step.
    expect(notch(300, 0, 30)).toBe(1)
    // Touchpad: 30 events of 4 pixels are 120 pixels, two steps, not 30.
    const pad = wheelNotches()
    const steps = Array.from({ length: 30 }, (_, i) => pad(4, 0, 1000 + i * 8)).filter(Boolean)
    expect(steps).toEqual([1, 1])
    // A pause or a turn the other way drops what was adding up.
    const p2 = wheelNotches()
    expect(p2(40, 0, 0)).toBe(0)
    expect(p2(40, 0, 1000)).toBe(0)
    expect(p2(-40, 0, 1010)).toBe(0)
    // Lines (Firefox): 3 lines is a notch.
    expect(wheelNotches()(3, 1, 0)).toBe(1)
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

  it('ClickNum takes the wheel only once clicked into, a notch at a time, and saves through set', () => {
    // No DOM in these tests: the fake-game spec (loot-filter-wheel) wheels a real row.
    const src = fs.readFileSync(path.resolve(__dirname, '../../src/web/woke/loot-filter/ClickNum.vue'), 'utf8')
    expect(src).toMatch(/@wheel="wheel"/)
    expect(src).toMatch(/wheelSaver\(n => \{[\s\S]*?emit\('set', n\)/)
    // Not clicked into: no step (the browser's own is stopped too), the page scrolls.
    const wheel = /function wheel \(e: WheelEvent\) \{[\s\S]*?\n\}/.exec(src)![0]
    expect(wheel).toMatch(/e\.preventDefault\(\)[\s\S]*?if \(document\.activeElement !== box\) \{ scrollPast\(box, e\.deltaY, e\.deltaMode\); return \}[\s\S]*?notch\(e\.deltaY/)
    expect(wheel).toMatch(/notch\(e\.deltaY/)
  })
})
