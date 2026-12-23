// The Loot tab counts in chaos in both games (Guy 2026-12-19), shown and typed
// in the player's unit; your own PoE 2 steps saved before (in exalts or in
// two-hundredths of a divine) reset to the defaults once.
import { afterEach, describe, expect, it } from 'vitest'
import { lootGame, lootFromShown, lootPriceText, lootToShown, lootUnit } from '@/web/woke/loot-filter/loot-game'
import { divReset } from '@/web/woke/loot-filter/currency-migrate'
import { defaultCurrency, normalizeCurrency } from '@/web/woke/loot-filter/currency-settings'
import { setDivineRate, setExaltRate, setSmallUnitPick } from '@/web/woke/ui/small-unit'

// poe.ninja PoE 2, 2026-12-19: 1 div = 19.3 chaos, 1 chaos = 13.9 ex.
const DIV2 = 19.3
const EX2 = 1 / 13.9

afterEach(() => { lootGame.value = 'poe1'; setSmallUnitPick('ex'); setDivineRate(undefined); setExaltRate(undefined) })

describe('shown and typed in your unit', () => {
  it('PoE 2 Exalted: a chaos reads 13.9 ex', () => {
    lootGame.value = 'poe2'
    setExaltRate(EX2); setDivineRate(DIV2); setSmallUnitPick('ex')
    expect(lootUnit()).toBe('ex')
    expect(lootPriceText(1)).toBe('14 ex')
    expect(lootPriceText(0.1)).toBe('1.4 ex')
    expect(lootFromShown(lootToShown(2.5))).toBeCloseTo(2.5)
  })

  it('PoE 2 Divines and Chaos', () => {
    lootGame.value = 'poe2'
    setExaltRate(EX2); setDivineRate(DIV2)
    setSmallUnitPick('div')
    expect(lootUnit()).toBe('div')
    expect(lootPriceText(DIV2 / 10)).toBe('0.1 div')
    setSmallUnitPick('chaos')
    expect(lootPriceText(2.5)).toBe('2.5c')
  })

  it('PoE 1 Divines: 45c reads 0.25 div; Chaos as before', () => {
    setDivineRate(180)
    setSmallUnitPick('chaos')
    expect(lootPriceText(45)).toBe('45c')
    setSmallUnitPick('div')
    expect(lootPriceText(45)).toBe('0.25 div')
    expect(lootFromShown(0.25)).toBeCloseTo(45)
  })

  it('before poe.ninja is in: chaos', () => {
    lootGame.value = 'poe2'
    setSmallUnitPick('div')
    expect(lootPriceText(3)).toBe('3c')
  })
})

describe('your PoE 2 prices saved before the Loot tab counted in chaos', () => {
  it('reset to the defaults once; the rest of your settings stay', () => {
    lootGame.value = 'poe2'
    const c = normalizeCurrency({ ...defaultCurrency(), line: 0.5, from: [2, 6, 20, 90], rulers: { orbs2: [0.1, 1, 2, 5, 40] }, bias: { orbs: 120 }, items: { 'Orb of Annulment': { price: 70, step: 4 }, 'Chaos Orb': { price: 5 } }, divV: 1 })
    expect(c.divV).toBe(1)
    divReset(c)
    const d = defaultCurrency()
    expect(c.line).toBe(d.line)
    expect(c.from).toEqual(d.from)
    expect(c.rulers).toEqual(d.rulers)
    expect(c.bias).toEqual({ orbs: 120 })
    expect(c.items).toEqual({ 'Orb of Annulment': { step: 4 } })
    expect(c.divV).toBe(2)
    // Saved and loaded again: not reset a second time.
    c.line = 0.3
    const again = normalizeCurrency(JSON.parse(JSON.stringify(c)))
    divReset(again)
    expect(again.line).toBe(0.3)
  })
})
