// "Add a mod" before anything is typed (price-insight/add-mod-suggest.ts), and a
// PoE 2 tablet's Uses box (filters/uses-box.ts), on each game's real data.
import fs from 'fs'
import path from 'path'
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { ItemCategory, type ParsedItem } from '@/parser'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { POE2_PRICE_ROWS } from '@/web/price-check/filters/poe2/rows'
import { setWantedMods } from '@/web/price-check/filters/wanted-mods'
import { usesRow, isHeaderBoxRow } from '@/web/price-check/filters/uses-box'
import type { ItemFilters, StatFilter } from '@/web/price-check/filters/interfaces'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { buildAddIndex, searchAddIndex, statKey, type AddEntry } from '@/web/woke/price-insight/add-mod-search'
import { JEWEL_WANTED, SUGGEST_LIMIT, buildStats, popularStats, rollsOf, suggestAdds } from '@/web/woke/price-insight/add-mod-suggest'
import type { PobItem } from '@/web/woke/pob-builds/widget'
/* eslint-enable import-x/first */

const read = (f: string) => JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data', f), 'utf8'))
const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }
const FILES = { poe1: 'craft-mods.json', poe2: 'poe2/mod-tiers.json' }
const pobItem = (rarity: PobItem['rarity'], base: string, mods: string[]): PobItem => ({ rarity, name: 'Test Item', base, sockets: '', implicits: [], mods })
const load = (game: 'poe1' | 'poe2') => async () => {
  Data.useGameData(game)
  await Data.init('en')
  useGameReader(game === 'poe2' ? POE2_READER : null)
  usePoe2PriceRows(game === 'poe2' ? POE2_PRICE_ROWS : null)
  setWantedMods(read('wanted-mods.json'))
}
afterAll(async () => { setWantedMods(null); await load('poe1')() })

