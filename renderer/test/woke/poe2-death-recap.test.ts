// Deaths in PoE 2 (death-recap/poe2/rules.ts, search.ts): PoE 2's
// Client.txt lines, its area table and waystone checks.
import { describe, expect, it, beforeAll, afterAll, vi } from 'vitest'
import fs from 'fs'
import path from 'path'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../helpers/game-data'

vi.mock('@/web/Config', () => ({ beforeQuitSave: new Set(), AppConfig: () => ({}) }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async () => ({ deaths: [], runs: [] }) }))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { useLogReader } from '@/web/woke/campaign/log-parse'
import { poe2LogEvent } from '@/web/woke/poe2/client-log'
import { Poe2Areas } from '@/assets/data/poe2/areas'
import type { Poe2AreaFile } from '@/assets/data/poe2/areas'
import { DeathTracker } from '@/web/woke/death-recap/death-log'
import type { DeathRecord, MapCheck, MapEntry, RunRecord } from '@/web/woke/death-recap/death-log'
import { checkFromItem } from '@/web/woke/death-recap/store'
import { cleanUnknown, matchWaystone, poe2AreaRules, waystoneFits } from '@/web/woke/death-recap/poe2/rules'
import { deathCards } from '@/web/woke/death-recap/poe2/search'
import { rateDeathMods } from '@/web/woke/death-recap/poe2/ratings'
import { defaultWaystoneRatings } from '@/web/woke/map-mods/poe2/waystone-rules'
import type { WaystoneData } from '@/web/woke/map-mods/poe2/waystone-rules'
/* eslint-enable import-x/first */

