// The run timer against what Client.txt really writes: the area ids, speakers
// and character mix-ups below all come from a real log.
import { describe, it, expect } from 'vitest'
import { parseLogLine } from '@/web/woke/campaign/log-parse'
import {
  HISTORY_LIMIT, SUB_SPLITS, applyBossSpeech, applyRunEvent, gameRestarted, runElapsed, townElapsed, bestSegments, endRun, isCleanRun, newRun, personalBest, startRun, sumOfBest, sumOfBestNow
} from '@/web/woke/campaign/run-timer'
import type { CampaignRun, RunTimerWidget } from '@/web/woke/campaign/run-timer'

type W = Pick<RunTimerWidget, 'run' | 'history' | 'autoStart' | 'charName' | 'subSplits'>

function widget (): W {
  return { run: null, history: [], autoStart: true, charName: '', subSplits: true }
}

const MIN = 60_000
const area = (id: string) => `2026/11/05 10:00:00 1 abc [DEBUG Client 1] Generating level 10 area "${id}" with seed 1`
const say = (who: string) => `2026/11/05 10:00:00 1 abc [INFO Client 1] ${who}: Some line.`

function enter (w: W, id: string, at: number) {
  applyRunEvent(w, parseLogLine(area(id))!, at)
}

// A finished run with `actMin` minutes in each of the 10 acts.
function finished (id: number, actMin: number[]): CampaignRun {
  const run = newRun(id)
  let total = 0
  run.splits = actMin.map((m, i) => { total += m * MIN; return { act: i + 1, totalMs: total, level: 50 } })
  run.act = 10
  run.finished = true
  return run
}

describe('run timer and other characters', () => {
  it('an alt entering a later act moves nothing', () => {
    const w = widget()
    enter(w, '1_1_1', 0)
    enter(w, '1_2_town', 10 * MIN)
    enter(w, '2_9_town', 11 * MIN)
    expect(w.run!.act).toBe(2)
    expect(w.run!.splits.map(s => s.act)).toEqual([1])
  })

  it('the Epilogue finishes a run only from act 10', () => {
    const w = widget()
    enter(w, '1_1_1', 0)
    enter(w, '1_2_town', 10 * MIN)
    enter(w, '2_11_endless', 12 * MIN)
    expect(w.run!.finished).toBe(false)
    expect(w.history).toEqual([])
  })

  it('walking the acts in order still splits each and finishes', () => {
    const w = widget()
    enter(w, '1_1_1', 0)
    const acts = ['1_2_town', '1_3_town', '1_4_town', '1_5_town', '2_6_town', '2_7_town', '2_8_town', '2_9_town', '2_10_town', '2_11_endless']
    acts.forEach((id, i) => { enter(w, id, (i + 1) * 10 * MIN) })
    expect(w.run!.finished).toBe(true)
    expect(w.run!.splits.map(s => s.act)).toEqual([1, 2, 3, 4, 5, 6, 7, 8, 9, 10])
    expect(personalBest(w.history)?.id).toBe(w.run!.id)
  })
})

describe('run timer staying in step with its own character', () => {
  const level = (w: W, name: string, at: number) => { applyRunEvent(w, parseLogLine(`2026/11/05 10:00:00 1 abc [INFO Client 1] : ${name} (Witch) is now level 40`)!, at) }

  it('a run started by hand in a later act begins there', () => {
    const w = widget()
    startRun(w, 0)
    enter(w, '1_3_town', MIN)
    expect(w.run!.act).toBe(3)
    expect(w.run!.splits).toEqual([])
    enter(w, '1_4_town', 2 * MIN)
    expect(w.run!.splits.map(s => s.act)).toEqual([3])
  })

  it('catches up when its own character levels in a later act', () => {
    const w = widget()
    enter(w, '1_1_1', 0)
    level(w, 'Mine', MIN)
    enter(w, '1_4_town', 60 * MIN)
    expect(w.run!.act).toBe(1)
    level(w, 'Mine', 61 * MIN)
    expect(w.run!.act).toBe(4)
    expect(w.run!.splits.map(s => s.act)).toEqual([1, 2, 3])
    expect(isCleanRun(w.run!)).toBe(false)
  })

  it("another character's level-up in a later act moves nothing", () => {
    const w = widget()
    enter(w, '1_1_1', 0)
    level(w, 'Mine', MIN)
    enter(w, '1_4_town', 60 * MIN)
    level(w, 'Alt', 61 * MIN)
    expect(w.run!.act).toBe(1)
  })
})

