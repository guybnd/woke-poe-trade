// PoE 2 1.0's fractured crafted mod: "{ Fractured Crafted Suffix Modifier
// "of Calamity" (Tier: 3) ... }". It reads as the fractured suffix it is, keeps
// its crafted look, and searches as fractured. Copy in testing/fixtures/poe2.
import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { ModifierType } from '@/parser/modifiers'
import { createPresets } from '@/web/price-check/filters/create-presets'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { POE2_PRICE_ROWS } from '@/web/price-check/filters/poe2/rows'
import { poeLook } from '@/web/woke/price-insight/poe-kind'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }
const TEXT = fixture('poe2/FracturedCraftedDagger.txt')

describe('PoE 2 fractured crafted mod', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
    usePoe2PriceRows(POE2_PRICE_ROWS)
  })
  afterAll(() => { useGameReader(null) })

  it('reads as a fractured, crafted suffix with its tier and range', () => {
    const item = parseItem(TEXT)
    expect(item.isFractured).toBe(true)
    const mod = item.newMods.find(m => m.info.name === 'of Calamity')!
    expect(mod).toBeDefined()
    expect(mod.info.type).toBe(ModifierType.Fractured)
    expect(mod.info.origin).toBe('crafted')
    expect(mod.info.generation).toBe('suffix')
    expect(mod.info.tier).toBe(3)
    expect(mod.stats[0].stat.ref).toBe('#% increased Critical Hit Chance')
    expect(mod.stats[0].roll).toMatchObject({ value: 45, min: 37, max: 46 })
  })

  it('leaves the other mods as they were', () => {
    const item = parseItem(TEXT)
    const mods = item.newMods.filter(m => m.info.generation).map(m => [m.info.name, m.info.type, m.info.generation, m.info.tier, m.info.origin])
    expect(mods).toEqual([
      ['Vapourising', ModifierType.Explicit, 'prefix', 1, undefined],
      ['Devastating', ModifierType.Explicit, 'prefix', 1, undefined],
      ['of Calamity', ModifierType.Fractured, 'suffix', 3, 'crafted'],
      ['of Celebration', ModifierType.Explicit, 'suffix', 1, undefined],
      ['of Ferocity', ModifierType.Explicit, 'suffix', 2, undefined]
    ])
    expect(item.newMods.some(m => m.info.type === ModifierType.Implicit)).toBe(true)
  })

  it('searches as fractured, and its label says crafted', () => {
    const out = createPresets(parseItem(TEXT), OPTS)
    const preset = out.presets.find(p => p.id === out.active)!
    const stats = preset.stats as StatFilter[]
    const crit = stats.find(s => s.statRef === '#% increased Critical Hit Chance' && s.sources.some(x => x.modifier.info.name === 'of Calamity'))!
    expect(crit).toBeDefined()
    expect(crit.origin).toBe('crafted')
    expect(poeLook(crit)).toEqual({ kind: 'fractured', label: 'Fractured crafted modifier' })
    const req = JSON.stringify(toPoe2Request(createTradeRequest(preset.filters, stats.map(s => s === crit ? { ...s, disabled: false } : s))))
    expect(req).toMatch(/"fractured\.stat_\d+"/)
  })
})
