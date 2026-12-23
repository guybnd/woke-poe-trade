// Leaving town, hideout and AFK time out of the run timer's splits (pick T1),
// both games. The AFK lines are real ones from Client.txt (PoE 1, 1 Dec);
// PoE 2 writes the same text.
import { describe, it, expect, afterEach } from 'vitest'
import { parseLogLine } from '@/web/woke/campaign/log-parse'
import { parsePoe2Line } from '@/web/woke/poe2/client-log'
import type { LogEvent } from '@/web/woke/campaign/log-parse'
import {
  POE1_RUN_RULES, adjustRun, adjustedStore, afkLine, applyAfk, applyRunEvent, awayNow, gameRestarted, isApprox, newRun,
  pauseRun, personalBest, resumeRun, runElapsed, runTotal, useRunRules
} from '@/web/woke/campaign/run-timer'
import type { CampaignRun, RunTimerStore, RunTimerWidget } from '@/web/woke/campaign/run-timer'
import { POE2_RUN_RULES } from '@/web/woke/poe2/run-timer'

type W = Pick<RunTimerWidget, 'run' | 'history' | 'autoStart' | 'charName' | 'subSplits'>
const widget = (): W => ({ run: null, history: [], autoStart: true, charName: '', subSplits: true })
const store = (w: W, skip: { town?: boolean, afk?: boolean }): RunTimerStore =>
  ({ run: w.run, history: w.history, compareTo: null, lastLogAt: 0, skipTown: skip.town, skipAfk: skip.afk })

const MIN = 60_000
const AFK_ON = '2026/12/01 17:27:46 1338742375 cffb06be [INFO Client 36128] : AFK mode is now ON. Autoreply "This player is AFK."'
const AFK_OFF = '2026/12/01 18:59:00 1344215828 cffb06be [INFO Client 36128] : AFK mode is now OFF.'
const area1 = (id: string) => `2026/11/05 10:00:00 1 abc [DEBUG Client 1] Generating level 10 area "${id}" with seed 1`
const enter1 = (w: W, id: string, at: number) => { applyRunEvent(w, parseLogLine(area1(id))!, at) }

afterEach(() => { useRunRules(null) })

describe('AFK lines', () => {
  it('reads the game\'s own AFK on and off lines, nothing else', () => {
    expect(afkLine(AFK_ON)).toBe(true)
    expect(afkLine(AFK_OFF)).toBe(false)
    expect(afkLine('2026/12/01 18:59:00 1 abc [INFO Client 1] @From Someone: AFK mode is now ON')).toBeNull()
    expect(afkLine(area1('1_1_1'))).toBeNull()
  })
})

