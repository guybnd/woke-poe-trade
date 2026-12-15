// PoE 1 side of the PoE 2 skill level / item level change: uniques still get no
// item level chip, rows carry no PoE 2 fold, and property rows fold as "Item".
import { describe, it, expect, beforeAll, vi } from 'vitest'
import { fixture, parseItem, loadGameData } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { createPresets } from '@/web/price-check/filters/create-presets'
import { FilterTag, type StatFilter } from '@/web/price-check/filters/interfaces'
import { foldOf } from '@/web/price-check/filters/folds'
import { listingTipItem } from '@/web/woke/price-insight/listing-tip'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }

function presetOf (file: string) {
  const out = createPresets(parseItem(fixture(`items/${file}`)), OPTS)
  return out.presets.find(p => p.id === out.active)!
}

describe('PoE 1: unchanged by the PoE 2 skill rows', () => {
  beforeAll(loadGameData)

  it('a unique still gets no item level chip', () => {
    expect(presetOf('unique-dawnbreaker.txt').filters.itemLevel).toBeUndefined()
  })

  it('rows get no PoE 2 fold; property rows fold as Item, the rest as Mods', () => {
    const stats = presetOf('rare-body-armour-ar-ev.txt').stats as StatFilter[]
    expect(stats.some(s => !s.group && s.fold)).toBe(false)
    for (const s of stats) {
      expect(foldOf(s)).toBe(!s.group && s.tag === FilterTag.Property ? 'item' : 'mods')
    }
    expect(stats.some(s => foldOf(s) === 'mods')).toBe(true)
  })

  it('a PoE 1 listing has no granted skills in its tooltip', () => {
    const tip = listingTipItem({ name: 'Kaom\'s Heart', typeLine: 'Glorious Plate', frameType: 3, ilvl: 80, explicitMods: ['+500 to maximum Life'] })!
    expect(tip.grantedSkills).toBeUndefined()
  })
})
