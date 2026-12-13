// A magic item's price check searches magic items: rares with the same two
// mods ask far more, and magic bases sell for crafting (PoE 2 above all).
import { describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { createFilters } from '@/web/price-check/filters/create-item-filters'
import { initUiModFilters } from '@/web/price-check/filters/create-stat-filters'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
import { rarityStep } from '@/web/price-check/filters/rarity-chip'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }

function rarityOf (path: string, exact = false) {
  const item = parseItem(fixture(path))
  const filters = createFilters(item, { ...OPTS, exact })
  const req = createTradeRequest(filters, initUiModFilters(item, { searchStatRange: 10 }))
  return { filters, req, option: req.query.filters.type_filters?.filters.rarity?.option }
}

describe('Magic items search magic (PoE 1)', () => {
  it('a magic ring defaults to Magic, in normal and exact mode', async () => {
    Data.useGameData('poe1')
    await Data.init('en')
    const { filters, option } = rarityOf('items/magic-ring.txt')
    expect(rarityStep(filters.rarity!)).toBe('magic')
    expect(option).toBe('magic')
    expect(rarityOf('items/magic-ring.txt', true).option).toBe('magic')
  })

  it('rares stay Any; magic flasks (no rarity chip) are unchanged', () => {
    expect(rarityOf('items/rare-ring.txt').option).toBe('nonunique')
    expect(rarityOf('items/magic-flask.txt').option).toBe('nonunique')
  })
})

describe('Magic items search magic (PoE 2)', () => {
  it('the magic ring from Guy defaults to Magic and reaches trade2', async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    const { filters, req, option } = rarityOf('poe2/MagicRingLifeCast.txt')
    expect(rarityStep(filters.rarity!)).toBe('magic')
    expect(option).toBe('magic')
    const p2 = toPoe2Request(req) as unknown as { query: { filters: Record<string, { filters: Record<string, unknown> }> } }
    expect(p2.query.filters.type_filters.filters.rarity).toEqual({ option: 'magic' })
  })

  it('a magic two-hand mace too; a rare ring stays Any', () => {
    expect(rarityOf('poe2/MagicItem.txt').option).toBe('magic')
    expect(rarityOf('poe2/RareRingResLife.txt').option).toBe('nonunique')
  })
})
