// A rolled unique priced by name opens unidentified; unticking its
// Unidentified chip swaps in an identified copy with its fixed mods and its
// picker; ticking it goes back (price-insight/rolled-unique-swap.ts). Guy,
// 22 Dec 2026. Both games: PoE 1 Megalomaniac / Watcher's Eye, PoE 2
// Megalomaniac / Mageblood.
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import { readFileSync } from 'node:fs'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', language: 'en', widgets: [], woke: { off: [] } }),
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))

/* eslint-disable import-x/first */
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { createFilters } from '@/web/price-check/filters/create-item-filters'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { virtualUnique } from '@/web/woke/ui/tooltip/item-menu-logic'
import { rolledSwap, swapRolledUnique } from '@/web/woke/price-insight/rolled-unique-swap'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: true }

// The data files as the app fetches them, from public/.
const realFetch = globalThis.fetch
beforeAll(() => {
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => /\/data\/(tips|poe2)\/[^/]+\.json$/.test(url)
    ? new Response(readFileSync(`public/${url.replace(/^\//, '')}`, 'utf8'))
    : realFetch(url, init))
})
afterAll(() => vi.unstubAllGlobals())

const named = (name: string) => virtualUnique(Data.ITEM_BY_REF('UNIQUE', name)![0])
const preset = (item: Parameters<typeof createPresets>[0]) => {
  const { presets, active } = createPresets(item, OPTS)
  return presets.find(p => p.id === active)!
}

for (const game of ['poe1', 'poe2'] as const) {
  describe(`${game}: a rolled unique's Unidentified chip`, () => {
    beforeAll(async () => {
      Data.useGameData(game); await Data.init('en')
      useGameReader(game === 'poe2' ? (await import('@/parser/poe2/steps')).POE2_READER : null)
      usePoe2PriceRows(game === 'poe2' ? (await import('@/web/price-check/filters/poe2/rows')).POE2_PRICE_ROWS : null)
    })

    it('opens unidentified, ticked, searching unidentified copies', () => {
      const item = named('Megalomaniac')
      expect(item.isUnidentified).toBe(true)
      expect(rolledSwap(item)).toBe('identify')
      const f = createFilters(item, { ...OPTS, exact: false })
      expect(f.unidentified).toEqual({ value: true, disabled: false })
    })

    it('unticked: an identified copy with its picker, the chip shown unticked; ticked again: back', async () => {
      const id = (await swapRolledUnique(named('Megalomaniac')))!
      expect(id.isUnidentified).toBe(false)
      expect(id.unidUnticked).toBe(true)
      const p = preset(id)
      expect(p.filters.unidentified).toEqual({ value: true, disabled: true })
      expect(p.filters.picker).toBeTruthy()
      const query = createTradeRequest(p.filters, p.stats).query
      expect(query.filters.misc_filters?.filters.identified).toBeUndefined()
      expect(query.name).toBe('Megalomaniac')
      expect(rolledSwap(id)).toBe('unidentify')
      const back = (await swapRolledUnique(id))!
      expect(back.isUnidentified).toBe(true)
      expect(back.unidUnticked).toBeUndefined()
    })

    it('leaves a real game copy alone', () => {
      expect(rolledSwap({ ...named('Megalomaniac'), rawText: 'Item Class: Jewels\nRarity: Unique' })).toBeNull()
      expect(rolledSwap(virtualUnique(Data.ITEM_BY_REF('UNIQUE', 'Headhunter')![0]))).toBeNull()
    })
  })
}

describe('poe2: Mageblood unticked', () => {
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    usePoe2PriceRows((await import('@/web/price-check/filters/poe2/rows')).POE2_PRICE_ROWS)
  })
  afterAll(() => usePoe2PriceRows(null))

  it('gets its fixed mods as unticked rows and the legacy lookup', async () => {
    const id = (await swapRolledUnique(named('Mageblood')))!
    const p = preset(id)
    expect(p.filters.mageblood).toBeTruthy()
    const stats = p.stats.filter(s => !s.group) as Array<{ text: string, disabled: boolean }>
    expect(stats.some(s => /Flask Recovery/.test(s.text))).toBe(true)
    expect(stats.every(s => s.disabled)).toBe(true)
  })
})
