// A gem's other versions: poe.ninja rows to a sorted list, and the filters a
// clicked row searches with.
import { beforeAll, describe, expect, it, vi } from 'vitest'
import { loadGameData, parseItem } from '../helpers/game-data'

import type { BaseType } from '@/assets/data'
import type { ItemFilters } from '@/web/price-check/filters/interfaces'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { getDetailsId } from '@/web/price-check/trends/getDetailsId'
import { gemForms, listVersions, parseVariant, versionFilters, type GemVersion } from '@/web/woke/gem-versions/versions'
import { versionRange, versionRows } from '@/web/woke/gem-versions/table'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

const OPTS = { league: 'Mirage', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }

function gem (name: string, level: number, quality: number, corrupted: boolean) {
  return `Item Class: Skill Gems
Rarity: Gem
${name}
--------
Projectile, Spell, Cold, Duration
Level: ${level}${level >= 20 ? ' (Max)' : ''}
Cost: 20 Mana
Cast Time: 0.70 sec
${quality ? `Quality: +${quality}% (augmented)\n` : ''}--------
Requirements:
Level: 70
Int: 155
--------
Fires a projectile.
--------
Experience: 1/1
--------
Place into an item socket of the right colour to gain this skill. Right click to remove from a socket.${corrupted ? '\n--------\nCorrupted' : ''}`
}

// Real poe.ninja rows for this gem on 2026-11-16.
const ROWS = [
  { name: 'Eye of Winter of Transience', variant: '21/23c', chaos: 155 },
  { name: 'Eye of Winter of Transience', variant: '21/20c', chaos: 90 },
  { name: 'Eye of Winter of Transience', variant: '21c', chaos: 30 },
  { name: 'Eye of Winter of Transience', variant: '20/20', chaos: 25 },
  { name: 'Eye of Winter of Transience', variant: '20/20c', chaos: 20 },
  { name: 'Eye of Winter of Transience', variant: '1/20', chaos: 10 },
  { name: 'Eye of Winter of Transience', variant: '1', chaos: 3 }
]

beforeAll(loadGameData)

describe('gem versions', () => {
  it('reads poe.ninja variant text', () => {
    expect(parseVariant('21/23c')).toEqual({ level: 21, quality: 23, corrupted: true })
    expect(parseVariant('1')).toEqual({ level: 1, quality: 0, corrupted: false })
    expect(parseVariant('20c')).toEqual({ level: 20, quality: 0, corrupted: true })
    expect(parseVariant('Something')).toBeNull()
    expect(parseVariant(undefined)).toBeNull()
  })

  it('sorts by level, quality, corrupted and marks the copied gem', () => {
    const item = parseItem(gem('Eye of Winter of Transience', 21, 20, true))
    expect(getDetailsId(item)!.variant).toBe('21/20c')
    const own = { vaal: false, level: item.gemLevel!, quality: item.quality!, corrupted: item.isCorrupted }
    const list = listVersions(ROWS, [{ name: 'Vaal X', variant: '1c', chaos: 1 }], own)
    expect(list.map(v => (v.vaal ? 'V' : '') + v.key)).toEqual(['1', '1/20', '20/20', '20/20c', '21c', '21/20c', '21/23c', 'V1c'])
    expect(list.filter(v => v.own).map(v => v.key)).toEqual(['21/20c'])
    // poe.ninja files a 20/17 gem under 20/20, but 20/20 is still another version to search.
    expect(listVersions(ROWS, [], { vaal: false, level: 20, quality: 17, corrupted: false }).some(v => v.own)).toBe(false)
  })

  it('searches a clicked version by level, quality and corruption', () => {
    const item = parseItem(gem('Eye of Winter of Transience', 21, 20, true))
    const presets = createPresets(item, OPTS)
    const filters = presets.presets.find(p => p.id === presets.active)!.filters
    const forms = gemForms(item)!
    const list = listVersions(ROWS, [], { vaal: false, level: 21, quality: 20, corrupted: true })
    const at = (key: string) => list.find(v => v.key === key)!

    const q2020 = createTradeRequest(versionFilters(filters, at('20/20'), forms, false), []).query
    expect(q2020.filters.misc_filters?.filters).toMatchObject({
      gem_level: { min: 20 }, quality: { min: 20 }, corrupted: { option: 'false' }
    })
    expect(q2020.filters.misc_filters?.filters.gem_imbued).toBeUndefined()

    const q1 = createTradeRequest(versionFilters(filters, at('1'), forms, false), []).query
    expect(q1.filters.misc_filters?.filters.gem_level).toBeUndefined()
    expect(q1.filters.misc_filters?.filters.quality).toBeUndefined()

    const q21 = createTradeRequest(versionFilters(filters, at('21/23c'), forms, false), []).query
    expect(q21.filters.misc_filters?.filters).toMatchObject({
      gem_level: { min: 21 }, quality: { min: 23 }, corrupted: { option: 'true' }, gem_imbued: { option: 'false' }
    })
    // The transfigured gem is still searched as itself.
    expect(q21.type).toEqual(createTradeRequest(filters, []).query.type)
    // The price check's own filters are left alone.
    expect(filters.gemLevel?.value).toBe(21)
  })

  it('switches between the normal and Vaal forms', () => {
    const base = { name: 'Righteous Fire', refName: 'Righteous Fire' } as unknown as BaseType
    const vaal = { name: 'Vaal Righteous Fire', refName: 'Vaal Righteous Fire', gem: { vaal: true } } as unknown as BaseType
    const forms = { base, vaal }
    const v = (vaalRow: boolean): GemVersion => ({ key: '20/20c', vaal: vaalRow, level: 20, quality: 20, corrupted: true, chaos: 60, own: false })
    const plain = { searchExact: { baseType: 'Righteous Fire', baseTypeTrade: 'Righteous Fire' }, trade: { league: 'Mirage' } } as unknown as ItemFilters

    expect(versionFilters(plain, v(true), forms, false).searchExact.sub).toEqual({ baseType: 'Vaal Righteous Fire', baseTypeTrade: 'Vaal Righteous Fire', disabled: false })
    expect(versionFilters(plain, v(false), forms, false).searchExact.sub).toBeUndefined()

    const withSub = { ...plain, searchExact: { ...plain.searchExact, sub: { baseType: 'Vaal Righteous Fire', disabled: false } } }
    expect(versionFilters(withSub, v(false), forms, false).searchExact.sub!.disabled).toBe(true)
    expect(versionFilters(withSub, v(true), forms, false).searchExact.sub!.disabled).toBe(false)

    // An English trade search from another client language uses the English name.
    const fr = { ...vaal, name: 'Feu vertueux de Vaal' } as BaseType
    expect(versionFilters(plain, v(true), { base, vaal: fr }, true).searchExact.sub!.baseTypeTrade).toBe('Vaal Righteous Fire')

    const namedVaal = { ...plain, searchExact: { baseType: 'Vaal Righteous Fire', baseTypeTrade: 'Vaal Righteous Fire' } }
    expect(versionFilters(namedVaal, v(false), forms, false).searchExact).toEqual({ baseType: 'Righteous Fire', baseTypeTrade: 'Righteous Fire' })
    expect(versionFilters(namedVaal, v(true), forms, false).searchExact).toEqual(namedVaal.searchExact)
  })
})

