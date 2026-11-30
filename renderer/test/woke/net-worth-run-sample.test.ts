import { describe, expect, it } from 'vitest'
import { smallSample, worthWithout, WITHOUT_MIN_SHARE } from '@/web/woke/net-worth/runs'

describe('the small-sample note', () => {
  it('leaves "without the top drop" out when the drop barely moves the profit', () => {
    // A friend's run: 27 maps, ~350 div profit (93c a div), best drop 2 crystals for 1.7 div.
    const profit = 350 * 93
    const top = { name: 'Maraketh Enshrouding Crystal', chaos: 1.7 * 93 }
    expect(smallSample(27, profit, top)?.few).toBe(true)
    expect(worthWithout(top, profit)).toBe(false)
  })

  it('keeps it when the drop is a real part of the profit', () => {
    expect(worthWithout({ name: 'Mageblood', chaos: 100 }, 100 / WITHOUT_MIN_SHARE)).toBe(true)
    expect(worthWithout({ name: 'Mageblood', chaos: 600 }, 1000)).toBe(true)
  })

  it('never without a top drop or a profit', () => {
    expect(worthWithout(null, 1000)).toBe(false)
    expect(worthWithout({ name: 'x', chaos: 10 }, 0)).toBe(false)
    expect(worthWithout({ name: 'x', chaos: 10 }, -50)).toBe(false)
  })
})
