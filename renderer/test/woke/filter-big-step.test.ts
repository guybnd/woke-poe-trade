// Big step (Guy 2026-12-18): in PoE 2 Big starts at 25 ex from Strict and
// 50 ex from Uber strict, kept in divines from 2026-12-19 (0.1 and 0.2 div,
// 20 and 40 loot units); PoE 1 keeps its prices. Unique Big no longer looks
// like Tink (white ground).
import { afterEach, describe, expect, it } from 'vitest'
import { currencyLook } from '@/web/woke/loot-filter/loot-looks'
import { scaled } from '@/web/woke/loot-filter/loot-strictness'
import { stepStarts } from '@/web/woke/loot-filter/loot-steps'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { lootGame } from '@/web/woke/loot-filter/loot-game'

afterEach(() => { lootGame.value = 'poe1' })

const bigAt = (strictness: string, rulers: Record<string, number[]> = {}) => {
  const c = scaled({ ...defaultCurrency(), rulers }, strictness)
  return { main: stepStarts(c)[3], tink: stepStarts(c)[4], ruler: rulers.uniqplain ? stepStarts(c, 'uniqplain')[3] : null }
}

describe('PoE 2 Big floor', () => {
  it('Big starts at 2c from Strict, 4c from Uber strict (in chaos, loot-numbers2.ts)', () => {
    lootGame.value = 'poe2'
    expect(bigAt('2-SEMI-STRICT').main).toBe(1)
    expect(bigAt('3-STRICT').main).toBe(2)
    expect(bigAt('4-VERYSTRICT').main).toBe(2)
    expect(bigAt('5-UBER-STRICT').main).toBe(4)
    expect(bigAt('6-UBER-PLUS-STRICT').main).toBe(4)
    // Tink (6c) stays above it.
    expect(bigAt('6-UBER-PLUS-STRICT').tink).toBe(6)
  })

  it('a 16 ex unique (The Coming Calamity, 1.15c at 13.9 ex a chaos) is under Big from Strict', () => {
    lootGame.value = 'poe2'
    expect(16 / 13.9).toBeLessThan(bigAt('3-STRICT').main)
  })

  it('a section ruler gets the same floor, a higher Big of your own stays', () => {
    lootGame.value = 'poe2'
    expect(bigAt('3-STRICT', { uniqplain: [0.02, 0.2, 0.5, 1.2, 4] }).ruler).toBe(2)
    expect(bigAt('5-UBER-STRICT', { uniqplain: [0.02, 0.2, 0.5, 1.2, 4] }).ruler).toBe(4)
    expect(bigAt('5-UBER-STRICT', { uniqplain: [0.02, 0.2, 0.5, 8, 20] }).ruler).toBe(8)
  })

  it('PoE 1 keeps Big where it is', () => {
    lootGame.value = 'poe1'
    expect(bigAt('3-STRICT').main).toBe(10)
    expect(bigAt('5-UBER-STRICT').main).toBe(10)
  })
})

describe('unique Big look', () => {
  for (const game of ['poe1', 'poe2'] as const) {
    it(`is not on Tink's white ground (${game})`, () => {
      lootGame.value = game
      const c = defaultCurrency()
      const big = currencyLook(4, 'uniqplain', c)
      expect(big.background?.slice(0, 3)).not.toEqual([255, 255, 255])
      expect(big.background?.slice(0, 3)).toEqual([125, 55, 15])
    })
  }
})