// The folded line's range bar and the table's marks (Guy's pick A, 2026-12-20).
describe('gem versions range and rows', () => {
  const own = { vaal: false, level: 21, quality: 20, corrupted: true }

  it('spans the cheapest to the dearest version, with your gem on a log scale', () => {
    const r = versionRange(listVersions(ROWS, [], own))!
    expect(r.low).toBe(3)
    expect(r.high).toBe(155)
    expect(r.own).toBe(90)
    // 90c between 3c and 155c: log puts it at about 86%, not linear's 57%.
    expect(r.at).toBeCloseTo(Math.log(30) / Math.log(155 / 3), 5)
  })

  it('has no tick when your gem has no price, and a middle tick when every version costs the same', () => {
    const none = versionRange(listVersions(ROWS, [], { vaal: false, level: 2, quality: 0, corrupted: false }))!
    expect(none.own).toBeNull()
    expect(none.at).toBeNull()
    const flat = versionRange(listVersions([{ name: 'X', variant: '1', chaos: 5 }, { name: 'X', variant: '20', chaos: 5 }], [], { vaal: false, level: 1, quality: 0, corrupted: false }))!
    expect(flat.at).toBe(0.5)
    expect(versionRange([])).toBeNull()
  })

  it('marks your row and leaves the other rows their difference', () => {
    const rows = versionRows(listVersions(ROWS, [], own))
    const mine = rows.find(r => r.level === 21 && r.quality === 20)!
    expect(mine.own).toBe(true)
    expect(rows.filter(r => r.own)).toHaveLength(1)
    expect(rows.find(r => r.level === 21 && r.quality === 23)!.delta).toBe(155 - 90)
    expect(rows.find(r => r.level === 1 && r.quality === 0)!.delta).toBe(3 - 90)
  })

  // PoE 2's gems version by level only (no quality, no Vaal form): the same range and rows.
  it('works for a PoE 2 gem priced by level', () => {
    const poe2 = [{ name: 'Lightning Arrow', variant: '1', chaos: 2 }, { name: 'Lightning Arrow', variant: '19', chaos: 40 }, { name: 'Lightning Arrow', variant: '20', chaos: 300 }]
    const list = listVersions(poe2, [], { vaal: false, level: 19, quality: 0, corrupted: false })
    const r = versionRange(list)!
    expect([r.low, r.high, r.own]).toEqual([2, 300, 40])
    expect(r.at! > 0 && r.at! < 1).toBe(true)
    expect(versionRows(list).map(x => x.own)).toEqual([false, true, false])
  })
})
