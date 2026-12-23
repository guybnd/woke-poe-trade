// The one map tracker (shared/map-runs.ts): every tool that counts maps run
// from Client.txt (Session story, Net worth, Drop counter, Death recap) counts
// the same maps, on real PoE 1 and PoE 2 logs. Map A, map B, back to A is one
// run of A (WOKEPOET-658).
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
import { parseLogLine, useLogReader } from '@/web/woke/campaign/log-parse'
import { MapRuns, RECENT_MAPS, countNewMap } from '@/web/woke/shared/map-runs'
import { isFarmedMap } from '@/web/woke/shared/map-areas'
import { MapLog } from '@/web/woke/session-story/map-log'
import { isSkippedArea } from '@/web/woke/shared/skip-areas'
import { emptyMarks, feedMarks } from '@/web/woke/net-worth/play-time'
import { DeathTracker } from '@/web/woke/death-recap/death-log'
import { poe2AreaRules as deathRules } from '@/web/woke/death-recap/poe2/rules'

const AREAS = new Poe2Areas(JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../public/data/poe2/areas.json'), 'utf-8')) as Poe2AreaFile)

const lines = (text: string) => text.split(/\r?\n/).filter(l => l && !l.startsWith('#'))
const poe2Night = (n: 1 | 2) => lines(fixture('client-logs/poe2-real-nights.txt').split(/^# NIGHT \d\r?$/m)[n])

const stamp = (t: string) => `2026/11/04 ${t} 300000000 2caa1679`
const area = (t: string, id: string, seed: string, level = 83) => `${stamp(t)} [DEBUG Client 21088] Generating level ${level} area "${id}" with seed ${seed}`
const zone = (t: string, name: string) => `${stamp(t)} [INFO Client 21088] : You have entered ${name}.`

// Map A (Strand), its Vaal side area, the hideout, map B (Cemetery), back
// into A through its portal, then a new Strand.
const A_B_A = [
  area('20:00:00', 'HideoutLuxurious', '1', 68), zone('20:00:01', 'Luxurious Hideout'),
  area('20:01:00', 'MapWorldsStrand', '11'), zone('20:01:01', 'Strand'),
  area('20:03:00', 'MapSideArea_VaalTemple', '12'), zone('20:03:01', 'Vaal Temple'),
  area('20:04:00', 'HideoutLuxurious', '1', 68), zone('20:04:01', 'Luxurious Hideout'),
  area('20:05:00', 'MapWorldsCemetery', '21'), zone('20:05:01', 'Cemetery'),
  area('20:09:00', 'HideoutLuxurious', '1', 68), zone('20:09:01', 'Luxurious Hideout'),
  area('20:10:00', 'MapWorldsStrand', '11'), zone('20:10:01', 'Strand'),
  area('20:12:00', 'HideoutLuxurious', '1', 68), zone('20:12:01', 'Luxurious Hideout'),
  area('20:13:00', 'MapWorldsStrand', '31'), zone('20:13:01', 'Strand'),
  area('20:15:00', 'HideoutLuxurious', '1', 68)
]

// Each tool's map count over the same lines.
function counts (log: string[], poe2 = false) {
  const keys = new Set<string>()
  const ml = new MapLog({ onLeave: () => {}, onDone: (r) => { if (!isSkippedArea(r.name)) keys.add(r.key) } })
  for (const l of log) ml.feed(l, 0)
  ml.finish(ml.lastAt)
  const s: { recentMaps?: string[] } = {}
  let drop = 0
  for (const l of log) {
    const ev = parseLogLine(l)
    if (ev?.kind === 'area' && isFarmedMap(ev.areaId) && countNewMap(s, ev.areaId, ev.seed)) drop++
  }
  let death = 0
  const dt = new DeathTracker({ onMap: (m) => { if (!m.returned) death++ }, onDeath: () => {} }, poe2 ? deathRules(AREAS) : undefined)
  for (const l of log) dt.feed(l, 0)
  return { sessionStory: keys.size, netWorth: feedMarks(emptyMarks(), log).maps.length, dropCounter: drop, deathRecap: death }
}

describe('map runs', () => {
  afterEach(() => {
    useAreaRules(null)
    useLogReader(null)
    Data.useGameData('poe1')
  })

  it('tells new maps, portals back in and side areas apart', () => {
    const r = new MapRuns()
    expect(r.enter('MapWorldsStrand', '11')).toEqual({ kind: 'map', key: 'MapWorldsStrand:11', isNew: true, farmed: true })
    expect(r.enter('MapSideArea_VaalTemple', '12')).toEqual({ kind: 'side', key: 'MapSideArea_VaalTemple:12', runKey: 'MapWorldsStrand:11' })
    expect(r.enter('HideoutLuxurious', '1').kind).toBe('other')
    // A portal back into the side area from the hideout is back in Strand.
    expect(r.enter('MapSideArea_VaalTemple', '12')).toMatchObject({ kind: 'side', runKey: 'MapWorldsStrand:11' })
    expect(r.enter('MapWorldsCemetery', '21')).toMatchObject({ isNew: true })
    expect(r.enter('MapWorldsStrand', '11')).toMatchObject({ kind: 'map', isNew: false })
    // The side area stays Strand's after another map and a vault, by its own portal too.
    expect(r.enter('MapWorldsCemetery', '21')).toMatchObject({ isNew: false })
    r.enter('MapWorldsMemoryVault1', '5')
    expect(r.enter('HideoutLuxurious', '1').kind).toBe('other')
    expect(r.enter('MapSideArea_VaalTemple', '12')).toMatchObject({ kind: 'side', runKey: 'MapWorldsStrand:11' })
    // Until Strand itself is forgotten.
    for (let i = 0; i < RECENT_MAPS; i++) r.enter('MapWorldsDunes', String(100 + i))
    expect(r.enter('HideoutLuxurious', '1').kind).toBe('other')
    expect(r.enter('MapSideArea_VaalTemple', '12')).toMatchObject({ kind: 'side', runKey: null })
  })

  it('remembers the last 16 maps, counts every entry without a seed, and never counts a vault', () => {
    const r = new MapRuns()
    r.enter('MapWorldsStrand', '1')
    for (let i = 0; i < RECENT_MAPS; i++) r.enter('MapWorldsDunes', String(100 + i))
    expect(r.enter('MapWorldsStrand', '1')).toMatchObject({ isNew: true })
    expect(r.enter('MapWorldsStrand', undefined)).toMatchObject({ isNew: true })
    expect(r.enter('MapWorldsStrand', undefined)).toMatchObject({ isNew: true })
    expect(r.enter('MapWorldsMemoryVault1', '5')).toMatchObject({ kind: 'map', farmed: false })
    expect(r.recent).not.toContain('MapWorldsMemoryVault1:5')
  })

  it('every tool counts the same maps in a real PoE 1 session', () => {
    expect(counts(lines(fixture('client-logs/mapping-session.txt')))).toEqual({ sessionStory: 2, netWorth: 2, dropCounter: 2, deathRecap: 2 })
  })

  it('map A, map B, back to A counts A once in every tool', () => {
    // Before, only the Drop counter differed: it counted 4 (it kept only the
    // last map). Session story saves A's second visit into A's record.
    expect(counts(A_B_A)).toEqual({ sessionStory: 3, netWorth: 3, dropCounter: 3, deathRecap: 3 })
  })

  // Session story also counts Expedition logbook runs (Guy's pick B, 2026-12-02,
  // session-story/logbook-runs.ts): 11 logbook runs that first night, 2 the second.
  it('every tool counts the same maps in two real PoE 2 nights, Session story its logbook runs too', () => {
    Data.useGameData('poe2')
    useAreaRules(poe2AreaRules(AREAS))
    useLogReader(poe2LogEvent)
    expect(counts(poe2Night(1), true)).toEqual({ sessionStory: 22, netWorth: 11, dropCounter: 11, deathRecap: 11 })
    expect(counts(poe2Night(2), true)).toEqual({ sessionStory: 11, netWorth: 9, dropCounter: 9, deathRecap: 9 })
  })
})
