// Session story in PoE 2: waystone maps, hideout time and the map toast's
// records, read from PoE 2's Client.txt shape (poe2/client-log.ts) with PoE 2's
// area rules (poe2/area-rules.ts). PoE 1's rules come back with none set.
import { afterAll, afterEach, beforeAll, describe, expect, it } from 'vitest'
import * as Data from '@/assets/data'
import { loadPoe2Areas, type Poe2Areas } from '@/assets/data/poe2/areas'
import { poe2AreaRules, poe2TierOf } from '@/web/woke/poe2/area-rules'
import { poe2LogEvent } from '@/web/woke/poe2/client-log'
import { useAreaRules } from '@/web/woke/shared/area-rules'
import { isMapArea, mapNameFromArea } from '@/web/woke/shared/map-areas'
import { isTownLike, useLogReader } from '@/web/woke/campaign/log-parse'
import { zoneKind } from '@/web/woke/shared/zone'
import { NightTracker, isEndgameArea, summarize } from '@/web/woke/session-story/story'
import type { NightDraft } from '@/web/woke/session-story/story'
import { MapLog, mapItemName, tierText } from '@/web/woke/session-story/map-log'
import type { MapRecord } from '@/web/woke/session-story/map-log'
import { activeGame, gameCollection } from '@/web/woke/game'
import { isGameStart } from '@/web/woke/session-story/my-char'

const stamp = (time: string) => `2026/12/01 ${time} 1786599000 2caa1afc`
const area = (time: string, id: string, seed: string, level = 79) =>
  `${stamp(time)} [DEBUG Client 443804] Generating level ${level} area "${id}" with seed ${seed}`
const scene = (time: string, name: string) => `${stamp(time)} [INFO Client 443804] [SCENE] Set Source [${name}]`
const slain = (time: string) => `${stamp(time)} [INFO Client 443804] : Exile_one has been slain.`
const at = (time: string) => new Date(`2026-12-01T${time}`).getTime()

// Hideout, a T15 waystone, the world map open and shut in it, back to the
// hideout, the same map again through the portal, the Realmgate, a boss
// arena, then a second map.
const NIGHT = [
  area('21:00:00', 'HideoutFelled', '1', 65),
  scene('21:00:01', 'Felled Hideout'),
  area('21:02:00', 'MapAlpineRidge', '11'),
  scene('21:02:00', '(null)'),
  scene('21:02:01', 'Alpine Ridge'),
  scene('21:04:00', 'Atlas'),
  scene('21:04:10', '(null)'),
  scene('21:04:11', 'Alpine Ridge'),
  slain('21:05:00'),
  area('21:08:00', 'HideoutFelled', '1', 65),
  area('21:09:00', 'MapAlpineRidge', '11'),
  area('21:10:00', 'Abyss_Depths1', '12'),
  area('21:11:00', 'MapAlpineRidge', '11'),
  area('21:12:00', 'MapLeaguePortal', '2', 65),
  area('21:13:00', 'MapUberBoss_IronCitadel', '3', 80),
  area('21:16:00', 'HideoutFelled', '1', 65),
  area('21:17:00', 'MapBluff', '13', 80),
  scene('21:17:01', 'Bluff'),
  area('21:23:00', 'HideoutFelled', '1', 65)
]

let areas: Poe2Areas

