// A screen snip (Win+Shift+S, Print Screen) takes focus from the game, and the
// overlay library hides the overlay on that: main/src/windowing/snip-hold.ts
// keeps it while the Snipping Tool is in front, however slowly it starts.
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest'
import {
  SnipHold, isSnipKey, isSnipProcess,
  SNIP_ARM_MS, SNIP_MAX_HOLD_MS, SNIP_NO_WATCH_MS, SNIP_OTHER_MS, SNIP_SHELL_MS
} from '../../main/src/windowing/snip-hold'

const key = (keycode: number, mods: Partial<{ metaKey: boolean, shiftKey: boolean, ctrlKey: boolean, altKey: boolean }> = {}) =>
  ({ keycode, metaKey: false, shiftKey: false, ctrlKey: false, altKey: false, ...mods })

function setup () {
  let hidden = 0
  let back = false
  let watching = 0
  let front: ((name: string) => void) | undefined
  let fail: ((why: string) => void) | undefined
  const fails: Array<(why: string) => void> = []
  const lines: string[] = []
  const hold = new SnipHold(() => { hidden++ }, () => back, (m) => lines.push(m), (onName, onFail) => {
    watching++
    front = onName
    fail = onFail
    fails.push(onFail)
    return () => { watching--; front = undefined }
  })
  // What the wrapped window.hide does.
  const libraryHides = () => { if (!hold.holdHide()) hidden++ }
  return {
    hold,
    libraryHides,
    lines,
    hidden: () => hidden,
    watching: () => watching,
    front: (name: string) => front?.(name),
    fail: (why: string) => fail?.(why),
    fails,
    setBack: (b: boolean) => { back = b }
  }
}

