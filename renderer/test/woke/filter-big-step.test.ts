// Big step (Guy 2026-12-18): in PoE 2 Big starts at 25 ex from Strict and
// 50 ex from Uber strict, kept in divines from 2026-12-19 (0.1 and 0.2 div,
// 20 and 40 loot units); PoE 1 keeps its prices. Unique Big no longer looks
// like Tink (white ground).
import { afterEach, describe, expect, it } from 'vitest'
import { currencyLook, scaled, stepStarts } from '@/web/woke/loot-filter/currency-weights'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { lootGame } from '@/web/woke/loot-filter/loot-game'

afterEach(() => { lootGame.value = 'poe1' })

const bigAt = (strictness: string, rulers: Record<string, number[]> = {}) => {
  const c = scaled({ ...defaultCurrency(), rulers }, strictness)
  return { main: stepStarts(c)[3], tink: stepStarts(c)[4], ruler: rulers.uniqplain ? stepStarts(c, 'uniqplain')[3] : null }
}

describe('PoE 2 Big floor', () => {
  it('Big starts at 0.1 div from Strict, 0.2 div from Uber strict', () => {
    lootGame.value = 'poe2'
    expect(bigAt('2-SEMI-STRICT').main).toBe(10)
    expect(bigAt('3-STRICT').main).toBe(20)
    expect(bigAt('4-VERYSTRICT').main).toBe(20)
    expect(bigAt('5-UBER-STRICT').main).toBe(40)
    expect(bigAt('6-UBER-PLUS-STRICT').main).toBe(40)
    // Tink (60) stays above it.
    expect(bigAt('6-UBER-PLUS-STRICT').tink).toBe(60)
  })

  it('a 16 ex unique (The Coming Calamity) is under Big from Strict', () => {
    lootGame.value = 'poe2'
    expect(16).toBeLessThan(bigAt('3-STRICT').main)
  })

  it('a section ruler gets the same floor, a higher Big of your own stays', () => {
    lootGame.value = 'poe2'
    expect(bigAt('3-STRICT', { uniqplain: [0.2, 2, 5, 12, 40] }).ruler).toBe(20)
    expect(bigAt('5-UBER-STRICT', { uniqplain: [0.2, 2, 5, 12, 40] }).ruler).toBe(40)
    expect(bigAt('5-UBER-STRICT', { uniqplain: [0.2, 2, 5, 80, 200] }).ruler).toBe(80)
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
