// Strictness as a min price per inventory slot (Guy's pick F1, 2026-11-29):
// 0.05 · 0.1 · 0.2 · 0.42 · 0.9 · 1.9 · 4c a slot from Soft to Uber plus;
// Normal, Decent, Big and Tink stay at the ruler's prices on every level.
import { describe, it, expect } from 'vitest'
import { SLOT_FLOOR, scaled, slotMult } from '@/web/woke/loot-filter/loot-strictness'
import { defaultCurrency, normalizeCurrency } from '@/web/woke/loot-filter/currency-settings'
import { slotFollows } from '@/web/woke/loot-filter/currency-migrate'
import { slotWeight, slotsOf, stacksFor } from '@/web/woke/loot-filter/loot-steps'
import type { CurrencyItem } from '@/web/woke/loot-filter/loot-item'
import { mergeParts } from '@/web/woke/loot-filter/share-parts'
import { defaultPresets, normalizePresets } from '@/web/woke/loot-filter/presets'
import { lootGame } from '@/web/woke/loot-filter/loot-game'

const LV = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']
const uniq = (chaos: number, size: string) => ({ name: 'Kaom\'s Heart', cls: 'Rarity Unique', type: 'uniques', tier: 't3', cat: 'uniqplain', chaos, full: 1, size }) as CurrencyItem
const orb = (chaos: number) => ({ name: 'Orb of Annulment', cat: 'orbs', type: 'currency', chaos, full: 20, est: false }) as CurrencyItem
// The step a single item gets (0 hidden).
const stepOf = (it: CurrencyItem, c: ReturnType<typeof scaled>) => { const s = stacksFor(it, c); let k = 0; s.forEach((at, i) => { if (at != null && at <= 1) k = i + 1 }); return k }

