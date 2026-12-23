// Prefix and suffix mistakes in the price check's side rows (affix audit, Dec 21):
// - a property row (Armour: #, Attacks per Second) isn't a prefix or suffix, even
//   when explicit mods add to it;
// - PoE 1's crafted mod counts as an open slot;
// - a corrupted item's heading never reads 3/2.
import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../helpers/game-data'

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
import { type StatFilter } from '@/web/price-check/filters/interfaces'
import { sideOf } from '@/web/price-check/filters/affix-sides'
import { affixSlots } from '@/web/price-check/filters/create-stat-filters'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }

function load (text: string) {
  const item = parseItem(text)
  const out = createPresets(item, OPTS)
  const active = out.presets.find(p => p.id === out.active)!
  const rows = active.stats.filter((f): f is StatFilter => !f.group)
  const row = (text: string) => {
    const r = rows.find(r => r.text.trim() === text)
    if (!r) throw new Error(`no row "${text}" in ${rows.map(r => r.text).join(' | ')}`)
    return r
  }
  return { item, row }
}

describe('PoE 1: side rows', () => {
  beforeAll(async () => {
    Data.useGameData('poe1')
    await Data.init('en')
  })

  it('a property row isn\'t a prefix, though explicit mods add to it', () => {
    const { row } = load(fixture('items/rare-body-armour-es.txt'))
    const es = row('Energy Shield: #')
    expect(es.sources.some(s => s.modifier.info.generation === 'prefix')).toBe(true)
    expect(sideOf(es)).toBeNull()
    expect(sideOf(row('+# total maximum Life'))).toBe('prefix')
  })

  it('a total of two suffixes is a suffix row', () => {
    const { row } = load(fixture('items/rare-body-armour-es.txt'))
    expect(sideOf(row('+#% total Elemental Resistance'))).toBe('suffix')
  })

  it('a crafted prefix counts as an open one', () => {
    const text = fixture('items/rare-ring.txt').replace('{ Prefix Modifier "Rotund" (Tier: 3) — Life }', '{ Master Crafted Prefix Modifier "Upgraded" (Rank: 1) — Life }')
    const { item, row } = load(text)
    expect(row('+# total maximum Life').sources[0].modifier.info.type).toBe('crafted')
    expect(affixSlots(item)!.prefix).toEqual({ used: 2, max: 3, open: 2 })
  })
})

describe('PoE 2: side rows', () => {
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

  it('Armour, Attacks per Second and Critical Hit Chance aren\'t prefixes or suffixes', () => {
    const armour = load(fixture('poe2/ArmourHighValueRareItem.txt'))
    expect(sideOf(armour.row('Armour: #'))).toBeNull()
    const crossbow = load(fixture('poe2/BowThreeAugments.txt'))
    expect(sideOf(crossbow.row('Attacks per Second: #'))).toBeNull()
    expect(sideOf(crossbow.row('Critical Hit Chance: #%'))).toBeNull()
    expect(sideOf(crossbow.row('#% increased Attack Speed'))).toBe('suffix')
  })

  it('a total of three resistance suffixes is a suffix row; life is a prefix', () => {
    const { row } = load(fixture('poe2/RareRingResLife.txt'))
    expect(row('#% total Elemental Resistance').sources).toHaveLength(3)
    expect(sideOf(row('#% total Elemental Resistance'))).toBe('suffix')
    expect(sideOf(row('+# total maximum Life'))).toBe('prefix')
  })

  it('a corrupted tablet with three prefixes reads 3/3', () => {
    const { item } = load(fixture('poe2/TabletCorruptedFiveMods.txt'))
    expect(affixSlots(item)).toEqual({ prefix: { used: 3, max: 3, open: 0 }, suffix: { used: 2, max: 2, open: 0 } })
  })
})
