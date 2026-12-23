// Town and AFK time left out of the Timeline tab, and filled in for runs
// timed before the run timer kept it (from each run's saved timeline), so the
// Splits tab's switches work on them too. PoE 1 zones are from a real act 1,
// PoE 2's from its own area ids; the AFK lines are real Client.txt lines.
import { describe, it, expect } from 'vitest'
import { adjustRun, hasAway, isApprox, newRun } from '@/web/woke/campaign/run-timer'
import type { CampaignRun } from '@/web/woke/campaign/run-timer'
import {
  afkSpans, backfillAway, cutTimeline, deathCount, leaveSpans, newTimeline, rebuildTimeline, recordStep, townSpans, zoneVisits, zonesByAct
} from '@/web/woke/campaign/run-timeline'
import type { RunTimeline } from '@/web/woke/campaign/run-timeline'
import { POE2_TIMELINE } from '@/web/woke/poe2/run-timer'

const S = 1000
const MIN = 60

function feed (tl: RunTimeline, steps: Array<[number, Parameters<typeof recordStep>[1]]>) {
  for (const [sec, input] of steps) recordStep(tl, input, sec * S, sec * S)
}
const area = (areaId: string) => ({ kind: 'area' as const, areaId })
const zone = (name: string) => ({ kind: 'zone' as const, name })
const afk = (on: boolean) => ({ kind: 'afk' as const, on })

// A real act 1 start: Lioneye's Watch 80-128 s and 324-407 s (131 s in town).
// `extra`: more steps (AFK) slotted in at their times, as the log has them.
function act1 (extra: Array<[number, Parameters<typeof recordStep>[1]]> = []): RunTimeline {
  const tl = newTimeline(1)
  const steps: Array<[number, Parameters<typeof recordStep>[1]]> = [...extra,
    [0, area('1_1_1')], [2, zone('The Twilight Strand')],
    [80, area('1_1_town')], [81, zone("Lioneye's Watch")],
    [128, area('1_1_2')], [129, zone('The Coast')],
    [187, area('1_1_2a')], [188, zone('The Tidal Island')], [275, { kind: 'death' as const }],
    [324, area('1_1_town')], [325, zone("Lioneye's Watch")],
    [407, area('1_1_2')], [408, zone('The Coast')],
    [500, area('1_2_1')], [501, zone('The Southern Forest')]
  ]
  feed(tl, steps.sort((a, b) => a[0] - b[0]))
  return tl
}
// Timed before the update: no town or AFK stamps on its split.
function oldRun (id = 1, splitSec = 500, endSec = 600): CampaignRun {
  const r = newRun(id)
  r.splits = [{ act: 1, totalMs: splitSec * S, level: null }]
  r.act = 2
  r.finished = true
  r.elapsedMs = endSec * S
  return r
}

