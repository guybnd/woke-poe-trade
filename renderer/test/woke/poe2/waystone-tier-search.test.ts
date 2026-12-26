// A waystone's tier box moves the name searched with it, "Not corrupted" gives
// way at Tier 16 (only corrupting makes one), and its mod count can be searched.
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import { reactive } from 'vue'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../../helpers/game-data'
import { mountSetup, stubPage } from '../../helpers/mount-setup'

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
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { POE2_PRICE_ROWS } from '@/web/price-check/filters/poe2/rows'
import { proposeSearchName } from '@/web/woke/trade-searches/propose-name'
import type { FilterPreset, StatFilter } from '@/web/price-check/filters/interfaces'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10 }
const MOD_COUNT = 'pseudo.pseudo_number_of_affix_mods'

function open (text: string) {
  const item = parseItem(text)
  const { presets, active } = createPresets(item, OPTS)
  return { item, presets, active: presets.find(p => p.id === active)! }
}
// eslint-disable-next-line @typescript-eslint/no-explicit-any -- the site's own request
const query = (p: FilterPreset) => toPoe2Request(createTradeRequest(p.filters, p.stats)).query as any
const modCount = (p: FilterPreset) => p.stats.find((f): f is StatFilter => !f.group && f.tradeId[0] === MOD_COUNT)

const EIGHT = () => fixture('poe2/RareWaystoneT15Corrupted.txt')
const SIX = () => EIGHT()
  .replace(/\{ Suffix Modifier "of the Prism"[^]*?reduced Flask Charges\r?\n/, '')
  .replace(/--------\r?\nCorrupted\s*$/, '')

describe('PoE 2 waystone search', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init()
    useGameReader(POE2_READER)
    usePoe2PriceRows(POE2_PRICE_ROWS)
  })
  afterAll(async () => {
    usePoe2PriceRows(null)
    useGameReader(null)
    Data.useGameData('poe1')
    await Data.init()
  })

  it('searches the name of whatever tier the box says, on every preset', () => {
    for (const preset of open(EIGHT()).presets) {
      expect(query(preset).type).toBe('Waystone (Tier 15)')
      for (let tier = 1; tier <= 16; tier++) {
        preset.filters.mapTier!.value = tier
        expect(query(preset).type).toBe(`Waystone (Tier ${tier})`)
        expect(query(preset).filters.map_filters.filters.map_tier).toEqual({ min: tier, max: tier })
      }
    }
  })

  it('searches any waystone with the tier box off', () => {
    const { active } = open(EIGHT())
    active.filters.mapTier!.disabled = true
    const q = query(active)
    expect(q.type).toBeUndefined()
    expect(q.filters.type_filters.filters.category).toEqual({ option: 'map.waystone' })
    expect(q.filters.map_filters.filters.map_tier).toBeUndefined()
  })

  it('a magic waystone has the box too', () => {
    const { active } = open(fixture('poe2/WaystoneMagic10.txt'))
    expect(active.filters.mapTier).toEqual({ value: 2, disabled: false })
  })

  it('an 8-mod waystone searches 8 mods; one with fewer has the row off', () => {
    const eight = open(EIGHT()).active
    expect(modCount(eight)).toMatchObject({ disabled: false, roll: { min: 8 } })
    expect(query(eight).stats[0].filters).toContainEqual(expect.objectContaining({ id: MOD_COUNT, value: expect.objectContaining({ min: 8 }), disabled: false }))
    const six = open(SIX()).active
    expect(modCount(six)).toMatchObject({ disabled: true, roll: { min: 6 } })
  })

  it('a saved search is named by the tier searched', () => {
    const { item, active: { filters, stats } } = open(EIGHT())
    const name = () => proposeSearchName(item, stats, filters.mapTier)
    expect(name()).toBe('Waystone (Tier 15)')
    filters.mapTier!.value = 16
    expect(name()).toBe('Waystone (Tier 16)')
    filters.mapTier!.disabled = true
    expect(name()).toBe('Waystone')
  })

  it('has no mod count on a copy that does not say which lines are one mod', () => {
    expect(modCount(open(EIGHT().replace(/^\{ .* \}\r?\n/gm, '')).active)).toBeUndefined()
  })

  describe('the header', () => {
    beforeAll(stubPage)
    afterAll(() => { vi.unstubAllGlobals() })

    async function header (text: string) {
      const { item, active } = open(text)
      const filters = reactive(active.filters)
      const FilterName = (await import('@/web/price-check/filters/FilterName.vue')).default
      const stats = reactive(active.stats)
      const { state, unmount } = mountSetup(FilterName, { item, filters, stats })
      return { filters, state, unmount, count: () => modCount({ ...active, stats } as FilterPreset)! }
    }

    it('names the tier searched; "Not corrupted" goes off at Tier 16 and comes back below it', async () => {
      const { filters, state, unmount } = await header(SIX())
      expect([state.label, state.baseName, filters.corrupted!.search]).toEqual(['Waystone (Tier 15)', '', 'not-corrupted'])
      filters.mapTier!.value = 16
      expect([state.label, state.baseName, filters.corrupted!.search]).toEqual(['Waystone (Tier 16)', '', 'any'])
      filters.mapTier!.value = 14
      expect([state.label, filters.corrupted!.search]).toEqual(['Waystone (Tier 14)', 'not-corrupted'])
      filters.mapTier!.disabled = true
      expect([state.label, filters.corrupted!.search]).toEqual(['Waystone', 'not-corrupted'])
      unmount()
    })

    it('leaves what you set yourself: an Any chosen before, and a chip changed at Tier 16', async () => {
      const { filters, unmount } = await header(SIX())
      filters.corrupted!.search = 'any'
      filters.mapTier!.value = 16
      filters.mapTier!.value = 15
      expect(filters.corrupted!.search).toBe('any')
      filters.corrupted!.search = 'not-corrupted'
      filters.mapTier!.value = 16
      filters.corrupted!.search = 'corrupted'
      filters.mapTier!.value = 15
      expect(filters.corrupted!.search).toBe('corrupted')
      unmount()
    })

    it('leaves a corrupted waystone\'s chip alone; its eight mods, which no Tier 16 has, are off there', async () => {
      const { filters, count, unmount } = await header(EIGHT())
      for (const tier of [16, 14]) {
        filters.mapTier!.value = tier
        expect([filters.corrupted!.search, count().disabled]).toEqual(['any', tier === 16])
      }
      unmount()
    })
  })
})
