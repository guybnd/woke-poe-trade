// The one ruler's log scale (price-scale.ts): steps as wide as their prices.
import { describe, it, expect } from 'vitest'
import { scaleOf, xOf, vOf, segsOf, stepsShown, tilesOf } from '@/web/woke/loot-filter/price-scale'
import { defaultCurrency, scaled, stepStarts } from '@/web/woke/loot-filter/currency-weights'
import { LEVEL_IDS, LEVEL_NAMES } from '@/web/woke/loot-filter/strictness'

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

// Guy 2026-11-30 ("buggy as hell" at Uber plus): every step in exactly one
// tile, no gaps, no overlaps, at every Strictness.
describe('ruler tiles', () => {
  const minPx = (s: number, ghost: boolean, short: boolean) => (short ? 1 : (s === 0 ? 5 : 6)) * 8 + (ghost ? 28 : 42)
  for (const [lvl, id] of LEVEL_IDS.entries()) {
    for (const cat of ['', 'orbs', 'essences']) {
      it(`tiles cover 0..100 once per step at ${LEVEL_NAMES[lvl]}${cat ? `, ${cat}` : ''}`, () => {
        const eff = scaled(defaultCurrency(), id)
        const starts = stepStarts({ ...eff, rulers: {} }, cat)
        const lo = Math.min(0.1, starts[0] / 2)
        const hi = Math.max(150, starts[4] * 1.6)
        const t = tilesOf(starts, { width: 544, lo, hi, minPx })
        expect(t.tiles[0].a).toBe(0)
        expect(t.tiles[t.tiles.length - 1].b).toBe(100)
        for (let i = 1; i < t.tiles.length; i++) expect(t.tiles[i].a).toBeCloseTo(t.tiles[i - 1].b, 9)
        // One tile per step, Faint to Tink.
        expect(t.tiles.map(x => x.step).sort()).toEqual([0, 1, 2, 3, 4, 5])
        // Each at least as wide as its name, none cut short at 544px.
        for (const x of t.tiles) {
          expect(x.short).toBe(false)
          expect((x.b - x.a) / 100 * 544).toBeGreaterThanOrEqual(minPx(x.step, x.ghost, false) - 1e-6)
        }
        // One join per step that shows, left to right, on a tile edge.
        const { shown } = stepsShown(starts)
        expect(t.joins.map(j => j.step)).toEqual(shown)
        for (let i = 1; i < t.joins.length; i++) expect(t.joins[i].x).toBeGreaterThan(t.joins[i - 1].x)
        for (const j of t.joins) {
          expect(t.x(j.value)).toBeCloseTo(j.x, 6)
          expect(t.v(j.x)).toBeCloseTo(j.value, 6)
        }
      })
    }
  }
  it('puts squeezed steps side by side under the line', () => {
    // The line over Normal and Decent: Small and Normal squeezed out.
    const starts = [5.3, 5.3, 5.3, 10, 60]
    const t = tilesOf(starts, { width: 544, lo: 0.1, hi: 150, minPx })
    expect(t.tiles.map(x => `${x.step}${x.ghost ? 'g' : ''}`)).toEqual(['0', '1g', '2g', '3', '4', '5'])
    expect(t.joins.map(j => j.handle)).toEqual([0, 3, 4])
    expect(t.joins[0].x).toBe(t.tiles[2].b)
  })
  it('falls back to letters when the names cannot all fit', () => {
    const t = tilesOf([0.2, 1, 3, 10, 60], { width: 200, lo: 0.1, hi: 150, minPx })
    expect(t.tiles.some(x => x.short)).toBe(true)
    expect(t.tiles[t.tiles.length - 1].b).toBe(100)
  })
})