describe('personal best with broken runs saved earlier', () => {
  const clean = finished(1, Array<number>(10).fill(30))
  // What an alt used to cause: 8 acts in the same instant, a 2-minute "PB".
  const broken = finished(2, [1, 1, 0, 0, 0, 0, 0, 0, 0, 0])

  it('tells them apart', () => {
    expect(isCleanRun(clean)).toBe(true)
    expect(isCleanRun(broken)).toBe(false)
  })

  it('leaves broken runs out of PB and sum of best', () => {
    expect(personalBest([broken, clean])?.id).toBe(1)
    expect(bestSegments([broken, clean]).get(3)).toBe(30 * MIN)
    expect(sumOfBest([broken, clean])).toBe(300 * MIN)
  })

  it('keeps the PB when newer runs fill the history', () => {
    const w = widget()
    w.history = [finished(1, Array<number>(10).fill(30))]
    for (let i = 0; i <= HISTORY_LIMIT; i++) {
      startRun(w, 1000 + i * 2 * MIN)
      w.run!.elapsedMs = 2 * MIN
      w.run!.runningSince = null
      w.run!.splits = [{ act: 1, totalMs: 2 * MIN, level: 5 }]
      endRun(w, 1000 + i * 2 * MIN)
    }
    expect(w.history.length).toBe(HISTORY_LIMIT)
    expect(personalBest(w.history)?.id).toBe(1)
  })
})

describe('boss sub-splits', () => {
  it('every boss sits in an area of its own act', () => {
    for (const def of SUB_SPLITS) {
      expect(Number(/^\d+_(\d+)_/.exec(def.areaId)?.[1])).toBe(def.act)
    }
  })

  it('a boss that speaks is timed by its first line in its area', () => {
    const w = widget()
    enter(w, '1_1_1', 0)
    enter(w, '1_1_7_2', 5 * MIN)
    expect(w.run!.marks).toEqual([])
    expect(applyBossSpeech(w, say('Brutus, the Warden'), 7 * MIN)).toBe(true)
    expect(applyBossSpeech(w, say('Brutus, the Warden'), 8 * MIN)).toBe(false)
    expect(w.run!.marks).toMatchObject([{ id: 'brutus', totalMs: expect.any(Number) }])
    expect(w.run!.marks![0].totalMs).toBe(w.run!.elapsedMs + 7 * MIN - w.run!.runningSince!)
  })

  it('the same words anywhere else count for nothing', () => {
    const w = widget()
    enter(w, '1_1_1', 0)
    enter(w, '1_1_6', MIN)
    expect(applyBossSpeech(w, say('Brutus, the Warden'), 2 * MIN)).toBe(false)
    expect(applyBossSpeech(w, say('Merveil'), 2 * MIN)).toBe(false)
  })

  it('player chat never counts', () => {
    const w = widget()
    enter(w, '1_1_1', 0)
    enter(w, '1_1_7_2', MIN)
    expect(applyBossSpeech(w, say('#Brutus, the Warden'), 2 * MIN)).toBe(false)
  })

  it('a boss that stays silent is timed on entering its area', () => {
    const w = widget()
    enter(w, '1_1_1', 0)
    enter(w, '1_2_town', MIN)
    enter(w, '1_2_10', 2 * MIN)
    expect(w.run!.marks!.map(m => m.id)).toEqual(['weaver'])
  })

  it('stay off when the setting is off', () => {
    const w = widget()
    w.subSplits = false
    enter(w, '1_1_1', 0)
    enter(w, '1_1_7_2', MIN)
    expect(applyBossSpeech(w, say('Brutus, the Warden'), 2 * MIN)).toBe(false)
    expect(w.run!.marks).toEqual([])
  })
})

describe('run timer: town time', () => {
  it('counts time in towns and hideouts apart', async () => {
    const { townElapsed, runElapsed } = await import('@/web/woke/campaign/run-timer')
    const w = widget()
    enter(w, '1_1_1', 0)
    enter(w, '1_1_town', 4 * MIN)
    enter(w, '1_1_2', 6 * MIN)
    enter(w, 'HideoutFelled', 8 * MIN)
    expect(townElapsed(w.run!, 9 * MIN)).toBe(3 * MIN)
    expect(runElapsed(w.run!, 9 * MIN)).toBe(9 * MIN)
  })
})

