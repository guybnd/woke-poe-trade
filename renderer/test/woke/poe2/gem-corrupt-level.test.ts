// PoE 2 gems can gain a level from corruption ("+1 Level from Corruption").
// The trade site has no filter for it: its Gem Level counts it in (a live
// Falling Thunder listing "19 Levels from Gem" + "+1 Level from Corruption"
// matched gem_level min 20, 22 Dec). So the price check searches the total
// level, and each listing shows its corruption part ("20 +1").
// Real items: Guy's Falling Thunder (18 + 1, Twice Corrupted) and the live listing's properties.
import { beforeAll, afterAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, loadGameData, parseItem } from '../../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { createFilters } from '@/web/price-check/filters/create-item-filters'
import { createTradeRequest, corruptLevelOf } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }

// As trade2's fetch sent them for the 19 + 1 Falling Thunder.
const LISTING_PROPS = [
  { name: '[Attack], [Melee]', values: [] },
  { name: 'Level', values: [['20', 1]], type: 5 },
  { name: '', values: [['19 Levels from Gem', 0]] },
  { name: '', values: [['+1 Level from Corruption', 1]] },
  { name: '[Quality]', values: [['+5%', 1]], type: 6 }
]
const CLEAN_PROPS = [{ name: 'Level', values: [['20 (Max)', 0]], type: 5 }]

describe('PoE 2: a gem level from corruption', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })
  afterAll(() => useGameReader(null))

  it("reads Guy's gem: total level 19, quality 18, 2 sockets, twice corrupted", () => {
    const item = parseItem(fixture('poe2/CorruptedLevelGem.txt'))
    expect(item.gemLevel).toBe(19)
    expect(item.quality).toBe(18)
    expect(item.gemSockets).toBe(2)
    expect(item.isCorrupted).toBe(true)
    expect(item.isTwiceCorrupted).toBe(true)
  })

  it('searches the total level, which the trade site counts corruption into', () => {
    const filters = createFilters(parseItem(fixture('poe2/CorruptedLevelGem.txt')), OPTS)
    const misc = toPoe2Request(createTradeRequest(filters, [])).query.filters.misc_filters?.filters
    expect(misc?.gem_level).toEqual({ min: 19 })
  })

  it("reads a listing's corruption level, and none on a clean gem", () => {
    expect(corruptLevelOf(LISTING_PROPS)).toBe(1)
    expect(corruptLevelOf(CLEAN_PROPS)).toBeUndefined()
    expect(corruptLevelOf(undefined)).toBeUndefined()
    expect(corruptLevelOf([{ values: [['+2 Levels from Corruption', 1]] }])).toBe(2)
  })
})

describe('PoE 1: a level 21 corrupted gem is unchanged', () => {
  beforeAll(async () => {
    Data.useGameData('poe1')
    await loadGameData()
  })

  it('searches level 21 and offers the imbued row', () => {
    const text = fixture('items/gem-transfigured.txt').replace(/^Level: \d+.*$/m, 'Level: 21 (Max)') + '\n--------\nCorrupted'
    const item = parseItem(text)
    expect(item.gemLevel).toBe(21)
    const filters = createFilters(item, OPTS)
    expect(createTradeRequest(filters, []).query.filters.misc_filters?.filters.gem_level).toEqual({ min: 21 })
    expect(filters.imbuedGem).toEqual({ disabled: true })
    // PoE 1 listings carry no corruption-level property.
    expect(corruptLevelOf([{ values: [['21 (Max)', 0]] }])).toBeUndefined()
  })
})
