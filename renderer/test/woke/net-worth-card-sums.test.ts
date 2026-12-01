// The Per hour box's numbers add up (Guy, 2026-12-01): Client.txt is read back
// to where the first read in the windows began (marksFrom), and Played / Net
// say what they're made of (hub-row.ts playedTip, netTip).
import { describe, it, expect } from 'vitest'
import { marksFrom, playRate, startOfDay } from '@/web/woke/net-worth/play-time'
import { netTip, playedTip } from '@/web/woke/net-worth/hub-row'
import type { PlayRate } from '@/web/woke/net-worth/play-time'

const MIN = 60_000
const H = 60 * MIN

describe('marksFrom', () => {
  const now = new Date(2026, 11, 1, 14, 0, 0).getTime()
  const day = startOfDay(now)

  it('reaches back to the read before today, plus two hours for its zone', () => {
    // Last night's read at 21:22: the first read today counts from there.
    const night = day - 2 * H - 38 * MIN
    expect(marksFrom(now, [night - H, night, day + 3 * H])).toBe(night - 2 * H)
  })

  it('without an older read, two hours before the windows', () => {
    expect(marksFrom(now, [day + 3 * H])).toBe(day - 2 * H)
    expect(marksFrom(now, [])).toBe(day - 2 * H)
  })

  it('at most a day before the windows', () => {
    expect(marksFrom(now, [day - 3 * 24 * H, day + H])).toBe(day - 24 * H - 2 * H)
  })

  it('early in the day the 3 hour window starts yesterday', () => {
    const early = day + H
    expect(marksFrom(early, [])).toBe(early - 3 * H - 2 * H)
  })
})

// A day with a map read and a hideout-only read (no map between two reads).
const T0 = new Date(2026, 11, 1, 2, 0, 0).getTime()
const marks = [
  { at: T0, s: 'hub' as const },
  { at: T0 + 10 * MIN, s: 'map' as const },
  { at: T0 + 30 * MIN, s: 'hub' as const }
]
const points = [
  { at: T0, netChaos: null },
  { at: T0 + 40 * MIN, netChaos: 300 },
  { at: T0 + 50 * MIN, netChaos: -20 }
]

describe('Played adds up', () => {
  const span = (ms: number) => `${Math.round(ms / MIN)}m`

  it('with hideout counted: maps + hideout, and the hideout-only stretch apart', () => {
    const r = playRate(points, marks, T0, T0 + 50 * MIN, true)
    expect(r.playMs).toBe(40 * MIN)
    expect(r.hubMs).toBe(30 * MIN)
    expect(r.hubOnlyMs).toBe(10 * MIN)
    // The bar shows maps 20m + hideout 30m = 50m; Played is 40m.
    expect(playedTip(r, true, true, false, span)).toBe('Played 40m = Maps 20m + hideout 20m\nNot in it: 10m in hideout with no map between two stash reads (its stash change is Stash in hideout)')
  })

  it('without hideout: maps only, hideout left out', () => {
    const r = playRate(points, marks, T0, T0 + 50 * MIN, false)
    expect(playedTip(r, true, false, false, span)).toBe('Played 20m: Maps 20m\nNot in it: 30m in hideout and town')
  })

  it('without Client.txt', () => {
    const r = playRate(points, [], T0, T0 + 50 * MIN)
    expect(playedTip(r, false, false, false, span)).toContain('Client.txt not found')
  })
})

describe('Net adds up', () => {
  const amount = (c: number) => `${c > 0 ? '+' : ''}${c}c`

  it('maps and play + Stash in hideout, inflation and sales said', () => {
    const r = playRate(points, marks, T0, T0 + 50 * MIN, true)
    expect(r.chaos).toBe(r.rateChaos + r.hubChaos)
    expect(netTip(r, 30, 12, amount)).toBe([
      'Net +280c = in the per hour +300c + Stash in hideout -20c',
      'Of it, inflation (price moves on what you held) +30c, loot +250c',
      'Sold +12c isn\'t added: a sale counts when its currency reaches your stash'
    ].join('\n'))
  })

  it('no hideout-only read: the whole change', () => {
    const r = { chaos: 50, rateChaos: 50, hubChaos: 0 } as PlayRate
    expect(netTip(r, null, 0, amount)).toBe('Net +50c: the stash\'s whole change in the window, maps and hideout')
  })
})