describe('run timer and the game closing', () => {
  it("time with the game closed isn't run time", () => {
    const w = widget()
    enter(w, '1_1_1', 0)
    enter(w, '1_1_town', 10 * MIN)
    // Last line at 15 min, the game opens again the next day.
    const nextDay = 20 * 60 * MIN
    expect(gameRestarted(w, 15 * MIN)).toBe(true)
    expect(runElapsed(w.run!, nextDay)).toBe(15 * MIN)
    enter(w, '1_1_2', nextDay)
    expect(runElapsed(w.run!, nextDay + 5 * MIN)).toBe(20 * MIN)
    expect(townElapsed(w.run!, nextDay + 5 * MIN)).toBe(5 * MIN)
  })

  it('a run paused by hand stays paused', () => {
    const w = widget()
    enter(w, '1_1_1', 0)
    w.run!.elapsedMs = runElapsed(w.run!, 5 * MIN)
    w.run!.runningSince = null
    expect(gameRestarted(w, 6 * MIN)).toBe(false)
    enter(w, '1_1_2', 60 * MIN)
    expect(w.run!.runningSince).toBeNull()
  })
})

// Pick new-char-run, the same rule as PoE 2: before the first split a new
// Twilight Strand (another seed) or another character reaching level 2 is a
// new character's run. The same seed again is the same Strand.
describe('a new character before the first split', () => {
  const strand = (seed: string) => `2026/11/05 10:00:00 1 abc [DEBUG Client 1] Generating level 1 area "1_1_1" with seed ${seed}`
  const lvl = (name: string, n: number) => `2026/11/05 10:00:00 1 abc [INFO Client 1] : ${name} (Marauder) is now level ${n}`

  it('a new Strand seed starts a new run; the same seed keeps it', () => {
    const w = widget()
    applyRunEvent(w, parseLogLine(strand('111'))!, 0)
    const run = w.run
    applyRunEvent(w, parseLogLine(strand('111'))!, 2 * MIN)
    expect(w.run).toBe(run)
    applyRunEvent(w, parseLogLine(lvl('Alpha', 3))!, 5 * MIN)
    // A new Strand: Alpha's run waits for another character to reach level 2.
    applyRunEvent(w, parseLogLine(strand('222'))!, 8 * MIN)
    expect(w.run).toBe(run)
    applyRunEvent(w, parseLogLine(lvl('Beta', 2))!, 9 * MIN)
    expect(w.run).not.toBe(run)
    expect(w.run!.charName).toBe('Beta')
    expect(w.run!.startedAt).toBe(8 * MIN)
    expect(w.run!.startSeed).toBe('222')
  })

  it('a run nobody has levelled in yet starts again on a new Strand', () => {
    const w = widget()
    applyRunEvent(w, parseLogLine(strand('111'))!, 0)
    const run = w.run
    applyRunEvent(w, parseLogLine(strand('222'))!, 3 * MIN)
    expect(w.run).not.toBe(run)
    expect(w.run!.startedAt).toBe(3 * MIN)
  })

  it('a party member reaching level 2 never takes the run', () => {
    const w = widget()
    applyRunEvent(w, parseLogLine(strand('111'))!, 0)
    applyRunEvent(w, parseLogLine(lvl('Alpha', 3))!, 5 * MIN)
    applyRunEvent(w, parseLogLine(lvl('Beta', 2))!, 9 * MIN)
    expect(w.run!.charName).toBe('Alpha')
    expect(w.run!.startedAt).toBe(0)
  })

  it('the same character in a fresh Strand keeps its run', () => {
    const w = widget()
    applyRunEvent(w, parseLogLine(strand('111'))!, 0)
    applyRunEvent(w, parseLogLine(lvl('Alpha', 3))!, 5 * MIN)
    const run = w.run
    applyRunEvent(w, parseLogLine(strand('222'))!, 8 * MIN)
    applyRunEvent(w, parseLogLine(lvl('Alpha', 4))!, 10 * MIN)
    applyRunEvent(w, parseLogLine(lvl('Beta', 2))!, 11 * MIN)
    expect(w.run).toBe(run)
    expect(w.run!.level).toBe(4)
  })
})

describe('sum of best during a run', () => {
  it("counts the current run's gold splits at once, and never its slower ones", () => {
    const history = [finished(1, Array<number>(10).fill(30))]
    const run = finished(2, [20, 40])
    run.act = 3
    run.finished = false
    expect(sumOfBestNow({ history, run: null })).toBe(300 * MIN)
    expect(sumOfBestNow({ history, run })).toBe(290 * MIN)
    expect(sumOfBestNow({ history: [], run })).toBeNull()
    // Ended, then deleted from the past runs: gone from here too.
    run.finished = true
    expect(sumOfBestNow({ history, run })).toBe(300 * MIN)
  })
})
