// Ctrl+Space's "dps ..." and "xp ..." answers (lookups/dps-xp.ts), PoE 1 and PoE 2.
import { describe, expect, it } from 'vitest'
import { dpsLookup, effectiveArea, poe1Xp, readDps, tierArea, xpLookup } from '@/web/woke/search/lookups/dps-xp'
import { xpMultiplier } from '@/web/woke/campaign/route-parse'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const ctx: LookupContext = { price: () => null, items: [], tools: new Set(), divine: 100, now: 0, league: null }

describe('dps', () => {
  it('"dps 45-87 1.5" is 99; "+ 10-20" adds the other damage', () => {
    expect(readDps('45-87 1.5')!.total).toBe(99)
    expect(readDps('45-87 + 10-20 1.5')!.total).toBe(121.5)
    expect(readDps('45 - 87 + 10 - 20 fire 1.5')!.ele).toBe(22.5)
  })
  it('the card names the total and copies it', () => {
    const [card] = dpsLookup('dps 45-87 1.5', ctx)
    expect(card.name).toBe('99.0 DPS')
    expect(card.actions[0]).toEqual({ label: 'Copy', copy: '99.0' })
    expect(card.sections[0].rows!.find(r => r.label === 'At 20% quality')!.value).toBe('118.8')
  })
  it('nothing for words it can\'t read or no attack speed', () => {
    expect(dpsLookup('dps 45-87', ctx)).toEqual([])
    expect(dpsLookup('dps zorp 1.5', ctx)).toEqual([])
    expect(dpsLookup('45-87 1.5', ctx)).toEqual([])
  })
})

describe('xp', () => {
  it('tiers: PoE 1 T16 is area 83, PoE 2 T15 is 79', () => {
    expect(tierArea('poe1', 16)).toBe(83)
    expect(tierArea('poe1', 1)).toBe(68)
    expect(tierArea('poe2', 15)).toBe(79)
  })
  it('PoE 1 counts area levels over 70 lower (the wiki\'s 71 -> 70.94, 78 -> 75.84)', () => {
    expect(effectiveArea(71)).toBeCloseTo(70.94, 2)
    expect(effectiveArea(78)).toBeCloseTo(75.84, 2)
    expect(effectiveArea(60)).toBe(60)
  })
  it('PoE 1 "xp 92 t16": the campaign tool\'s formula on the counted level', () => {
    expect(poe1Xp(92, 83)).toBeCloseTo(xpMultiplier(92, effectiveArea(83)), 10)
    const [card] = xpLookup('poe1')('xp 92 t16', ctx)
    expect(card.name).toBe(`${Math.round(poe1Xp(92, 83) * 100)}% experience`)
    expect(card.sub).toBe('level 92 · tier 16 (area 83)')
    expect(card.sections[0].rows!.map(r => r.label)).toEqual(['Area level', 'Counts as', 'Safe range', 'In tier 15', 'In tier 17'])
    expect(xpLookup('poe1')('xp 60 60', ctx)[0].name).toBe('100% experience')
  })
  it('PoE 2 gives the area level and gap, no percentage', () => {
    const [card] = xpLookup('poe2')('xp 92 t15', ctx)
    expect(card.name).toBe('Level 92 in tier 15')
    expect(card.sub).toBe('area level 79 · 13 over')
    expect(JSON.stringify(card)).not.toMatch(/\d%/)
    expect(xpLookup('poe2')('xp 92 t17', ctx)).toEqual([])
  })
})
