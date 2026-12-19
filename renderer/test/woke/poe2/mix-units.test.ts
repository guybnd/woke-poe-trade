// PoE 2 with Chaos picked mixes by size (Guy 2026-12-19): under 1c reads in
// exalts, 1c and up in chaos, a divine and up in divines. Exalted and Divines
// keep one unit; PoE 1 has no exalt rate and is unchanged.
import { afterEach, describe, expect, it } from 'vitest'
import { formatChaos, formatPrice, formatPriceSmall } from '@/web/woke/ui/format'
import { exaltFor, setDivineRate, setExaltRate, setSmallUnitPick } from '@/web/woke/ui/small-unit'
import { lootGame, lootFromShown, lootIn, lootPriceText, lootToShown, lootUnit } from '@/web/woke/loot-filter/loot-game'

// poe.ninja PoE 2, 2026-12-19: 1 div = 19.3 chaos, 1 chaos = 13.9 ex.
const DIV = 19.3
const EX = 1 / 13.9

afterEach(() => { lootGame.value = 'poe1'; setSmallUnitPick('ex'); setDivineRate(undefined); setExaltRate(undefined) })

describe('PoE 2, Chaos picked', () => {
  const chaos2 = () => { lootGame.value = 'poe2'; setExaltRate(EX); setDivineRate(DIV); setSmallUnitPick('chaos') }

  it('prices: under 1c in ex, then chaos, then div', () => {
    chaos2()
    expect(formatPrice(0.1)).toBe('1.4 ex')
    expect(formatPrice(2.5)).toBe('2.5 c')
    expect(formatPrice(40)).toBe('2.1 div')
    // A column keeps chaos; an Exalted Orb's own price (exaltFor: 0) stays chaos.
    expect(formatPriceSmall(0.1)).toBe('0.1 c')
    expect(formatChaos(EX, DIV, 'auto', exaltFor('Exalted Orb'))).toBe('0.07 c')
    // Anything else worth one exalt reads 1 ex; a loss reads the same way.
    expect(formatPrice(EX)).toBe('1 ex')
    expect(formatChaos(-0.1, DIV)).toBe('-1.4 ex')
  })

  it('the Loot tab: the unit follows the price, and typing reads in the unit shown', () => {
    chaos2()
    expect(lootPriceText(0.1)).toBe('1.4 ex')
    expect(lootPriceText(0.25)).toBe('3.5 ex')
    expect(lootPriceText(1)).toBe('1c')
    expect(lootPriceText(2.5)).toBe('2.5c')
    expect(lootUnit(0.1)).toBe('ex')
    expect(lootUnit(1)).toBe('c')
    expect(lootToShown(0.1)).toBeCloseTo(1.39)
    // 2 typed beside an exalt price is 2 ex; beside a chaos price 2c.
    expect(lootFromShown(2, 'ex')).toBeCloseTo(2 * EX)
    expect(lootFromShown(2, 'c')).toBe(2)
    expect(lootIn(1, 'ex')).toBeCloseTo(13.9)
  })
})

describe('one unit elsewhere', () => {
  it('PoE 2 Exalted: all in ex', () => {
    lootGame.value = 'poe2'; setExaltRate(EX); setDivineRate(DIV); setSmallUnitPick('ex')
    expect(lootPriceText(2.5)).toBe('35 ex')
    expect(formatPrice(2.5)).toBe('35 ex')
  })

  it('PoE 1 Chaos: no exalts, 0.1c stays chaos', () => {
    setDivineRate(180); setSmallUnitPick('chaos')
    expect(lootPriceText(0.1)).toBe('0.1c')
    expect(formatPrice(0.1)).toBe('0.1 c')
  })
})
