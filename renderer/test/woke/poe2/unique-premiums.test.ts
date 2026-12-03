// Unique premiums (WOKEPOET-901), PoE 2: poe.ninja's PoE 2 unique rows are one
// per unique and base, uncorrupted, no sockets, so Corrupted and Sockets come
// from your own searches only. A real PoE 2 copy (testing/fixtures/poe2) and
// poe.ninja's PoE 2 reply shape (Runes of Aldur, 2026-12-03).
import { beforeAll, describe, expect, it, vi } from 'vitest'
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
import { createPresets } from '@/web/price-check/filters/create-presets'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { POE2_PRICE_ROWS } from '@/web/price-check/filters/poe2/rows'
import { getDetailsId } from '@/web/price-check/trends/getDetailsId'
import { itemRows } from '@/web/background/poe2/ninja'
import { applyVariant, canSearchVariant, classifySearch, premiumsFor, premiumText, restoreVariant, snapshotVariant, unlinkedVariant, type OwnRead } from '@/web/woke/price-insight/unique-premiums'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
/* eslint-enable import-x/first */

const OPTS = { league: 'Runes of Aldur', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }
const NOW = Date.UTC(2026, 11, 3, 12)
const HOUR = 60 * 60 * 1000

// poe.ninja's PoE 2 UniqueArmours lines for the mask (divines, 1 div = 7.03 c).
const REPLY = {
  core: { rates: { exalted: 484.9, chaos: 7.03 }, primary: 'divine' },
  lines: [
    { name: 'Mask of the Sanguimancer', baseType: 'Runemastered Face Mask', primaryValue: 0.03031, listingCount: 64 },
    { name: 'Mask of the Sanguimancer', baseType: 'Face Mask', primaryValue: 0.00137, listingCount: 4489 }
  ]
}

