import { describe, expect, it } from 'vitest'
import { TOUR_STEPS } from '@/web/woke/price-insight/tour-steps'

describe('price check tour', () => {
  it('goes mods, price, listing', () => {
    expect(TOUR_STEPS.map(s => s.id)).toEqual(['mods', 'price', 'listing'])
  })
})
