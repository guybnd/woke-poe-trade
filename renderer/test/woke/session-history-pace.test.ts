// Map history's pace (Guy's pick a3 A, 2026-12-20): each map's time against
// your usual for it, from the same comparison as the map toast (chip.ts).
import { afterEach, describe, expect, it } from 'vitest'
import { PACE_EVEN, mapPace } from '@/web/woke/session-story/history-days'
import { compareMap } from '@/web/woke/session-story/chip'
import type { MapRecord } from '@/web/woke/session-story/map-log'
import { activeGame } from '@/web/woke/game'

const M = 60_000
const rec = (name: string, enteredAt: number, mapMs: number, areaLevel = 83): MapRecord => ({
  key: `${name}:${enteredAt}`, name, areaLevel, enteredAt, leftAt: enteredAt + mapMs, mapMs, deaths: 0, npcs: [], char: 'whekq', className: null, charLevel: 90, levelsGained: 0
})
const paceIn = (done: MapRecord, older: MapRecord[]) => {
  const c = compareMap(done, older)
  return mapPace(done.mapMs, c.hourAvg ?? c.usual)
}

describe('mapPace', () => {
  afterEach(() => { activeGame.value = 'poe1' })

  it('reads faster as fast, with the bar left of the usual tick', () => {
    // 5:02 against a usual 6:12: about 19% faster.
    const p = mapPace(302_000, 372_000)!
    expect(p.tone).toBe('fast')
    expect(p.diffMs).toBe(-70_000)
    expect(p.left + p.width).toBe(50)
    expect(p.width).toBeCloseTo(18.8, 1)
  })

  it('reads slower as slow, from the tick rightwards, stopping at the edge', () => {
    const p = mapPace(460_000, 330_000)!
    expect(p.tone).toBe('slow')
    expect(p.left).toBe(50)
    expect(p.width).toBeCloseTo(39.4, 1)
    // Three times your usual still fits the track.
    expect(mapPace(3 * 330_000, 330_000)!.width).toBe(50)
  })

  it('reads close to the usual as even', () => {
    expect(mapPace(360_000, 372_000)!.tone).toBe('even')
    expect(mapPace(372_000 * (1 + PACE_EVEN), 372_000)!.tone).toBe('slow')
  })

  it('has no pace without a usual, or for a quick look in', () => {
    expect(mapPace(300_000, null)).toBeNull()
    expect(mapPace(20_000, 300_000)).toBeNull()
  })

  it('PoE 1: a map run twice in the hour is held to that hour\'s runs', () => {
    const now = 100 * M
    const older = [rec('Strand', now - 10 * M, 6 * M), rec('Strand', now - 30 * M, 6 * M), rec('Fortress', now - 40 * M, 2 * M)]
    const p = paceIn(rec('Strand', now, 4 * M), older)!
    expect(p.usualMs).toBe(6 * M)
    expect(p.tone).toBe('fast')
  })

  it('PoE 2: a waystone map with no run this hour is held to your last maps', () => {
    activeGame.value = 'poe2'
    const now = 500 * M
    const older = [rec('Crypt', now - 200 * M, 5 * M, 79), rec('Burial Bog', now - 210 * M, 5 * M, 79), rec('Savannah', now - 220 * M, 5 * M, 79)]
    const p = paceIn(rec('Crypt', now, 8 * M, 79), older)!
    expect(p.usualMs).toBe(5 * M)
    expect(p.tone).toBe('slow')
  })
})
