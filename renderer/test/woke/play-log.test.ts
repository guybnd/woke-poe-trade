// The time in maps that Session story's card (story.ts), Map history
// (map-log.ts) and Net worth (play-time.ts) read from the same Client.txt.
import { afterEach, describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import { fixture } from '../helpers/game-data'
import * as Data from '@/assets/data'
import { Poe2Areas } from '@/assets/data/poe2/areas'
import type { Poe2AreaFile } from '@/assets/data/poe2/areas'
import { poe2AreaRules } from '@/web/woke/poe2/area-rules'
import { poe2LogEvent } from '@/web/woke/poe2/client-log'
import { useAreaRules } from '@/web/woke/shared/area-rules'
import { useLogReader } from '@/web/woke/campaign/log-parse'
import { MapLog } from '@/web/woke/session-story/map-log'
import type { MapRecord } from '@/web/woke/session-story/map-log'
import { isLogbookKey } from '@/web/woke/session-story/logbook-runs'
import { NightTracker, summarize } from '@/web/woke/session-story/story'
import type { NightDraft } from '@/web/woke/session-story/story'
import { PlayLog } from '@/web/woke/shared/play-log'
import { lineTime } from '@/web/woke/campaign/log-tail'
import { emptyMarks, feedMarks, timeIn } from '@/web/woke/net-worth/play-time'

const AREAS = new Poe2Areas(JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../public/data/poe2/areas.json'), 'utf-8')) as Poe2AreaFile)
const lines = (text: string) => text.split(/\r?\n/).filter(l => l && !l.startsWith('#'))
const poe2Night = (n: 1 | 2) => lines(fixture('client-logs/poe2-real-nights.txt').split(/^# NIGHT \d\r?$/m)[n])

function usePoe2 () {
  Data.useGameData('poe2')
  useAreaRules(poe2AreaRules(AREAS))
  useLogReader(poe2LogEvent)
}
afterEach(() => {
  useAreaRules(null)
  useLogReader(null)
  Data.useGameData('poe1')
})

const sum = (list: number[]) => list.reduce((n, x) => n + x, 0) / 1000

// Seconds in maps. `logbooks`: Session story's logbook runs, which only it
// counts as maps (session-story/logbook-runs.ts), apart.
function seconds (log: string[]) {
  const nights: NightDraft[] = []
  const tracker = new NightTracker(d => { nights.push(d) })
  for (const l of log) tracker.feed(l, 0)
  if (tracker.draft) nights.push(tracker.draft)
  const recs: MapRecord[] = []
  const maps = new MapLog({ onLeave: () => {}, onDone: r => { recs.push(r) } })
  for (const l of log) maps.feed(l, 0)
  maps.finish(maps.lastAt)
  const m = feedMarks(emptyMarks(), log)
  return {
    card: sum(nights.map(d => summarize(d).mapMs)),
    history: sum(recs.map(r => r.mapMs)),
    netWorth: timeIn(m.marks, m.marks[0].at, m.lastAt!).map / 1000,
    logbooks: sum(recs.filter(r => isLogbookKey(r.key)).map(r => r.mapMs))
  }
}

const stamp = (t: string) => `2026/11/04 ${t} 300000000 2caa1679`
const area = (t: string, id: string, seed: string, level = 83) => `${stamp(t)} [DEBUG Client 21088] Generating level ${level} area "${id}" with seed ${seed}`
const info = (t: string, text: string) => `${stamp(t)} [INFO Client 21088] ${text}`
const AFK_ON = ': AFK mode is now ON. Autoreply "x"'
const AFK_OFF = ': AFK mode is now OFF.'

describe('time in maps, one log through every tool', () => {
  it('a real PoE 1 session', () => {
    expect(seconds(lines(fixture('client-logs/mapping-session.txt')))).toEqual({ card: 370, history: 370, netWorth: 370, logbooks: 0 })
  })
  it('two real PoE 2 nights', () => {
    usePoe2()
    expect(seconds(poe2Night(1))).toEqual({ card: 18816, history: 18816, netWorth: 10914, logbooks: 7902 })
    expect(seconds(poe2Night(2))).toEqual({ card: 1565, history: 1565, netWorth: 2330, logbooks: 135 })
  })
  it('20 min in a map, 10 of them AFK', () => {
    expect(seconds([area('20:00:00', 'MapWorldsStrand', '11'), info('20:05:00', AFK_ON), info('20:15:00', AFK_OFF), area('20:20:00', 'HideoutLuxurious', '1', 68)])).toEqual({ card: 600, history: 600, netWorth: 600, logbooks: 0 })
  })
  it('a log quiet for 50 min in a map', () => {
    expect(seconds([area('20:00:00', 'MapWorldsStrand', '11'), info('20:10:00', ': hello'), area('21:00:00', 'HideoutLuxurious', '1', 68)])).toEqual({ card: 600, history: 600, netWorth: 1500, logbooks: 0 })
  })

  // Logbooks are maps in Session story only; night 2 has a quiet gap in a map
  // (a night ends at its last line, Net worth counts QUIET_GAP_MS more).
  it('a real log per game: the same map time in all three', () => {
    const same = (log: string[]) => {
      const s = seconds(log)
      expect(s.history).toBe(s.card)
      expect(s.netWorth).toBe(s.card - s.logbooks)
      expect(s.netWorth).toBeGreaterThan(0)
    }
    same(lines(fixture('client-logs/mapping-session.txt')))
    usePoe2()
    same(poe2Night(1))
  })
})

describe('the play log', () => {
  const at = (t: string) => new Date(`2026-11-04T${t}`).getTime()

  it('ends a stretch with each area, AFK and game start', () => {
    const log = new PlayLog()
    const ended = [
      area('20:00:00', 'MapWorldsStrand', '11'),
      area('20:04:00', 'MapSideArea1', '12'),
      info('20:05:00', AFK_ON),
      info('20:07:00', AFK_OFF),
      area('20:08:00', 'HideoutLuxurious', '1', 68),
      info('20:11:00', ': hello'),
      '2026/11/04 20:12:00 ***** LOG FILE OPENING *****'
    ].flatMap(l => log.feed(l, lineTime(l)!))
    const run = 'MapWorldsStrand:11'
    expect(ended.map(s => [(s.to - s.from) / 60_000, s.state, s.afk, s.runKey])).toEqual([
      [4, 'map', false, run], [1, 'map', false, run], [2, 'map', true, run], [1, 'map', false, run], [3, 'hub', false, null]
    ])
    expect(log.current).toMatchObject({ state: 'off', runKey: null })
  })

  it('a log read in two parts gives Net worth the same time', () => {
    const log = [area('20:00:00', 'MapWorldsStrand', '11'), info('20:05:00', AFK_ON), info('20:07:00', AFK_OFF), area('20:08:00', 'ChayulaLeagueTower', '5'), area('20:10:00', 'HideoutLuxurious', '1', 68)]
    const whole = feedMarks(emptyMarks(), log)
    for (let i = 1; i < log.length; i++) expect(feedMarks(feedMarks(emptyMarks(), log.slice(0, i)), log.slice(i)).marks, String(i)).toEqual(whole.marks)
  })

  it('a portal back into a side area after a stash read is still map time', () => {
    const log = [
      area('20:00:00', 'MapWorldsStrand', '11'), area('20:05:00', 'ChayulaLeagueTower', '5'), area('20:10:00', 'HideoutLuxurious', '1', 68),
      area('20:11:00', 'MapWorldsStrand', '11'), area('20:12:00', 'HideoutLuxurious', '1', 68), area('20:13:00', 'ChayulaLeagueTower', '5'), area('20:20:00', 'HideoutLuxurious', '1', 68)
    ]
    const mapMin = (m: ReturnType<typeof feedMarks>) => timeIn(m.marks, m.marks[0].at, m.lastAt!).map / 60_000
    expect(mapMin(feedMarks(emptyMarks(), log))).toBe(18)
    for (let i = 1; i < log.length; i++) expect(mapMin(feedMarks(feedMarks(emptyMarks(), log.slice(0, i)), log.slice(i))), String(i)).toBe(18)
  })

  it('a real PoE 2 night read in parts gives Net worth the same marks', () => {
    usePoe2()
    const log = poe2Night(1)
    const whole = feedMarks(emptyMarks(), log)
    for (const size of [7, 50, 333]) {
      let m = emptyMarks()
      for (let i = 0; i < log.length; i += size) m = feedMarks(m, log.slice(i, i + size))
      expect(m, String(size)).toEqual(whole)
    }
  })

  it('marks and nights from before side areas were kept still carry on', () => {
    const log = [area('20:00:00', 'MapWorldsStrand', '11'), area('20:05:00', 'ChayulaLeagueTower', '5'), area('20:10:00', 'HideoutLuxurious', '1', 68)]
    const { runs, ...old } = feedMarks(emptyMarks(), log.slice(0, 1))
    expect(runs).toBeDefined()
    expect(feedMarks(old, log.slice(1)).marks).toEqual(feedMarks(emptyMarks(), log).marks)
    // As master saved it.
    const at0 = at('20:00:00')
    const next = new NightTracker(() => {})
    next.draft = { startedAt: at0, lastAt: at0, segs: [{ at: at0, map: true, key: 'MapWorldsStrand:11', name: 'Strand', named: true, level: 83 }], deaths: [] }
    for (const l of log.slice(1)) next.feed(l, 0)
    expect(summarize(next.draft)).toMatchObject({ mapMs: 10 * 60_000, maps: [{ name: 'Strand' }] })
  })

  it('a night read back from disk while AFK carries on', () => {
    const log = [area('20:00:00', 'MapWorldsStrand', '11'), info('20:05:00', AFK_ON), info('20:06:00', '#Someone: hi'), info('20:09:00', AFK_OFF), area('20:10:00', 'HideoutLuxurious', '1', 68)]
    const whole = new NightTracker(() => {})
    for (const l of log) whole.feed(l, 0)
    for (let i = 1; i < log.length; i++) {
      const first = new NightTracker(() => {})
      for (const l of log.slice(0, i)) first.feed(l, 0)
      const next = new NightTracker(() => {})
      next.draft = JSON.parse(JSON.stringify(first.draft)) as NightDraft
      for (const l of log.slice(i)) next.feed(l, 0)
      expect(summarize(next.draft!), String(i)).toEqual(summarize(whole.draft!))
    }
    expect(summarize(whole.draft!).mapMs).toBe(6 * 60_000)
  })

  it("the glance bar's map time stands still while AFK", () => {
    const maps = new MapLog({ onLeave: () => {}, onDone: () => {} })
    const shown = (now: string) => (maps.timeBefore + (maps.afkSince ?? at(now)) - maps.enteredThisTime) / 60_000
    maps.feed(area('20:00:00', 'MapWorldsStrand', '11'), 0)
    expect(shown('20:03:00')).toBe(3)
    maps.feed(info('20:05:00', AFK_ON), 0)
    expect(shown('20:09:00')).toBe(5)
    maps.feed(info('20:10:00', AFK_OFF), 0)
    expect(shown('20:12:00')).toBe(7)
    maps.feed(area('20:13:00', 'HideoutLuxurious', '1', 68), 0)
    maps.feed(area('20:15:00', 'MapWorldsStrand', '11'), 0)
    expect(shown('20:16:00')).toBe(9)
  })
})
