// Two real nights from Guy's PoE 2 Client.txt (testing/fixtures/client-logs/poe2-real-nights.txt)
// through every tool that reads the log in PoE 2: the Drop counter's map count,
// Session story, Death recap, Boss runs' arena look-up and the shared zone kind.
// Night 1: waystone maps, Expedition logbooks (with a death in one) and a unique
// map. Night 2: pinnacle bosses between maps. PoE 1 runs on its own rules
// (game-log.test.ts, session-story.test.ts, death-recap.test.ts).
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import fs from 'fs'
import path from 'path'
import { fixture } from '../helpers/game-data'

vi.mock('@/web/Config', () => ({ beforeQuitSave: new Set(), AppConfig: () => ({}) }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async () => ({ deaths: [], runs: [] }) }))

/* eslint-disable import-x/first */
import * as Data from '@/assets/data'
import { Poe2Areas } from '@/assets/data/poe2/areas'
import type { Poe2AreaFile } from '@/assets/data/poe2/areas'
import { poe2AreaRules } from '@/web/woke/poe2/area-rules'
import { poe2LogEvent, parsePoe2Line } from '@/web/woke/poe2/client-log'
import { useAreaRules } from '@/web/woke/shared/area-rules'
import { countNewMap } from '@/web/woke/shared/map-runs'
import { zoneKind } from '@/web/woke/shared/zone'
import { parseLogLine, useLogReader } from '@/web/woke/campaign/log-parse'
import { MapLog, runItemName, tierText, usualMapMs } from '@/web/woke/session-story/map-log'
import { STORY_RULES, isLogbookRun } from '@/web/woke/session-story/logbook-runs'
import type { MapRecord } from '@/web/woke/session-story/map-log'
import { NightTracker, summarize } from '@/web/woke/session-story/story'
import type { NightDraft } from '@/web/woke/session-story/story'
import { DeathTracker } from '@/web/woke/death-recap/death-log'
import type { DeathRecord, MapEntry } from '@/web/woke/death-recap/death-log'
import { poe2AreaRules as deathRules } from '@/web/woke/death-recap/poe2/rules'
import { isPoe2Map } from '@/web/woke/drop-counter/poe2/drops-logic'
import { POE2_PINNACLES, poe2ArenaIndex } from '@/web/woke/boss-runs/poe2/bosses'
/* eslint-enable import-x/first */