describe('PoE 1: the Timeline without town time', () => {
  it('finds the town stretches in the timeline', () => {
    expect(townSpans(act1(), 600)).toEqual([[80, 128], [324, 407]])
  })

  it('moves every step, split and the end earlier by the town time before it', () => {
    const tl = act1()
    const run = oldRun()
    const cut = cutTimeline(run, tl, 600, leaveSpans(tl, 600, { town: true, afk: false }))
    expect(cut.run.splits[0].totalMs).toBe((500 - 131) * S)
    expect(cut.endSec).toBe(600 - 131)
    const v = zoneVisits(cut.tl, cut.endSec)
    // Towns end up with no time; the rest keep theirs.
    expect(v.filter(x => x.town).every(x => x.dur === 0)).toBe(true)
    expect(v.find(x => x.name === 'The Tidal Island')!.dur).toBe(324 - 187)
    // Act 1's zones add up to the act's time without town.
    const acts = zonesByAct(cut.run, cut.tl, null, null, cut.endSec)
    expect(acts[0].zones.reduce((n, z) => n + z.sec, 0)).toBe(500 - 131)
    // The source is untouched.
    expect(run.splits[0].totalMs).toBe(500 * S)
  })

  it('leaves nothing out with both switches on Count', () => {
    const tl = act1()
    const run = oldRun()
    const cut = cutTimeline(run, tl, 600, leaveSpans(tl, 600, { town: false, afk: false }))
    expect(cut.run).toBe(run)
  })

  it('records AFK on and off, once each, and AFK steps are not deaths', () => {
    const tl = act1([[200, afk(true)], [210, afk(true)], [260, afk(false)], [270, afk(false)]])
    expect(tl.ev.filter(e => e[1] === 'a')).toEqual([[200, 'a', 1], [260, 'a', 0]])
    expect(afkSpans(tl, 600)).toEqual([[200, 260]])
    expect(deathCount(tl)).toBe(1)
    expect(zoneVisits(tl, 600).find(x => x.name === 'The Tidal Island')!.deaths).toBe(1)
  })

  it('counts time that was town and AFK at once only once', () => {
    const tl = act1([[300, afk(true)], [350, afk(false)]]) // 300-324 out, 324-350 in town
    const spans = leaveSpans(tl, 600, { town: true, afk: true })
    expect(spans).toEqual([[80, 128], [300, 407]])
    const cut = cutTimeline(oldRun(), tl, 600, spans)
    expect(cut.run.splits[0].totalMs).toBe((500 - 48 - 107) * S)
  })

  it('rebuilds AFK from real Client.txt lines', () => {
    const t0 = new Date(2026, 11, 1, 17, 27, 0).getTime()
    const at = (sec: number) => t0 + sec * S
    const raw = [
      { line: '2026/12/01 17:27:00 1 cffb06be [DEBUG Client 36128] Generating level 1 area "1_1_1" with seed 1', at: at(0) },
      { line: '2026/12/01 17:27:46 1338742375 cffb06be [INFO Client 36128] : AFK mode is now ON. Autoreply "This player is AFK."', at: at(46) },
      { line: '2026/12/01 17:28:46 1344215828 cffb06be [INFO Client 36128] : AFK mode is now OFF.', at: at(106) }
    ]
    const r = oldRun(t0, 500, 600)
    r.startedAt = t0
    r.endedAt = at(600)
    const tl = rebuildTimeline(r, raw)
    expect(tl.afk).toBe(true)
    expect(afkSpans(tl, 600)).toEqual([[46, 106]])
  })

  it('ends AFK at the last line before the game closed (the next start never says it is off)', () => {
    const t0 = new Date(2026, 11, 1, 17, 27, 0).getTime()
    const at = (sec: number) => t0 + sec * S
    const raw = [
      { line: '2026/12/01 17:27:00 1 cffb06be [DEBUG Client 36128] Generating level 1 area "1_1_1" with seed 1', at: at(0) },
      { line: '2026/12/01 17:27:46 1338742375 cffb06be [INFO Client 36128] : AFK mode is now ON. Autoreply "This player is AFK."', at: at(46) },
      { line: '2026/12/01 17:28:40 1338796375 cffb06be [INFO Client 36128] #Someone: hi', at: at(100) },
      { line: '2026/12/01 17:29:00 ***** LOG FILE OPENING *****', at: at(120) },
      { line: '2026/12/01 17:29:30 1 cffb06be [DEBUG Client 36128] Generating level 2 area "1_1_2" with seed 1', at: at(150) },
      { line: '2026/12/01 17:31:46 1338742375 cffb06be [INFO Client 36128] : AFK mode is now ON. Autoreply "This player is AFK."', at: at(286) },
      { line: '2026/12/01 17:32:00 1344215828 cffb06be [INFO Client 36128] : AFK mode is now OFF.', at: at(300) }
    ]
    const r = oldRun(t0, 500, 600)
    r.startedAt = t0
    r.endedAt = at(600)
    const tl = rebuildTimeline(r, raw)
    expect(afkSpans(tl, 600)).toEqual([[46, 100], [286, 300]])
  })

  it('marks town time from a rebuilt timeline as an estimate', () => {
    const run = oldRun()
    const tl = act1()
    tl.rebuilt = true
    backfillAway(run, tl)
    expect(run.awayEstimated).toBe(true)
    expect(isApprox(run, { town: true, afk: false })).toBe(true)
    expect(isApprox(run, { town: false, afk: false })).toBe(false)
  })
})

