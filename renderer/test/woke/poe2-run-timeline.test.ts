// PoE 2's run timeline: zones by chapter, interludes in the order played,
// the Ziggurat Refuge left out, and a past run rebuilt from PoE 2 log lines.
// Area ids and zone names are PoE 2's own (data/poe2/areas.json).
import { describe, it, expect, afterEach } from 'vitest'
import { useLogReader } from '@/web/woke/campaign/log-parse'
import { lineTime } from '@/web/woke/campaign/log-tail'
import { newRun, POE1_TIMELINE } from '@/web/woke/campaign/run-timer'
import type { CampaignRun } from '@/web/woke/campaign/run-timer'
import {
  deathCount, idleSummary, levelSteps, newTimeline, rebuildTimeline, recordStep, stepRows, recordRouteStep, visitsByAct, zoneVisits, zonesByAct
} from '@/web/woke/campaign/run-timeline'
import type { RunTimeline } from '@/web/woke/campaign/run-timeline'
import { poe2LogEvent } from '@/web/woke/poe2/client-log'
import { POE2_RUN_RULES, POE2_TIMELINE } from '@/web/woke/poe2/run-timer'
import { formatClock } from '@/web/woke/ui/format'

const S = 1000
const MIN = 60

afterEach(() => { useLogReader(null) })

// A finished PoE 2 run: acts 1-4, then interludes 2, 1, 3 (minutes).
function finished (id = 1): CampaignRun {
  const r = newRun(id)
  const order = [1, 2, 3, 4, 22, 21, 23]
  r.splits = order.map((act, i) => ({ act, totalMs: (i + 1) * 10 * MIN * S, level: null }))
  r.act = 23
  r.finished = true
  r.elapsedMs = 70 * MIN * S
  r.endedAt = id + 70 * MIN * S
  return r
}

function feed (tl: RunTimeline, steps: Array<[number, Parameters<typeof recordStep>[1]]>) {
  for (const [sec, input] of steps) recordStep(tl, input, sec * S, sec * S)
}
const area = (areaId: string) => ({ kind: 'area' as const, areaId })
const zone = (name: string) => ({ kind: 'zone' as const, name })

function campaign (): RunTimeline {
  const tl = newTimeline(1)
  feed(tl, [
    [0, area('G1_1')], [1, zone('The Riverbank ')], [3 * MIN, area('G1_town')], [3 * MIN + 1, zone('Clearfell Encampment')],
    [10 * MIN, area('G2_1')], [10 * MIN + 1, zone('Vastiri Outskirts')],
    [20 * MIN, area('G3_1')], [20 * MIN + 1, zone('Sandswept Marsh')],
    [30 * MIN, area('G4_1_1')], [30 * MIN + 1, zone('Isle of Kin')],
    [40 * MIN, area('P2_1')], [40 * MIN + 1, zone('The Khari Crossing')],
    // Back to Kingsmarch mid interlude 2: counts toward it.
    [45 * MIN, area('G4_town')], [45 * MIN + 1, zone('Kingsmarch')],
    [50 * MIN, area('P1_1')], [50 * MIN + 1, zone('Scorched Farmlands')],
    [60 * MIN, area('P3_1')], [60 * MIN + 1, zone('Ashen Forest')],
    [70 * MIN, area('G_Endgame_Town')], [70 * MIN + 1, zone('The Ziggurat Refuge')]
  ])
  return tl
}

describe("PoE 2's timeline rules", () => {
  it('reads chapters from PoE 2 area ids', () => {
    expect(POE2_RUN_RULES.timeline).toBe(POE2_TIMELINE)
    expect(POE2_TIMELINE.chapterOf('G3_1')).toBe(3)
    expect(POE2_TIMELINE.chapterOf('P2_Town')).toBe(22)
    expect(POE2_TIMELINE.isEnd('G_Endgame_Town')).toBe(true)
    expect(POE2_TIMELINE.isEnd('G4_town')).toBe(false)
    expect([1, 4, 21, 23].map(POE2_TIMELINE.short)).toEqual(['1', '4', 'I1', 'I3'])
  })

  it("leaves PoE 1's rules as they were", () => {
    expect(POE1_TIMELINE.chapterOf('1_5_2')).toBe(5)
    expect(POE1_TIMELINE.isEnd('2_11_1')).toBe(true)
    expect(POE1_TIMELINE.isEnd('G_Endgame_Town')).toBe(false)
    expect(POE1_TIMELINE.chapterOf('G1_1')).toBeNull()
  })
})

