// PoE 2 side of Guy's pick C1 (2026-12-21): Normal on a rare prices its base as
// a white on trade2. Real item: a PoE 2 rare ring.
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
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
import { initUiModFilters } from '@/web/price-check/filters/create-stat-filters'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
import { stepRarityChip } from '@/web/woke/price-insight/white-route'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }
const ticked = (stats: ReturnType<typeof initUiModFilters>) => stats.filter((f): f is StatFilter => !f.group && !f.disabled).map(f => f.text)

function setup (file: string) {
  const item = parseItem(fixture(file))
  const filters = createFilters(item, OPTS)
  const stats = initUiModFilters(item, { searchStatRange: 10 })
  return { item, filters, stats }
}

describe('PoE 2: Normal on a rare prices its base as a white', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })
  afterAll(() => useGameReader(null))

  it('a rare ring searches white rings of its base, then gets its mods back', () => {
    const { item, filters, stats } = setup('poe2/RareRingResLife.txt')
    const before = ticked(stats)
    stepRarityChip(item, filters, stats)
    expect(ticked(stats)).toEqual([])
    const q = toPoe2Request(createTradeRequest(filters, stats)).query
    expect(q.filters.type_filters?.filters.rarity?.option).toBe('normal')
    stepRarityChip(item, filters, stats)
    expect(filters.rarity?.value).toBe('magic')
    expect(ticked(stats)).toEqual(before)
  })

  it('a fractured PoE 2 bow: Normal unticks the fractured mod, Magic puts it back', () => {
    const { item, filters, stats } = setup('poe2/FracturedItem.txt')
    const before = ticked(stats)
    stepRarityChip(item, filters, stats)
    expect(ticked(stats)).toEqual([])
    expect(filters.fractured).toBeUndefined()
    stepRarityChip(item, filters, stats)
    expect(ticked(stats)).toEqual(before)
  })
})