describe('older runs get their town time from their timeline', () => {
  it('fills in each split, so the Splits switch cuts them', () => {
    const run = oldRun()
    expect(hasAway(run)).toBe(false)
    const tl = act1()
    delete tl.afk // recorded before AFK was kept
    expect(backfillAway(run, tl)).toBe(true)
    expect(hasAway(run)).toBe(true)
    expect(run.splits[0].townMs).toBe(131 * S)
    expect(run.afkUnknown).toBe(true)
    const shown = adjustRun(run, { town: true, afk: false }, 0)
    expect(shown.splits[0].totalMs).toBe((500 - 131) * S)
    // Town: exact now. AFK: still unknown, so marked ~.
    expect(isApprox(run, { town: true, afk: false })).toBe(false)
    expect(isApprox(run, { town: false, afk: true })).toBe(true)
    // Once is enough.
    expect(backfillAway(run, tl)).toBe(false)
  })

  it('takes AFK too when the timeline kept it', () => {
    const run = oldRun()
    const tl = act1([[200, afk(true)], [260, afk(false)]])
    backfillAway(run, tl)
    expect(run.splits[0].afkMs).toBe(60 * S)
    expect(run.afkUnknown).toBeUndefined()
    expect(adjustRun(run, { town: true, afk: true }, 0).splits[0].totalMs).toBe((500 - 131 - 60) * S)
  })

  it('leaves a run with no zones in its timeline alone', () => {
    const run = oldRun()
    expect(backfillAway(run, newTimeline(1))).toBe(false)
    expect(hasAway(run)).toBe(false)
  })
})

describe('PoE 2', () => {
  // Clearfell Encampment 3-10 min, Kingsmarch 45-50 min; the Ziggurat Refuge ends the run.
  function campaign (): RunTimeline {
    const tl = newTimeline(1)
    feed(tl, [
      [0, area('G1_1')], [1, zone('The Riverbank ')], [3 * MIN, area('G1_town')], [3 * MIN + 1, zone('Clearfell Encampment')],
      [10 * MIN, area('G2_1')], [10 * MIN + 1, zone('Vastiri Outskirts')],
      [20 * MIN, area('G3_1')], [20 * MIN + 1, zone('Sandswept Marsh')],
      [30 * MIN, area('G4_1_1')], [30 * MIN + 1, zone('Isle of Kin')],
      [40 * MIN, area('P2_1')], [40 * MIN + 1, zone('The Khari Crossing')],
      [45 * MIN, area('G4_town')], [45 * MIN + 1, zone('Kingsmarch')],
      [50 * MIN, area('P1_1')], [50 * MIN + 1, zone('Scorched Farmlands')],
      [60 * MIN, area('P3_1')], [60 * MIN + 1, zone('Ashen Forest')],
      [70 * MIN, area('G_Endgame_Town')], [70 * MIN + 1, zone('The Ziggurat Refuge')]
    ])
    return tl
  }
  function finished (): CampaignRun {
    const r = newRun(1)
    r.splits = [1, 2, 3, 4, 22, 21, 23].map((act, i) => ({ act, totalMs: (i + 1) * 10 * MIN * S, level: null }))
    r.act = 23
    r.finished = true
    r.elapsedMs = 70 * MIN * S
    return r
  }

  it('cuts town out of the chapters, but not the end town', () => {
    const tl = campaign()
    expect(townSpans(tl, 70 * MIN, POE2_TIMELINE)).toEqual([[3 * MIN, 10 * MIN], [45 * MIN, 50 * MIN]])
    const cut = cutTimeline(finished(), tl, 70 * MIN, leaveSpans(tl, 70 * MIN, { town: true, afk: false }, POE2_TIMELINE))
    expect(cut.run.splits.map(s => s.totalMs / S / MIN)).toEqual([3, 13, 23, 33, 38, 48, 58])
    const acts = zonesByAct(cut.run, cut.tl, null, null, cut.endSec, POE2_TIMELINE)
    expect(acts.map(a => a.act)).toEqual([1, 2, 3, 4, 22, 21, 23])
  })

  it('fills in an older PoE 2 run', () => {
    const run = finished()
    backfillAway(run, campaign(), POE2_TIMELINE)
    expect(run.splits.map(s => s.townMs! / S / MIN)).toEqual([7, 7, 7, 7, 12, 12, 12])
    expect(adjustRun(run, { town: true, afk: false }, 0).splits[6].totalMs).toBe(58 * MIN * S)
  })
})
