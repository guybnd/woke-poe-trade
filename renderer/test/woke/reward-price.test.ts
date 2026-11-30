import { describe, expect, it } from 'vitest'
import { rewardPrice } from '@/web/woke/shared/reward-price'

describe('rewardPrice', () => {
  it('takes a unique\'s own row as it is', () => {
    expect(rewardPrice([{ chaos: 9000 }, { variant: '6L', chaos: 20000 }])).toEqual({ chaos: 9000 })
    expect(rewardPrice([{ variant: 'Leather Belt', chaos: 9000 }])).toEqual({ chaos: 9000 })
  })

  it('averages a unique poe.ninja prices by roll only, as an estimate', () => {
    // Mageblood, 2026-11-30: the cheapest roll alone said 85 div for The Apothecary.
    const rows = [
      { variant: '5 Flasks, Heavy Belt', chaos: 390166 },
      { variant: '4 Flasks, Heavy Belt', chaos: 40725 },
      { variant: '3 Flasks, Heavy Belt', chaos: 28576 },
      { variant: '2 Flasks, Heavy Belt', chaos: 12924 }
    ]
    const p = rewardPrice(rows)!
    expect(Math.round(p.chaos)).toBe(118098)
    expect(p.approx).toContain('average of its 4 kinds')
  })

  it('leaves linked copies and Relics out, unless nothing else is priced', () => {
    expect(rewardPrice([{ variant: 'Vaal Axe, 6L', chaos: 500 }, { variant: 'Vaal Axe', chaos: 40 }, { variant: 'Relic', chaos: 900 }])).toEqual({ chaos: 40 })
    expect(rewardPrice([{ variant: 'Vaal Axe, 6L', chaos: 500 }])).toEqual({ chaos: 500 })
  })

  it('prices a corrupted reward as a clean copy, as an estimate', () => {
    expect(rewardPrice([{ chaos: 9000 }], true)).toEqual({ chaos: 9000, approx: 'Corrupted: priced as a clean copy' })
  })

  it('has no price without a priced row', () => {
    expect(rewardPrice([])).toBeNull()
    expect(rewardPrice([{ chaos: 0 }])).toBeNull()
  })
})
