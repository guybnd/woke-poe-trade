import { describe, it, expect } from 'vitest'
import { segText, segWidths, stackSegs } from '@/web/woke/loot-filter/stack-bar'
import { CSTEP_NAMES } from '@/web/woke/loot-filter/currency-settings'

describe('stack bar', () => {
  it('splits a stack into the steps its piles get, marking a step that is off as hidden', () => {
    // Small from 5, Small off: every pile hides, the bar says why.
    const s = stackSegs([5, null, null, null, null], [1], 20)
    expect(s).toEqual([{ step: 0, from: 1, to: 4, off: false }, { step: 1, from: 5, to: 20, off: true }])
    expect(segText(s[1], CSTEP_NAMES)).toBe('5–20: Small, which is off, so hidden')
    expect(segText(s[0], CSTEP_NAMES)).toBe('1–4: hidden (under the min price)')
    expect(segText(s[0], CSTEP_NAMES, 'Faint')).toBe('1–4: Faint (under the min price)')
    expect(segText(s[0], CSTEP_NAMES, 'hidden', 'Hidden, section off')).toBe('1–4: Hidden, section off')
    // Normal from 2, Decent from 8, on a 40 stack.
    expect(stackSegs([2, 2, 8, null, null], [], 40)).toEqual([{ step: 0, from: 1, to: 1, off: false }, { step: 2, from: 2, to: 7, off: false }, { step: 3, from: 8, to: 40, off: false }])
    // One item that never shows.
    expect(stackSegs([null, null, null, null, null], [], 1)).toEqual([{ step: 0, from: 1, to: 1, off: false }])
  })
  it('widths add up to the bar', () => {
    const w = segWidths(stackSegs([5, null, 30, null, null], [], 40))
    expect(w.reduce((a, b) => a + b, 0)).toBeCloseTo(100)
    expect(w[0]).toBeCloseTo(10)
  })
})
