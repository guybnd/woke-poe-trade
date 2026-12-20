// Levelling tools polish (round 2 picks C3, C4, R3, R4): the XP chip's words,
// the route word icons, the recipe chip, the Timeline's idle line and the
// Past runs split. PoE 1 and PoE 2 each with their own real areas and zones.
import { describe, it, expect } from 'vitest'
import { xpChipText } from '@/web/woke/campaign/xp-chip'
import { xpState } from '@/web/woke/campaign/route-parse'
import { KIND_ICON } from '@/web/woke/campaign/route-icons'
import { craftChip, craftNames } from '@/web/woke/campaign/recipes'
import { idleSummary, newTimeline, recordStep, zoneVisits } from '@/web/woke/campaign/run-timeline'
import type { RunTimeline } from '@/web/woke/campaign/run-timeline'
import { historyGroups } from '@/web/woke/campaign/run-history'
import { formatClock } from '@/web/woke/ui/format'

const S = 1000
function feed (tl: RunTimeline, steps: Array<[number, Parameters<typeof recordStep>[1]]>) {
  for (const [sec, input] of steps) recordStep(tl, input, sec * S, sec * S)
}
const area = (areaId: string) => ({ kind: 'area' as const, areaId })
const zone = (name: string) => ({ kind: 'zone' as const, name })

describe('XP chip (C4)', () => {
  it('PoE 1: the XP you get in the penalty, the gap at the edge, else Full XP', () => {
    // Level 30 in The Coast (area 2): far over, penalised.
    const pen = xpState(30, 2)
    expect(pen.band).toBe('penalty')
    expect(xpChipText(pen)).toBe(`${Math.round(pen.multiplier * 100)}% XP`)
    // Level 22 in The Crossroads (area 23): full XP.
    expect(xpChipText(xpState(22, 23))).toBe('Full XP')
    // The last safe level: the gap, signed.
    const edge = [...Array(20).keys()].map(d => xpState(13 + d, 13)).find(x => x.band === 'edge')!
    expect(xpChipText(edge)).toMatch(/^[+−]\d+$/)
  })
  // PoE 2's chip (the zone's suggested range) is in poe2-campaign.test.ts: it needs the route file.
})

describe('route words (C3)', () => {
  it('every coloured kind but zones and towns has an icon', () => {
    for (const k of ['kill', 'waypoint', 'portal', 'trial', 'quest', 'item', 'craft'] as const) expect(KIND_ICON[k]).toMatch(/^fas fa-/)
    expect(KIND_ICON.area).toBeUndefined()
    expect(KIND_ICON.town).toBeUndefined()
  })
  it('the recipe chip has words for the card and keeps ⚒ for plain text', () => {
    const r = ['Damage over Time - Rank 1', 'Cold Damage - Rank 1']
    expect(craftNames(r)).toBe('DoT 1 · Cold 1')
    expect(craftChip(r)).toBe('⚒ DoT 1 · Cold 1')
  })
})

describe("Timeline's idle line (R3)", () => {
  it('PoE 1: zones, town time and deaths of a real Act 1', () => {
    const tl = newTimeline(1)
    feed(tl, [
      [0, area('1_1_1')], [2, zone('The Twilight Strand')],
      [80, area('1_1_town')], [81, zone("Lioneye's Watch")],
      [128, area('1_1_2')], [129, zone('The Coast')],
      [187, area('1_1_2a')], [188, zone('The Tidal Island')],
      [324, area('1_1_town')], [325, zone("Lioneye's Watch")],
      [407, area('1_1_2')], [408, zone('The Coast')],
      [413, area('1_1_3')], [414, zone('The Mud Flats')]
    ])
    const v = zoneVisits(tl, 500)
    expect(idleSummary(v, 1)).toBe(`4 zones · ${formatClock(131 * S)} in town · ☠ 1`)
    expect(idleSummary(v, 0)).toBe(`4 zones · ${formatClock(131 * S)} in town`)
    expect(idleSummary(null, null)).toBe('')
  })
  // PoE 2's idle line is in poe2-run-timeline.test.ts (PoE 2 rules load on demand).
})

describe('Past runs (R4)', () => {
  it('finished runs first in their order, quit runs in their own fold', () => {
    const runs = [{ id: 1, done: true }, { id: 2, done: false }, { id: 3, done: true }, { id: 4, done: false }]
    const g = historyGroups(runs, r => r.done)
    expect(g.map(p => [p.key, p.runs.map(r => r.id)])).toEqual([['done', [1, 3]], ['quit', [2, 4]]])
    expect(historyGroups(runs.filter(r => r.done), r => r.done).map(p => p.key)).toEqual(['done'])
    expect(historyGroups([], () => true)).toEqual([])
    // No finished run yet: the quit runs are the list, not a fold.
    expect(historyGroups(runs.filter(r => !r.done), r => r.done).map(p => [p.key, p.runs.length])).toEqual([['done', 2]])
  })
})
