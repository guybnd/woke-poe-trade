// The Mageblood lookup (filters/poe2/mageblood.ts, Guy's picks 21 Dec 2026):
// tick legacies, ask for extra copies of them (or of any legacy). Real belts:
// the 422 div Topaz x2 + Bismuth x2 listing (21 Dec) and the plain fixture.
// PoE 1's Mageblood has no legacies and gets no lookup.
import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest'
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
import { LEGACY_REF, magebloodGroups, maxExtra } from '@/web/price-check/filters/poe2/mageblood'
import type { MagebloodFilter, StatFilter } from '@/web/price-check/filters/interfaces'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }
const ID = 'explicit.stat_264262054'
const TOPAZ = 14; const BISMUTH = 3

function check (text: string) {
  const item = parseItem(text)
  const { presets } = createPresets(item, OPTS)
  const preset = presets[0]
  const request = () => toPoe2Request(createTradeRequest(preset.filters, preset.stats))
  return { preset, request }
}

describe('PoE 2: Mageblood lookup', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
    usePoe2PriceRows(POE2_PRICE_ROWS)
  })
  afterAll(async () => {
    usePoe2PriceRows(null)
    useGameReader(null)
    Data.useGameData('poe1')
    await Data.init('en')
  })

  it('opens with the belt\'s legacies ticked and its copies counted', () => {
    const { preset } = check(fixture('poe2/UniqueMagebloodDuplicates.txt'))
    expect(preset.filters.mageblood).toEqual({ picks: [BISMUTH, TOPAZ], extra: 2, copiesOf: 'picks', disabled: false })
    // The lookup takes the legacy rows' place; "per duplicate" stays a row.
    const refs = preset.stats.map(s => (s as StatFilter).statRef)
    expect(refs).not.toContain(LEGACY_REF)
    expect(refs.some(r => /per duplicate/.test(r))).toBe(true)
  })

  it('a belt with no copies opens with 0 extra', () => {
    const { preset } = check(fixture('poe2/UniqueMageblood.txt'))
    expect(preset.filters.mageblood).toEqual({ picks: [3, 5, 6, 8], extra: 0, copiesOf: 'picks', disabled: false })
  })

  it('2 copies of your picks: Topaz x2 + Bismuth x2 is no longer priced as plain Topaz + Bismuth', () => {
    const { request } = check(fixture('poe2/UniqueMagebloodDuplicates.txt'))
    const stats = request().query.stats
    expect(stats[0].filters).toEqual(expect.arrayContaining([
      { id: `${ID}|${BISMUTH}`, disabled: false },
      { id: `${ID}|${TOPAZ}`, disabled: false }
    ]))
    const count = stats.find(g => g.type === 'count')!
    expect(count.value).toEqual({ min: 2 })
    expect(count.filters.map(f => `${f.id.split('|')[1]}>=${f.value!.min}`)).toEqual(['3>=2', '3>=3', '3>=4', '14>=2', '14>=3', '14>=4'])
  })

  it('copies of any legacy: at most 4 - N different legacies', () => {
    const { preset, request } = check(fixture('poe2/UniqueMagebloodDuplicates.txt'))
    preset.filters.mageblood!.copiesOf = 'any'
    preset.filters.mageblood!.extra = 1
    const count = request().query.stats.find(g => g.type === 'count')!
    expect(count.value).toEqual({ max: 3 })
    expect(count.filters).toHaveLength(14)
    expect(count.filters.every(f => f.value == null)).toBe(true)
  })

  it('unticking the lookup leaves the legacies out of the search', () => {
    const { preset, request } = check(fixture('poe2/UniqueMagebloodDuplicates.txt'))
    preset.filters.mageblood!.disabled = true
    const ids = request().query.stats.flatMap(g => g.filters.map(f => f.id))
    expect(ids.some(id => id.startsWith(ID))).toBe(false)
  })

  it("a version chip (Corrupted) searches the version alone, not this belt's legacies", async () => {
    const { applyVariant } = await import('@/web/woke/price-insight/unique-premiums')
    const { preset, request } = check(fixture('poe2/UniqueMagebloodDuplicates.txt'))
    applyVariant({ key: 'corrupted', s: 0 }, preset.filters, preset.stats)
    expect(request().query.stats.flatMap(g => g.filters.map(f => f.id)).some(id => id.startsWith(ID))).toBe(false)
  })

  it('a Mageblood checked by name opens empty', () => {
    const { preset, request } = check(['Item Class: Belts', 'Rarity: Unique', 'Mageblood', 'Utility Belt', '--------', 'Item Level: 82'].join('\n'))
    expect(preset.filters.mageblood).toEqual({ picks: [], extra: 0, copiesOf: 'picks', disabled: false })
    expect(request().query.stats.flatMap(g => g.filters.map(f => f.id)).some(id => id.startsWith(ID))).toBe(false)
  })
})

describe('the copy groups', () => {
  const f = (picks: number[], extra: number, copiesOf: 'picks' | 'any' = 'picks'): MagebloodFilter => ({ picks, extra, copiesOf, disabled: false })

  it('extra copies fit in what the ticks leave of 4', () => {
    expect(maxExtra(f([8, 5, 14], 0))).toBe(1)
    expect(maxExtra(f([8, 5], 0))).toBe(2)
    expect(maxExtra(f([], 0))).toBe(3)
    // 3 picks can't have 2 copies: it asks for 1.
    expect(magebloodGroups(f([8, 5, 14], 2)).groups[0].value).toEqual({ min: 1 })
  })

  it('no ticks: copies of any legacy', () => {
    const { and, groups } = magebloodGroups(f([], 2))
    expect(and).toEqual([])
    expect(groups[0].value).toEqual({ max: 2 })
  })
})

describe('PoE 1', () => {
  it('Mageblood (the flask belt) gets no lookup', () => {
    const item = parseItem(fixture('items/unique-mageblood-4-flasks.txt'))
    const { presets } = createPresets(item, OPTS)
    expect(presets.every(p => p.filters.mageblood == null)).toBe(true)
  })
})

describe("PoE 2's Ctrl+Space", () => {
  it('"legacy of topaz" or "mageblood lookup" offers the lookup, which opens a Mageblood by name', async () => {
    const { magebloodLookup } = await import('@/web/woke/search/poe2/mageblood')
    const ctx = { price: () => 100 } as unknown as Parameters<typeof magebloodLookup>[1]
    for (const q of ['legacy of topaz', 'mageblood lookup', "mage's legacy"]) {
      const cards = magebloodLookup(q, ctx)
      expect(cards.map(c => c.id), q).toEqual(['mageblood-lookup'])
      expect(cards[0].actions[0]).toMatchObject({ checkItem: { name: 'Mageblood', namespace: 'UNIQUE' } })
    }
    expect(magebloodLookup('tabula rasa', ctx)).toEqual([])
  })
})

describe('review fixes', () => {
  it('Ctrl+Space: a gem word alone ("gold", "ruby") is an item search, not the lookup', async () => {
    const { magebloodLookup } = await import('@/web/woke/search/poe2/mageblood')
    const ctx = { price: () => 100 } as unknown as Parameters<typeof magebloodLookup>[1]
    for (const q of ['gold', 'ruby', 'sapphire', 'blood', 'search']) expect(magebloodLookup(q, ctx), q).toEqual([])
  })
})