const AREAS = new Poe2Areas(JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../public/data/poe2/areas.json'), 'utf-8')) as Poe2AreaFile)

const text = fixture('client-logs/poe2-real-nights.txt')
function night (n: 1 | 2): string[] {
  const parts = text.split(/^# NIGHT \d\r?$/m)
  return parts[n].split(/\r?\n/).filter(l => l && !l.startsWith('#'))
}

function areaIds (lines: string[]): string[] {
  const out: string[] = []
  for (const l of lines) {
    const ev = parseLogLine(l)
    if (ev?.kind === 'area') out.push(ev.areaId)
  }
  return out
}

// As WidgetDropCounter.vue counts maps run.
function dropCounterMaps (lines: string[]) {
  const s: { recentMaps?: string[] } = {}
  const out: string[] = []
  for (const line of lines) {
    const ev = parseLogLine(line)
    if (ev?.kind !== 'area' || !isPoe2Map(AREAS, ev.areaId)) continue
    if (countNewMap(s, ev.areaId, ev.seed)) out.push(ev.areaId)
  }
  return out
}

function deaths (lines: string[]) {
  const maps: MapEntry[] = []
  const died: Array<Omit<DeathRecord, 'nth'>> = []
  const tracker = new DeathTracker({ onMap: (m) => { maps.push(m) }, onDeath: (d) => { died.push(d) } }, deathRules(AREAS))
  for (const line of lines) tracker.feed(line, 0)
  return { maps, died }
}

function story (lines: string[]) {
  const done: NightDraft[] = []
  const tracker = new NightTracker((d) => { done.push(d) })
  for (const line of lines) tracker.feed(line, 0)
  return { done, open: tracker.draft }
}

const NIGHT1_MAPS = [
  'The Assembly', 'Marrow', 'Overgrown', 'Bastille', 'Snowfall', 'Riverhold',
  'The Assembly', 'Sump', 'Razed Fields', 'Riverhold', 'Site of the Chosen'
]

describe('two real PoE 2 nights', () => {
  beforeAll(() => {
    Data.useGameData('poe2')
    useLogReader(poe2LogEvent)
    useAreaRules(poe2AreaRules(AREAS))
  })
  afterAll(() => {
    useAreaRules(null)
    useLogReader(null)
    Data.useGameData('poe1')
  })

  it('reads every area and scene line', () => {
    for (const n of [1, 2] as const) {
      const lines = night(n)
      const evs = lines.map(parsePoe2Line).filter(e => e != null)
      expect(evs.filter(e => e.kind === 'area')).toHaveLength(lines.filter(l => l.includes('Generating level')).length)
      // Every scene line is a zone, or the world map or a blank screen.
      expect(evs.filter(e => e.kind === 'zone' || e.kind === 'screen')).toHaveLength(lines.filter(l => l.includes('[SCENE] Set Source')).length)
    }
  })

  it('Drop counter: each new waystone or unique map counts once, never a logbook, hideout or boss arena', () => {
    expect(dropCounterMaps(night(1))).toEqual([
      'MapVaalFactory', 'MapMarrow', 'MapOvergrown', 'MapBastille', 'MapSnowfall', 'MapRiverhold',
      'MapVaalFactory', 'MapSump', 'MapRazedFields', 'MapRiverhold', 'MapUniqueReactor_04'
    ])
    // Grimhaven twice through its portal (one seed) is one map; the Origin Tower,
    // the Withered Willow and four Kingsmarch runs are pinnacle fights.
    expect(dropCounterMaps(night(2))).toEqual([
      'MapVaalCity', 'MapNecropolis', 'MapOrnateChambers', 'MapSteppe', 'MapGrimhaven',
      'MapSandspit', 'MapRugosa', 'MapRazedFields', 'MapExcavation'
    ])
  })

  it("Death recap: maps by their scene names; the death in a logbook is no map's", () => {
    const one = deaths(night(1))
    expect(one.maps.map(m => m.name)).toEqual(NIGHT1_MAPS)
    expect(one.died).toHaveLength(1)
    expect(one.died[0]).toMatchObject({ character: 'Exile_one', areaId: 'ExpeditionLogBook_Tundra', name: 'Frigid Bluffs', level: 82, runKey: null })
    expect(one.died[0].sinceEnterMs).toBe(15 * 60_000 + 33_000)
    const two = deaths(night(2))
    // Back into Grimhaven: the same map, marked as returned.
    expect(two.maps.filter(m => m.name === 'Grimhaven').map(m => m.returned)).toEqual([false, true])
    expect(two.maps.map(m => m.name)).not.toContain('The Origin Tower')
    expect(two.died).toEqual([])
  })

  // Session story counts logbook runs as maps (Guy's pick B, session-story/logbook-runs.ts).
  it('Session story: one night of eleven maps and eleven logbook runs, the death in Frigid Bluffs', () => {
    const { done, open } = story(night(1))
    expect(done).toEqual([])
    const s = summarize(open!)
    const names = s.maps.map(m => m.name)
    expect(names.filter(n => NIGHT1_MAPS.includes(n))).toEqual(NIGHT1_MAPS)
    expect(names.filter(n => !NIGHT1_MAPS.includes(n))).toEqual([
      'Grazed Prairie', 'Grazed Prairie', 'Scorched Cay', 'Lush Isle', 'Frigid Bluffs', 'Secluded Temple',
      'Obscure Island', 'Stagnant Basin', 'Lush Isle', 'Barren Atoll', 'Frigid Bluffs'
    ])
    expect(s.maps.filter(m => m.deaths).map(m => m.name)).toEqual(['Frigid Bluffs'])
    expect(s.deathsAt).toHaveLength(1)
    expect(s.levelUps).toEqual([{ char: 'Exile_one', from: 96, to: 97 }])
    // Not the 1h 18m of logbooks between Riverhold and Site of the Chosen any more.
    // Now 00:53 to 01:11, after the death.
    expect(Math.round((s.longestBreakMs ?? 0) / 1000)).toBe(18 * 60 + 2)
    expect(Math.round(s.mapMs / 60_000)).toBe(314)
  })

  it('Session story: the boss evening is two nights, Grimhaven once, the fights outside maps', () => {
    const { done, open } = story(night(2))
    expect(done).toHaveLength(1)
    const first = summarize(done[0])
    expect(first.maps.map(m => m.name)).toEqual([
      'Vaal City', 'Necropolis', 'Ornate Chambers', 'Steppe', 'Grimhaven', 'Sandspit', 'Rugosa', 'Razed Fields', 'Digsite'
    ])
    expect(first.maps.map(m => m.level)).toEqual([75, 75, 75, 75, 76, 76, 76, 76, 76])
    // Two logbook runs before the Kingsmarch fights; the fights stay out.
    expect(summarize(open!).maps.map(m => m.name)).toEqual(['Frigid Bluffs', 'Obscure Island'])
  })

  it("logbook runs show as an Expedition Logbook; PoE 1's logbook areas count too", () => {
    expect(runItemName({ key: 'ExpeditionLogBook_Tundra:970789879', name: 'Frigid Bluffs', areaLevel: 82 })).toBe('Expedition Logbook')
    expect(runItemName({ key: 'ExpeditionSubArea_OlrothBoss:3030909877', name: 'Obscure Island', areaLevel: 79 })).toBe('Expedition Logbook')
    expect(runItemName({ key: 'MapBastille:1604051667', name: 'Bastille', areaLevel: 79 })).toBe('Waystone (Tier 15)')
    expect(isLogbookRun('ExpeditionKaruiWargraves')).toBe(true)
    expect(isLogbookRun('ExpeditionSubArea_Cavern')).toBe(false)
    expect(STORY_RULES.staysInRun('ExpeditionSubArea_Cavern')).toBe(true)
    for (const id of ['MapBastille', 'HideoutShoreline', 'Abyss_Hub', 'MapUberBoss_FallenStar', 'G1_1', 'ExpeditionLeagueBoss']) expect(isLogbookRun(id), id).toBe(false)
    expect(STORY_RULES.staysInRun('ExpeditionSubArea_Kalguur_Act1')).toBe(false)
  })

  it("the usual map time leaves logbook runs out: they aren't timed against waystones", () => {
    const rec = (key: string, min: number) => ({ key, name: key, areaLevel: 79, mapMs: min * 60_000 }) as unknown as MapRecord
    const maps = [rec('MapBastille:1', 6), rec('MapSump:2', 8), rec('MapMarrow:3', 7)]
    expect(usualMapMs(maps)).toBe(7 * 60_000)
    expect(usualMapMs([rec('ExpeditionLogBook_Tundra:9', 30), ...maps])).toBe(7 * 60_000)
  })

  it("Session story's map toast: waystone tiers from the area level", () => {
    const finished: MapRecord[] = []
    const log = new MapLog({ onLeave: () => {}, onDone: r => finished.push({ ...r }) })
    for (const line of night(2)) log.feed(line, 0)
    expect(finished.slice(0, 5).map(m => [m.name, tierText(m.areaLevel)])).toEqual([
      ['Vaal City', 'T11'], ['Necropolis', 'T11'], ['Ornate Chambers', 'T11'], ['Steppe', 'T11'], ['Grimhaven', 'T12']
    ])
  })

  it('Boss runs: every pinnacle arena in the log names its boss, the others none', () => {
    const arenas = poe2ArenaIndex()
    const seen = new Set([...areaIds(night(1)), ...areaIds(night(2))])
    expect([...seen].filter(id => arenas.has(id)).sort()).toEqual(['ExpeditionSubArea_OlrothBoss', 'MapUberBoss_Delirium', 'MapUberBoss_Divinity', 'MapUberBoss_FallenStar'])
    expect(arenas.get('ExpeditionSubArea_OlrothBoss')).toEqual(['poe2-olroth'])
    expect(arenas.get('MapUberBoss_FallenStar')).toEqual(['poe2-aberration'])
    // Four Kingsmarch runs, each its own instance.
    const seeds = night(2).map(parseLogLine).flatMap(e => e?.kind === 'area' && e.areaId === 'MapUberBoss_FallenStar' ? [e.seed] : [])
    expect(new Set(seeds).size).toBe(4)
  })

  it('Boss runs: every pinnacle arena of the area table has its boss', () => {
    const arenas = poe2ArenaIndex()
    const pinnacles = Object.entries(AREAS.file.areas).filter(([, a]) => a.kind === 'pinnacle').map(([id]) => id)
    expect(pinnacles.length).toBeGreaterThan(5)
    for (const id of pinnacles) expect(arenas.get(id), id).toHaveLength(1)
    expect(new Set(POE2_PINNACLES.map(p => p.id)).size).toBe(POE2_PINNACLES.length)
  })

  it('zone kinds: hideouts, maps, the endgame town; boss arenas are fights, not maps', () => {
    const kinds = new Map([...areaIds(night(1)), ...areaIds(night(2))].map(id => [id, zoneKind(id, '')]))
    expect(kinds.get('HideoutShoreline')).toBe('hideout')
    expect(kinds.get('MapVaalFactory')).toBe('map')
    expect(kinds.get('MapUniqueReactor_04')).toBe('map')
    expect(kinds.get('G_Endgame_Town')).toBe('town')
    expect(kinds.get('ExpeditionLogBook_Tundra')).toBe('other')
    for (const id of ['MapUberBoss_Divinity', 'MapUberBoss_Delirium', 'MapUberBoss_FallenStar']) expect(kinds.get(id), id).toBe('boss')
    // Arenas not in this log, from the table.
    for (const id of ['BreachDomain_01', 'Abyss_Pinnacle', 'MapUberBoss_IronCitadel', 'ExpeditionLeagueBoss']) expect(zoneKind(id, ''), id).toBe('boss')
  })

  it("boss arenas by their id while the area table isn't in", () => {
    const rules = poe2AreaRules(null)
    const table = Object.entries(AREAS.file.areas).filter(([, a]) => a.kind === 'boss' || a.kind === 'pinnacle').map(([id]) => id)
    for (const id of table) expect(rules.isBoss!(id), id).toBe(true)
    for (const id of ['MapAlpineRidge', 'HideoutShoreline', 'ExpeditionLogBook_Tundra', 'Abyss_Hub', 'G1_1', 'MapLeaguePortal']) expect(rules.isBoss!(id), id).toBe(false)
  })
})
