// "Search only this" (Ctrl+Click a mod row) and a unique's premium search ("Corrupted"...)
// turn every other row off: the item picker's pick too, and with "Search only this" the
// mods added with Add a mod (they stay in the list, unticked).
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import { ref, type Ref } from 'vue'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', widgets: [], woke: { off: [] } }),
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))
vi.mock('@/web/woke/ui', () => ({ openMenu: vi.fn(), copyText: vi.fn(), toast: vi.fn() }))
vi.mock('@/web/woke/price-insight/window-style', () => ({ poeOn: { value: true } }))
vi.mock('@/web/woke/shared/hints', () => ({ retireHint: vi.fn(), MOD_KEYS_HINT: 'x' }))

/* eslint-disable import-x/first */
import type { ParsedItem } from '@/parser'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { POE2_PRICE_ROWS } from '@/web/price-check/filters/poe2/rows'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import type { FilterOrGroup, ItemFilters, StatFilter } from '@/web/price-check/filters/interfaces'
import { provideStatActions } from '@/web/woke/price-insight/stat-actions'
import { applyVariant } from '@/web/woke/price-insight/unique-premiums'
import { addedModFrom, buildAddIndex } from '@/web/woke/price-insight/add-mod-search'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }

function searchedAfterSearchOnly (file: string, rowRef: string) {
  const item = parseItem(fixture(file))
  const out = createPresets(item, OPTS)
  const preset = out.presets.find(p => p.id === out.active)!
  const stats = ref(preset.stats)
  const filters = ref(preset.filters)
  const warn = vi.spyOn(console, 'warn').mockImplementation(() => {})
  const actions = provideStatActions(ref(item) as Ref<ParsedItem>, stats as Ref<FilterOrGroup[]>, () => 10, undefined, filters as Ref<ItemFilters>)
  warn.mockRestore()
  const row = stats.value.find(s => !s.group && (s as StatFilter).statRef === rowRef) as StatFilter
  expect(row, `${rowRef} row`).toBeDefined()
  expect(filters.value.picker?.picks).toHaveLength(1)
  actions.searchOnly(row)
  const sent = createTradeRequest(filters.value as ItemFilters, stats.value as FilterOrGroup[]).query.stats
    .flatMap(g => g.filters).filter(f => !f.disabled).map(f => f.id)
  return { sent, wanted: row.tradeId }
}

function pickerIdsInPremiumSearch (file: string) {
  const out = createPresets(parseItem(fixture(file)), OPTS)
  const { filters, stats } = out.presets.find(p => p.id === out.active)!
  const sent = () => createTradeRequest(filters, stats).query.stats.flatMap(g => g.filters).filter(f => !f.disabled).map(f => f.id)
  expect(sent().length).toBeGreaterThan(0)
  applyVariant({ key: 'corrupted' }, filters, stats)
  return sent()
}

// A real ring with a mod added in the first group and one in a Not group.
function searchedWithAddedMods (file: string, rowRef: string) {
  const item = parseItem(fixture(file))
  const out = createPresets(item, OPTS)
  const preset = out.presets.find(p => p.id === out.active)!
  const stats = ref(preset.stats)
  const filters = ref(preset.filters) as Ref<ItemFilters>
  const added = (refName: string) => addedModFrom(buildAddIndex(Data.STATS_ITERATOR('')).find(e => e.ref.replace(/^\+/, '') === refName && e.ids.explicit)!, 'explicit')
  filters.value.addedGroups = [{ id: 0, type: 'and', min: '', max: '' }, { id: 1, type: 'not', min: '', max: '' }]
  filters.value.addedMods = [
    { ...added('#% increased Rarity of Items found'), min: 10 },
    { ...added('# to Strength'), group: 1 }
  ]
  const warn = vi.spyOn(console, 'warn').mockImplementation(() => {})
  const actions = provideStatActions(ref(item) as Ref<ParsedItem>, stats as Ref<FilterOrGroup[]>, () => 10, undefined, filters)
  warn.mockRestore()
  const row = stats.value.find(s => !s.group && (s as StatFilter).statRef === rowRef) as StatFilter
  expect(row, `${rowRef} row`).toBeDefined()
  const sent = () => createTradeRequest(filters.value, stats.value as FilterOrGroup[]).query.stats
    .flatMap(g => g.filters).filter(f => !f.disabled).map(f => f.id)
  const before = sent()
  actions.searchOnly(row)
  return { before, sent: sent(), wanted: row.tradeId, mods: filters.value.addedMods, again: () => { filters.value.addedMods![0].disabled = false; return sent() } }
}
function expectOnlyTheRow (r: ReturnType<typeof searchedWithAddedMods>) {
  const ids = r.mods.map(m => m.tradeId[0])
  expect(r.before).toEqual(expect.arrayContaining(ids))
  expect(r.sent).toEqual(r.wanted)
  // Still in the list with their numbers; one tick brings one back.
  expect(r.mods.map(m => [m.disabled, m.min])).toEqual([[true, 10], [true, '']])
  expect(r.again()).toEqual(expect.arrayContaining([...r.wanted, ids[0]]))
}

describe('Search only this, on an item with a picker', () => {
  describe('PoE 1', () => {
    beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })
    it('Thread of Hope: only the resistance line is searched, not the ring too', () => {
      const { sent, wanted } = searchedAfterSearchOnly('pickers/poe1/thread-of-hope.txt', '+#% to all Elemental Resistances')
      expect(sent).toEqual(wanted)
    })
    it('a ring with mods added: they stay in the list, unticked', () => {
      expectOnlyTheRow(searchedWithAddedMods('items/rare-ring.txt', '+# total maximum Life'))
    })
    it('Thread of Hope: a premium search asks for any copy, not this ring', () => {
      expect(pickerIdsInPremiumSearch('pickers/poe1/thread-of-hope.txt')).toEqual([])
    })
  })
  describe('PoE 2', () => {
    beforeAll(async () => { Data.useGameData('poe2'); await Data.init('en'); useGameReader(POE2_READER); usePoe2PriceRows(POE2_PRICE_ROWS) })
    afterAll(async () => { usePoe2PriceRows(null); useGameReader(null); Data.useGameData('poe1'); await Data.init('en') })
    it('Controlled Metamorphosis: only the resistance line is searched, not the ring too', () => {
      const { sent, wanted } = searchedAfterSearchOnly('poe2/ControlledMetamorphosisAdvanced.txt', '#% to all Elemental Resistances')
      expect(sent).toEqual(wanted)
    })
    it('a ring with mods added: they stay in the list, unticked', () => {
      expectOnlyTheRow(searchedWithAddedMods('poe2/RareRingResLife.txt', '+# total maximum Life'))
    })
    it('Controlled Metamorphosis: a premium search asks for any copy, not this ring', () => {
      expect(pickerIdsInPremiumSearch('poe2/ControlledMetamorphosisAdvanced.txt')).toEqual([])
    })
  })
})
