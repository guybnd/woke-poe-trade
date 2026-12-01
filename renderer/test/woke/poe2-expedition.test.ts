// PoE 2 0.5 Expedition: Logbooks and Sagas are stackable currency (copies in
// testing/fixtures/poe2: LogbookOcean.txt, SagaOlroth.txt, written from live
// trade2 listings), remnant mods are rated in Map mods.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, it, expect, beforeAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', widgets: [], woke: { off: [] } }),
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { apiToSatisfySearch } from '@/web/price-check/trade/common'
import { basePriceItem } from '@/web/woke/ui/tooltip/item-menu-logic'
import { defaultRemnantRatings, expeditionItemKind, ratedRemnants, remnantKey, sagaLine } from '@/web/woke/map-mods/poe2/expedition'
import type { ExpeditionData } from '@/web/woke/map-mods/poe2/expedition'
import { expeditionLookup } from '@/web/woke/map-mods/poe2/expedition-search'
import { poe2State } from '@/web/woke/map-mods/poe2/state'
import type { LookupContext } from '@/web/woke/search/lookups/types'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }
const data: ExpeditionData = JSON.parse(readFileSync(join(__dirname, '../../public/data/poe2/expedition-mods.json'), 'utf8'))
const ctx = { price: () => null, items: [], tools: new Set(['woke-map-mods']), divine: null, now: 0, league: null } as unknown as LookupContext

describe('PoE 2 0.5 Logbook and Saga price check', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })

  it('a Logbook goes to the exchange instead of throwing', () => {
    const item = parseItem(fixture('poe2/LogbookOcean.txt'))
    expect(item.info.refName).toBe('Expedition Logbook')
    expect(item.stackSize).toEqual({ value: 3, max: 10 })
    const { presets, active } = createPresets(item, OPTS)
    const p = presets.find(x => x.id === active)!
    expect(apiToSatisfySearch(item, p.stats, p.filters)).toBe('bulk')
  })

  it('a Saga goes to the exchange too', () => {
    const item = parseItem(fixture('poe2/SagaOlroth.txt'))
    const { presets, active } = createPresets(item, OPTS)
    const p = presets.find(x => x.id === active)!
    expect(apiToSatisfySearch(item, p.stats, p.filters)).toBe('bulk')
    expect(expeditionItemKind(item.info.refName)).toBe('saga')
  })

  it('a price check by name prices a PoE 2 Logbook in bulk, not by area', () => {
    const item = basePriceItem(Data.ITEM_BY_REF('ITEM', 'Expedition Logbook')![0])
    expect(item).toBeNull()
  })

  it('a Logbook copy of the old kind, with areas, keeps its area presets', () => {
    const { presets } = createPresets(parseItem(fixture('poe2/Logbook.txt')), OPTS)
    expect(presets.length).toBe(2)
  })
})

describe('remnant mods', () => {
  it('the data has remnant downsides, upsides and the four island bosses', () => {
    expect(data.remnant.length).toBeGreaterThan(40)
    expect(data.remnant.some(m => m.kind === 'P' && m.lines[0] === "Monsters' Hits can't be Evaded")).toBe(true)
    expect(data.remnant.some(m => m.kind === 'S')).toBe(true)
    expect(data.island.filter(m => m.boss).map(m => m.boss)).toEqual(['Medved', 'Vorana', 'Uhtred', 'Olroth'])
    // Each mod has its own key (two share the first line).
    expect(new Set(data.remnant.map(remnantKey)).size).toBe(data.remnant.length)
    expect(new Set(data.island.map(m => m.lines[0])).size).toBe(data.island.length)
    // Every default rating names a real mod.
    const keys = new Set(data.remnant.map(remnantKey))
    for (const k of Object.keys(defaultRemnantRatings())) expect(keys.has(k), k).toBe(true)
  })

  it('an older config gets the Expedition ratings', () => {
    const owner = { poe2: { waystone: { ratings: {}, highlight: 'good', autoTrim: true, mins: {} }, tablet: { ratings: {}, highlight: 'good', autoTrim: true, type: null }, tab: 'expedition', regexText: { waystone: '', tablet: '' } } } as never
    const s = poe2State(owner)
    expect(s.expedition.ratings).toEqual(defaultRemnantRatings())
    expect(s.tab).toBe('expedition')
  })

  it('lists rated mods Bad first', () => {
    const r = ratedRemnants(data, { "Monsters' Hits are always Critical Hits": 'warn', "Monsters' Hits can't be Evaded": 'deadly' })
    expect(r.map(x => x.rating)).toEqual(['deadly', 'warn'])
  })

  it('says what a Saga does', () => {
    expect(sagaLine("Olroth's Saga")).toContain('Olroth')
    expect(sagaLine("Aldur's Saga")).toContain('Grand Expeditions')
    expect(sagaLine('Exalted Orb')).toBeNull()
  })
})

describe('Ctrl+Space', () => {
  const look = expeditionLookup(data)
  it('remnant mods, by text', () => {
    expect(look('remnant mods', ctx)[0].name).toBe('Remnant mods')
    const crit = look('remnant critical', ctx)[0]
    expect(crit.name).toContain('critical')
    expect(crit.sections[0].table!.rows.length).toBeGreaterThan(1)
  })
  it('sagas and logbook islands', () => {
    expect(look('sagas', ctx)[0].name).toBe('Logbooks and Sagas')
    expect(look('logbook boss', ctx)[0].name).toBe('Logbooks and Sagas')
    expect(look('logbook mods', ctx)[0].name).toBe('Logbook island mods')
    // A plain item name is left to the item cards.
    expect(look('expedition logbook', ctx)).toEqual([])
  })
})
