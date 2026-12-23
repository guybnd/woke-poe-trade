// Steps Strictness squeezes out (Guy 2026-11-30): stepStarts holds every step
// at the line; stepStartsRaw keeps each at its own price, for the rulers.
import { describe, it, expect } from 'vitest'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { stepStarts, stepStartsRaw } from '@/web/woke/loot-filter/loot-steps'

describe('step starts at their own price', () => {
  it('a high line squeezes Small and Normal out of stepStarts, not stepStartsRaw', () => {
    const c = { ...defaultCurrency(), line: 5 }
    expect(stepStarts(c)).toEqual([5, 5, 5, 10, 60])
    expect(stepStartsRaw(c)).toEqual([5, 1, 3, 10, 60])
  })
  it('keeps a section ruler as it is', () => {
    const c = { ...defaultCurrency(), rulers: { orbs: [4, 2, 3, 10, 60] } }
    expect(stepStartsRaw(c, 'orbs')).toEqual([4, 2, 3, 10, 60])
  })
})
