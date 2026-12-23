// From Uber no currency shows Small, in both games and both tunings (Guy
// 2026-12-23: "uber should hide 'small' currency"). Louder currency, other
// sections and an item you set yourself stay.
import { afterEach, describe, expect, it } from 'vitest'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import type { CurrencySettings } from '@/web/woke/loot-filter/currency-settings'
import type { CurrencyItem } from '@/web/woke/loot-filter/loot-item'
import { stacksFor, stepOfPile } from '@/web/woke/loot-filter/loot-steps'
import { rulerSmallMult, scaled } from '@/web/woke/loot-filter/loot-strictness'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { setTuning, TUNING_IDS } from '@/web/woke/loot-filter/tuning'

afterEach(() => { lootGame.value = 'poe1'; setTuning(null) })

const VERY = '4-VERY-STRICT'
const LEVELS = ['5-UBER-STRICT', '6-UBER-PLUS-STRICT']
const orb = (cat: string, chaos: number, more: Partial<CurrencyItem> = {}) => ({ name: 'An Orb', cat, type: 'currency', chaos, full: 20, est: false, ...more }) as CurrencyItem
const step = (it: CurrencyItem, c: CurrencySettings, level: string, stack = 1) => stepOfPile(stacksFor(it, scaled(c, level)), stack)
const piles = Array.from({ length: 20 }, (_, i) => i + 1)
const CAT = { poe1: 'orbs', poe2: 'orbs2' } as const

for (const game of ['poe1', 'poe2'] as const) {
  describe.each(TUNING_IDS)(`${game}, %s`, tuning => {
    it('no price and no pile lands on Small; Very strict still has it', () => {
      lootGame.value = game
      setTuning(tuning)
      const c = defaultCurrency()
      for (const level of LEVELS) {
        for (const est of [false, true]) {
          for (let chaos = 0.01; chaos < 8; chaos *= 1.15) {
            for (const k of piles) expect(step(orb(CAT[game], chaos, { est }), c, level, k), `${level} ${chaos} x${k}`).not.toBe(1)
          }
        }
      }
      expect(step(orb(CAT[game], game === 'poe1' ? 0.95 : 0.2), c, VERY)).toBe(1)
      // Normal and up still show.
      expect(step(orb(CAT[game], 4.5), c, LEVELS[1])).toBeGreaterThan(1)
    })

    it('an item you keep yourself still shows', () => {
      lootGame.value = game
      setTuning(tuning)
      const c = { ...defaultCurrency(), items: { 'An Orb': { min: 1 as const } } }
      expect(step(orb(CAT[game], 0.05), c, LEVELS[0])).toBe(1)
    })
  })
}

it('PoE 2: 0.2 to 0.25c hides at Uber; Small lowered on the ruler brings it back', () => {
  lootGame.value = 'poe2'
  const c = defaultCurrency()
  expect([0.2, 0.22, 0.249].map(p => step(orb('orbs2', p), c, LEVELS[0]))).toEqual([0, 0, 0])
  expect(step(orb('orbs2', 0.25), c, LEVELS[0])).toBe(2)
  const mine = { ...c, rulers: { ...c.rulers, currency: [0.1 / rulerSmallMult('currency', 5), 0.25, 1, 2.5, 10] } }
  expect(step(orb('orbs2', 0.12), mine, LEVELS[0])).toBe(1)
  expect(step(orb('orbs2', 0.05, { est: true }), mine, LEVELS[0])).toBe(1)
})

it('PoE 2: an item with no price at all still shows (Guy 2026-12-18)', () => {
  lootGame.value = 'poe2'
  for (const level of LEVELS) expect(step(orb('orbs2', 0.3, { est: true, none: true }), defaultCurrency(), level)).toBeGreaterThan(0)
})

it('fragments keep their Small', () => {
  lootGame.value = 'poe1'
  setTuning('std')
  expect(step(orb('invites', 0.3), defaultCurrency(), LEVELS[0])).toBe(1)
})
