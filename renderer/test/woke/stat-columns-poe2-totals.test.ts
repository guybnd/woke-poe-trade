// Bug report (2026-12-15): a PoE 2 price check searching total Life showed "–"
// in the Life column on every listing. The column's pseudo rule is written in
// PoE 1's wording ("+# to maximum Life") and PoE 2's mod is "# to maximum Life",
// so no listing line matched. Total Elemental Resistance got no column at all:
// its PoE 2 pseudo ref has no "+" either. Checked on a PoE 1 and a PoE 2 ring.
import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, loadGameData, parseItem } from '../helpers/game-data'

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
import { pickStatColumns, listingStatValue } from '@/web/woke/price-insight/stat-columns'
import type { ListingItem } from '@/web/woke/price-insight/listing-tip'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }

// Every total ticked, as a player searching them would have it.
function columnsFor (text: string) {
  const item = parseItem(text)
  const presets = createPresets(item, OPTS)
  const preset = presets.presets.find(p => p.id === presets.active)!
  for (const f of preset.stats) {
    if (!f.group && f.tradeId[0].startsWith('pseudo.')) (f as StatFilter).disabled = false
  }
  return { item, columns: pickStatColumns(preset.stats) }
}

function valueOf (text: string, label: string, listing: ListingItem) {
  const { item, columns } = columnsFor(text)
  const column = columns.find(c => c.label === label)
  expect(column, `a ${label} column`).toBeDefined()
  return listingStatValue(listing, column!, item.category)
}

// A trade2 listing: its mod lines come as plain strings.
const POE2_LISTING: ListingItem = {
  explicitMods: ['+88 to maximum Life', '+150 to maximum Mana', '+30% to Fire Resistance', '+25% to Cold Resistance', '+20 to Strength']
} as ListingItem

describe('PoE 2: total columns read the listing', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })
  afterAll(async () => {
    Data.useGameData('poe1')
    await Data.init('en')
    useGameReader(null)
  })

  it('total Life is the listing\'s Life, Strength not counted', () => {
    expect(valueOf(fixture('poe2/RareRingResLife.txt'), 'Life', POE2_LISTING)).toBe(88)
  })

  it('total Mana is the listing\'s Mana', () => {
    expect(valueOf(fixture('poe2/RareRingResLife.txt'), 'Mana', POE2_LISTING)).toBe(150)
  })

  it('total Elemental Resistance gets a column and adds the res lines', () => {
    expect(valueOf(fixture('poe2/RareRingResLife.txt'), 'Res', POE2_LISTING)).toBe(55)
  })
})

describe('PoE 1: total columns unchanged', () => {
  beforeAll(loadGameData)

  it('total Life still counts half the Strength', () => {
    const listing = { explicitMods: ['+70 to maximum Life', '+20 to Strength'] } as ListingItem
    expect(valueOf(fixture('items/rare-body-fractured-fire-res.txt'), 'Life', listing)).toBe(80)
  })
})
