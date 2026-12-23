// The PoE 2 Loot tab counts in chaos, like PoE 1 (Guy 2026-12-19), with its
// numbers in one place (loot-numbers2.ts). A Chaos Orb is 1, so it shows
// as Decent on currency's own steps, not hidden under the line, as it was
// when the tab counted two-hundredths of a divine and read it as 1.3 ex.
import { afterEach, describe, expect, it } from 'vitest'
import { lootGame, lootDivine, lootUnitChaos } from '@/web/woke/loot-filter/loot-game'
import { POE2_LOOT } from '@/web/woke/loot-filter/loot-numbers2'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { divReset } from '@/web/woke/loot-filter/currency-migrate'
import { rulerSmallMult, scaled, slotMult } from '@/web/woke/loot-filter/loot-strictness'
import { stepStarts } from '@/web/woke/loot-filter/loot-steps'
import { basePrice } from '@/web/woke/loot-filter/economy'
import { lookups2 } from '@/web/woke/loot-filter/prices2'
import { fullStack } from '@/web/woke/loot-filter/stack-sizes'

afterEach(() => { lootGame.value = 'poe1' })

const STRICT = '3-STRICT'
const VERY = '4-VERY-STRICT'
const UBER = '5-UBER-STRICT'

describe('PoE 2 Loot tab in chaos', () => {
  it('a loot unit is a chaos, and a divine its chaos price', () => {
    lootGame.value = 'poe2'
    expect(lootUnitChaos()).toBe(1)
    expect(lootDivine(19.3)).toBe(19.3)
    const { lookup } = lookups2({ exalt: lootUnitChaos()!, item: n => n === 'Chaos Orb' ? 1 : n === 'Divine Orb' ? 19.3 : null, unique: () => null, uniquesOn: () => [] })
    expect(basePrice(lookup, 'currency', 'Chaos Orb')).toBe(1)
    expect(lookup({ type: 'Currency' } as never, 'Divine Orb')?.chaos).toBe(19.3)
  })

  it('currency\'s own steps: 0.1c, 0.25c, 1c, 2.5c, 10c, held until Uber', () => {
    lootGame.value = 'poe2'
    const c = defaultCurrency()
    expect(c.rulers.currency).toEqual([0.1, 0.25, 1, 2.5, 10])
    for (const lv of [STRICT, VERY]) expect(stepStarts(scaled(c, lv), 'orbs2')).toEqual([0.1, 0.25, 1, 2.5, 10])
    // Uber: Small is gone (it starts where Normal does), Big to its floor.
    expect(stepStarts(scaled(c, UBER), 'orbs2')).toEqual([0.25, 0.25, 1, 4, 10])
    // A Chaos Orb (1c) is Decent at Very strict.
    const s = stepStarts(scaled(c, VERY), 'orbs2')
    expect(s[2] <= 1 && s[3] > 1).toBe(true)
  })

  it('a Small dragged on currency\'s ruler is stored as set until Uber (Guy: the handle snapped back)', () => {
    lootGame.value = 'poe2'
    for (const lv of [3, 4]) expect(rulerSmallMult('currency', lv)).toBe(1)
    expect(rulerSmallMult('orbs2', 4)).toBe(1)
    expect(rulerSmallMult('currency', 5)).toBe(2.5)
    // Other loot's Small follows Strictness.
    expect(rulerSmallMult('uniqplain', 4)).toBe(slotMult(4))
    lootGame.value = 'poe1'
    expect(rulerSmallMult('currency', 4)).toBe(slotMult(4))
  })

  it('Verisium stacks to 1000 in PoE 2, so its steps reach big piles', () => {
    lootGame.value = 'poe2'
    expect(fullStack('Verisium')).toBe(1000)
    // The two games' sizes differ, so PoE 2 never reads PoE 1's.
    expect(['Exalted Orb', 'Divine Orb', 'Omen of Refreshment', 'Greater Chaos Orb', 'Orb of Chance'].map(fullStack)).toEqual([20, 10, 10, 20, 10])
    lootGame.value = 'poe1'
    expect(fullStack('Verisium')).toBe(10)
  })

  it('other loot keeps where it was: Normal from 0.1c a slot at Strict, 0.2c at Very strict', () => {
    lootGame.value = 'poe2'
    const c = defaultCurrency()
    expect(stepStarts(scaled(c, STRICT), 'uniqplain')[0]).toBeCloseTo(0.1)
    expect(stepStarts(scaled(c, VERY), 'uniqplain')[0]).toBeCloseTo(0.2)
    expect(POE2_LOOT.from[0]).toBe(0.1)
  })

  it('saved before (exalts or 200ths of a divine): reset once to these defaults', () => {
    lootGame.value = 'poe2'
    const c = { ...defaultCurrency(), line: 2, from: [10, 30, 100, 600] as [number, number, number, number], rulers: {}, divV: 1 as const, items: { 'Chaos Orb': { price: 10 } } }
    divReset(c)
    expect(c.line).toBe(POE2_LOOT.line)
    expect(c.from).toEqual(POE2_LOOT.from)
    expect(c.rulers).toEqual({ currency: [0.1, 0.25, 1, 2.5, 10] })
    expect(c.items).toEqual({})
    expect(c.divV).toBe(2)
  })

  it('PoE 1 unchanged: chaos, its own built-in steps, no currency ruler', () => {
    const c = defaultCurrency()
    expect(c.line).toBe(0.2)
    expect(c.from).toEqual([1, 3, 10, 60])
    expect(c.rulers).toEqual({})
    expect(lootDivine(180)).toBe(180)
    expect(basePrice(() => null, 'currency', 'Chaos Orb')).toBe(1)
  })
})
