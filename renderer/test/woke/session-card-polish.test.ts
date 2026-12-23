// The session card's ten fixed tiles (pick s1 B, 2026-12-20), in PoE 1 and
// PoE 2 shapes where they differ.
import { describe, expect, it } from 'vitest'
import { nightTiles } from '@/web/woke/session-story/night-tiles'

const MIN = 60_000
const maps = (n: number) => Array.from({ length: n }, () => ({})) as never[]

describe('session card tiles', () => {
  const KEYS = ['profit', 'perHour', 'perMap', 'avgMap', 'mapsPerHour', 'out', 'other', 'afk', 'break', 'deaths']

  it('PoE 1, a full session: ten tiles in the same order, every value there', () => {
    const t = nightTiles({ maps: maps(22), mapMs: 22 * 6 * MIN, otherMs: 40 * MIN, hubMs: 24 * MIN, afkMs: 12 * MIN, longestBreakMs: 9 * MIN, deathsAt: [1, 2] }, 3000, 3)
    expect(t.map(x => x.key)).toEqual(KEYS)
    const v = Object.fromEntries(t.map(x => [x.key, x.value]))
    expect(v.profit).toBe(3000)
    expect(v.perHour).toBe(1000)
    expect(v.perMap).toBeCloseTo(3000 / 22)
    expect(v.avgMap).toBe(6 * MIN)
    expect(v.mapsPerHour).toBeCloseTo(22 / 3)
    expect(v.out).toBe(24 * MIN)
    expect(v.other).toBe(16 * MIN)
    expect(v.afk).toBe(12 * MIN)
    expect(v.break).toBe(9 * MIN)
    expect(v.deaths).toBe(2)
    expect(t.find(x => x.key === 'out')!.label).toBe('Hideout')
  })

  it('PoE 2 sales, a short night: the same ten tiles, what it has not got is null (a dash)', () => {
    const t = nightTiles({ maps: maps(1), mapMs: 5 * MIN, otherMs: 3 * MIN, deathsAt: [] }, 120, 0.1)
    expect(t.map(x => x.key)).toEqual(KEYS)
    const v = Object.fromEntries(t.map(x => [x.key, x.value]))
    expect(v.perHour).toBeNull()
    expect(v.mapsPerHour).toBeNull()
    expect(v.perMap).toBe(120)
    expect(v.other).toBeNull()
    expect(v.afk).toBeNull()
    expect(v.break).toBeNull()
    expect(v.deaths).toBe(0)
    // No hideout time recorded: the tile says what it counts.
    expect(t.find(x => x.key === 'out')!.label).toBe('Out of maps')
  })

  it('no profit and no maps: still ten tiles', () => {
    const t = nightTiles({ maps: [], mapMs: 0, otherMs: 0, hubMs: 0, deathsAt: [] }, null, 1)
    expect(t).toHaveLength(10)
    expect(t.filter(x => x.value == null).map(x => x.key)).toEqual(['profit', 'perHour', 'perMap', 'avgMap', 'mapsPerHour', 'other', 'afk', 'break'])
  })
})