describe('PoE 2 zone review', () => {
  it('groups zones by chapter in the order played, without the Ziggurat Refuge', () => {
    const run = finished()
    const acts = zonesByAct(run, campaign(), null, null, 70 * MIN, POE2_TIMELINE)
    expect(acts.map(a => a.act)).toEqual([1, 2, 3, 4, 22, 21, 23])
    expect(acts[0].zones.map(z => [z.name, z.sec])).toEqual([['The Riverbank', 3 * MIN], ['Clearfell Encampment', 7 * MIN]])
    // Kingsmarch, visited during interlude 2, counts toward it.
    expect(acts[4].zones.map(z => z.name)).toEqual(['The Khari Crossing', 'Kingsmarch'])
    expect(acts.flatMap(a => a.zones).some(z => z.areaId === 'G_Endgame_Town')).toBe(false)
    const strips = [...visitsByAct(run, zoneVisits(campaign(), 70 * MIN, POE2_TIMELINE), POE2_TIMELINE).keys()]
    expect(strips).toEqual([1, 2, 3, 4, 22, 21, 23])
  })

  it('counts a run still going toward the chapter it is on', () => {
    const run = finished()
    run.finished = false
    run.splits = run.splits.slice(0, 4)
    run.act = 22
    const tl = campaign()
    tl.ev = tl.ev.filter(e => e[0] <= 45 * MIN + 1)
    const acts = zonesByAct(run, tl, null, null, 46 * MIN, POE2_TIMELINE)
    expect(acts.map(a => a.act)).toEqual([1, 2, 3, 4, 22])
    expect(acts[4].zones.map(z => [z.name, z.sec])).toEqual([['The Khari Crossing', 5 * MIN], ['Kingsmarch', MIN]])
  })

  it('compares each zone with the same chapter of the other run', () => {
    const mine = finished(1)
    const other = finished(2)
    const acts = zonesByAct(mine, campaign(), other, campaign(), 70 * MIN, POE2_TIMELINE)
    expect(acts[1].zones[0].cmpSec).toBe(10 * MIN)
  })

  it('puts campaign card steps under the chapter they were done in', () => {
    const tl = campaign()
    recordRouteStep(tl, 0, 'Kill the Miller', 2 * MIN * S)
    recordRouteStep(tl, 1, 'Enter the Khari Crossing', 41 * MIN * S)
    expect(stepRows(finished(), tl, null, null, POE2_TIMELINE).map(r => r.act)).toEqual([1, 22])
  })
})

describe('rebuilding a PoE 2 run from Client.txt', () => {
  it('times zones between splits with interludes out of order, and stops at the Ziggurat Refuge', () => {
    useLogReader(poe2LogEvent)
    const t0 = new Date(2026, 11, 1, 10, 0, 0).getTime()
    const stamp = (sec: number) => {
      const d = new Date(t0 + sec * S)
      const p = (n: number) => String(n).padStart(2, '0')
      return `${d.getFullYear()}/${p(d.getMonth() + 1)}/${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())} 1 abc`
    }
    // As PoE 2 writes them (testing/fixtures/client-logs/poe2-lines.txt).
    const enter = (sec: number, id: string, name: string) => [
      `${stamp(sec)} [DEBUG Client 1] Generating level 10 area "${id}" with seed 1`,
      `${stamp(sec)} [INFO Client 1] [SCENE] Set Source [(null)]`,
      `${stamp(sec + 1)} [INFO Client 1] [SCENE] Set Source [${name} ]`
    ]
    const raw = [
      ...enter(0, 'G1_1', 'The Riverbank'),
      `${stamp(60)} [INFO Client 1] : Exile_one (Mercenary) is now level 2`,
      `${stamp(61)} [INFO Client 1] : Someone (Warrior) is now level 40`,
      `${stamp(90)} [INFO Client 1] : Exile_one has been slain.`,
      ...enter(10 * MIN, 'G2_1', 'Vastiri Outskirts'),
      ...enter(20 * MIN, 'G3_1', 'Sandswept Marsh'),
      ...enter(30 * MIN, 'G4_1_1', 'Isle of Kin'),
      ...enter(40 * MIN, 'P2_1', 'The Khari Crossing'),
      ...enter(50 * MIN, 'P1_1', 'Scorched Farmlands'),
      ...enter(60 * MIN, 'P3_1', 'Ashen Forest'),
      ...enter(70 * MIN, 'G_Endgame_Town', 'The Ziggurat Refuge'),
      ...enter(80 * MIN, 'G1_1', 'The Riverbank')
    ].map(line => ({ line, at: lineTime(line)! }))
    const r = finished(t0)
    r.charName = 'Exile_one'
    // A break of 5 minutes in act 2: the timer was paused, the log clock wasn't.
    r.splits = r.splits.map((s, i) => ({ ...s, totalMs: s.totalMs - (i >= 1 ? 5 * MIN * S : 0) }))
    r.elapsedMs = 65 * MIN * S
    const tl = rebuildTimeline(r, raw, POE2_TIMELINE)
    expect(tl.zones.map(z => z[0])).toEqual(['G1_1', 'G2_1', 'G3_1', 'G4_1_1', 'P2_1', 'P1_1', 'P3_1', 'G_Endgame_Town'])
    expect(tl.zones[0][1]).toBe('The Riverbank')
    expect(levelSteps(tl)).toEqual([[60, 2]])
    expect(deathCount(tl)).toBe(1)
    // Exact at each split, in the order the interludes were played.
    const entered = tl.ev.filter(e => e[1] === 'z').map(e => e[0])
    expect(entered).toEqual([0, 10, 15, 25, 35, 45, 55, 65].map(m => m * MIN))
    const acts = zonesByAct(r, tl, null, null, undefined, POE2_TIMELINE)
    expect(acts.map(a => [a.act, a.zones.map(z => z.areaId)])).toEqual([
      [1, ['G1_1']], [2, ['G2_1']], [3, ['G3_1']], [4, ['G4_1_1']], [22, ['P2_1']], [21, ['P1_1']], [23, ['P3_1']]
    ])
    expect(acts[1].zones[0].sec).toBe(5 * MIN)
  })
})

describe("PoE 2: the Timeline's idle line (pick R3)", () => {
  it('counts zones, town time and deaths of a real Act 1', () => {
    const tl = newTimeline(1)
    feed(tl, [
      [0, area('G1_1')], [1, zone('The Riverbank')],
      [180, area('G1_town')], [181, zone('Clearfell Encampment')],
      [240, area('G1_2')], [241, zone('Clearfell')]
    ])
    expect(idleSummary(zoneVisits(tl, 300, POE2_TIMELINE), 2)).toBe(`2 zones · ${formatClock(60 * S)} in town · ☠ 2`)
  })
})