describe('PoE 1: town, hideout and AFK left out', () => {
  // Act 1: 10 min out, 5 min in Lioneye's Watch (2 of them AFK there), 3 min AFK
  // in the field, 2 min out; then act 2.
  function play () {
    const w = widget()
    enter1(w, '1_1_1', 0)
    enter1(w, '1_1_town', 10 * MIN)
    applyAfk(w, true, 13 * MIN)
    enter1(w, '1_1_2', 15 * MIN)
    applyAfk(w, false, 18 * MIN)
    enter1(w, '1_2_1', 20 * MIN)
    return w
  }

  it('keeps town, AFK and both-at-once time on each split', () => {
    const w = play()
    expect(w.run!.splits[0]).toMatchObject({ act: 1, totalMs: 20 * MIN, townMs: 5 * MIN, afkMs: 5 * MIN, bothMs: 2 * MIN })
  })

  it('leaves out town, AFK, or both (time that was both comes off once)', () => {
    const w = play()
    const split = (o: { town: boolean, afk: boolean }) => adjustRun(w.run!, o, 20 * MIN).splits[0].totalMs
    expect(split({ town: false, afk: false })).toBe(20 * MIN)
    expect(split({ town: true, afk: false })).toBe(15 * MIN)
    expect(split({ town: false, afk: true })).toBe(15 * MIN)
    expect(split({ town: true, afk: true })).toBe(12 * MIN)
  })

  it('the live clock runs without the time left out, and leaves the run itself alone', () => {
    const w = play()
    enter1(w, '1_2_town', 25 * MIN)
    const shown = adjustedStore(store(w, { town: true }), 27 * MIN)
    // 27 min, minus 5 in act 1's town and 2 in act 2's town so far.
    expect(runElapsed(shown.run!, 27 * MIN)).toBe(20 * MIN)
    expect(runElapsed(w.run!, 27 * MIN)).toBe(27 * MIN)
    expect(w.run!.splits[0].totalMs).toBe(20 * MIN)
  })

  it('AFK ends with the game: a restart closes it', () => {
    const w = play()
    applyAfk(w, true, 21 * MIN)
    expect(gameRestarted(w, 24 * MIN)).toBe(true)
    expect(awayNow(w.run!, 24 * 60 * MIN).afkMs).toBe(8 * MIN)
  })

  it.each([['PoE 1', null], ['PoE 2', POE2_RUN_RULES]] as const)('%s: a restart closes AFK of a run paused by hand too, and leaves it paused', (_game, rules) => {
    useRunRules(rules)
    const w = { run: newRun(0) }
    pauseRun(w.run, 10 * MIN)
    applyAfk(w, true, 15 * MIN)
    expect(gameRestarted(w, 30 * MIN)).toBe(true)
    expect(w.run.runningSince).toBeNull()
    expect(w.run.pausedByClose).toBeFalsy()
    resumeRun(w.run, 1000 * MIN)
    expect(runElapsed(w.run, 1020 * MIN)).toBe(30 * MIN)
    expect(awayNow(w.run, 1020 * MIN).afkMs).toBe(0)
  })

  it('a finished run\'s clock leaves the time out too', () => {
    const w = play()
    w.run!.finished = true
    w.run!.runningSince = null
    w.run!.elapsedMs = 20 * MIN
    expect(runElapsed(adjustRun(w.run!, { town: true, afk: false }, 99 * MIN), 99 * MIN)).toBe(15 * MIN)
  })

  it('a run timed before this keeps its whole time, marked approximate', () => {
    const old = newRun(1)
    old.splits = [{ act: 1, totalMs: 41 * MIN, level: 15 }]
    const o = { town: true, afk: true }
    expect(adjustRun(old, o, 0)).toBe(old)
    expect(isApprox(old, o)).toBe(true)
    expect(isApprox(old, { town: false, afk: false })).toBe(false)
    expect(isApprox(play().run, o)).toBe(false)
  })

  it('the personal best is picked by the time without town', () => {
    // Run 1 is faster on the clock, run 2 spent 2 hours of it in town.
    const fast = finished(1, 300, 10)
    const slow = finished(2, 320, 120)
    const w = { ...widget(), history: [fast, slow] }
    expect(personalBest(w.history)?.id).toBe(1)
    const shown = adjustedStore(store(w, { town: true }), 0)
    const pb = personalBest(shown.history)!
    expect(pb.id).toBe(2)
    expect(runTotal(pb)).toBe(200 * MIN)
  })
})

// A finished PoE 1 run: `min` minutes over 10 equal acts, `townMin` of it in town.
function finished (id: number, min: number, townMin: number): CampaignRun {
  const run = newRun(id)
  run.splits = Array.from({ length: 10 }, (_, i) => ({
    act: i + 1, totalMs: (i + 1) * min / 10 * MIN, level: 60, townMs: (i + 1) * townMin / 10 * MIN, afkMs: 0, bothMs: 0
  }))
  run.act = 10
  run.finished = true
  return run
}

describe('PoE 2: town, hideout and AFK left out', () => {
  const area2 = (id: string) => `2026/11/30 10:00:00 1 abc [DEBUG Client 1] Generating level 10 area "${id}" with seed 1`
  const enter2 = (w: W, id: string, at: number) => { POE2_RUN_RULES.applyRunEvent(w, parsePoe2Line(area2(id)) as LogEvent, at) }

  it('Clearfell Encampment and AFK come off act 1', () => {
    useRunRules(POE2_RUN_RULES)
    const w = widget()
    enter2(w, 'G1_1', 0)
    enter2(w, 'G1_town', 8 * MIN)
    applyAfk(w, true, 10 * MIN)
    enter2(w, 'G1_2', 12 * MIN)
    applyAfk(w, false, 14 * MIN)
    enter2(w, 'G2_1', 30 * MIN)
    const s = w.run!.splits[0]
    expect(s).toMatchObject({ act: 1, totalMs: 30 * MIN, townMs: 4 * MIN, afkMs: 4 * MIN, bothMs: 2 * MIN })
    expect(adjustRun(w.run!, { town: true, afk: true }, 30 * MIN).splits[0].totalMs).toBe(24 * MIN)
    expect(POE1_RUN_RULES.game).toBe('poe1')
  })
})
