// The least time each "per hour" needs before it shows a rate.
import { describe, expect, it } from 'vitest'
import { compareRows, emptyRun, runPerHour, runTotals } from '@/web/woke/net-worth/runs'
import { emptyMarks, feedMarks, playRate } from '@/web/woke/net-worth/play-time'
import { perHourOf } from '@/web/woke/session-story/glance-fields'
import { nightTiles } from '@/web/woke/session-story/night-tiles'
import { perHour } from '@/web/woke/analytics/stats'
import { incomeRows } from '@/web/woke/session-story/income'

const MIN = 60_000
const split = (map: number, play: number, hub: number, off: number) => ({ map: map * MIN, play: play * MIN, hub: hub * MIN, off: off * MIN })

describe('per hour needs enough time', () => {
  it("Net worth's runs: 10 min", () => {
    expect(runPerHour(100, 10 * MIN, null, 'play')).toBe(600)
    expect(runPerHour(100, 10 * MIN - 1, null, 'play')).toBeNull()
    const run = emptyRun('a', 'L', 'Strand', 0)
    expect(runTotals(run, [], 0, 10 * MIN).perHourChaos).toBe(0)
    expect(runTotals(run, [], 0, 10 * MIN - 1).perHourChaos).toBeNull()
  })

  it("Net worth's windows: 10 min of play", () => {
    const at = new Date(2026, 10, 4, 20).getTime()
    const marks = feedMarks(emptyMarks(), ['2026/11/04 20:00:00 1 a [DEBUG Client 1] Generating level 83 area "MapWorldsStrand" with seed 1']).marks
    const rate = (ms: number) => playRate([{ at, netChaos: null }, { at: at + ms, netChaos: 100 }], marks, at, at + ms).perHour
    expect(rate(10 * MIN)).toBe(600)
    expect(rate(10 * MIN - 1000)).toBeNull()
  })

  it('the glance bar: 10 min, and none without a profit', () => {
    expect(perHourOf(100, 10 * MIN)).toBe(600)
    expect(perHourOf(100, 10 * MIN - 1)).toBeNull()
    expect(perHourOf(null, 60 * MIN)).toBeNull()
  })

  it('the session card: 15 min, per hour and maps per hour', () => {
    const s = { maps: [{ name: 'Strand', level: 83, enteredAt: 0, mapMs: 9 * MIN, otherMs: 0, deaths: 0 }], mapMs: 9 * MIN, otherMs: 0, hubMs: 0, afkMs: 0, longestBreakMs: 0, deathsAt: [] }
    const tile = (hours: number, key: string) => nightTiles(s, 100, hours).find(t => t.key === key)!.value
    expect(tile(0.25, 'perHour')).toBe(400)
    expect(tile(0.25, 'mapsPerHour')).toBe(4)
    expect(tile(0.249, 'perHour')).toBeNull()
    expect(tile(0.249, 'mapsPerHour')).toBeNull()
  })

  it('Session analytics: over a minute', () => {
    expect(perHour([{ profit: 1, ms: MIN, ts: 0, name: 'Strand' }])).toBeNull()
    expect(perHour([{ profit: 1, ms: MIN + 1, ts: 0, name: 'Strand' }])).toBeCloseTo(60, 1)
  })

  it('one stash read in Map history: 5 min', () => {
    const row = (ms: number) => incomeRows([{ at: ms, since: 0, netChaos: 10, netDivine: null }] as unknown as Parameters<typeof incomeRows>[0], [])[0].perHour
    expect(row(5 * MIN)).toBe(120)
    expect(row(5 * MIN - 1)).toBeNull()
  })
})

describe('the time a run is rated over', () => {
  it('Play counts maps and other areas, and a crafting run its hideout too', () => {
    const t = split(20, 10, 30, 60)
    expect(runPerHour(100, 120 * MIN, t, 'play')).toBe(200)
    expect(runPerHour(100, 120 * MIN, t, 'hub')).toBe(100)
    expect(runPerHour(100, 120 * MIN, t, 'all')).toBe(50)
    expect(runPerHour(100, 120 * MIN, split(0, 0, 60, 0), 'play')).toBeNull()
    expect(runPerHour(100, 120 * MIN, split(0, 0, 60, 0), 'play', true)).toBe(100)
  })

  it('a split with no zone time counts as none: the clock', () => {
    expect(runPerHour(100, 60 * MIN, split(0, 0, 0, 60), 'play')).toBe(100)
  })

  it('compare rows rate the same', () => {
    const run = { ...emptyRun('a', 'L', 'Craft', 0), kind: 'craft' as const, stoppedAt: 120 * MIN, final: { profitChaos: 100, maps: 0, time: split(0, 0, 60, 0) } }
    expect(compareRows([run] as unknown as Parameters<typeof compareRows>[0], 'play')[0].perHourChaos).toBe(100)
  })
})
