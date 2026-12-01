import { describe, expect, it } from 'vitest'
import { fitPoints, points, pointsText } from '@/web/woke/loot-filter/weight-samples'

describe('fitPoints', () => {
  it('makes rounded parts add up to the rounded total', () => {
    // ×1.5 (+5.85) and ×1.2 (+2.63): rounded alone they say +6 +3 = +9, the total is +8.
    const parts = [points(1.5), points(1.2)]
    const total = points(1.5 * 1.2)
    const out = fitPoints(parts, total)
    expect(out.reduce((s, p) => s + p, 0)).toBe(Math.round(total))
    expect(out).toEqual([6, 2])
  })
  it('handles negatives and many parts', () => {
    const mults = [0.7, 1.4, 0.85, 3, 0.35, 1.2]
    const parts = mults.map(points)
    const total = points(mults.reduce((a, b) => a * b, 1))
    const out = fitPoints(parts, total)
    expect(out.reduce((s, p) => s + p, 0)).toBe(Math.round(total))
    out.forEach((p, i) => expect(Math.abs(p - parts[i])).toBeLessThan(1))
  })
  it('leaves parts alone when they do not add up to the total', () => {
    expect(fitPoints([5.4, 3.3], 20)).toEqual([5.4, 3.3])
    expect(fitPoints([5, -Infinity], -Infinity)).toEqual([5, -Infinity])
  })
  it('keeps the display the same as pointsText when nothing needs moving', () => {
    expect(fitPoints([10, 20], 30).map(pointsText)).toEqual(['+10', '+20'])
  })
})
