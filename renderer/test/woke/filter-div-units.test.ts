// The Loot tab kept in divines (Guy's picks, 2026-12-19): PoE 2's steps and
// floors are in loot units, a two-hundredth of a divine, so they stay put as
// exalts lose value; shown and typed in the player's unit; your own PoE 2
// steps saved in exalts reset to the defaults once (pick move C).
import { afterEach, describe, expect, it } from 'vitest'
import { lootGame, lootDivine, lootFromShown, lootPriceText, lootToShown, lootUnit, lootUnitChaos, LOOT_PER_DIV2 } from '@/web/woke/loot-filter/loot-game'
import { lookups2 } from '@/web/woke/loot-filter/prices2'
import { divReset, defaultCurrency, normalizeCurrency } from '@/web/woke/loot-filter/currency-weights'
import { setDivineRate, setExaltRate, setSmallUnitPick } from '@/web/woke/ui/small-unit'

// poe.ninja PoE 2, 2026-12-19: 1 div = 19.7 chaos = 275 exalted.
const DIV2 = 19.7
const EX2 = 19.7 / 275

afterEach(() => { lootGame.value = 'poe1'; setSmallUnitPick('ex'); setDivineRate(undefined); setExaltRate(undefined) })

describe('the loot unit', () => {
  it('PoE 2: a two-hundredth of a divine, however many exalts a divine is', () => {
    lootGame.value = 'poe2'
    expect(lootUnitChaos(DIV2)).toBeCloseTo(DIV2 / 200)
    expect(lootDivine(DIV2)).toBe(LOOT_PER_DIV2)
    // A Divine Orb is 200 loot units and an Exalted Orb about 0.73 of one.
    const { lookup } = lookups2({ exalt: lootUnitChaos(DIV2)!, item: n => n === 'Divine Orb' ? DIV2 : n === 'Exalted Orb' ? EX2 : null, unique: () => null, uniquesOn: () => [] })
    expect(lookup({ type: 'Currency' } as never, 'Divine Orb')?.chaos).toBeCloseTo(200)
    expect(lookup({ type: 'Currency' } as never, 'Exalted Orb')?.chaos).toBeCloseTo(200 / 275)
  })

  it('PoE 1: chaos, as before', () => {
    expect(lootUnitChaos(180)).toBe(1)
    expect(lootDivine(180)).toBe(180)
  })
})

describe('shown and typed in your unit', () => {
  it('PoE 2 Exalted: Strict\'s 1-a-slot floor reads 1.4 ex today', () => {
    lootGame.value = 'poe2'
    setExaltRate(EX2); setDivineRate(DIV2); setSmallUnitPick('ex')
    expect(lootUnit()).toBe('ex')
    expect(lootPriceText(1)).toBe('1.4 ex')
    expect(lootFromShown(lootToShown(20))).toBeCloseTo(20)
  })

  it('PoE 2 Divines and Chaos', () => {
    lootGame.value = 'poe2'
    setExaltRate(EX2); setDivineRate(DIV2)
    setSmallUnitPick('div')
    expect(lootUnit()).toBe('div')
    expect(lootPriceText(20)).toBe('0.1 div')
    expect(lootPriceText(1)).toBe('0.005 div')
    setSmallUnitPick('chaos')
    expect(lootPriceText(20)).toBe('2c')
  })

  it('PoE 1 Divines: 45c reads 0.25 div; Chaos as before', () => {
    setDivineRate(180)
    setSmallUnitPick('chaos')
    expect(lootPriceText(45)).toBe('45c')
    setSmallUnitPick('div')
    expect(lootPriceText(45)).toBe('0.25 div')
    expect(lootFromShown(0.25)).toBeCloseTo(45)
  })

  it('before poe.ninja is in: the loot unit as is', () => {
    lootGame.value = 'poe2'
    setSmallUnitPick('div')
    expect(lootPriceText(3)).toBe('3 ex')
  })
})

describe('your PoE 2 prices saved in exalts', () => {
  it('reset to the defaults once; the rest of your settings stay', () => {
    const c = normalizeCurrency({ ...defaultCurrency(), line: 0.5, from: [2, 6, 20, 90], rulers: { orbs2: [0.1, 1, 2, 5, 40] }, bias: { orbs: 120 }, items: { 'Orb of Annulment': { price: 70, step: 4 }, 'Chaos Orb': { price: 5 } } })
    expect(c.divV).toBeUndefined()
    divReset(c)
    const d = defaultCurrency()
    expect(c.line).toBe(d.line)
    expect(c.from).toEqual(d.from)
    expect(c.rulers).toEqual({})
    expect(c.bias).toEqual({ orbs: 120 })
    expect(c.items).toEqual({ 'Orb of Annulment': { step: 4 } })
    expect(c.divV).toBe(1)
    // Saved and loaded again: not reset a second time.
    c.line = 0.3
    const again = normalizeCurrency(JSON.parse(JSON.stringify(c)))
    divReset(again)
    expect(again.line).toBe(0.3)
  })
})
