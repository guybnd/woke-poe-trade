// PoE 2 Net worth's per-sync history (main/src/woke/personal/poe2-stash-history.ts):
// the point the overlay sends for each sync is checked, kept next to the
// stash file, replaced on the same sync, item counts only on the newest
// points, and capped. Read back after a restart.
import { describe, it, expect } from 'vitest'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { COUNTS_KEPT, MAX_POINTS, addPoint, cleanPoint, emptyHistory, readHistory } from '../../main/src/woke/personal/poe2-stash-history'
import { Poe2StashSync } from '../../main/src/woke/personal/poe2-stash-sync'

const LEAGUE = 'Conquerors of Wraeclast'
// A sync of a real PoE 2 stash: 13.0 div at 300 chaos each.
const POINT = { at: 1_766_000_000_000, chaos: 3900, divine: 300, byKind: { Currency: 2850, Runes: 390, Essences: 297 }, counts: { '5||Divine Orb': 4, '5||Chaos Orb': 79 } }

describe('a point from the overlay', () => {
  it('keeps the total, divine rate, kinds and counts', () => {
    expect(cleanPoint(POINT)).toEqual(POINT)
  })
  it('keeps what the gain is worked out from', () => {
    const p = { ...POINT, units: { '5||Divine Orb': 300 }, own: ['id|a'], out: ['id|b'], scope: '', gain: 12, exalt: 1.4, held: { was: 1200, now: 1240 } }
    expect(cleanPoint(p)).toEqual(p)
    expect(cleanPoint({ ...POINT, scope: null, gain: null, held: null })).toEqual({ ...POINT, scope: null, gain: null, held: null })
    expect(cleanPoint({ ...POINT, exalt: 0, held: { was: 'x', now: 1 } })).toEqual(POINT)
  })
  it("keeps every line of a big stash: one cut off would read as gained by the next sync", () => {
    const counts = Object.fromEntries(Array.from({ length: 8000 }, (_, i) => [`id|${i}`, 1]))
    expect(Object.keys(cleanPoint({ ...POINT, counts, units: counts })!.counts!)).toHaveLength(8000)
  })
  it('turns down what isn\'t a point, and drops bad fields', () => {
    expect(cleanPoint(null)).toBeNull()
    expect(cleanPoint({ at: 'x', chaos: 1 })).toBeNull()
    expect(cleanPoint({ at: 1, chaos: -1 })).toBeNull()
    expect(cleanPoint({ at: 1, chaos: 5, divine: -2, byKind: { A: 'no', B: 2 }, counts: [1] })).toEqual({ at: 1, chaos: 5, byKind: { B: 2 } })
  })
})

describe('the history', () => {
  it('one point per sync, oldest first; the same sync replaces its point', () => {
    let h = emptyHistory(LEAGUE)
    h = addPoint(h, { ...POINT, at: 30 })
    h = addPoint(h, { ...POINT, at: 10 })
    h = addPoint(h, { ...POINT, at: 30, chaos: 4000 })
    expect(h.points.map(p => [p.at, p.chaos])).toEqual([[10, 3900], [30, 4000]])
  })
  it('item counts stay on the newest points only', () => {
    let h = emptyHistory(LEAGUE)
    for (let i = 1; i <= 5; i++) h = addPoint(h, { ...POINT, at: i })
    expect(h.points.filter(p => p.counts).map(p => p.at)).toEqual([4, 5].slice(-COUNTS_KEPT))
    expect(h.points[0].byKind).toEqual(POINT.byKind)
  })
  it('keeps at most MAX_POINTS', () => {
    let h = { ...emptyHistory(LEAGUE), points: Array.from({ length: MAX_POINTS }, (_, i) => ({ at: i + 1, chaos: 1, byKind: {} })) }
    h = addPoint(h, { ...POINT, at: MAX_POINTS + 1 })
    expect(h.points).toHaveLength(MAX_POINTS)
    expect(h.points[0].at).toBe(2)
  })
  it('a broken or old file reads as empty', () => {
    expect(readHistory(null, LEAGUE).points).toEqual([])
    expect(readHistory({ version: 2, points: [] }, LEAGUE).points).toEqual([])
    expect(readHistory({ version: 1, points: [POINT, { at: 'x' }] }, LEAGUE).points).toEqual([POINT])
  })
})

describe('kept next to the stash file', () => {
  it('adds a point, and reads it back after a restart', async () => {
    const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'poe2-hist-'))
    const deps = { get: async () => ({ status: 200, headers: {}, body: '' }), post: async () => ({ status: 200, headers: {}, body: '' }), now: () => 0, sleep: async () => {}, dir: () => dir }
    const a = new Poe2StashSync(deps)
    expect((await a.history(LEAGUE)).points).toEqual([])
    expect((await a.history(LEAGUE, POINT)).points).toEqual([POINT])
    // Not a point: nothing written.
    expect((await a.history(LEAGUE, { at: 'x' })).points).toHaveLength(1)
    expect(fs.existsSync(path.join(dir, `${LEAGUE}.history.json`))).toBe(true)
    const b = new Poe2StashSync(deps)
    expect((await b.history(LEAGUE)).points).toEqual([POINT])
    // Another league's history is its own.
    expect((await b.history('Standard')).points).toEqual([])
  })
})
