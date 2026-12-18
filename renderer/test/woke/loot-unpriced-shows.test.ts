// PoE 2: an item with no price now or last league always shows, at least
// Small, whatever the Strictness and the steps turned off (Guy, 18 Dec: "we
// should show if we do not know price"). PoE 1 keeps its 1c rule (30 Nov)
// until Guy decides. The full PoE 2 filter: poe2/loot-tablets-always.test.ts.
import { afterEach, describe, expect, it } from 'vitest'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { offSteps, stacksFor } from '@/web/woke/loot-filter/currency-weights'
import type { CurrencyItem } from '@/web/woke/loot-filter/currency-weights'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'

// Facetor's Lens: a real item poe.ninja has no price for (the rule reads only `none`).
const lens = (extra: Partial<CurrencyItem> = {}): CurrencyItem => ({ name: "Facetor's Lens", cls: 'Stackable Currency', type: 'currency', tier: null, cat: 'other', chaos: 1, est: true, free: true, full: 1, ...extra })

function cfg (level: number, off: number[] = []) {
  return { ...defaultCurrency(), on: true, level, mult: 100, offBy: { all: off } }
}

describe('an item with no price shows (PoE 2), PoE 1 unchanged', () => {
  afterEach(() => { lootGame.value = 'poe1' })
  it('PoE 1: still hides at Uber plus strict with Small turned off', () => {
    lootGame.value = 'poe1'
    const c = cfg(6, [1])
    expect(offSteps(lens({ none: true }), c)).toEqual([1])
  })
  it('PoE 2: shows at Uber plus strict with Small turned off', () => {
    lootGame.value = 'poe2'
    const c = cfg(6, [1])
    expect(stacksFor(lens({ none: true }), c)[0]).toBe(1)
    expect(offSteps(lens({ none: true }), c)).toEqual([])
  })
  it('PoE 2: a cheap priced one still hides', () => {
    lootGame.value = 'poe2'
    const c = cfg(6, [1])
    const cheap = lens({ free: undefined, est: false, chaos: 0.01 })
    expect(stacksFor(cheap, c)[0]).toBeNull()
    expect(offSteps(cheap, c)).toEqual([1])
  })
  it('PoE 2: your own price takes over', () => {
    lootGame.value = 'poe2'
    const c = { ...cfg(6, [1]), items: { "Facetor's Lens": { price: 0.01 } } }
    expect(offSteps(lens({ none: true, own: true, chaos: 0.01 }), c)).toEqual([1])
  })
})
