// Session analytics follows the app's one price unit (pick a1 B): a fresh
// profile reads in each game's default unit, and Divines when picked.
import { describe, expect, it } from 'vitest'
import { analyticsUnit } from '@/web/woke/analytics/analytics-unit'
import { priceUnitFor, setPriceUnitFor } from '@/web/woke/ui/price-unit'

describe('Session analytics unit', () => {
  it('PoE 1 fresh profile reads in chaos, the shared default', () => {
    expect(analyticsUnit(priceUnitFor({}, 'poe1'))).toBe('chaos')
  })
  it('PoE 2 fresh profile reads in its small unit (exalts)', () => {
    expect(priceUnitFor({}, 'poe2')).toBe('ex')
    expect(analyticsUnit(priceUnitFor({}, 'poe2'))).toBe('chaos')
  })
  it('Divines picked in either game reads in div', () => {
    for (const game of ['poe1', 'poe2'] as const) {
      const config = {}
      setPriceUnitFor(config, game, 'div')
      expect(analyticsUnit(priceUnitFor(config, game))).toBe('div')
    }
  })
})
