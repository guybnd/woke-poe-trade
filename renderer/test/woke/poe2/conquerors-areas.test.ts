// 1.0's league, Conquerors of Wraeclast: its areas are in the area table
// (scripts/build-poe2-areas.mjs), so an endgame point of interest or a castle
// counts as a map run in Session story, Drop counter and Death recap. Before,
// the table left every Conquerors_ area out and they read as plain endgame play.
import { afterEach, describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import { Poe2Areas } from '@/assets/data/poe2/areas'
import type { Poe2AreaFile } from '@/assets/data/poe2/areas'
import { poe2AreaRules } from '@/web/woke/poe2/area-rules'
import { poe2LogEvent } from '@/web/woke/poe2/client-log'
import { useAreaRules } from '@/web/woke/shared/area-rules'
import { isMapArea, mapNameFromArea } from '@/web/woke/shared/map-areas'
import { useLogReader } from '@/web/woke/campaign/log-parse'
import { NightTracker, isEndgameArea, summarize } from '@/web/woke/session-story/story'
import type { NightDraft } from '@/web/woke/session-story/story'
import { mapItemName, runItemName, tierText } from '@/web/woke/session-story/map-log'
import { DeathTracker } from '@/web/woke/death-recap/death-log'
import type { DeathRecord, MapCheck, MapEntry } from '@/web/woke/death-recap/death-log'
import { matchWaystone, poe2AreaRules as poe2DeathRules } from '@/web/woke/death-recap/poe2/rules'
import { atlasProgress } from '@/web/woke/search/poe2/atlas-progress'
import { isPoe2Map } from '@/web/woke/drop-counter/poe2/drops-logic'
import { buildAreas, kindOf } from '../../../scripts/build-poe2-areas.mjs'

const AREAS = new Poe2Areas(JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/areas.json'), 'utf8')) as Poe2AreaFile)

const stamp = (time: string) => `2026/12/12 ${time} 1786599000 2caa1afc`
const area = (time: string, id: string, seed: string, level: number) =>
  `${stamp(time)} [DEBUG Client 443804] Generating level ${level} area "${id}" with seed ${seed}`
const scene = (time: string, name: string) => `${stamp(time)} [INFO Client 443804] [SCENE] Set Source [${name}]`
const slain = (time: string) => `${stamp(time)} [INFO Client 443804] : Exile_one has been slain.`

// Hideout, the league's endgame point of interest at T6, a death there, the
// hideout, a castle, the hideout.
const NIGHT = [
  area('21:00:00', 'HideoutFelled', '1', 65),
  scene('21:00:01', 'Felled Hideout'),
  area('21:01:00', 'Conquerors_Prison_Endgame', '4242', 70),
  scene('21:01:01', 'Fortified Penitentiary'),
  slain('21:03:00'),
  area('21:06:00', 'HideoutFelled', '1', 65),
  area('21:07:00', 'Conquerors_Castle_Ezomyte', '777', 80),
  scene('21:07:01', 'Rathmire Castle'),
  area('21:15:00', 'HideoutFelled', '1', 65)
]

afterEach(() => {
  useAreaRules(null)
  useLogReader(null)
})

describe('Conquerors of Wraeclast areas', () => {
  it('are in the area table: endgame points of interest and castles as maps, campaign ones in their act', () => {
    expect(AREAS.get('Conquerors_Prison_Endgame')).toMatchObject({ name: 'Fortified Penitentiary', kind: 'map', level: 65 })
    expect(AREAS.get('Conquerors_Castle_Ezomyte')).toMatchObject({ name: 'Rathmire Castle', kind: 'map', level: 80 })
    expect(AREAS.get('Conquerors_Prison')).toMatchObject({ name: 'Ogham Prison', kind: 'league', act: 1, level: 15 })
    // Endgame copies the game doesn't tag as maps (defences).
    expect(AREAS.get('Conquerors_Village_Defence_Endgame')).toMatchObject({ kind: 'league', level: 65 })
    expect(AREAS.get('Conquerors_Village_Defence_Endgame')?.act).toBeUndefined()
    // Level 1 screens (the faction town maps) stay out, like the world maps.
    expect(AREAS.get('Conquerors_TownMapEzomyte')).toBeUndefined()
    expect(AREAS.get('G5_WorldMap')).toBeUndefined()
  })

  it('a point of interest and a castle are maps to Session story, with their names and tiers', () => {
    useAreaRules(poe2AreaRules(AREAS))
    useLogReader(poe2LogEvent)
    expect(isMapArea('Conquerors_Prison_Endgame')).toBe(true)
    expect(isMapArea('Conquerors_Castle_Ezomyte')).toBe(true)
    expect(mapNameFromArea('Conquerors_Prison_Endgame')).toBe('Fortified Penitentiary')
    expect(tierText(70)).toBe('T6')
    // The campaign one is levelling, not endgame play.
    expect(isMapArea('Conquerors_Prison')).toBe(false)
    expect(isEndgameArea('Conquerors_Prison', 15)).toBe(false)

    const done: NightDraft[] = []
    const tracker = new NightTracker((d) => { done.push(d) })
    for (const line of NIGHT) tracker.feed(line, 0)
    const s = summarize(tracker.draft!)
    expect(s.maps.map(m => m.name)).toEqual(['Fortified Penitentiary', 'Rathmire Castle'])
    expect(s.maps[0].deaths).toBe(1)
    expect(s.mapMs).toBe((5 + 8) * 60_000)
  })

  it('a death in a point of interest is that map\'s in Death recap', () => {
    useLogReader(poe2LogEvent)
    const maps: MapEntry[] = []
    const deaths: Array<Omit<DeathRecord, 'nth'>> = []
    const tracker = new DeathTracker({ onMap: (m) => { maps.push(m) }, onDeath: (d) => { deaths.push(d) } }, poe2DeathRules(AREAS))
    for (const line of NIGHT) tracker.feed(line, 0)
    expect(maps.map(m => m.key)).toEqual(['Conquerors_Prison_Endgame:4242', 'Conquerors_Castle_Ezomyte:777'])
    expect(deaths).toHaveLength(1)
    expect(deaths[0]).toMatchObject({ name: 'Fortified Penitentiary', runKey: 'Conquerors_Prison_Endgame:4242', level: 70 })
  })

  it('a castle or point of interest shows its level and own name, never a waystone tier', () => {
    useAreaRules(poe2AreaRules(AREAS))
    // A castle is level 80 by itself: not a Tier 16 waystone.
    expect(tierText(80, 'Rathmire Castle')).toBe('Level 80')
    expect(mapItemName('Rathmire Castle', undefined, 80)).toBe('Rathmire Castle')
    expect(runItemName({ key: 'Conquerors_Castle_Ezomyte:777', name: 'Rathmire Castle', areaLevel: 80 })).toBe('Rathmire Castle')
    expect(tierText(70, 'Fortified Penitentiary')).toBe('Level 70')
    // Waystone maps as before.
    expect(tierText(80, 'Bluff')).toBe('T16')
    expect(tierText(80)).toBe('T16')
    expect(mapItemName('Bluff', undefined, 80)).toBe('Waystone (Tier 16)')
  })

  it('Death recap matches no waystone to a league area, a waystone map as before', () => {
    const check: MapCheck = { at: 1_000, tier: 16, mods: [] } as unknown as MapCheck
    expect(matchWaystone([check], { key: 'Conquerors_Castle_Ezomyte:777', level: 80, at: 2_000 })).toBeNull()
    expect(matchWaystone([check], { key: 'Conquerors_Prison_Endgame:4242', level: 80, at: 2_000 })).toBeNull()
    expect(matchWaystone([check], { key: 'MapBluff:13', level: 80, at: 2_000 })?.check).toBe(check)
  })

  it('Atlas progress counts a castle as a map in no tier', () => {
    const p = atlasProgress([
      { key: 'Conquerors_Castle_Ezomyte:777', name: 'Rathmire Castle', areaLevel: 80, enteredAt: 1 },
      { key: 'MapBluff:13', name: 'Bluff', areaLevel: 70, enteredAt: 2 }
    ], null, id => AREAS.get(id), [])
    expect(p.maps).toBe(2)
    expect(p.byTier).toEqual([{ tier: 6, maps: 1 }])
    expect(p.topTier).toBe(6)
  })

  it('Drop counter counts them as map runs', () => {
    expect(isPoe2Map(AREAS, 'Conquerors_Prison_Endgame')).toBe(true)
    expect(isPoe2Map(AREAS, 'Conquerors_Castle_Ezomyte')).toBe(true)
    expect(isPoe2Map(AREAS, 'Conquerors_Prison')).toBe(false)
  })

  it('PoE 1 reads area ids as before', () => {
    expect(isMapArea('MapWorldsStrand')).toBe(true)
    expect(isMapArea('Conquerors_Prison_Endgame')).toBe(false)
  })
})

describe('build-poe2-areas: the league rule and the loud left-out list', () => {
  const row = (id: string, extra: object = {}) => ({ id, name: 'X', act: 10, area_level: 65, is_town: false, has_waypoint: false, tags: [] as string[], area_type_tags: null, ...extra })

  it('sorts the league\'s areas', () => {
    expect(kindOf(row('Conquerors_Prison_Endgame', { tags: ['map'] }))).toBe('map')
    expect(kindOf(row('Conquerors_Village_Defence_Endgame'))).toBe('league')
    expect(kindOf(row('Conquerors_Castle_Karui', { area_level: 80 }))).toBe('map')
    expect(kindOf(row('Conquerors_Prison', { act: 1, area_level: 15 }))).toBe('league')
    expect(kindOf(row('Conquerors_TownMapKarui', { act: 13, area_level: 1 }))).toBe(null)
  })

  it('names areas above level 1 that no rule takes; screens and test worlds are only left out', () => {
    const out = buildAreas([
      row('G1_WorldMap', { name: 'Act 1', act: 1, area_level: 1 }),
      row('Programming', { name: 'Programming World', act: 3, area_level: 80 }),
      row('SomeNewLeague_Area', { name: 'New Place', area_level: 70 }),
      row('MapBluff', { name: 'Bluff', tags: ['map'] })
    ], '1.0.0.1')
    expect(out.unplaced).toEqual(['SomeNewLeague_Area'])
    expect(out.skipped).toEqual(['G1_WorldMap', 'SomeNewLeague_Area'])
    expect(Object.keys(out.areas)).toEqual(['MapBluff'])
  })
})
