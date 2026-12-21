// PoE 2: a white base opens on Normal in the price check (Guy's pick B,
// 2026-12-21), and trade2 gets rarity "normal". Real items: a white Superior
// Divine Crown (item level 81) and a rare ring.
import { beforeAll, afterAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { createFilters } from '@/web/price-check/filters/create-item-filters'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { nextRarity } from '@/web/price-check/filters/rarity-chip'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }
const rarityOf = (filters: ReturnType<typeof createFilters>) =>
  toPoe2Request(createTradeRequest(filters, [])).query.filters.type_filters?.filters.rarity?.option

describe('PoE 2: white bases search whites', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })
  afterAll(() => useGameReader(null))

  it('a white Superior Divine Crown opens on Normal', () => {
    const item = parseItem(fixture('poe2/NormalItem.txt'))
    const { presets, active } = createPresets(item, OPTS)
    expect(rarityOf(presets.find(p => p.id === active)!.filters)).toBe('normal')
  })

  it('a rare ring opens on Any and its chip steps to Normal', () => {
    const filters = createFilters(parseItem(fixture('poe2/RareRingResLife.txt')), OPTS)
    expect(rarityOf(filters)).toBe('nonunique')
    nextRarity(filters.rarity!)
    expect(rarityOf(filters)).toBe('normal')
  })
})
