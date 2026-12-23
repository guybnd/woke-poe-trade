// A gem copy without a Level line (a 1.0 lineage support) got a lit Gem Level box with no number.
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../../helpers/game-data'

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
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { POE2_PRICE_ROWS } from '@/web/price-check/filters/poe2/rows'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }

describe('PoE 2: a lineage support gem', () => {
  beforeAll(async () => { Data.useGameData('poe2'); await Data.init('en'); useGameReader(POE2_READER); usePoe2PriceRows(POE2_PRICE_ROWS) })
  afterAll(async () => { usePoe2PriceRows(null); useGameReader(null); Data.useGameData('poe1'); await Data.init('en') })
  it('a lineage support gem without a Level line has no empty Gem Level box', () => {
    const item = parseItem(fixture('poe2/LineageSupportGem-1.0.txt'))
    const out = createPresets(item, OPTS)
    expect(item.gemLevel).toBeUndefined()
    expect(out.presets.find(p => p.id === out.active)!.filters.gemLevel).toBeUndefined()
  })
  it('a skill gem with a Level line keeps its box', () => {
    const item = parseItem(fixture('poe2/CorruptedLevelGem.txt'))
    const out = createPresets(item, OPTS)
    expect(out.presets.find(p => p.id === out.active)!.filters.gemLevel?.value).toBe(item.gemLevel)
    expect(item.gemLevel).toBeGreaterThan(0)
  })
})
