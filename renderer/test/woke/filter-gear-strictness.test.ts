// The Gear line follows Strictness (Guy's A + W1, 2026-11-29): `need` is the
// line at Strict, each level moves it like NeverSink's stages, a dragged line
// stays a bias over Strictness, and the weights themselves never move.
import { describe, it, expect } from 'vitest'
import { STAGE_NEED, lineAt, lineOf, needAt, setLine, withLine, lineFollows, defaultWeights, normalizeWeights, NEED_MAX, NEED_MIN } from '@/web/woke/loot-filter/weight-settings'
import { shownLevel, strictMult } from '@/web/woke/loot-filter/currency-weights'

const pts = (n: number) => Math.round(10 * Math.log2(n))

describe('Gear line follows Strictness', () => {
  it('the default line is each stage: +20 at Strict, +30 Very strict, +40 Uber', () => {
    const need = defaultWeights().need
    expect(STAGE_NEED.map((_, lvl) => lineAt(need, lvl))).toEqual(STAGE_NEED)
    expect([3, 4, 5].map(l => pts(lineAt(need, l)))).toEqual([20, 30, 40])
  })

  it('a dragged line is a bias that Strictness still moves', () => {
    // Dragged to +35 at Very strict: +5 over the stage, so +45 at Uber.
    const need = needAt(2 ** 3.5, 4)
    expect(pts(lineAt(need, 4))).toBe(35)
    expect(pts(lineAt(need, 5))).toBe(45)
    expect(pts(lineAt(need, 3))).toBe(25)
  })

  it('needAt undoes lineAt, and both stay in range', () => {
    for (let lvl = 0; lvl < 7; lvl++) {
      for (const line of [NEED_MIN, 0.1, 1, 3.3, 40, 900, NEED_MAX]) expect(lineAt(needAt(line, lvl), lvl)).toBeCloseTo(line, 2)
    }
    expect(lineAt(NEED_MAX, 6)).toBe(NEED_MAX)
    expect(lineAt(NEED_MIN, 0)).toBe(NEED_MIN)
  })

  it('withLine moves the line only (W1: weights, steps and pins stay)', () => {
    const w = normalizeWeights({ on: true, need: 4, lineV: 1, always: ['fract'] })
    const at = withLine(w, 5)
    expect(at.need).toBe(16)
    expect(at.mult).toBe(w.mult)
    expect(at.loud).toBe(w.loud)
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
  it('a line saved at Very strict stays where it was, as a bias over that level', () => {
    const w = normalizeWeights({ on: true, need: 8 })
    expect(w.lineV).toBe(0)
    // Until moved, it's the line itself at any level.
    expect(lineOf(w, 5)).toBe(8)
    expect(withLine(w, 5)).toBe(w)
    lineFollows(w, 4)
    expect(w.lineV).toBe(1)
    expect(lineOf(w, 4)).toBe(8)
    expect(lineOf(w, 5)).toBe(16)
    // and only once
    lineFollows(w, 2)
    expect(lineOf(w, 4)).toBe(8)
  })

  it('an untouched default line just follows the stages', () => {
    const w = normalizeWeights({ on: true })
    lineFollows(w, 4)
    expect(lineOf(w, 4)).toBe(8)
  })

  it('new settings and saved v1 lines follow at once; an old share code or undo step does not', () => {
    expect(normalizeWeights(undefined).lineV).toBe(1)
    expect(normalizeWeights({ need: 8, lineV: 1 }).lineV).toBe(1)
    expect(normalizeWeights({ need: 8, v: 4 } as never).lineV).toBe(0)
  })

  it('setting the line makes it a bias over Strictness', () => {
    const w = normalizeWeights({ on: true, need: 8 })
    setLine(w, 2 ** 3.5, 4)
    expect(w.lineV).toBe(1)
    expect(pts(lineOf(w, 5))).toBe(45)
  })
})