const AREAS = new Poe2Areas(JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../public/data/poe2/areas.json'), 'utf-8')) as Poe2AreaFile)

const stamp = (time: string) => `2026/12/01 ${time} 1786599000 775aed1e`
const area = (time: string, id: string, seed: string, level: number) => `${stamp(time)} [DEBUG Client 443804] Generating level ${level} area "${id}" with seed ${seed}`
const scene = (time: string, name: string) => `${stamp(time)} [INFO Client 443804] [SCENE] Set Source [${name}]`
const info = (time: string, text: string) => `${stamp(time)} [INFO Client 443804] ${text}`
const slain = (time: string, who = 'Exile_one') => info(time, `: ${who} has been slain.`)

function follow (lines: string[]) {
  const maps: MapEntry[] = []
  const deaths: Array<Omit<DeathRecord, 'nth'>> = []
  const tracker = new DeathTracker({ onMap: (m) => { maps.push(m) }, onDeath: (d) => { deaths.push(d) } }, poe2AreaRules(AREAS))
  for (const line of lines) tracker.feed(line, 0)
  return { maps, deaths }
}

beforeAll(() => { useLogReader(poe2LogEvent) })
afterAll(() => { useLogReader(null) })

describe('PoE 2 deaths from Client.txt', () => {
  it('a death in a waystone map is that map\'s, named by its scene line', () => {
    const { maps, deaths } = follow([
      area('10:00:00', 'HideoutFelled', '1', 65),
      scene('10:00:01', 'Felled Hideout'),
      area('10:01:00', 'MapAugury', '12345', 79),
      scene('10:01:00', '(null)'),
      scene('10:01:01', 'Augury'),
      info('10:01:40', 'The Bloated Miller: Saw you in half!'),
      slain('10:02:00')
    ])
    expect(maps).toEqual([{ key: 'MapAugury:12345', name: 'Augury', level: 79, at: maps[0].at, returned: false }])
    expect(deaths).toHaveLength(1)
    expect(deaths[0]).toMatchObject({ name: 'Augury', runKey: 'MapAugury:12345', level: 79, character: 'Exile_one', sinceEnterMs: 60_000 })
    expect(deaths[0].voice?.name).toBe('The Bloated Miller')
  })

  it('closing the world map logs the zone again: still one map entry', () => {
    const { maps } = follow([
      area('10:01:00', 'MapAugury', '12345', 79),
      scene('10:01:01', 'Augury'),
      scene('10:03:00', 'Atlas'),
      scene('10:03:02', '(null)'),
      scene('10:03:02', 'Augury')
    ])
    expect(maps).toHaveLength(1)
  })

  it('campaign zones, towns and hideouts are areas, not maps', () => {
    const { maps, deaths } = follow([
      area('09:50:55', 'G1_4', '3690647437', 4),
      scene('09:50:55', '(null)'),
      scene('09:50:55', 'The Grelwood'),
      slain('09:57:20')
    ])
    expect(maps).toEqual([])
    expect(deaths[0]).toMatchObject({ name: 'The Grelwood', runKey: null })
  })

  it('the Realmgate and boss arenas start with "Map" but are not maps', () => {
    const { maps } = follow([
      area('10:00:00', 'MapLeaguePortal', '1', 65), scene('10:00:01', 'The Realmgate'),
      area('10:01:00', 'MapUberBoss_IronCitadel', '2', 80), scene('10:01:01', 'The Iron Citadel')
    ])
    expect(maps).toEqual([])
  })

  it('the Abyssal Depths stay the map\'s run', () => {
    const { deaths } = follow([
      area('10:01:00', 'MapAugury', '12345', 79), scene('10:01:01', 'Augury'),
      area('10:04:00', 'Abyss_Depths2', '777', 79), scene('10:04:01', 'Abyssal Depths'),
      slain('10:05:00')
    ])
    expect(deaths[0]).toMatchObject({ name: 'Abyssal Depths', runKey: 'MapAugury:12345' })
  })

  it("Abyss bosses, the Delirium boss and Expedition sub-areas stay the map's run", () => {
    for (const id of ['Abyss_Boss1', 'Delirium_HungerBoss', 'ExpeditionSubArea_Catacomb']) {
      const { deaths } = follow([
        area('10:01:00', 'MapAugury', '12345', 79), scene('10:01:01', 'Augury'),
        area('10:04:00', id, '777', 80), scene('10:04:01', 'Somewhere'),
        slain('10:05:00')
      ])
      expect(deaths[0].runKey).toBe('MapAugury:12345')
    }
  })

  it('a claimable hideout run with a waystone is a map', () => {
    const { maps, deaths } = follow([
      area('10:01:00', 'MapHideoutCanal_Claimable', '4242', 72), scene('10:01:01', 'Canal Hideout'),
      slain('10:05:00')
    ])
    expect(maps).toHaveLength(1)
    expect(deaths[0].runKey).toBe('MapHideoutCanal_Claimable:4242')
  })

  it('a logbook boss or the Vaal Ruins after the hideout is no map', () => {
    for (const id of ['ExpeditionSubArea_OlrothBoss', 'IncursionHub']) {
      const { deaths } = follow([
        area('10:01:00', 'MapAugury', '12345', 79), scene('10:01:01', 'Augury'),
        area('10:03:00', 'HideoutFelled', '1', 65), scene('10:03:01', 'Felled Hideout'),
        area('10:04:00', id, '777', 80), scene('10:04:01', 'Somewhere'),
        slain('10:05:00')
      ])
      expect(deaths[0].runKey).toBeNull()
    }
  })

  it('a side area of a logbook belongs to the logbook\'s row, but to no map', () => {
    const { deaths } = follow([
      area('10:01:00', 'ExpeditionLogBook_Tundra', '970', 79), scene('10:01:01', 'Frigid Bluffs'),
      slain('10:02:00'),
      area('10:03:00', 'ExpeditionSubArea_Cavern', '55', 79), scene('10:03:01', 'Cavern'),
      slain('10:04:00'),
      area('10:05:00', 'HideoutFelled', '1', 65), scene('10:05:01', 'Felled Hideout'),
      slain('10:06:00')
    ])
    expect(deaths.map(d => [d.key, d.runKey, d.rowKey])).toEqual([
      ['ExpeditionLogBook_Tundra:970', null, undefined],
      ['ExpeditionSubArea_Cavern:55', null, 'ExpeditionLogBook_Tundra:970'],
      ['HideoutFelled:1', null, undefined]
    ])
  })

  it('the Vaal Ruins from inside a map are not that map', () => {
    const { deaths } = follow([
      area('10:01:00', 'MapAugury', '12345', 79), scene('10:01:01', 'Augury'),
      area('10:04:00', 'IncursionHub', '777', 80), scene('10:04:01', 'Vaal Ruins'),
      slain('10:05:00')
    ])
    expect(deaths[0].runKey).toBeNull()
  })

  it('a scene name with a space before the bracket is trimmed', () => {
    const { deaths } = follow([area('10:00:00', 'G2_town', '1', 20), scene('10:00:01', 'Sel Khari Sanctuary '), slain('10:00:30')])
    expect(deaths[0].name).toBe('Sel Khari Sanctuary')
  })

  it('a death before the scene line names the area from the table', () => {
    const { deaths } = follow([area('10:01:00', 'MapAugury', '12345', 79), slain('10:01:02')])
    expect(deaths[0].name).toBe('Augury')
  })
})

describe('waystone checks', () => {
  const check = (at: number, tier: number): MapCheck => ({ at, name: `Waystone (Tier ${tier})`, tier, mods: [{ matcher: '#% increased Monster Damage', roll: 28 }], unknown: [] })
  const MIN = 60_000

  it('tier + 64 is the map\'s level; T16 and up from 80', () => {
    expect(waystoneFits(1, 65)).toBe(true)
    expect(waystoneFits(15, 79)).toBe(true)
    expect(waystoneFits(15, 80)).toBe(false)
    expect(waystoneFits(16, 80)).toBe(true)
    expect(waystoneFits(16, 82)).toBe(true)
  })

  it('matches the newest checked waystone of the tier, only ever as likely', () => {
    const checks = [check(0, 15), check(5 * MIN, 15), check(6 * MIN, 14)]
    const m = matchWaystone(checks, { level: 79, at: 10 * MIN })
    expect(m?.check).toBe(checks[1])
    expect(m).toMatchObject({ match: 'likely', candidates: 2, byTier: true })
  })

  it('ignores checks over 30 minutes old and checks made after entering', () => {
    expect(matchWaystone([check(0, 15)], { level: 79, at: 31 * MIN })).toBeNull()
    expect(matchWaystone([check(5 * MIN, 15)], { level: 79, at: 3 * MIN })).toBeNull()
  })

  it('reads a copied waystone\'s mods; unread lines lose their roll range', async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
    try {
      const c = checkFromItem(parseItem(fixture('poe2/RareMap.txt')), 1)!
      expect(c.tier).toBe(14)
      expect(c.mods).toContainEqual({ matcher: '#% increased Monster Damage', roll: 28 })
      // The game's "to Monster Critical Damage Bonus" wording is read now (WOKEPOET-869).
      expect(c.mods.filter(m => /Critical Damage Bonus/.test(m.matcher))).toEqual([{ matcher: expect.any(String), roll: 26 }])
      expect(c.unknown.map(cleanUnknown)).toEqual([])
      expect(cleanUnknown('+26(26-30)% to Monster Critical Damage Bonus')).toBe('+26% to Monster Critical Damage Bonus')
    } finally {
      useGameReader(null)
      Data.useGameData('poe1')
    }
  })
})

