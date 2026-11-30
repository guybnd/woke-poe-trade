// The one ruler's log scale (price-scale.ts): steps as wide as their prices.
import { describe, it, expect } from 'vitest'
import { scaleOf, xOf, vOf, segsOf } from '@/web/woke/loot-filter/price-scale'

const STARTS = [0.1, 1, 3, 10, 60]

describe('price scale', () => {
  it('runs from an eighth of Small to four times Tink', () => {
    const sc = scaleOf(STARTS)
    expect(sc.lo).toBeCloseTo(0.0125)
    expect(sc.hi).toBe(240)
    expect(xOf(sc, 0)).toBe(0)
    expect(xOf(sc, 1000)).toBe(100)
  })
  it('reads back the price at a spot', () => {
    const sc = scaleOf(STARTS)
    for (const v of [0.05, 1, 12, 200]) expect(vOf(sc, xOf(sc, v))).toBeCloseTo(v)
  })
  it('gives each step its price range, Faint first', () => {
    const sc = scaleOf(STARTS)
    const segs = segsOf(sc, STARTS, s => String(s), () => ({}))
    expect(segs.map(s => s.key)).toEqual([0, 1, 2, 3, 4, 5])
    expect(segs[0].a).toBe(0)
    expect(segs[5].b).toBe(100)
    for (let i = 1; i < segs.length; i++) expect(segs[i].a).toBeCloseTo(segs[i - 1].b)
    // Small (0.1c to 1c) is wider than Normal (1c to 3c).
    expect(segs[1].b - segs[1].a).toBeGreaterThan(segs[2].b - segs[2].a)
  })
})
