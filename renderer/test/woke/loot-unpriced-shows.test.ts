// An item with no price now or last league always shows, at least Small,
// whatever the Strictness and the steps turned off (Guy, 18 Dec: "we should
// show if we do not know price"). PoE 1 here; PoE 2's in
// poe2/loot-tablets-always.test.ts.
import { describe, expect, it } from 'vitest'
import { offSteps, stacksFor } from '@/web/woke/loot-filter/currency-weights'
import type { CurrencyItem } from '@/web/woke/loot-filter/currency-weights'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'

// Facetor's Lens: a real PoE 1 item poe.ninja has no price for.
const lens = (extra: Partial<CurrencyItem> = {}): CurrencyItem => ({ name: "Facetor's Lens", cls: 'Stackable Currency', type: 'currency', tier: null, cat: 'other', chaos: 1, est: true, free: true, full: 1, ...extra })

function cfg (level: number, off: number[] = []) {
  return { ...defaultCurrency(), on: true, level, mult: 100, offBy: { all: off } }
}

describe('an item with no price shows (PoE 1)', () => {
  it('at Uber plus strict with Small turned off', () => {
    const c = cfg(6, [1])
    expect(stacksFor(lens({ none: true }), c)[0]).toBe(1)
    expect(offSteps(lens({ none: true }), c)).toEqual([])
  })
  it('a cheap priced one still hides', () => {
    const c = cfg(6, [1])
    const cheap = lens({ free: undefined, est: false, chaos: 0.01 })
    expect(stacksFor(cheap, c)[0]).toBeNull()
    expect(offSteps(cheap, c)).toEqual([1])
  })
  it('your own price takes over', () => {
    const c = { ...cfg(6, [1]), items: { "Facetor's Lens": { price: 0.01 } } }
    expect(offSteps(lens({ none: true, own: true, chaos: 0.01 }), c)).toEqual([1])
  })
})