describe('Ctrl+Space card', () => {
  const death = (over: Partial<DeathRecord>): DeathRecord => ({
    id: '1', at: 1000, character: 'Exile_one', areaId: 'MapAugury', key: 'MapAugury:1', runKey: 'MapAugury:1',
    name: 'Augury', level: 79, nth: 2, sinceEnterMs: 95_000, returned: false, voice: null, ...over
  })
  const run: RunRecord = { key: 'MapAugury:1', name: 'Augury', level: 79, at: 900, tier: 15, mods: [{ matcher: '#% more Monster Life', roll: 22 }], unknown: ['+26% to Monster Critical Damage Bonus'], match: 'likely', byTier: true }

  it('shows the last death with its waystone mods', () => {
    const [card] = deathCards([death({})], new Map([[run.key, run]]), true, 2000)
    expect(card.name).toBe('Last death: Augury')
    expect(card.sections[0].rows).toContainEqual({ label: 'Death', value: '2nd in this map' })
    expect(card.sections[0].rows).toContainEqual({ label: 'Waystone', value: 'Tier 15' })
    expect(card.sections[1].rows?.map(r => r.label)).toEqual(['22% more Monster Life', '+26% to Monster Critical Damage Bonus'])
    expect(card.actions).toEqual([{ label: 'Open Sessions', open: { tool: 'woke-session-analytics', id: 'history' } }])
  })

  it('says how to get mods when none were checked, and nothing with no deaths', () => {
    const [card] = deathCards([death({})], new Map(), true, 2000)
    expect(card.sections[1].text?.[0]).toMatch(/price check a waystone/)
    expect(deathCards([], new Map(), true)).toEqual([])
  })
})

