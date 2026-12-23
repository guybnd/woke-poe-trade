// A white Blighted or Blight-ravaged Map whose copy names no area gave the
// "error while parsing" box instead of a price check (PoE 1 only: PoE 2 has no
// blighted maps).
import { beforeAll, describe, expect, it, vi } from 'vitest'
import { loadGameData } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', language: 'en' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { parseClipboard } from '@/parser'
import { createFilters } from '@/web/price-check/filters/create-item-filters'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
/* eslint-enable import-x/first */

beforeAll(loadGameData)

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: true }

function query (name: string, area?: string) {
  const copy = ['Item Class: Maps', 'Rarity: Normal', `${name} (Tier 16)`, '--------', ...(area ? [`Map Area: ${area}`, '--------'] : []),
    'Item Level: 83', '--------', 'Travel to this Map by using it in a personal Map Device. Maps can only be used once.'].join('\n')
  const { presets, active } = createPresets(parseClipboard(copy)._unsafeUnwrap(), OPTS)
  const preset = presets.find(p => p.id === active)!
  return createTradeRequest(preset.filters, preset.stats).query
}

describe('blighted maps', () => {
  it.each([
    ['Blighted Map', 'map_blighted', 'blighted'],
    ['Blight-ravaged Map', 'map_uberblighted', 'uberblighted']
  ] as const)('%s: searched by kind and tier without an area, and by area with one', (name, flag, disc) => {
    const any = query(name)
    expect(any.type).toEqual({ option: 'Map', discriminator: 'map' })
    expect(any.filters.map_filters!.filters).toMatchObject({ [flag]: { option: 'true' }, map_tier: { min: 16, max: 16 } })

    const strand = query(name, 'Strand')
    expect(strand.type).toEqual({ option: '10021', discriminator: disc })
    expect(strand.filters.map_filters!.filters).toMatchObject({ [flag]: { option: 'true' }, map_tier: { min: 16, max: 16 } })
  })
})

describe('a Scrying Orb', () => {
  it('is searched without its map when the copy names none, and by map with one', () => {
    const orb = (area?: string) => createFilters(parseClipboard(['Item Class: Stackable Currency', 'Rarity: Currency', 'Scrying Orb', '--------', ...(area ? [`Map Area: ${area}`, '--------'] : []),
      'Right click this item to use it.'].join('\n'))._unsafeUnwrap(), { ...OPTS, exact: false }).searchExact
    expect(orb()).toMatchObject({ baseType: 'Scrying Orb' })
    expect(orb()!.sub).toBeUndefined()
    expect(orb('Strand')!.sub).toMatchObject({ baseType: 'Strand' })
  })
})