describe.each(['poe1', 'poe2'] as const)('%s', (game) => {
  let index: AddEntry[]
  beforeAll(async () => { await load(game)(); index = buildAddIndex(Data.STATS_ITERATOR('')) })
  const rolls = (kind: string) => rollsOf(game, kind, read(FILES[game]))
  const names = (list: ReturnType<typeof suggestAdds>) => list.map(s => statKey(s.entry.ref))
  const ring = { category: ItemCategory.Ring } as ParsedItem

  it('the build\'s stats come first, its ring\'s before its boots\'; a unique\'s don\'t count', () => {
    const build = buildStats([
      { slot: 'Boots', item: pobItem('RARE', game === 'poe2' ? 'Wrapped Sandals' : 'Wool Shoes', ['+30 to Dexterity', '30% increased Movement Speed']) },
      { slot: 'Ring 1', item: pobItem('RARE', 'Gold Ring', ['+60 to maximum Life', '+30% to Cold Resistance']) },
      { slot: 'Belt', item: pobItem('UNIQUE', 'Leather Belt', ['+30 to Strength']) }
    ], ItemCategory.Ring)
    expect(build.slice(0, 2).map(statKey).sort()).toEqual(['# to maximum life', '#% to cold resistance'])
    expect(build.map(statKey)).toContain('#% increased movement speed')
    expect(build.map(statKey)).not.toContain('# to strength')
    const list = suggestAdds(index, { rolls: rolls('Rings'), build, popular: popularStats(ring), have: [], picked: [] })
    expect(list.filter(s => s.from === 'build').every(s => s.build)).toBe(true)
    expect(names(list).slice(0, 2).sort()).toEqual(['# to maximum life', '#% to cold resistance'])
    expect(list[2].from).toBe('build')
    // A ring can't roll it.
    expect(names(list)).not.toContain('#% increased movement speed')
    expect(list.at(-1)!.from).toBe('popular')
    expect(list).toHaveLength(SUGGEST_LIMIT)
  })
  it('typing keeps the build\'s stats first among equals', () => {
    const cold = index.find(e => statKey(e.ref) === '#% to cold resistance' && e.ids.explicit)!
    const mine = searchAddIndex(index, 'resistance', 'explicit', 8, undefined, undefined, undefined, new Set([cold.ref]))
    expect(mine[0]).toMatchObject({ entry: { ref: cold.ref }, build: true })
  })
  it('no build: the ones that sell, without those on the item', () => {
    const all = suggestAdds(index, { rolls: rolls('Rings'), build: [], popular: popularStats(ring), have: [], picked: [] })
    expect(all.length).toBeGreaterThan(4)
    expect(new Set(all.map(s => s.from))).toEqual(new Set(['popular']))
    const have = [all[0].entry.ref]
    expect(names(suggestAdds(index, { rolls: rolls('Rings'), build: [], popular: popularStats(ring), have, picked: [] }))).not.toContain(statKey(have[0]))
  })
  it('no build, with picks: ones like them first', () => {
    const list = suggestAdds(index, { rolls: rolls('Rings'), build: [], popular: popularStats(ring), have: ['#% to Fire Resistance'], picked: ['#% to Fire Resistance'] })
    expect(list[0].from).toBe('like')
    expect(names(list)[0]).toMatch(/resistance/)
    expect(list.some(s => s.from === 'popular')).toBe(true)
    expect(names(list)).not.toContain('#% to fire resistance')
  })
  it('a total on the item counts its parts: they aren\'t offered', () => {
    const list = names(suggestAdds(index, { rolls: rolls('Rings'), build: ['+# to maximum Life', '#% to Cold Resistance'], popular: popularStats(ring), have: ['+# total maximum Life', '+#% total Elemental Resistance'], picked: [] }))
    expect(list.length).toBeGreaterThan(1)
    expect(list.filter(n => /^# to maximum life|(fire|cold|lightning|elemental) resistance/.test(n))).toEqual([])
  })
  it('every jewel stat listed rolls on a jewel of this game', () => {
    const kinds = Object.keys(read(FILES[game]).classes).filter(k => /jewel|ruby|emerald|sapphire/i.test(k) && !/Time/.test(k))
    const any = new Set(kinds.flatMap(k => [...rolls(k)]))
    expect(JEWEL_WANTED[game].filter(s => !any.has(statKey(s)))).toEqual([])
  })
})

describe('a tablet\'s uses', () => {
  const stats = (f: string) => {
    const { presets } = createPresets(parseItem(fixture(`poe2/${f}`)), OPTS)
    return presets.map(p => ({ filters: p.filters as ItemFilters, stats: p.stats as StatFilter[] }))
  }
  describe('PoE 2', () => {
    beforeAll(load('poe2'))
    it.each(['TabletNormal.txt', 'TabletMagic.txt', 'TabletRareRemnant.txt'])('%s: searched from the start, at its own uses', (f) => {
      for (const p of stats(f)) {
        const row = usesRow(p.stats)!
        expect(row.disabled).toBe(false)
        expect(row.roll!.min).toBe(row.roll!.value)
        expect(p.stats.filter(isHeaderBoxRow)).toEqual([row])
        const ids = row.tradeId
        const q = JSON.parse(JSON.stringify(createTradeRequest(p.filters, p.stats))).query
        expect(q.stats.flatMap((g: { filters: Array<{ id: string, value: { min: number } }> }) => g.filters).filter((s: { id: string }) => ids.includes(s.id))[0].value.min).toBe(row.roll!.value)
      }
    })
    it('a ring has no such box', () => {
      for (const p of stats('RareRingResLife.txt')) expect(usesRow(p.stats)).toBeUndefined()
    })
  })
  describe('PoE 1', () => {
    beforeAll(load('poe1'))
    it('nothing has it', () => {
      const { presets } = createPresets(parseItem(fixture('items/rare-ring.txt')), OPTS)
      for (const p of presets) expect(usesRow(p.stats)).toBeUndefined()
    })
  })
})