describe('waystone ratings', () => {
  const data = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../public/data/poe2/waystone-mods.json'), 'utf-8')) as WaystoneData

  it('rates the kept mods and the unread lines with Map mods\' waystone ratings', () => {
    const rated = rateDeathMods(
      [{ matcher: 'Players have #% less Recovery Rate of Life and Energy Shield', roll: 40 }, { matcher: '#% more Monster Life', roll: 22 }],
      ['+26% to Monster Critical Damage Bonus', 'Something new'],
      data,
      { ...defaultWaystoneRatings(), '#% more Monster Life': 'deadly' })
    expect(rated.map(r => [r.text, r.rating])).toEqual([
      ['22% more Monster Life', 'deadly'],
      ['Players have 40% less Recovery Rate of Life and Energy Shield', 'warn'],
      ['+26% to Monster Critical Damage Bonus', 'ok'],
      ['Something new', 'ok']
    ])
    expect(rated[2].key).not.toBeNull()
    expect(rated[3].key).toBeNull()
  })

  describe('with PoE 2 stat data', () => {
    beforeAll(async () => { Data.useGameData('poe2'); await Data.init('en') })
    afterAll(() => { Data.useGameData('poe1') })

    it("finds a mod kept under the stat's first wording, and shows the waystone's", () => {
      const [r] = rateDeathMods([{ matcher: 'Map contains # additional Abysses', roll: 2 }], [], data, { 'Area contains # additional Abysses': 'good' })
      expect(r).toMatchObject({ text: 'Area contains 2 additional Abysses', key: 'Area contains # additional Abysses', rating: 'good' })
    })

    it("a multi-line mod's lines are one row, worst rated first", () => {
      const rated = rateDeathMods([
        { matcher: '#% increased Monster Damage', roll: 28 },
        // The game's own wording: the mod only rolls 1 Modifier.
        { matcher: 'Rare Monsters have # additional Modifier', roll: 1 },
        { matcher: '#% increased number of Rare Monsters', roll: 25 },
        { matcher: '#% increased Waystones found in Area', roll: 10 }
      ], [], data, { 'Rare Monsters have # additional Modifier': 'deadly' })
      expect(rated.map(r => r.text)).toEqual([
        'Rare Monsters have 1 additional Modifier\n25% increased number of Rare Monsters\n10% increased Waystones found in Area',
        '28% increased Monster Damage'
      ])
      expect(rated[0].rating).toBe('deadly')
    })
  })

  it('without the mod data, nothing is rated', () => {
    expect(rateDeathMods([{ matcher: '#% more Monster Life', roll: 22 }], [], null, { '#% more Monster Life': 'deadly' })[0]).toMatchObject({ key: null, rating: 'ok' })
  })
})
