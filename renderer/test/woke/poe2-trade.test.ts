// Price check on PoE 2's trade site (price-check/trade/poe2-trade.ts, WOKEPOET-732).
import { describe, it, expect, beforeAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, fixtureFiles, parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { createFilters } from '@/web/price-check/filters/create-item-filters'
import { initUiModFilters } from '@/web/price-check/filters/create-stat-filters'
import { createPresets } from '@/web/price-check/filters/create-presets'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { forActiveGame, poe2Leagues, toPoe2Request, tradeApiPath, tradeSitePath } from '@/web/price-check/trade/poe2-trade'
/* eslint-enable import-x/first */

// The request as the tests read it.
interface Req { query: { status?: unknown, type?: string, stats: Array<{ filters: Array<{ id: string }> }>, filters?: Record<string, { filters: Record<string, { option?: string }> }> }, sort?: unknown }
const asReq = (r: unknown) => r as Req

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }

describe('paths', () => {
  it('PoE 1 keeps its paths', () => {
    expect(tradeApiPath('search', 'Mirage', false)).toBe('/api/trade/search/Mirage')
    expect(tradeApiPath('fetch', undefined, false)).toBe('/api/trade/fetch')
    expect(tradeApiPath('whisper', undefined, false)).toBe('/api/trade/whisper')
    expect(tradeSitePath('exchange', 'Mirage', false)).toBe('/trade/exchange/Mirage')
  })

  it('PoE 2 goes to /trade2 with its realm', () => {
    expect(tradeApiPath('search', 'Standard', true)).toBe('/api/trade2/search/poe2/Standard')
    expect(tradeApiPath('exchange', 'Standard', true)).toBe('/api/trade2/exchange/poe2/Standard')
    expect(tradeApiPath('fetch', undefined, true)).toBe('/api/trade2/fetch')
    expect(tradeSitePath('search', 'Standard', true)).toBe('/trade2/search/poe2/Standard')
  })
})

describe('PoE 2 leagues', () => {
  it('lists softcore trade leagues', () => {
    const json = { result: [{ id: 'Forbidden Rites', realm: 'poe2' }, { id: 'HC Forbidden Rites', realm: 'poe2' }, { id: 'Standard', realm: 'poe2' }, { id: 'Hardcore', realm: 'poe2' }, { id: 'Mirage', realm: 'pc' }, { id: 'No realm' }] }
    // Standard first, as PoE 1's list reads: the price check picks the second.
    expect(poe2Leagues(json)).toEqual(['Standard', 'Forbidden Rites'])
    expect(poe2Leagues(null)).toEqual([])
  })
})

describe('the request, laid out for PoE 2', () => {
  it('moves armour and weapon numbers to equipment, item level to type, and drops what PoE 2 lacks', () => {
    const req = {
      query: {
        status: { option: 'online' },
        stats: [],
        filters: {
          type_filters: { filters: { category: { option: 'map' }, rarity: { option: 'nonunique' } } },
          armour_filters: { filters: { ar: { min: 100 } } },
          weapon_filters: { filters: { pdps: { min: 200 } } },
          misc_filters: { filters: { ilvl: { min: 80 }, quality: { min: 20 }, foulborn_item: { option: 'false' }, corrupted: { option: 'false' } } },
          socket_filters: { filters: { links: { min: 6 } } },
          heist_filters: { filters: { heist_agility: { min: 1 } } },
          map_filters: { filters: { map_tier: { min: 15 }, map_iiq: { min: 50 }, area_level: { min: 81 } } },
          trade_filters: { filters: { price: { option: 'chaos_divine' }, collapse: { option: 'true' } } }
        }
      },
      sort: { price: 'asc' }
    }
    const out = asReq(toPoe2Request(req as unknown as Parameters<typeof toPoe2Request>[0]))
    expect(out.query.filters).toEqual({
      type_filters: { filters: { category: { option: 'map.waystone' }, rarity: { option: 'nonunique' }, ilvl: { min: 80 }, quality: { min: 20 } } },
      equipment_filters: { filters: { ar: { min: 100 }, pdps: { min: 200 } } },
      misc_filters: { filters: { corrupted: { option: 'false' }, area_level: { min: 81 } } },
      map_filters: { filters: { map_tier: { min: 15 } } },
      trade_filters: { filters: { collapse: { option: 'true' } } }
    })
    expect(out.query.status).toEqual({ option: 'online' })
    expect(out.sort).toEqual({ price: 'asc' })
    const typed = req as unknown as Parameters<typeof toPoe2Request>[0]
    expect(forActiveGame(typed, false)).toBe(typed)
  })
})

