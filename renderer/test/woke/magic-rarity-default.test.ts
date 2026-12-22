// A magic item's price check searches magic items: rares with the same two
// mods ask far more, and magic bases sell for crafting (PoE 2 above all).
import { describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { createFilters } from '@/web/price-check/filters/create-item-filters'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { initUiModFilters } from '@/web/price-check/filters/create-stat-filters'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
import { rarityStep } from '@/web/price-check/filters/rarity-chip'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }

function rarityOf (path: string, exact = false) {
  const item = parseItem(fixture(path))
  const filters = createFilters(item, { ...OPTS, exact })
  const req = createTradeRequest(filters, initUiModFilters(item, { searchStatRange: 10 }))
  return { filters, req, option: req.query.filters.type_filters?.filters.rarity?.option }
}

// What the price check opens on (the active preset), and the Base item preset.
function opened (text: string) {
  const { presets, active } = createPresets(parseItem(text), OPTS)
  const option = (id: string) => {
    const p = presets.find(p => p.id === id)
    return p && createTradeRequest(p.filters, p.stats).query.filters.type_filters?.filters.rarity?.option
  }
  return { active: option(active), base: option('filters.preset_base_item') }
}

const FRACTURED_CIRCLET = `Item Class: Helmets
Rarity: Magic
Unassailable Lich's Circlet of Ephij
--------
Energy Shield: 248 (augmented)
--------
Requirements:
Level: 84
Int: 224
--------
Item Level: 85
--------
{ Fractured Prefix Modifier "Unassailable" (Tier: 1) — Defences, Energy Shield }
97(92-100)% increased Energy Shield
{ Suffix Modifier "of Ephij" (Tier: 1) — Elemental, Lightning, Resistance }
+48(46-48)% to Lightning Resistance
--------
Fractured Item`

describe('Magic items search magic (PoE 1)', () => {
  it('a magic ring opens on Magic; its Base item search stays Any', async () => {
    Data.useGameData('poe1')
    await Data.init('en')
    const { filters, option } = rarityOf('items/magic-ring.txt')
    expect(rarityStep(filters.rarity!)).toBe('magic')
    expect(option).toBe('magic')
    expect(opened(fixture('items/magic-ring.txt'))).toEqual({ active: 'magic', base: 'nonunique' })
    expect(rarityOf('items/magic-ring.txt', true).option).toBe('nonunique')
  })

  it('a fractured magic base searches any rarity with its fractured mod', () => {
    expect(opened(FRACTURED_CIRCLET).active).toBe('nonunique')
  })

  it('rares stay Any; a magic flask opens on Any (it prices on the exact path)', () => {
    expect(rarityOf('items/rare-ring.txt').option).toBe('nonunique')
    expect(opened(fixture('items/magic-flask.txt')).active).toBe('nonunique')
  })
})

describe('Magic items search magic (PoE 2)', () => {
  it('the magic ring from Guy defaults to Magic and reaches trade2', async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    const { filters, req, option } = rarityOf('poe2/MagicRingLifeCast.txt')
    expect(rarityStep(filters.rarity!)).toBe('magic')
    expect(option).toBe('magic')
    const p2 = toPoe2Request(req) as unknown as { query: { filters: Record<string, { filters: Record<string, unknown> }> } }
    expect(p2.query.filters.type_filters.filters.rarity).toEqual({ option: 'magic' })
  })

  it('a magic two-hand mace too; a rare ring stays Any', () => {
    expect(rarityOf('poe2/MagicItem.txt').option).toBe('magic')
    expect(opened(fixture('poe2/MagicItem.txt')).active).toBe('magic')
    expect(rarityOf('poe2/RareRingResLife.txt').option).toBe('nonunique')
  })

  it('base searches keep Any: overquality and unidentified magic gear', () => {
    const overquality = fixture('poe2/MagicItem.txt').replace('Physical Damage:', 'Quality: +28% (augmented)\nPhysical Damage:')
    expect(parseItem(overquality).quality).toBe(28)
    expect(opened(overquality).active).toBe('nonunique')
    expect(opened(fixture('poe2/UnidentifiedTier.txt')).active).toBe('nonunique')
  })
})
