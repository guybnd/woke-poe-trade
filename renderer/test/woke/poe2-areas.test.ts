// PoE 2's area table (data/poe2/areas.json), loaded only in PoE 2 (WOKEPOET-729 F4).
import { describe, it, expect, afterEach } from 'vitest'
import * as Data from '@/assets/data'
import { loadPoe2Areas } from '@/assets/data/poe2/areas'
import { buildAreas, kindOf } from '../../scripts/build-poe2-areas.mjs'

describe('PoE 2 areas', () => {
  afterEach(() => { Data.useGameData('poe1') })

  it('is not loaded in PoE 1', async () => {
    Data.useGameData('poe1')
    await expect(loadPoe2Areas()).rejects.toThrow(/only loaded in PoE 2/)
  })

  it('loads in PoE 2, keyed by Client.txt area id', async () => {
    Data.useGameData('poe2')
    const areas = await loadPoe2Areas()
    expect(areas.version).toMatch(/^\d+\.\d+/)
    expect(areas.get('G1_1')).toMatchObject({ name: 'The Riverbank', kind: 'act', act: 1, level: 1 })
    expect(areas.get('G1_town')).toMatchObject({ kind: 'town', act: 1 })
    // 1.0 turned 0.5's interludes (P1-P3) into Acts 5 and 6.
    expect(areas.get('P1_1')).toBeUndefined()
    expect(areas.get('G5_1')).toMatchObject({ name: 'Oriath Harbour', kind: 'act', act: 5 })
    expect(areas.get('G6_town')).toMatchObject({ kind: 'town', act: 6 })
    expect(areas.isTownOrHideout('G_Endgame_Town')).toBe(true)
    expect(areas.isHideout('MapHideoutFelled_Claimable')).toBe(true)
    expect(areas.isMap('MapAugury')).toBe(true)
    expect(areas.get('MapPrecursorTowerDesert')?.tower).toBe(true)
    expect(areas.kind('MapUberBoss_Monolith')).toBe('pinnacle')
    expect(areas.isBossArena('MapUberBoss_IronCitadel')).toBe(true)
    expect(areas.isCampaign('G3_10')).toBe(false)
    expect(areas.kind('Sanctum_3')).toBe('trial')
    expect(areas.get('ExpeditionSubArea_Kalguur_Act2')).toMatchObject({ kind: 'league', act: 2 })
    expect(areas.get('constructor')).toBeUndefined()
    expect(areas.get('Nowhere')).toBeUndefined()
    // Loaded once.
    expect(await loadPoe2Areas()).toBe(areas)
  })

  it('every act and interlude zone has its number, every town a place', async () => {
    Data.useGameData('poe2')
    const areas = await loadPoe2Areas()
    for (const [id, a] of areas.ofKind('act')) expect(a.act, id).toBeGreaterThan(0)
    for (const [id, a] of areas.ofKind('interlude')) expect(a.interlude, id).toBeGreaterThan(0)
    for (const [id, a] of areas.ofKind('town')) expect(a.act ?? a.interlude ?? a.endgame, id).toBeTruthy()
    expect(areas.ofKind('pinnacle').length).toBeGreaterThan(0)
    expect(areas.ofKind('map').length).toBeGreaterThan(50)
  })
})

describe('build-poe2-areas', () => {
  const row = (id: string, extra: object = {}) => ({ id, name: 'X', act: 1, area_level: 1, is_town: false, has_waypoint: false, tags: [], area_type_tags: null, ...extra })

  it('sorts areas into kinds', () => {
    expect(kindOf(row('G1_2'))).toBe('act')
    expect(kindOf(row('G1_town', { is_town: true }))).toBe('town')
    expect(kindOf(row('G1_WorldMap'))).toBe(null)
    expect(kindOf(row('P2_3', { act: 6 }))).toBe('interlude')
    // 1.0's last two acts (id shape as acts 1-4).
    expect(kindOf(row('G5_3', { act: 5 }))).toBe('act')
    expect(kindOf(row('G6_3', { act: 6 }))).toBe('act')
    expect(kindOf(row('HideoutCave'))).toBe('hideout')
    expect(kindOf(row('MapAugury', { act: 10, tags: ['map'] }))).toBe('map')
    expect(kindOf(row('MapUberBoss_Ritual', { act: 10, tags: ['map'], area_type_tags: ['map', 'pinnacle_boss'] }))).toBe('pinnacle')
    expect(kindOf(row('Sanctum_1', { act: 2 }))).toBe('trial')
    expect(kindOf(row('G3_10', { act: 3 }))).toBe('trial')
    expect(kindOf(row('ExpeditionLogBook_Reef', { act: 10 }))).toBe('league')
    expect(kindOf(row('G_login', { is_town: true }))).toBe(null)
  })

  it('drops unused areas and trims names', () => {
    const out = buildAreas([
      row('G4_ship', { name: '[DNT] Ship', act: 4 }),
      row('P2_3', { name: 'Sel Khari Sanctuary ', act: 6, has_waypoint: true })
    ], '0.5')
    expect(out.areas).toEqual({ P2_3: { name: 'Sel Khari Sanctuary', kind: 'interlude', level: 1, interlude: 2, waypoint: true } })
    expect(out.version).toBe('0.5')
    expect(out.skipped).toEqual([])
  })

  it('gives act 6 its act, an interlude town its interlude', () => {
    const { areas } = buildAreas([
      row('G6_town', { act: 6, is_town: true }),
      row('G6_2', { act: 6 }),
      row('P1_Town', { act: 6, is_town: true })
    ], '1.0')
    expect(areas).toEqual({
      G6_town: { name: 'X', kind: 'town', level: 1, act: 6 },
      G6_2: { name: 'X', kind: 'act', level: 1, act: 6 },
      P1_Town: { name: 'X', kind: 'town', level: 1, interlude: 1 }
    })
  })
})