describe('per slot', () => {
  it('only Small follows Strictness', () => {
    const c = defaultCurrency()
    LV.forEach((lv, i) => {
      const s = scaled(c, lv)
      expect(s.line).toBeCloseTo(SLOT_FLOOR[i])
      expect(s.from).toEqual([1, 3, 10, 60])
      expect(s.sizeOn).toBe(false)
    })
    expect(slotMult(2)).toBe(1)
    expect(slotsOf(uniq(1, '2x4'))).toBe(8)
    expect(slotsOf(orb(1))).toBe(1)
  })
  it('Uber plus: a 1x1 shows from 4c, a 2x4 from 32c, at the step its price says', () => {
    const s = scaled(defaultCurrency(), LV[6])
    expect(stepOf(orb(3.9), s)).toBe(0)
    expect(stepOf(orb(4.2), s)).toBe(3)
    expect(stepOf(uniq(20, '2x4'), s)).toBe(0)
    expect(stepOf(uniq(40, '2x4'), s)).toBe(4)
    expect(stepOf(uniq(30, '2x3'), s)).toBe(4)
    expect(stepOf(uniq(10, '2x3'), s)).toBe(0)
    // Semi-strict: a 2x4 shows from 1.6c.
    const ss = scaled(defaultCurrency(), LV[2])
    expect(stepOf(uniq(1.5, '2x4'), ss)).toBe(0)
    expect(stepOf(uniq(2, '2x4'), ss)).toBe(2)
  })
  it('settings saved before stay where they were at the filter\'s level', () => {
    const old = normalizeCurrency({ on: true, line: 0.3, from: [1.6, 3.2, 10, 60], rulers: { essences: [0.5, 2, 4, 8, 100] } })
    expect(old.slotV).toBe(0)
    const before = scaled(old, LV[4])
    slotFollows(old, LV[4])
    expect(old.slotV).toBe(1)
    const after = scaled(old, LV[4])
    expect(after.line).toBeCloseTo(before.line, 2)
    after.from.forEach((f, i) => expect(f).toBeCloseTo(before.from[i], 1))
    after.rulers.essences.forEach((f, i) => expect(f).toBeCloseTo(before.rulers.essences[i], 1))
    // Defaults take the new ladder.
    const dflt = normalizeCurrency({ on: true })
    slotFollows(dflt, LV[4])
    expect(dflt.line).toBe(0.2)
    expect(dflt.from).toEqual([1, 3, 10, 60])
    expect(normalizeCurrency(undefined).slotV).toBe(1)
    expect(normalizeCurrency(old).slotV).toBe(1)
  })
  it('an old share code is moved to per slot before it is merged, so no page mixes scales', () => {
    const mine = defaultPresets()
    const old = normalizePresets({ currency: { on: true, line: 0.3, from: [1.6, 3.2, 10, 60], rulers: { uniqplain: [0.5, 2, 4, 8, 100] } } } as never)
    expect(old.currency.slotV).toBe(0)
    const out = mergeParts(mine, old, ['uniques'], () => undefined, LV[4])
    expect(out.currency.slotV).toBe(1)
    // 0.5 at Very strict was 0.775c shown; per slot it still is.
    expect(scaled(out.currency, LV[4]).rulers.uniqplain[0]).toBeCloseTo(0.775, 2)
    expect(out.currency.rulers.uniqplain.slice(1)).toEqual([3.1, 6.2, 12.4, 155])
  })
  it('PoE 2 (Guy 2026-12-15): from Strict cheap currency goes, and an item shows from 1 exalted a slot; PoE 1 keeps its own', () => {
    const wisdom = { ...orb(0.002), name: 'Scroll of Wisdom' } as CurrencyItem
    const c = defaultCurrency()
    // PoE 1: every currency item still shows through Strict.
    expect(stepOf(wisdom, scaled(c, LV[3]))).toBeGreaterThan(0)
    lootGame.value = 'poe2'
    try {
      expect(stepOf(wisdom, scaled(c, LV[2]))).toBeGreaterThan(0)
      expect(stepOf(wisdom, scaled(c, LV[3]))).toBe(0)
      expect(scaled(c, LV[3]).line).toBeCloseTo(1)
      expect(stepOf(orb(1), scaled(c, LV[3]))).toBeGreaterThan(0)
      expect(stepOf(orb(0.9), scaled(c, LV[3]))).toBe(0)
      expect(scaled(c, LV[4]).line).toBeCloseTo(2)
    } finally { lootGame.value = 'poe1' }
  })
  it('PoE 2 (Guy 2026-12-15): a big item needs the square root of its slots, not one price a slot; PoE 1 keeps one a slot', () => {
    const c = defaultCurrency()
    // PoE 1: a 2x4 still needs 8 times Small's price.
    expect(slotWeight(uniq(1, '2x4'))).toBe(8)
    const p1 = scaled(c, LV[6])
    expect(stepOf(uniq(20, '2x4'), p1)).toBe(0)
    lootGame.value = 'poe2'
    try {
      expect(slotWeight(uniq(1, '2x2'))).toBe(2)
      expect(slotWeight(uniq(1, '2x4'))).toBeCloseTo(Math.SQRT2 * 2)
      expect(slotWeight(orb(1))).toBe(1)
      const s = scaled(c, LV[3])
      // Strict, 1 ex a slot: a 2x4 at 5.3 ex shows at Decent (it needed 8 ex
      // before); under 2.83 ex it stays hidden.
      expect(stepOf(uniq(5.3, '2x4'), s)).toBe(3)
      expect(stepOf(uniq(3.6, '2x4'), s)).toBeGreaterThan(0)
      expect(stepOf(uniq(2.7, '2x4'), s)).toBe(0)
      // A 2x2 or 1x4 from 2 ex, a 1x3 from 1.73 ex.
      expect(stepOf(uniq(2.6, '2x2'), s)).toBeGreaterThan(0)
      expect(stepOf(uniq(1.9, '1x4'), s)).toBe(0)
      expect(stepOf(uniq(1.8, '1x3'), s)).toBeGreaterThan(0)
      expect(stepOf(uniq(1.6, '1x3'), s)).toBe(0)
    } finally { lootGame.value = 'poe1' }
  })
})
