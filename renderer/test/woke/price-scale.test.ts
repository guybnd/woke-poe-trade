// The one ruler's log scale (price-scale.ts): steps as wide as their prices.
import { describe, it, expect } from 'vitest'
import { scaleOf, xOf, vOf, segsOf, stepsShown, tilesOf } from '@/web/woke/loot-filter/price-scale'
import { defaultCurrency, scaled, stepStarts, stepStartsRaw } from '@/web/woke/loot-filter/currency-weights'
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

// Guy 2026-11-30 ("buggy as hell" at Uber plus, then "dragging just resets
// it"): every step in exactly one tile, no gaps, no overlaps, each as wide as
// its prices give it, at every Strictness; a drag lands where it was dropped.
describe('ruler tiles', () => {
  const minPx = (s: number, ghost: boolean, short: boolean) => (short ? 1 : (s === 0 ? 5 : 6)) * 8 + (ghost ? 28 : 42)
  const W = 544
  const layout = (starts: number[], own?: number[]) => tilesOf(starts, { width: W, lo: Math.min(0.1, starts[0] / 2, ...(own ?? []).map(v => v / 2)), hi: Math.max(150, starts[4] * 1.6), minPx, own })
  // The main ruler's drop: a price set on a handle, the steps kept in order.
  const setAt = (starts: number[], h: number, v: number) => {
    const n = [...starts]
    n[h] = v
    for (let j = h + 1; j < 5; j++) n[j] = Math.max(n[j], v)
    for (let j = h - 1; j >= 0; j--) n[j] = Math.min(n[j], v)
    return n
  }
  for (const [lvl, id] of LEVEL_IDS.entries()) {
    for (const cat of ['', 'orbs', 'essences']) {
      const eff = scaled(defaultCurrency(), id)
      const starts = stepStarts({ ...eff, rulers: {} }, cat)
      const own = stepStartsRaw({ ...eff, rulers: {} }, cat)
      it(`tiles cover 0..100 once per step at ${LEVEL_NAMES[lvl]}${cat ? `, ${cat}` : ''}`, () => {
        const t = layout(starts, own)
        expect(t.tiles[0].a).toBe(0)
        expect(t.tiles[t.tiles.length - 1].b).toBe(100)
        for (let i = 1; i < t.tiles.length; i++) expect(t.tiles[i].a).toBeCloseTo(t.tiles[i - 1].b, 9)
        expect(t.tiles.map(x => x.step).sort()).toEqual([0, 1, 2, 3, 4, 5])
        // Never narrower than its letter.
        for (const x of t.tiles) expect((x.b - x.a) / 100 * W).toBeGreaterThanOrEqual(minPx(x.step, x.ghost, true) - 1e-6)
        const { shown } = stepsShown(starts)
        expect(t.joins.map(j => j.step)).toEqual(shown)
        for (let i = 1; i < t.joins.length; i++) expect(t.joins[i].x).toBeGreaterThan(t.joins[i - 1].x)
        for (const j of t.joins) {
          expect(t.x(j.value)).toBeCloseTo(j.x, 6)
          expect(t.v(j.x)).toBeCloseTo(j.value, 6)
        }
      })
      it(`a dragged handle stays where it was dropped at ${LEVEL_NAMES[lvl]}${cat ? `, ${cat}` : ''}`, () => {
        const t = layout(starts, own)
        for (let i = 1; i < t.joins.length; i++) {
          const j = t.joins[i]
          const next = t.joins[i + 1]?.x ?? 100
          // Drop it a third of the way to the next join.
          const p = j.x + (next - j.x) / 3
          const v = t.v(p)
          const after = layout(setAt(starts, j.handle, v), own)
          const moved = after.joins.find(k => k.handle === j.handle)!
          expect(Math.abs(moved.x - p)).toBeLessThan(4)
        }
      })
    }
  }
  it('gives a squeezed step the width its own prices would', () => {
    // The line (5.3c) over Small's own 0.42c and Normal's own 1c and Decent's 3c.
    const starts = [5.3, 5.3, 5.3, 10, 60]
    const own = [0.42, 1, 3, 10, 60]
    const t = layout(starts, own)
    expect(t.tiles.map(x => `${x.step}${x.ghost ? 'g' : ''}`)).toEqual(['0', '1g', '2g', '3', '4', '5'])
    const lo = Math.min(0.1, 5.3 / 2, 0.21)
    const span = Math.log(Math.max(150, 96) / lo)
    const natural = (a: number, b: number) => Math.log(b / a) / span * 100
    // Small 0.42c to 1c: its own width; Normal from 1c up to the line (its own 1c
    // to 3c, and the hidden stretch up to the line).
    expect(t.tiles[1].b - t.tiles[1].a).toBeCloseTo(natural(0.42, 1), 0)
    expect(t.tiles[2].b - t.tiles[2].a).toBeCloseTo(natural(1, 5.3), 0)
    expect(t.joins.map(j => j.handle)).toEqual([0, 3, 4])
  })
  it('falls back to letters when the names cannot all fit', () => {
    const t = tilesOf([0.2, 1, 3, 10, 60], { width: 200, lo: 0.1, hi: 150, minPx })
    expect(t.tiles.some(x => x.short)).toBe(true)
    expect(t.tiles[t.tiles.length - 1].b).toBe(100)
  })
})
