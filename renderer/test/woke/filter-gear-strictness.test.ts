// Rare gear's step ladder (Guy 2026-11-30): Strictness no longer slides the
// whole ruler. Each level has its own Small/Normal/Big/Beam points, Small is
// gone from Very strict on, and a player's drag is an offset that rides along.
import { describe, it, expect } from 'vitest'
import { overrideTuning, setTuning, TUNINGS } from '@/web/woke/loot-filter/tuning'
import { GEAR_LADDER, GEAR_LOUD_DEFAULT, GEAR_NEED_DEFAULT, lineOf, setLine, setLoud, withLine, lineFollows, loudOf, loudSaved, defaultWeights, normalizeWeights } from '@/web/woke/loot-filter/weight-settings'
import { loudAt, stepOf } from '@/web/woke/loot-filter/weights'
import { shownLevel, strictMult } from '@/web/woke/loot-filter/currency-weights'

const pts = (n: number) => Math.round(10 * Math.log2(n))
// Small (null when hidden), Normal, Big, Beam in use at a level.
function steps (w: ReturnType<typeof defaultWeights>, level: number) {
  const at = withLine(w, level)
  const l = loudAt(at.need, at.loud).map(pts)
  return [at.need >= loudAt(at.need, at.loud)[0] ? null : pts(at.need), ...l]
}

// The ladder's mechanics on Guy's first ladder (GEAR_LADDER, the one saved
// numbers are relative to), whose Small is gone from Very strict. Both
// tunings now use Standard's Small line (Guy's pick B, 2026-12-02), so this
// file runs a tuning with that first ladder.
const SHIPPED = TUNINGS.woke.gearLadder
overrideTuning('woke', { ...TUNINGS.woke, gearLadder: GEAR_LADDER.map(r => [...r] as [number | null, number, number, number]) })
setTuning('woke')

// The ladder that ships (both tunings, tuning.ts): a fresh profile's line
// sits on it at every level, Small kept through Uber.
describe('Gear step ladder as shipped', () => {
  it('fresh settings sit on the ladder both tunings use', () => {
    const w = defaultWeights()
    // Woke tuned ships Standard's ladder (this file swaps Woke tuned below).
    expect(SHIPPED).toEqual(TUNINGS.std.gearLadder)
    setTuning('std')
    expect([0, 1, 2, 3, 4, 5, 6].map(l => steps(w, l))).toEqual(SHIPPED.map(r => [...r]))
    setTuning('woke')
  })
})

describe('Gear step ladder', () => {
  it('fresh settings sit on Guy\'s ladder at every level', () => {
    const w = defaultWeights()
    expect([0, 1, 2, 3, 4, 5, 6].map(l => steps(w, l))).toEqual(GEAR_LADDER.map(r => [...r]))
    expect(GEAR_LADDER.map(r => r[0])).toEqual([22, 30, 34, 38, null, null, null])
  })

  it('Very strict and up: nothing is Small', () => {
    const w = defaultWeights()
    for (const lvl of [4, 5, 6]) {
      const at = withLine(w, lvl)
      const [n] = loudAt(at.need, at.loud)
      expect(stepOf(at.need, at.need, at.loud)).toBe(2)
      expect(stepOf(n * 0.99, at.need, at.loud)).toBe(0)
    }
  })

  it('a dragged line is an offset that rides along', () => {
    const w = defaultWeights()
    // +5 at Strict (43) → Soft 27, Regular 35.
    setLine(w, 2 ** 4.3, 3)
    expect(pts(lineOf(w, 3))).toBe(43)
    expect(pts(lineOf(w, 0))).toBe(27)
    expect(pts(lineOf(w, 1))).toBe(35)
    // Where Small is hidden a raised line sits over Normal by as much.
    expect(pts(lineOf(w, 4))).toBe(60)
    // Lowered: Small stays hidden, the line is Normal.
    setLine(w, 2 ** 3.0, 3)
    expect(pts(lineOf(w, 5))).toBe(60)
  })

  it('a dragged step is an offset too', () => {
    const w = defaultWeights()
    const eff = loudOf(w.loud, 5)
    w.loud = loudSaved([eff[0], eff[1] * 2, eff[2]], 5)
    expect(loudOf(w.loud, 5).map(pts)).toEqual([60, 78, 80])
    expect(loudOf(w.loud, 0).map(pts)).toEqual([38, 64, 80])
  })

  it('a step drag writes only that step and keeps the saved steps in order', () => {
    const w = defaultWeights()
    // Soft: Normal dragged up to Big (54) would save above Big at Strict.
    setLoud(w, 0, 2 ** 5.4, 0)
    expect(w.loud[1]).toBeGreaterThanOrEqual(w.loud[0])
    expect(w.loud[2]).toBe(GEAR_LOUD_DEFAULT[2])
    expect(normalizeWeights({ ...w }).loud).toEqual(w.loud)
    const v = defaultWeights()
    setLoud(v, 2, 2 ** 8.5, 5)
    expect(v.loud.slice(0, 2)).toEqual(GEAR_LOUD_DEFAULT.slice(0, 2))
  })

  it('where Small is hidden a line drag never loses a lowered offset', () => {
    const w = defaultWeights()
    setLine(w, 2 ** 1.6, 0)
    expect(pts(lineOf(w, 0))).toBe(16)
    setLine(w, 2 ** 5.0, 5)
    expect(pts(lineOf(w, 0))).toBe(16)
    expect(pts(lineOf(w, 5))).toBe(60)
  })

  it('an old untouched default line takes the new default', () => {
    const w = normalizeWeights({ on: true, need: 4, lineV: 0 } as never)
    lineFollows(w, 2)
    expect(w.need).toBe(GEAR_NEED_DEFAULT)
  })

  it('withLine keeps weights and pins, moves line and steps', () => {
    const w = normalizeWeights({ on: true, lineV: 1, always: ['fract'] })
    const at = withLine(w, 5)
    expect(at.mult).toBe(w.mult)
    expect(at.always).toBe(w.always)
    expect(withLine(w, 3)).toBe(w)
  })

  it('the Gear line follows the level the slider shows, a hand multiplier too', () => {
    expect(shownLevel({ mult: null }, '4-VERY-STRICT')).toBe(4)
    expect(shownLevel({ mult: null }, null)).toBe(2)
    expect(shownLevel({ mult: strictMult(5) }, '1-REGULAR')).toBe(5)
  })
})

describe('Gear line: lines saved before stay put once', () => {
  it('a line saved at Regular stays where it was, as an offset over that level', () => {
    const w = normalizeWeights({ on: true, need: 2 ** 3.2 })
    expect(w.lineV).toBe(0)
    expect(lineOf(w, 5)).toBe(w.need)
    lineFollows(w, 1)
    expect(w.lineV).toBe(1)
    expect(pts(lineOf(w, 1))).toBe(32)
    expect(pts(lineOf(w, 3))).toBe(40)
    lineFollows(w, 2)
    expect(pts(lineOf(w, 1))).toBe(32)
  })

  it('new settings follow at once; an old share code or undo step does not', () => {
    expect(normalizeWeights(undefined).lineV).toBe(1)
    expect(normalizeWeights({ need: 8, lineV: 1 }).lineV).toBe(1)
    expect(normalizeWeights({ need: 8, v: 4 } as never).lineV).toBe(0)
  })
})
