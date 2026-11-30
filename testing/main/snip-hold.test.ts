// A screen snip (Win+Shift+S, Print Screen) takes focus from the game, and the
// overlay library hides the overlay on that: main/src/windowing/snip-hold.ts
// makes the hide wait until the snip has frozen the screen.
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest'
import { SnipHold, SNIP_HOLD_MS, isSnipKey } from '../../main/src/windowing/snip-hold'

const key = (keycode: number, mods: Partial<{ metaKey: boolean, shiftKey: boolean, ctrlKey: boolean, altKey: boolean }> = {}) =>
  ({ keycode, metaKey: false, shiftKey: false, ctrlKey: false, altKey: false, ...mods })

function setup () {
  let hidden = 0
  let back = false
  const lines: string[] = []
  const hold = new SnipHold(() => { hidden++ }, () => back, (m) => lines.push(m))
  // What the wrapped window.hide does.
  const libraryHides = () => { if (!hold.holdHide()) hidden++ }
  return { hold, libraryHides, lines, hidden: () => hidden, setBack: (b: boolean) => { back = b } }
}

describe('screen snip keeps the overlay', () => {
  beforeEach(() => { vi.useFakeTimers() })
  afterEach(() => { vi.useRealTimers() })

  it('knows the snip keys', () => {
    expect(isSnipKey(key(31, { metaKey: true, shiftKey: true }))).toBe(true)
    expect(isSnipKey(key(3639))).toBe(true)
    expect(isSnipKey(key(31, { shiftKey: true }))).toBe(false)
    expect(isSnipKey(key(31, { metaKey: true }))).toBe(false)
    expect(isSnipKey(key(31, { metaKey: true, shiftKey: true, ctrlKey: true }))).toBe(false)
    expect(isSnipKey(key(3639, { altKey: true }))).toBe(false)
    expect(isSnipKey(key(3639, { metaKey: true }))).toBe(false)
  })

  it('hides at once when no snip key was pressed (Alt+Tab)', () => {
    const t = setup()
    t.libraryHides()
    expect(t.hidden()).toBe(1)
  })

  it('waits after Win+Shift+S, then hides if the game is still away', () => {
    const t = setup()
    t.hold.arm()
    t.libraryHides()
    expect(t.hidden()).toBe(0)
    vi.advanceTimersByTime(SNIP_HOLD_MS - 1)
    expect(t.hidden()).toBe(0)
    vi.advanceTimersByTime(1)
    expect(t.hidden()).toBe(1)
    expect(t.lines.some(l => l.includes('Screen snip'))).toBe(true)
  })

  it("doesn't hide when the game is back before the wait ends", () => {
    const t = setup()
    t.hold.arm()
    t.libraryHides()
    t.setBack(true)
    vi.advanceTimersByTime(SNIP_HOLD_MS)
    expect(t.hidden()).toBe(0)
  })

  it('a game focus cancels the wait, and a later Alt+Tab hides at once', () => {
    const t = setup()
    t.hold.arm()
    t.libraryHides()
    t.hold.cancel()
    vi.advanceTimersByTime(SNIP_HOLD_MS)
    expect(t.hidden()).toBe(0)
    t.libraryHides()
    expect(t.hidden()).toBe(1)
  })

  it('the hold runs out: an Alt+Tab long after the snip keys hides at once', () => {
    const t = setup()
    t.hold.arm()
    vi.advanceTimersByTime(SNIP_HOLD_MS + 1)
    t.libraryHides()
    expect(t.hidden()).toBe(1)
  })

  it('two hides in one snip wait once', () => {
    const t = setup()
    t.hold.arm()
    t.libraryHides()
    t.libraryHides()
    vi.advanceTimersByTime(SNIP_HOLD_MS)
    expect(t.hidden()).toBe(1)
  })
})
