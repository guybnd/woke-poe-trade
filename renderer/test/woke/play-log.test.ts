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
    expect(seconds(poe2Night(1))).toEqual({ card: 18816, history: 19083, netWorth: 10914, logbooks: 8050 })
    expect(seconds(poe2Night(2))).toEqual({ card: 1565, history: 1565, netWorth: 2330, logbooks: 135 })
  })
  it('20 min in a map, 10 of them AFK', () => {
    expect(seconds([area('20:00:00', 'MapWorldsStrand', '11'), info('20:05:00', AFK_ON), info('20:15:00', AFK_OFF), area('20:20:00', 'HideoutLuxurious', '1', 68)])).toEqual({ card: 600, history: 1200, netWorth: 600, logbooks: 0 })
  })
  it('a log quiet for 50 min in a map', () => {
    expect(seconds([area('20:00:00', 'MapWorldsStrand', '11'), info('20:10:00', ': hello'), area('21:00:00', 'HideoutLuxurious', '1', 68)])).toEqual({ card: 600, history: 600, netWorth: 1500, logbooks: 0 })
  })
})
