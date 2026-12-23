// PoE 2 price check gaps (feature map brief 37): catalyst quality on
// jewellery and the listings' Runes column.
import { describe, it, expect, beforeAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../helpers/game-data'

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
import { runeSlots } from '@/web/woke/price-insight/listing-tip'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }

describe('PoE 2 catalysed jewellery', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })

  it('reads "Quality (Mana Modifiers): +18%" as the item quality', () => {
    const item = parseItem(fixture('poe2/RareRingResLife.txt'))
    expect(item.quality).toBe(18)
    expect(item.catalystKind).toBe('Mana')
  })

  it('offers an off quality chip, not "without catalyst quality"', () => {
    const item = parseItem(fixture('poe2/RareRingResLife.txt'))
    const filters = createFilters(item, OPTS)
    expect(filters.notCatalysed).toBeUndefined()
    expect(filters.quality).toEqual({ value: 18, disabled: true })
    filters.quality!.disabled = false
    const req = toPoe2Request(createTradeRequest(filters, initUiModFilters(item, { searchStatRange: 10 }))) as unknown as { query: { filters: Record<string, { filters: Record<string, unknown> }> } }
    expect(req.query.filters.type_filters.filters.quality).toEqual({ min: 18 })
  })

  it('an uncatalysed ring keeps "without catalyst quality"', () => {
    const item = parseItem(fixture('poe2/RareWithImplicit.txt'))
    expect(item.catalystKind).toBeUndefined()
    expect(createFilters(item, OPTS).notCatalysed).toEqual({ disabled: true })
  })
})

describe('Runes column', () => {
  it('lists each augment socket with what is in it', () => {
    // As trade2's fetch sends it (live, 2026-12-01).
    const item = {
      sockets: [{ group: 0, type: 'rune' }, { group: 1, type: 'rune' }, { group: 2, type: 'rune' }],
      socketedItems: [{ typeLine: 'Storm Rune', baseType: 'Storm Rune', socket: 1, icon: 'https://web.poecdn.com/x.png' }]
    } as unknown as Parameters<typeof runeSlots>[0]
    expect(runeSlots(item)).toEqual([{}, { name: 'Storm Rune', icon: 'https://web.poecdn.com/x.png' }, {}])
  })

  it('PoE 1 coloured sockets are no rune sockets', () => {
    expect(runeSlots({ sockets: [{ group: 0, sColour: 'R' }] })).toEqual([])
    expect(runeSlots(undefined)).toEqual([])
    // A gem's support sockets aren't augment sockets.
    expect(runeSlots({ sockets: [{ group: 0, type: 'gem' }] } as unknown as Parameters<typeof runeSlots>[0])).toEqual([])
  })
})
