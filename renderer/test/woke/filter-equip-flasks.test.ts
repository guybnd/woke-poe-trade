// Flasks on the Equipment tab (Guy's F1, 2026-11-27): base rank × quality ×
// item level, on Rare weights' line and steps.
import { describe, it, expect } from 'vitest'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { matchItem } from '@/web/woke/loot-filter/match'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { validateFilter } from '@/web/woke/loot-filter/validate'
import { FLASK_BASES, TINCTURE_BASES, applyFlasks, flaskRank, flaskStep, flaskWeight } from '@/web/woke/loot-filter/flask-weights'
import { WEIGHT_TYPE, defaultWeights } from '@/web/woke/loot-filter/weights'
import { FLASK_Q_DEFAULT, normalizeWeights } from '@/web/woke/loot-filter/weight-settings'
import { neverSink } from '../helpers/neversink'

const SEMI = neverSink('2-SEMI-STRICT')
const flask = (baseType: string, quality: number, itemLevel: number, areaLevel = 83): ItemFacts => ({
  name: baseType, baseType, itemClass: 'Utility Flasks', rarity: 'Magic', quality, itemLevel, areaLevel, influences: [], explicitModNames: []
} as ItemFacts)

describe('flasks on the Equipment tab', () => {
  it('scores rank × quality × item level (Guy F3: points, quality per %)', () => {
    const w = defaultWeights()
    const f = w.flasks!.flasks
    expect(flaskWeight(w, 'Quicksilver Flask', 0, 70)).toBe(f.rank.r1)
    expect(flaskWeight(w, 'Quicksilver Flask', 20, 85)).toBeCloseTo(f.rank.r1 * FLASK_Q_DEFAULT[0] * f.i85)
    expect(flaskWeight(w, 'Stibnite Flask', 26, 85)).toBeCloseTo(f.rank.r3 * FLASK_Q_DEFAULT[6] * f.i85)
    // On NeverSink's exotic list: Top (M8).
    expect(flaskWeight(w, 'Iron Flask', 0, 70)).toBe(f.rank.r1)
    w.ranks = { 'Bismuth Flask': 'rj' }
    expect(flaskStep(w, 'Bismuth Flask', 0, 70)).toBe(0)
    // Tinctures have their own settings.
    w.flasks!.tinctures.rank.r2 = 64
    expect(flaskWeight(w, 'Oakbranch Tincture', 0, 70)).toBe(64)
    expect(flaskWeight(w, 'Ruby Flask', 0, 70)).toBe(f.rank.r2)
  })

  it("starts a fresh profile on Guy's ranks (2026-11-30)", () => {
    const w = defaultWeights()
    const want: Record<string, number> = {
      Ashbark: 3, 'Blood Sap': 3, Borealwood: 3, Fulgurite: 3, Ironwood: 3, Oakbranch: 2, Poisonberry: 3, Prismatic: 1, Rosethorn: 2, Sporebloom: 3
    }
    const flasks: Record<string, number> = {
      Amethyst: 2, Aquamarine: 3, Basalt: 2, Bismuth: 1, Corundum: 3, Diamond: 1, Gold: 1, Granite: 2, Iron: 1, Jade: 2, Quartz: 2, Quicksilver: 1, Ruby: 2, Sapphire: 2, Silver: 1, Stibnite: 3, Sulphur: 1, Topaz: 2
    }
    for (const [n, r] of Object.entries(want)) expect(flaskRank(w, `${n} Tincture`)).toBe(`r${r}`)
    for (const [n, r] of Object.entries(flasks)) expect(flaskRank(w, `${n} Flask`)).toBe(`r${r}`)
    expect(Object.keys(want).length + Object.keys(flasks).length).toBe(TINCTURE_BASES.length + FLASK_BASES.length)
  })

  it('writes rules the game takes, in maps only', () => {
    const w = { ...defaultWeights(), on: true }
    const doc = parseFilter(SEMI)
    expect(applyFlasks(doc, w).length).toBeGreaterThan(2)
    const hit = (f: ItemFacts) => matchItem(doc, f)
    expect(hit(flask('Quicksilver Flask', 20, 85)).final?.block.type).toBe(WEIGHT_TYPE)
    expect(hit(flask('Quicksilver Flask', 20, 85)).visibility).toBe('Show')
    expect(hit(flask('Stibnite Flask', 0, 70)).visibility).toBe('Hide')
    expect(hit(flask('Iron Flask', 0, 70, 72)).visibility).toBe('Show')
    // From area 75 at Strict, plain ones hide whatever their rank (Guy 2026-12-17).
    expect(hit(flask('Iron Flask', 0, 70)).visibility).toBe('Hide')
    expect(hit(flask('Stibnite Flask', 0, 70, 40)).final?.block.type).not.toBe(WEIGHT_TYPE)
    expect(validateFilter(parseFilter(serializeFilter(doc))).map(p => p.message)).toEqual([])
    expect(applyFlasks(parseFilter(SEMI), defaultWeights())).toEqual([])
  })

  it('has its own line, which follows Strictness (Guy F3)', () => {
    const w = defaultWeights()
    expect(w.flasks!.flasks.need).toBe(4)
    // A Rank 2 Ruby Flask: +20 plain (Small), +30 at ilvl 85 (Normal), +41 at 22% and 85 (Big).
    w.ranks = { 'Ruby Flask': 'r2' }
    expect(flaskStep(w, 'Ruby Flask', 0, 70)).toBe(1)
    expect(flaskStep(w, 'Ruby Flask', 0, 85)).toBe(2)
    expect(flaskStep(w, 'Ruby Flask', 22, 85)).toBe(3)
    // A Rank 3 one needs quality and item level.
    expect(flaskStep(w, 'Stibnite Flask', 0, 84)).toBe(0)
    expect(flaskStep(w, 'Stibnite Flask', 26, 85)).toBeGreaterThan(0)
    // The rares' line doesn't move it; Strictness does.
    expect(flaskStep({ ...w, need: 500 } as typeof w, 'Ruby Flask', 0, 85)).toBe(2)
    expect(flaskStep(w, 'Ruby Flask', 0, 70, 6)).toBe(0)
    // A row turned off counts as nothing.
    w.flasks!.flasks.off = ['i85']
    expect(flaskStep(w, 'Ruby Flask', 0, 85)).toBe(1)
  })

  it('carries the shared flask line and ranks over to both sets once (v7)', () => {
    const n = normalizeWeights({ flaskLine: 8, mult: { r1: 16 }, v: 6 } as never)
    expect(n.flasks!.flasks.need).toBe(8)
    expect(n.flasks!.tinctures.rank.r1).toBe(16)
  })

  it('moves the old flask line of 8 to 4 once (M8)', () => {
    expect(normalizeWeights({ flaskLine: 8, v: 2 }).flaskLine).toBe(4)
    expect(normalizeWeights({ flaskLine: 8, v: 3 }).flaskLine).toBe(8)
    expect(normalizeWeights({ flaskLine: 12, v: 2 }).flaskLine).toBe(12)
  })
})