describe('unique premiums, PoE 2', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
    usePoe2PriceRows(POE2_PRICE_ROWS)
  })

  function mask () {
    const item = parseItem(fixture('poe2/UniqueKeystone.txt'))
    const out = createPresets(item, OPTS)
    const preset = out.presets.find(p => p.id === out.active)!
    return { item, filters: preset.filters, stats: preset.stats as StatFilter[] }
  }

  it('a search by name tells plain, Corrupted, or a socket count; a ticked mod tells nothing', () => {
    const { item, filters, stats } = mask()
    expect(item.runeSockets).toBe(1)
    expect(filters.corrupted?.search).toBe('not-corrupted')
    const sockets = stats.find(s => s.tradeId[0] === 'item.rune_sockets')!
    expect(sockets.disabled).toBe(true)
    // Unticked mods only: the plain unique.
    const off = stats.map(s => ({ ...s, disabled: true }))
    expect(classifySearch(filters, off, 'poe2')).toEqual({ tag: 'plain' })
    expect(classifySearch({ ...filters, corrupted: { search: 'corrupted' } }, off, 'poe2')).toEqual({ tag: 'corrupted' })
    const twoSockets = off.map(s => s.tradeId[0] === 'item.rune_sockets' ? { ...s, disabled: false, roll: { ...s.roll!, min: 2 } } : s)
    expect(classifySearch(filters, twoSockets, 'poe2')).toEqual({ tag: 'sockets', s: 2 })
    const mod = off.map((s, i) => i === off.length - 1 ? { ...s, disabled: false } : s)
    expect(mod.at(-1)!.tradeId[0]).not.toBe('item.rune_sockets')
    expect(classifySearch(filters, mod, 'poe2')).toBeNull()
    // PoE 1's links aren't a PoE 2 version: a search with them tells nothing.
    expect(classifySearch({ ...filters, linkedSockets: { value: 6, disabled: false } }, off, 'poe2')).toBeNull()
  })

  it('Corrupted and Sockets from your searches against poe.ninja\'s plain row; never 6L, 5L, Foil or Foulborn', () => {
    const { item } = mask()
    const id = getDetailsId(item)!
    expect(id.variant).toBe('Face Mask')
    const rows = itemRows('UniqueArmour', REPLY)!
    const plain = rows.find(r => r.name === id.name && r.variant === unlinkedVariant(id.variant))!
    expect(plain.chaos).toBeCloseTo(0.00963, 4)
    const reads: OwnRead[] = [
      { g: 'poe2', league: 'Runes of Aldur', name: 'Mask of the Sanguimancer', tag: 'corrupted', fair: 0.02, n: 30, ts: NOW - HOUR },
      { g: 'poe2', league: 'Runes of Aldur', name: 'Mask of the Sanguimancer', tag: 'sockets', s: 2, fair: 0.05, n: 12, ts: NOW - HOUR },
      // A PoE 1-only version never shows here.
      { g: 'poe2', league: 'Runes of Aldur', name: 'Mask of the Sanguimancer', tag: 'foil', fair: 1, n: 3, ts: NOW - HOUR }
    ]
    const list = premiumsFor({
      game: 'poe2',
      plain,
      l6: { name: id.name, variant: 'Face Mask, 6L', chaos: 1 },
      l5: null,
      foulborn: [{ name: `Foulborn ${id.name}`, variant: 'Face Mask', chaos: 1 }],
      baseVariant: 'Face Mask',
      reads,
      item: { links: 0, corrupted: item.isCorrupted, foil: false, foulborn: false, sockets: item.runeSockets ?? 0 },
      now: NOW
    })
    expect(list.map(p => [p.label, premiumText(p), p.applies, p.source])).toEqual([
      ['Corrupted', '×2.1', false, 'mine'],
      // This copy has one socket: not the 2-socket version.
      ['2 sockets', '×5.2', false, 'mine']
    ])
  })

  it("poe.ninja's real plain price for the mask (0.00137 div) is too thin to divide by: the Corrupted price shows alone", () => {
    const { item } = mask()
    const rows = itemRows('UniqueArmour', REPLY)!
    const plain = rows.find(r => r.name === 'Mask of the Sanguimancer' && r.variant === 'Face Mask')!
    const reads: OwnRead[] = [{ g: 'poe2', league: 'Runes of Aldur', name: 'Mask of the Sanguimancer', tag: 'corrupted', fair: 0.5, n: 30, ts: NOW - HOUR }]
    const input = {
      game: 'poe2' as const,
      plain,
      l6: null,
      l5: null,
      foulborn: [],
      reads,
      item: { links: 0, corrupted: item.isCorrupted, foil: false, foulborn: false, sockets: 1 },
      now: NOW,
      divine: 7.03
    }
    const [corrupted] = premiumsFor(input)
    expect(corrupted.price).toBe(0.5)
    expect(corrupted.low).toBeNull()
    expect(premiumText(corrupted)).toBe('')
    expect(corrupted.why).toContain('no plain price to compare against')
    // Your own plain search is trusted: the multiplier comes back.
    const withPlain = premiumsFor({ ...input, reads: [...reads, { g: 'poe2', league: 'Runes of Aldur', name: 'Mask of the Sanguimancer', tag: 'plain', fair: 0.25, n: 40, ts: NOW - HOUR }] })
    expect(premiumText(withPlain[0])).toBe('×2')
  })

  it('a plain PoE 2 unique with no reads: no line', () => {
    const item = parseItem(fixture('poe2/UniqueItem.txt'))
    const id = getDetailsId(item)!
    expect(premiumsFor({
      game: 'poe2',
      plain: { name: id.name, variant: id.variant, chaos: 5 },
      l6: null,
      l5: null,
      foulborn: [],
      reads: [],
      item: { links: 0, corrupted: false, foil: false, foulborn: false, sockets: 0 },
      now: NOW
    })).toEqual([])
  })

  it('a chip\'s click searches Corrupted or 2 sockets on trade2, and a second click puts the item\'s own search back', () => {
    const { filters, stats } = mask()
    const req = () => toPoe2Request(createTradeRequest(filters, stats)) as any // eslint-disable-line @typescript-eslint/no-explicit-any
    const before = JSON.stringify(req())
    const own = snapshotVariant(filters, stats)
    expect(canSearchVariant({ key: 'corrupted' }, filters, stats)).toBe(true)
    expect(canSearchVariant({ key: 'sockets', s: 2 }, filters, stats)).toBe(true)

    applyVariant({ key: 'corrupted' }, filters, stats)
    expect(req().query.filters.misc_filters.filters.corrupted.option).toBe('true')

    restoreVariant(filters, stats, own)
    applyVariant({ key: 'sockets', s: 2 }, filters, stats)
    expect(req().query.filters.misc_filters.filters.corrupted.option).toBe('false')
    expect(req().query.filters.equipment_filters.filters.rune_sockets.min).toBe(2)
    // The mask's mods start ticked; the chip unticks them, so its search is the version's.
    expect(classifySearch(filters, stats, 'poe2')).toEqual({ tag: 'sockets', s: 2 })

    restoreVariant(filters, stats, own)
    applyVariant({ key: 'corrupted' }, filters, stats)
    expect(classifySearch(filters, stats, 'poe2')).toEqual({ tag: 'corrupted' })

    restoreVariant(filters, stats, own)
    expect(JSON.stringify(req())).toBe(before)
  })

  it('a Sanctified mask searches Sanctified copies only: not the plain price; a chip turns Sanctified off and back on', () => {
    const item = parseItem(fixture('poe2/UniqueKeystone.txt').trimEnd() + '\n--------\nSanctified\n')
    expect(item.isSanctified).toBe(true)
    const out = createPresets(item, OPTS)
    const { filters, stats } = out.presets.find(p => p.id === out.active)!
    expect(filters.sanctified).toEqual({ disabled: false })
    const req = () => toPoe2Request(createTradeRequest(filters, stats)) as any // eslint-disable-line @typescript-eslint/no-explicit-any
    expect(req().query.filters.misc_filters.filters.sanctified.option).toBe('true')
    // Every mod unticked, still Sanctified: not the plain copy's price.
    const off = stats.map(s => s.group ? s : { ...s, disabled: true })
    expect(classifySearch(filters, off, 'poe2')).toBeNull()
    const before = JSON.stringify(req())
    const own = snapshotVariant(filters, stats)
    applyVariant({ key: 'corrupted' }, filters, stats)
    expect(req().query.filters.misc_filters.filters.sanctified).toBeUndefined()
    expect(classifySearch(filters, stats, 'poe2')).toEqual({ tag: 'corrupted' })
    restoreVariant(filters, stats, own)
    expect(JSON.stringify(req())).toBe(before)
  })
})
