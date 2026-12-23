// PoE 2 listings name their properties "[Critical|Critical Hit] Chance", "[Block] chance"
// and "[Pack|Pack Size]", not as PoE 1 does: the Crit, Block and Pack columns read "–" on
// every row, and ticking one after a search hid every loaded listing. The listings are
// real ones from trade2 (2026-12-23), trimmed.
import fs from 'fs'
import path from 'path'
import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { FIXTURES, fixture, parseItem } from '../../helpers/game-data'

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
import { compareToSearched } from '@/web/woke/price-insight/local-filter'
import { formatStatValue, pickStatColumns, listingStatValue } from '@/web/woke/price-insight/stat-columns'
import type { ListingItem } from '@/web/woke/price-insight/listing-tip'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }
const presetOf = (name: string) => {
  const item = parseItem(fixture(name))
  const all = createPresets(item, OPTS)
  return { item, preset: all.presets.find(p => p.id === all.active)! }
}
const LISTINGS = JSON.parse(fs.readFileSync(path.join(FIXTURES, 'poe2-trade2/listings-properties.json'), 'utf8')) as Array<ListingItem & { typeLine: string }>
const listing = (typeLine: string) => LISTINGS.find(l => l.typeLine.startsWith(typeLine))!

describe('PoE 2 property columns on real listings', () => {
  beforeAll(async () => { Data.useGameData('poe2'); await Data.init('en'); useGameReader(POE2_READER) })
  afterAll(async () => { Data.useGameData('poe1'); await Data.init('en'); useGameReader(null) })

  // Every property row a listing in the fixture can answer.
  for (const [file, id, from, value] of [
    ['poe2/RareSpear.txt', 'item.crit', 'Ironwood Shortbow', 5],
    ['poe2/RareSpear.txt', 'item.aps', 'Ironwood Shortbow', 1.25],
    ['poe2/BowThreeAugments.txt', 'item.total_dps', 'Ironwood Shortbow', 87.5],
    ['poe2/BowThreeAugments.txt', 'item.physical_dps', 'Ironwood Shortbow', 87.5],
    ['poe2/RareGoldenTarge.txt', 'item.block', 'Steadfast Stratified Targe', 29],
    ['poe2/RareGoldenTarge.txt', 'item.armour', 'Steadfast Stratified Targe', 96],
    ['poe2/RareGoldenTarge.txt', 'item.evasion_rating', 'Steadfast Stratified Targe', 86],
    ['poe2/RareMap.txt', 'item.map_pack_size', 'Waystone', 7],
    ['poe2/RareWaystoneT15Corrupted.txt', 'item.map_item_rarity', 'Waystone', 39]
  ] as const) {
    it(`${id} reads the listing's number`, () => {
      const { item, preset } = presetOf(file)
      const row = preset.stats.find(f => !f.group && f.tradeId[0] === id) as StatFilter
      expect(row, `${id} row`).toBeDefined()
      const col = pickStatColumns([{ ...row, disabled: false }])[0]
      expect(listingStatValue(listing(from), col, item.category)).toBe(value)
    })
  }

  for (const [file, id, from] of [
    ['poe2/RareSpear.txt', 'item.crit', 'Ironwood Shortbow'],
    ['poe2/RareGoldenTarge.txt', 'item.block', 'Steadfast Stratified Targe']
  ] as const) {
    it(`${id} ticked after a search: a listing that fits stays, one that doesn't goes`, () => {
      const { item, preset } = presetOf(file)
      const sent = JSON.stringify(createTradeRequest(preset.filters, preset.stats))
      const old = preset.stats.map(f => f.group ? f : { ...f, roll: f.roll && { ...f.roll } })
      const row = preset.stats.find(f => !f.group && f.tradeId[0] === id) as StatFilter
      row.disabled = false
      const fits = (min: number) => {
        row.roll!.min = min
        const state = compareToSearched(sent, old, preset.filters, preset.stats)
        if (state.kind !== 'narrowed') throw new Error(state.kind)
        return state.fits(listing(from), item.category)
      }
      expect(fits(4)).toBe(true)
      expect(fits(60)).toBe(false)
    })
  }

  it('a waystone shows the Pack column on a default search', () => {
    const { preset } = presetOf('poe2/RareMap.txt')
    expect(pickStatColumns(preset.stats).find(c => c.label === 'Pack')?.yours).toBe(34)
  })

  // Guy's pick, 23 Dec 2026: a column for each waystone number that is ticked.
  const row = (name: string, preset: ReturnType<typeof presetOf>['preset'], item: ReturnType<typeof presetOf>['item']) => {
    const l = LISTINGS.find(x => x.name === name)!
    return pickStatColumns(preset.stats).map(c => `${c.label} ${formatStatValue(listingStatValue(l, c, item.category), c)}`)
  }
  it('a waystone shows Rarity, Pack and Drop Chance by default', () => {
    const { item, preset } = presetOf('poe2/RareWaystoneT15Corrupted.txt')
    expect(pickStatColumns(preset.stats).map(c => [c.label, c.yours])).toEqual([['Rarity', 56], ['Pack', 15], ['Drop', 125]])
    expect(row('Secluded Choice', preset, item)).toEqual(['Rarity 27', 'Pack 17', 'Drop 95'])
  })
  it('Monster Rarity, Monster Effectiveness and Revives get theirs when ticked', () => {
    const { item, preset } = presetOf('poe2/RareWaystoneT15Corrupted.txt')
    for (const f of preset.stats) if (!f.group && f.tradeId[0].startsWith('item.map_')) f.disabled = false
    expect(row('Secluded Choice', preset, item)).toEqual(['Rarity 27', 'Pack 17', 'Drop 95', 'Rares 19', 'Effect 16'])
    // A listing without Monster Rarity: the usual empty mark.
    expect(row('Mystic Control', preset, item)).toEqual(['Rarity 39', 'Pack 7', 'Drop 85', 'Rares –', 'Effect 26'])
    // This copy has Revives, and the older "Rare Monsters" wording.
    const old = presetOf('poe2/RareMap.txt')
    for (const f of old.preset.stats) if (!f.group && f.tradeId[0].startsWith('item.map_')) f.disabled = false
    expect(pickStatColumns(old.preset.stats).find(c => c.label === 'Revive')?.yours).toBe(2)
    expect(row('Secluded Choice', old.preset, old.item)).toEqual(expect.arrayContaining(['Drop 95', 'Rares 19', 'Revive 0']))
  })
})

describe('a PoE 1 map keeps its own columns', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })
  it('shows its numbers, none of the waystone ones', () => {
    const { preset } = presetOf('items/map-nightmare-330.txt')
    for (const f of preset.stats) if (!f.group && f.tradeId[0].startsWith('item.map_')) f.disabled = false
    const labels = pickStatColumns(preset.stats).map(c => c.label)
    expect(labels).toEqual(expect.arrayContaining(['Rarity', 'Pack', 'Atlas']))
    for (const l of ['Drop', 'Rares', 'Effect', 'Revive']) expect(labels).not.toContain(l)
  })
})