describe('Session story in PoE 2', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    areas = await loadPoe2Areas()
  })
  afterAll(() => { Data.useGameData('poe1') })
  afterEach(() => {
    useAreaRules(null)
    useLogReader(null)
    activeGame.value = 'poe1'
  })
  const usePoe2 = () => {
    useAreaRules(poe2AreaRules(areas))
    useLogReader(poe2LogEvent)
  }

  it('reads waystone maps, hideouts, hubs and boss arenas from the area table', () => {
    usePoe2()
    expect(isMapArea('MapAlpineRidge')).toBe(true)
    expect(isMapArea('MapUniqueLake')).toBe(true)
    // Claimable hideouts are run with a waystone (Guy's log: level 66-79).
    expect(isMapArea('MapHideoutFelled_Claimable')).toBe(true)
    expect(isTownLike('MapHideoutFelled_Claimable')).toBe(false)
    expect(isTownLike('HideoutFelled')).toBe(true)
    // The dock and other tools read it as a map too, though its name says hideout.
    expect(zoneKind('MapHideoutShrine_Claimable', 'Shrine Hideout')).toBe('map')
    expect(zoneKind('HideoutFelled', 'Felled Hideout')).toBe('hideout')
    expect(isMapArea('MapLeaguePortal')).toBe(false)
    expect(isMapArea('MapUberBoss_IronCitadel')).toBe(false)
    expect(isMapArea('MapVoidReliquary')).toBe(false)
    expect(isMapArea('Abyss_Depths1')).toBe(false)
    expect(isTownLike('HideoutFelled')).toBe(true)
    expect(isTownLike('G_Endgame_Town')).toBe(true)
    expect(isTownLike('MapLeaguePortal')).toBe(true)
    expect(isEndgameArea('MapUberBoss_IronCitadel', 80)).toBe(true)
    expect(isEndgameArea('G1_4', 4)).toBe(false)
    expect(isEndgameArea('G3_10', 50)).toBe(false)
    // Endgame trials carry an act tag but run at endgame levels.
    expect(isEndgameArea('Sanctum_3', 75)).toBe(true)
    expect(isEndgameArea('G3_10', 75)).toBe(true)
    expect(isEndgameArea('G2_13', 22)).toBe(false)
    expect(mapNameFromArea('MapAlpineRidge')).toBe('Alpine Ridge')
  })

  it('falls back to the id when the table is missing or new ids come', () => {
    useAreaRules(poe2AreaRules(null))
    expect(isMapArea('MapSomethingNew')).toBe(true)
    expect(isMapArea('MapHideoutNew_Claimable')).toBe(true)
    expect(isMapArea('HideoutNew')).toBe(false)
    expect(isMapArea('MapUberBoss_New')).toBe(false)
    expect(isTownLike('HideoutNew')).toBe(true)
    expect(mapNameFromArea('MapSomethingNew')).toBe('Something New')
  })

  it('names waystone tiers and their item', () => {
    usePoe2()
    expect(poe2TierOf(65)).toBe(1)
    expect(poe2TierOf(80)).toBe(16)
    expect(poe2TierOf(81)).toBeNull()
    expect(tierText(79)).toBe('T15')
    expect(tierText(82)).toBe('Level 82')
    expect(mapItemName('Alpine Ridge', undefined, 79)).toBe('Waystone (Tier 15)')
    expect(mapItemName('Bluff', undefined, 83)).toBe('Waystone (Tier 16)')
    expect(mapItemName('Bluff')).toBe('Waystone (Tier 1)')
  })

  it('counts two maps, with hideout and hub time, in a night', () => {
    usePoe2()
    const done: NightDraft[] = []
    const tracker = new NightTracker((d) => { done.push(d) })
    for (const line of NIGHT) tracker.feed(line, 0)
    expect(done).toHaveLength(0)
    const s = summarize(tracker.draft!)
    expect(s.maps.map(m => m.name)).toEqual(['Alpine Ridge', 'Bluff'])
    expect(s.deathsAt).toHaveLength(1)
    // Alpine Ridge 2:00-8:00 and 9:00-12:00 (Abyssal Depths is the map's), Bluff 6 min.
    expect(s.mapMs).toBe(15 * 60_000)
    // Hideout 2 + 1 + 1 + 0 (end), the Realmgate 1.
    expect(s.hubMs).toBe(5 * 60_000)
  })

  it('counts a claimable hideout run with a waystone as a map, with its tier', () => {
    usePoe2()
    const finished: MapRecord[] = []
    const log = new MapLog({ onLeave: () => {}, onDone: r => finished.push({ ...r }) })
    for (const line of [
      area('22:00:00', 'HideoutFelled', '1', 65),
      area('22:01:00', 'MapHideoutShrine_Claimable', '21', 72),
      scene('22:01:01', 'Shrine Hideout'),
      area('22:07:00', 'HideoutFelled', '1', 65)
    ]) log.feed(line, 0)
    log.finish(at('22:07:00'))
    expect(finished.map(m => [m.name, tierText(m.areaLevel), m.mapMs / 60_000])).toEqual([['Shrine Hideout', 'T8', 6]])
  })

  it('an Abyss boss arena or the Delirium boss is the map\'s time, not a new map', () => {
    usePoe2()
    for (const side of ['Abyss_Boss2', 'Delirium_HungerBoss']) {
      const left: MapRecord[] = []
      const finished: MapRecord[] = []
      const log = new MapLog({ onLeave: r => left.push({ ...r }), onDone: r => finished.push({ ...r }) })
      // Real PoE 2 log, 2025/09/20: MapCenotes, Abyss_Boss2, the same map, the hideout.
      for (const line of [
        area('13:13:03', 'MapCenotes', '485314174', 79),
        area('13:15:06', side, '9', 79),
        area('13:17:15', 'MapCenotes', '485314174', 79),
        area('13:17:25', 'HideoutShoreline', '1', 65)
      ]) log.feed(line, 0)
      log.finish(at('13:17:25'))
      expect(left).toHaveLength(1)
      expect(finished.map(m => m.mapMs / 1000)).toEqual([262])
    }
  })

  it('the Well of Souls counts as hideout time', () => {
    expect(poe2AreaRules(areas).isTownLike('Abyss_Hub')).toBe(true)
    expect(poe2AreaRules(areas).isTownLike('Abyss_Depths1')).toBe(false)
  })

  it('a PoE 2 login line is a game start, so a new character is noticed', () => {
    expect(isGameStart('2025/12/12 22:30:53 1 abc [INFO Client 1] Connected to fra.login.pathofexile2.com in 16ms.')).toBe(true)
    expect(isGameStart('2025/12/12 22:30:53 1 abc [INFO Client 1] Connected to fra.login.pathofexile.com in 16ms.')).toBe(true)
    expect(isGameStart('2025/12/12 22:30:53 1 abc [INFO Client 1] Connected to fra.login.pathofexile3.com in 16ms.')).toBe(false)
  })

  it('gives the map toast its records, the world map adding nothing', () => {
    usePoe2()
    const left: MapRecord[] = []
    const finished: MapRecord[] = []
    const log = new MapLog({ onLeave: r => left.push({ ...r }), onDone: r => finished.push({ ...r }) })
    for (const line of NIGHT) log.feed(line, 0)
    log.finish(at('21:23:00'))
    expect(finished.map(m => [m.name, tierText(m.areaLevel), m.mapMs / 60_000, m.deaths])).toEqual([
      ['Alpine Ridge', 'T15', 9, 1],
      ['Bluff', 'T16', 6, 0]
    ])
    // Out to the hideout twice and the Realmgate once from Alpine Ridge, once from Bluff.
    expect(left.map(m => m.name)).toEqual(['Alpine Ridge', 'Alpine Ridge', 'Bluff'])
  })

  it('keeps PoE 1 rules when none are set', () => {
    expect(zoneKind('MapHideoutShrine_Claimable', 'Shrine Hideout')).toBe('hideout')
    expect(isMapArea('MapLeaguePortal')).toBe(true)
    expect(tierText(83)).toBe('T16')
    expect(isTownLike('HideoutChurch')).toBe(true)
  })

  it('keeps each game in its own story files', () => {
    expect(gameCollection('session-story')).toBe('session-story')
    activeGame.value = 'poe2'
    expect(gameCollection('session-story')).toBe('session-story-poe2')
    expect(gameCollection('map-history')).toBe('map-history-poe2')
  })
})