describe('screen snip keeps the overlay', () => {
  beforeEach(() => { vi.useFakeTimers() })
  afterEach(() => { vi.useRealTimers() })

  it('knows the snip keys and programs', () => {
    expect(isSnipKey(key(31, { metaKey: true, shiftKey: true }))).toBe(true)
    expect(isSnipKey(key(3639))).toBe(true)
    expect(isSnipKey(key(31, { shiftKey: true }))).toBe(false)
    expect(isSnipKey(key(31, { metaKey: true }))).toBe(false)
    expect(isSnipKey(key(31, { metaKey: true, shiftKey: true, ctrlKey: true }))).toBe(false)
    expect(isSnipKey(key(3639, { altKey: true }))).toBe(false)
    expect(isSnipKey(key(3639, { metaKey: true }))).toBe(false)
    expect(isSnipProcess('SnippingTool')).toBe(true)
    expect(isSnipProcess('ScreenClippingHost')).toBe(true)
    expect(isSnipProcess('chrome')).toBe(false)
  })

  it('hides at once when no snip key was pressed (Alt+Tab), with no watcher', () => {
    const t = setup()
    t.libraryHides()
    expect(t.hidden()).toBe(1)
    expect(t.watching()).toBe(0)
  })

  it('a slow Snipping Tool: stays while it is in front, hides once something else is', () => {
    const t = setup()
    t.hold.arm()
    t.front('PathOfExileSteam')
    vi.advanceTimersByTime(8000) // Windows takes its time
    t.front('SnippingTool')
    t.libraryHides()
    vi.advanceTimersByTime(30_000)
    expect(t.hidden()).toBe(0)
    t.front('explorer')
    vi.advanceTimersByTime(SNIP_OTHER_MS)
    expect(t.hidden()).toBe(1)
    expect(t.watching()).toBe(0)
  })

  it('the snip ends back in the game: no hide, watcher stops', () => {
    const t = setup()
    t.hold.arm()
    t.front('SnippingTool')
    t.libraryHides()
    t.front('PathOfExileSteam')
    t.setBack(true)
    t.hold.cancel() // the game's focus event
    vi.advanceTimersByTime(SNIP_MAX_HOLD_MS)
    expect(t.hidden()).toBe(0)
    expect(t.watching()).toBe(0)
  })

  it('the game in front before its focus event arrives: no hide', () => {
    const t = setup()
    t.hold.arm()
    t.front('SnippingTool')
    t.libraryHides()
    t.front('PathOfExileSteam')
    t.setBack(true)
    vi.advanceTimersByTime(SNIP_OTHER_MS)
    expect(t.hidden()).toBe(0)
    expect(t.watching()).toBe(0)
  })

  it('Alt+Tab soon after the snip keys still hides quickly', () => {
    const t = setup()
    t.hold.arm()
    t.front('PathOfExileSteam')
    t.front('chrome')
    t.libraryHides()
    vi.advanceTimersByTime(SNIP_OTHER_MS - 1)
    expect(t.hidden()).toBe(0)
    vi.advanceTimersByTime(1)
    expect(t.hidden()).toBe(1)
  })

  it('the watcher has said nothing yet: waits, then hides if still silent', () => {
    const t = setup()
    t.hold.arm()
    t.libraryHides()
    vi.advanceTimersByTime(SNIP_NO_WATCH_MS - 1)
    t.front('SnippingTool')
    vi.advanceTimersByTime(SNIP_NO_WATCH_MS)
    expect(t.hidden()).toBe(0)
  })

  it('a silent watcher: hides after a few seconds', () => {
    const t = setup()
    t.hold.arm()
    t.libraryHides()
    vi.advanceTimersByTime(SNIP_NO_WATCH_MS)
    expect(t.hidden()).toBe(1)
  })

  it('the watcher fails: hides at once', () => {
    const t = setup()
    t.hold.arm()
    t.libraryHides()
    t.fail('no powershell')
    expect(t.hidden()).toBe(1)
    expect(t.lines.some(l => l.includes('no powershell'))).toBe(true)
  })

  it('never waits past the cap', () => {
    const t = setup()
    t.hold.arm()
    t.front('SnippingTool')
    t.libraryHides()
    vi.advanceTimersByTime(SNIP_MAX_HOLD_MS)
    expect(t.hidden()).toBe(1)
  })

  it('no snip came: the watcher stops, and a later Alt+Tab hides at once', () => {
    const t = setup()
    t.hold.arm()
    expect(t.watching()).toBe(1)
    vi.advanceTimersByTime(SNIP_ARM_MS)
    expect(t.watching()).toBe(0)
    t.libraryHides()
    expect(t.hidden()).toBe(1)
  })

  it("Windows' shell in front on the way to a slow snip: waits for it", () => {
    const t = setup()
    t.hold.arm()
    t.front('explorer')
    t.libraryHides()
    vi.advanceTimersByTime(SNIP_SHELL_MS - 1)
    t.front('SnippingTool')
    vi.advanceTimersByTime(SNIP_MAX_HOLD_MS / 2)
    expect(t.hidden()).toBe(0)
    // After the snip, the desktop is just another program.
    t.front('explorer')
    vi.advanceTimersByTime(SNIP_OTHER_MS)
    expect(t.hidden()).toBe(1)
  })

  it('the shell in front and no snip ever comes: hides', () => {
    const t = setup()
    t.hold.arm()
    t.front('')
    t.libraryHides()
    vi.advanceTimersByTime(SNIP_SHELL_MS)
    expect(t.hidden()).toBe(1)
  })

  it('a watcher failing after it was replaced changes nothing', () => {
    const t = setup()
    t.hold.arm()
    t.fails[0]('x') // fails before any hold: it's dropped
    t.hold.arm() // a new watcher
    t.fails[0]('late exit') // the old one again
    t.front('SnippingTool')
    t.libraryHides()
    vi.advanceTimersByTime(SNIP_NO_WATCH_MS)
    expect(t.hidden()).toBe(0)
    expect(t.fails.length).toBe(2)
  })

  it('two hides in one snip hide once', () => {
    const t = setup()
    t.hold.arm()
    t.front('SnippingTool')
    t.libraryHides()
    t.libraryHides()
    t.front('chrome')
    vi.advanceTimersByTime(SNIP_OTHER_MS)
    expect(t.hidden()).toBe(1)
  })
})
