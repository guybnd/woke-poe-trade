// PoE 2 option stats with a number of their own ("+3 to Level of all Arc
// Skills": choice 98, level 3) search the choice and the level.
import { describe, it, expect, beforeAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { initUiModFilters } from '@/web/price-check/filters/create-stat-filters'
import { createFilters } from '@/web/price-check/filters/create-item-filters'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }
const AMULET = ['Item Class: Amulets', 'Rarity: Rare', 'Grim Pendant', 'Gold Amulet', '--------', 'Item Level: 80', '--------',
  '{ Prefix Modifier "Test" (Tier: 1) }', '+3 to Level of all Arc Skills',
  '{ Suffix Modifier "of Test" (Tier: 1) }', '+5 to Level of all Comet Skills'].join('\n')

describe('PoE 2 skill-level options', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })

  it('searches the skill by its choice and the level from this item\'s up', () => {
    const item = parseItem(AMULET)
    const stats = initUiModFilters(item, { searchStatRange: 10 }) as StatFilter[]
    const lv = stats.filter(f => f.statRef === '# to Level of all # Skills')
    expect(lv.map(f => [f.text, f.option?.value, f.roll?.value, f.roll?.min])).toEqual([
      ['# to Level of all Arc Skills', 98, 3, 3],
      ['# to Level of all Comet Skills', 37, 5, 5]
    ])
    const req = createTradeRequest(createFilters(item, OPTS), stats) as unknown as { query: { stats: Array<{ filters: Array<{ id: string, value?: { min?: number, option?: number } }> }> } }
    const sent = req.query.stats.flatMap(g => g.filters).filter(f => f.value?.option != null)
    expect(sent.map(f => f.value)).toEqual(expect.arrayContaining([expect.objectContaining({ min: 3, option: 98 }), expect.objectContaining({ min: 5, option: 37 })]))
  })
})