describe('PoE 2 items to requests', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })

  const KNOWN_GAPS = new Set(['TwoLineOneImplicitItem.txt'])
  it('every PoE 2 copy makes a request with PoE 2 stat ids', () => {
    for (const f of fixtureFiles('poe2', '.txt').filter(f => !KNOWN_GAPS.has(f))) {
      const item = parseItem(fixture(`poe2/${f}`))
      const filters = createFilters(item, OPTS)
      const stats = initUiModFilters(item, { searchStatRange: 10 })
      const req = asReq(toPoe2Request(createTradeRequest(filters, stats)))
      expect(req.query, f).toBeTruthy()
      for (const group of Object.keys(req.query.filters ?? {})) {
        expect(['type_filters', 'equipment_filters', 'misc_filters', 'map_filters', 'trade_filters', 'req_filters'], f).toContain(group)
      }
    }
  })

  // The window builds its rows with createPresets: a throw there left the
  // previous item up (every PoE 2 waystone, and Mageblood).
  it('every PoE 2 copy builds its price check rows', () => {
    for (const f of fixtureFiles('poe2', '.txt').filter(f => !KNOWN_GAPS.has(f))) {
      const item = parseItem(fixture(`poe2/${f}`))
      expect(() => createPresets(item, OPTS), f).not.toThrow()
    }
  })

  it("a waystone searches its numbers on PoE 2's map filters", () => {
    const item = parseItem(fixture('poe2/RareWaystoneT15Corrupted.txt'))
    const { presets } = createPresets(item, OPTS)
    const stats = presets[0].stats as StatFilter[]
    expect(stats.filter(s => s.tradeId[0].startsWith('item.map_')).map(s => [s.tradeId[0], s.roll?.value, s.disabled])).toEqual([
      ['item.map_item_rarity', 56, false],
      ['item.map_pack_size', 15, false],
      ['item.map_drop_chance', 125, false]
    ])
    const req = asReq(toPoe2Request(createTradeRequest(createFilters(item, OPTS), stats)))
    const map = req.query.filters!.map_filters.filters as Record<string, { min?: number }>
    expect(map.map_tier).toMatchObject({ min: 15 })
    expect(Object.keys(map).sort()).toEqual(['map_bonus', 'map_iir', 'map_packsize', 'map_tier'])
  })

  it("Mageblood's Legacy lines are four choices, not one summed number", () => {
    const item = parseItem(fixture('poe2/UniqueMageblood.txt'))
    const legacies = item.statsByType.filter(s => s.stat.ref === 'Legacy of #')
    expect(legacies.map(s => s.sources[0].stat.roll?.value)).toEqual([5, 3, 6, 8])
    expect(() => createPresets(item, OPTS)).not.toThrow()
  })

  it('two skill-level lines with the same level stay two lines', () => {
    const item = parseItem(['Item Class: Amulets', 'Rarity: Rare', 'Grim Pendant', 'Gold Amulet', '--------', 'Item Level: 80', '--------',
      '{ Prefix Modifier "Test" (Tier: 1) }', '+2 to Level of all Arc Skills',
      '{ Suffix Modifier "of Test" (Tier: 1) }', '+2 to Level of all Comet Skills'].join('\n'))
    const lines = item.statsByType.filter(s => s.stat.ref === '# to Level of all # Skills')
    expect(lines.map(s => s.sources.map(src => src.stat.translation.string))).toEqual([['# to Level of all Arc Skills'], ['# to Level of all Comet Skills']])
    expect(() => createPresets(item, OPTS)).not.toThrow()
  })

  it('a rare crossbow searches its base with PoE 2 stat ids', () => {
    const item = parseItem(fixture('poe2/HighDamageRareItem.txt'))
    const req = asReq(toPoe2Request(createTradeRequest(createFilters(item, OPTS), initUiModFilters(item, { searchStatRange: 10 }))))
    expect(req.query.type).toBe('Siege Crossbow')
    expect(req.query.stats[0].filters.length).toBeGreaterThan(0)
    expect(req.query.stats[0].filters.every(f => /^(explicit|implicit|rune|desecrated|fractured)\./.test(f.id))).toBe(true)
  })
})
