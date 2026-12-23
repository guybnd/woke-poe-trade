// Woke tuned's Strict in PoE 2 keeps a currency item at Small only from
// 0.2 exalted a piece (Guy 2026-12-15: Regal and Greater Augmentation stay
// while mapping, Wisdom and shards go by price). PoE 1, Standard, fragments
// and the other levels are untouched.
import { afterEach, describe, it, expect } from 'vitest'
import { setTuning } from '@/web/woke/loot-filter/tuning'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { scaled } from '@/web/woke/loot-filter/loot-strictness'
import { stacksFor } from '@/web/woke/loot-filter/loot-steps'
import type { CurrencyItem } from '@/web/woke/loot-filter/loot-item'
import { lootGame } from '@/web/woke/loot-filter/loot-game'

// PoE 2 prices below are written in exalts and given in chaos (the Loot tab
// counts in chaos): 13.9 exalts a chaos, 2026-12-19.
const EX = 13.9
const LV = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']
const item = (name: string, cat: string, chaos: number, o: Partial<CurrencyItem> = {}) =>
  ({ name, cls: 'Stackable Currency', type: 'currency', tier: null, cat, chaos, full: 20, est: false, ...o }) as CurrencyItem
// Does one of it show (at least Small)?
const one = (it: CurrencyItem, n: number) => stacksFor(it, scaled(defaultCurrency(), LV[n]))[0] === 1

afterEach(() => { lootGame.value = 'poe1'; setTuning('std') })

describe('Woke tuned: Strict keeps PoE 2 currency from 0.2 ex each', () => {
  it('PoE 2 (exalts): Regal and Greater Augmentation stay at Strict, Wisdom, Transmutation and Lesser Jeweller\'s go by price', () => {
    lootGame.value = 'poe2'
    setTuning('woke')
    const regal = item('Regal Orb', 'orbs2', 0.22 / EX)
    const gaug = item('Greater Orb of Augmentation', 'orbs2', 0.32 / EX)
    const cheap = [item('Scroll of Wisdom', 'orbs2', 0.01 / EX), item('Orb of Transmutation', 'orbs2', 0.05 / EX), item("Lesser Jeweller's Orb", 'orbs2', 0.14 / EX)]
    expect(one(regal, 3)).toBe(true)
    expect(one(gaug, 3)).toBe(true)
    for (const it of cheap) {
      expect(one(it, 3)).toBe(false)
      // Soft to Semi-strict: still kept whatever its price.
      for (const n of [0, 1, 2]) expect(one(it, n)).toBe(true)
    }
    // Very strict: price decides (1 exalted a slot floor is 2 there).
    expect(one(regal, 4)).toBe(false)
    // Bigger stacks still step up by price: 7 Regals reach currency's Small (0.1c).
    expect(stacksFor(regal, scaled(defaultCurrency(), LV[4]))[0]).toBe(7)
  })

  it('PoE 1 is unchanged: Woke tuned keeps every currency item through Strict, price decides from Very strict', () => {
    setTuning('woke')
    for (const it of [item('Regal Orb', 'orbs', 0.5), item('Orb of Alchemy', 'orbs', 0.1), item('Scroll of Wisdom', 'orbs', 0.002), item('Orb of Transmutation', 'orbs', 0.05)]) {
      for (const n of [0, 1, 2, 3]) expect(one(it, n)).toBe(true)
    }
    expect(one(item('Scroll of Wisdom', 'orbs', 0.002), 4)).toBe(false)
  })

  it('PoE 2: a guessed price keeps the old rule (by price, a guess counting as 1 ex, at Strict)', () => {
    lootGame.value = 'poe2'
    setTuning('woke')
    expect(one(item('Scroll of Wisdom', 'orbs2', 0.01 / EX, { est: true }), 3)).toBe(false)
    expect(one(item('Scroll of Wisdom', 'orbs2', 0.01 / EX, { est: true }), 2)).toBe(true)
  })

  it('fragments keep their rule at Strict in both games', () => {
    setTuning('woke')
    const frag = item('Sacrifice at Dusk', 'fragother', 0.01, { cls: 'Map Fragments', type: 'fragments' })
    expect(one(frag, 3)).toBe(true)
    lootGame.value = 'poe2'
    expect(one(item('Breachstone', 'frag2', 0.05 / EX, { cls: 'Map Fragments', type: 'fragments' }), 3)).toBe(false)
  })

  it('Standard is unchanged: PoE 1 keeps every currency item through Very strict, PoE 2 through Semi-strict', () => {
    setTuning('std')
    const wis1 = item('Scroll of Wisdom', 'orbs', 0.002)
    for (const n of [0, 1, 2, 3, 4]) expect(one(wis1, n)).toBe(true)
    expect(one(wis1, 5)).toBe(false)
    lootGame.value = 'poe2'
    const wis2 = item('Scroll of Wisdom', 'orbs2', 0.01 / EX)
    expect(one(wis2, 2)).toBe(true)
    expect(one(wis2, 3)).toBe(false)
    // Regal at 0.22 ex goes by price at Strict in Standard (1 ex a slot).
    expect(one(item('Regal Orb', 'orbs2', 0.22 / EX), 3)).toBe(false)
  })
})
