// Unique premiums (WOKEPOET-901), PoE 1: what 6L, 5L, Corrupted, Foil and
// Foulborn copies of a unique are worth against a plain one. poe.ninja rows as
// its PoE 1 dense overview sends them (Covens, 2026-12-03); real item copies
// from testing/fixtures/items.
import { beforeAll, describe, expect, it, vi } from 'vitest'
import { fixture, loadGameData, parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import type { ParsedItem } from '@/parser'
import { createFilters } from '@/web/price-check/filters/create-item-filters'
import { createPresets } from '@/web/price-check/filters/create-presets'
import type { FilterOrGroup, StatFilter } from '@/web/price-check/filters/interfaces'
import { getDetailsId } from '@/web/price-check/trends/getDetailsId'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import {
  applyVariant, canSearchVariant, classifySearch, foulbornRows, premiumPrice, premiumsFor, premiumText, restoreVariant, snapshotVariant, unlinkedVariant,
  type NinjaRow, type OwnRead, type PremiumInput
} from '@/web/woke/price-insight/unique-premiums'
import { readsOf } from '@/web/woke/price-insight/unique-reads'
/* eslint-enable import-x/first */

const OPTS = { league: 'Covens', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }
const NOW = Date.UTC(2026, 11, 3, 12)
const HOUR = 60 * 60 * 1000

// poe.ninja's UniqueArmour rows for Carcass Jack, as the dense overview has them.
const CARCASS: NinjaRow[] = [
  { name: 'Carcass Jack', variant: 'Varnished Coat, 6L', chaos: 35 },
  { name: 'Carcass Jack', variant: 'Varnished Coat, 5L', chaos: 5 },
  { name: 'Carcass Jack', variant: 'Varnished Coat', chaos: 2 }
]
const FOULBORN_CARCASS: NinjaRow[] = [
  { name: 'Foulborn Carcass Jack', variant: 'Intensify, Varnished Coat, 6L', chaos: 378.6 },
  { name: 'Foulborn Carcass Jack', variant: 'Intensify, Aura Effect, Varnished Coat, 5L', chaos: 48 },
  { name: 'Foulborn Carcass Jack', variant: 'Aura Effect, Varnished Coat, 6L', chaos: 39.71 },
  { name: 'Foulborn Carcass Jack', variant: 'Intensify, Aura Effect, Varnished Coat', chaos: 15 },
  { name: 'Foulborn Carcass Jack', variant: 'Intensify, Varnished Coat, 5L', chaos: 10 },
  { name: 'Foulborn Carcass Jack', variant: 'Aura Effect, Varnished Coat, 5L', chaos: 5 },
  { name: 'Foulborn Carcass Jack', variant: 'Intensify, Varnished Coat', chaos: 5 },
  { name: 'Foulborn Carcass Jack', variant: 'Aura Effect, Varnished Coat', chaos: 4.3 }
]
const row = (variant: string) => CARCASS.find(r => r.variant === variant) ?? null

function facts (item: ParsedItem) {
  return { links: item.sockets?.linked ?? 0, corrupted: item.isCorrupted, foil: Boolean(item.isFoil), foulborn: Boolean(item.isFoulborn), sockets: item.runeSockets ?? 0 }
}

function carcassInput (item: ParsedItem, reads: OwnRead[] = []): PremiumInput {
  const base = unlinkedVariant(getDetailsId(item)!.variant)!
  return {
    game: 'poe1',
    plain: row(base),
    l6: row(`${base}, 6L`),
    l5: row(`${base}, 5L`),
    foulborn: FOULBORN_CARCASS,
    baseVariant: base,
    reads,
    item: facts(item),
    now: NOW
  }
}

describe('unique premiums, PoE 1', () => {
  beforeAll(loadGameData)

  it('a 6-link Carcass Jack: poe.ninja\'s 6L and 5L rows against its plain row, and Foulborn as a range; 6L lit', () => {
    const item = parseItem(fixture('items/unique-carcass-jack-6l.txt'))
    expect(item.sockets?.linked).toBe(6)
    expect(getDetailsId(item)!.variant).toBe('Varnished Coat, 6L')
    const list = premiumsFor(carcassInput(item))
    const c = (chaos: number) => `${chaos} c`
    expect(list.map(p => [p.label, premiumPrice(p, c), premiumText(p), p.applies])).toEqual([
      ['6-link', '35 c', '×18', true],
      ['5-link', '5 c', '×2.5', false],
      // Unlinked Foulborn rows only: 4.3c, 5c and 15c against 2c.
      ['Foulborn', '4.3 c–15 c', '×2.2–7.5', false]
    ])
    expect(list.every(p => p.source === 'ninja')).toBe(true)
  })

  it('a Foulborn Carcass Jack lights Foulborn; its own name is the plain unique\'s', () => {
    const item = parseItem(fixture('items/unique-carcass-jack-foulborn.txt'))
    expect(item.isFoulborn).toBe(true)
    expect(item.info.refName).toBe('Carcass Jack')
    const list = premiumsFor(carcassInput(item))
    expect(list.find(p => p.key === 'foulborn')?.applies).toBe(true)
    expect(list.find(p => p.key === '6L')?.applies).toBe(false)
  })

  it('Foulborn rows: linked ones and other bases are left out', () => {
    expect(foulbornRows(FOULBORN_CARCASS, 'Varnished Coat').map(r => r.chaos)).toEqual([15, 5, 4.3])
    expect(foulbornRows(FOULBORN_CARCASS, 'Sadist Garb')).toEqual([])
    expect(unlinkedVariant('Varnished Coat, 5L')).toBe('Varnished Coat')
    expect(unlinkedVariant('6L')).toBeUndefined()
  })

  it('Corrupted and Foil come from your own searches, against your plain search, or poe.ninja\'s plain row', () => {
    const item = parseItem(fixture('items/unique-carcass-jack-6l.txt'))
    const reads: OwnRead[] = [
      { league: 'Covens', name: 'Carcass Jack', tag: 'corrupted', fair: 1.8, n: 14, ts: NOW - 2 * HOUR },
      { league: 'Covens', name: 'Carcass Jack', tag: 'foil', fair: 12, n: 3, ts: NOW - HOUR },
      // Too old to use.
      { league: 'Covens', name: 'Carcass Jack', tag: 'plain', fair: 9, n: 20, ts: NOW - 8 * 24 * HOUR }
    ]
    const list = premiumsFor(carcassInput(item, reads), ts => `${Math.round((NOW - ts) / HOUR)}h ago`)
    const corrupted = list.find(p => p.key === 'corrupted')!
    expect(premiumText(corrupted)).toBe('×0.9')
    expect(premiumPrice(corrupted, ch => `${ch} c`)).toBe('1.8 c')
    expect(corrupted.source).toBe('mine')
    expect(corrupted.why).toContain('2h ago (14 listings) against poe.ninja\'s plain row')
    expect(premiumText(list.find(p => p.key === 'foil')!)).toBe('×6')
    expect(list.map(p => p.key)).toEqual(['6L', '5L', 'corrupted', 'foil', 'foulborn'])

    // A plain search of your own is used before poe.ninja's plain row.
    const withPlain = premiumsFor(carcassInput(item, [...reads, { league: 'Covens', name: 'Carcass Jack', tag: 'plain', fair: 3, n: 20, ts: NOW - HOUR }]))
    expect(premiumText(withPlain.find(p => p.key === 'foil')!)).toBe('×4')
  })

  it('a corrupted Kaom\'s Heart: nothing from poe.ninja but its plain row, so only your Corrupted read shows, lit', () => {
    const item = parseItem(fixture('items/unique-kaoms-heart-corrupted.txt'))
    const list = premiumsFor({
      game: 'poe1',
      plain: { name: "Kaom's Heart", variant: 'Glorious Plate', chaos: 10 },
      l6: null,
      l5: null,
      foulborn: [],
      baseVariant: 'Glorious Plate',
      reads: [{ league: 'Covens', name: "Kaom's Heart", tag: 'corrupted', fair: 8, n: 9, ts: NOW - HOUR }],
      item: facts(item),
      now: NOW
    })
    expect(list.map(p => [p.label, premiumText(p), p.applies])).toEqual([['Corrupted', '×0.8', true]])
  })

  it('no data: no line', () => {
    const item = parseItem(fixture('items/unique-kaoms-heart.txt'))
    expect(premiumsFor({ game: 'poe1', plain: null, l6: null, l5: null, foulborn: [], reads: [], item: facts(item), now: NOW })).toEqual([])
  })

  it('a search tells one version only when it is the unique by name with one property asked for', () => {
    const item = parseItem(fixture('items/unique-carcass-jack-6l.txt'))
    const filters = createFilters(item, OPTS)
    const none: StatFilter[] = []
    // The item's own search: 6 links, not corrupted.
    expect(filters.linkedSockets).toEqual({ value: 6, disabled: false })
    expect(filters.corrupted?.search).toBe('not-corrupted')
    expect(classifySearch(filters, none, 'poe1')).toEqual({ tag: '6L' })
    expect(classifySearch({ ...filters, linkedSockets: { value: 6, disabled: true } }, none, 'poe1')).toEqual({ tag: 'plain' })
    expect(classifySearch({ ...filters, linkedSockets: undefined, corrupted: { search: 'corrupted' } }, none, 'poe1')).toEqual({ tag: 'corrupted' })
    // Two at once, or "any" corruption, says nothing clean.
    expect(classifySearch({ ...filters, corrupted: { search: 'corrupted' } }, none, 'poe1')).toBeNull()
    expect(classifySearch({ ...filters, corrupted: { search: 'any' } }, none, 'poe1')).toBeNull()
    expect(classifySearch({ ...filters, linkedSockets: undefined, foil: { disabled: false } }, none, 'poe1')).toEqual({ tag: 'foil' })
    // A ticked mod narrows the search: not a version's price.
    const ticked = { tradeId: ['explicit.stat_1'], disabled: false } as unknown as StatFilter
    expect(classifySearch(filters, [ticked], 'poe1')).toBeNull()

    const foul = createFilters(parseItem(fixture('items/unique-carcass-jack-foulborn.txt')), OPTS)
    expect(foul.foulborn).toEqual({ value: true })
    // The Foulborn item's own search takes plain copies too: no version.
    expect(classifySearch({ ...foul, linkedSockets: undefined }, none, 'poe1')).toBeNull()
    expect(classifySearch({ ...foul, linkedSockets: undefined, foulborn: { value: true, only: true } }, none, 'poe1')).toEqual({ tag: 'foulborn' })
  })

  it('reads are kept apart by game and league', () => {
    const reads: OwnRead[] = [
      { league: 'Standard', name: 'Carcass Jack', tag: 'corrupted', fair: 1, n: 5, ts: NOW },
      { g: 'poe2', league: 'Standard', name: 'Carcass Jack', tag: 'corrupted', fair: 1, n: 5, ts: NOW },
      { league: 'Covens', name: 'Carcass Jack', tag: 'corrupted', fair: 1, n: 5, ts: NOW }
    ]
    expect(readsOf('Carcass Jack', 'Standard', 'poe1', reads)).toEqual([reads[0]])
    expect(readsOf('Carcass Jack', 'Standard', 'poe2', reads)).toEqual([reads[1]])
  })

  it('a chip\'s click sets the check\'s own filters to that version alone, and a second click puts them back', () => {
    const item = parseItem(fixture('items/unique-carcass-jack-foulborn.txt'))
    const filters = createFilters(item, OPTS)
    const stats: StatFilter[] = []
    const own = snapshotVariant(filters, stats)
    const before = JSON.stringify(createTradeRequest(filters, stats))
    const opt = (k: string) => (createTradeRequest(filters, stats).query.filters as any)?.misc_filters?.filters?.[k]?.option // eslint-disable-line @typescript-eslint/no-explicit-any

    applyVariant({ key: '6L' }, filters, stats)
    expect(createTradeRequest(filters, stats).query.filters.socket_filters?.filters.links?.min).toBe(6)
    expect(opt('corrupted')).toBe('false')
    expect(opt('foulborn_item')).toBe('false')
    expect(classifySearch(filters, stats, 'poe1')).toEqual({ tag: '6L' })

    restoreVariant(filters, stats, own)
    applyVariant({ key: 'corrupted' }, filters, stats)
    expect(createTradeRequest(filters, stats).query.filters.socket_filters).toBeUndefined()
    expect(opt('corrupted')).toBe('true')
    expect(classifySearch(filters, stats, 'poe1')).toEqual({ tag: 'corrupted' })

    restoreVariant(filters, stats, own)
    applyVariant({ key: 'foulborn' }, filters, stats)
    expect(opt('foulborn_item')).toBe('true')
    expect(classifySearch(filters, stats, 'poe1')).toEqual({ tag: 'foulborn' })

    restoreVariant(filters, stats, own)
    applyVariant({ key: 'foil' }, filters, stats)
    expect((createTradeRequest(filters, stats).query.filters as any).type_filters.filters.rarity.option).toBe('uniquefoil') // eslint-disable-line @typescript-eslint/no-explicit-any
    expect(classifySearch(filters, stats, 'poe1')).toEqual({ tag: 'foil' })

    restoreVariant(filters, stats, own)
    applyVariant({ key: '5L' }, filters, stats)
    // 6-links are 5-linked too: the 5-link chip caps the links at 5.
    expect(createTradeRequest(filters, stats).query.filters.socket_filters?.filters.links).toEqual({ min: 5, max: 5 })
    expect(classifySearch(filters, stats, 'poe1')).toEqual({ tag: '5L' })

    restoreVariant(filters, stats, own)
    expect(JSON.stringify(createTradeRequest(filters, stats))).toBe(before)
    expect(['6L', '5L', 'corrupted', 'foil', 'foulborn'].every(key => canSearchVariant({ key } as any, filters, stats))).toBe(true) // eslint-disable-line @typescript-eslint/no-explicit-any
  })

  // The price check's real default presets: mods and socket colours start ticked.
  function preset (file: string) {
    const item = parseItem(fixture(file))
    const out = createPresets(item, OPTS)
    const p = out.presets.find(p => p.id === out.active)!
    return { item, filters: p.filters, stats: p.stats }
  }
  const ticked = (stats: FilterOrGroup[]) => stats.filter(r => r.group ? !r.meta.disabled : !r.disabled).length

  it("Kaom's Heart and Foulborn Carcass Jack at their default presets: the item's own search tells nothing, every chip's search is that version's, and a second click puts the ticks back", () => {
    for (const file of ['items/unique-kaoms-heart.txt', 'items/unique-carcass-jack-foulborn.txt']) {
      const { filters, stats } = preset(file)
      expect(ticked(stats), file).toBeGreaterThan(0)
      // Its rolls are ticked: not a version's price.
      expect(classifySearch(filters, stats, 'poe1'), file).toBeNull()
      const before = JSON.stringify(createTradeRequest(filters, stats))
      const own = snapshotVariant(filters, stats)
      for (const key of ['6L', '5L', 'corrupted', 'foil', 'foulborn'] as const) {
        if (!canSearchVariant({ key }, filters, stats)) continue
        restoreVariant(filters, stats, own)
        applyVariant({ key }, filters, stats)
        expect(ticked(stats), `${file} ${key}`).toBe(0)
        expect(classifySearch(filters, stats, 'poe1'), `${file} ${key}`).toEqual({ tag: key })
      }
      restoreVariant(filters, stats, own)
      expect(JSON.stringify(createTradeRequest(filters, stats)), file).toBe(before)
      expect(ticked(stats), file).toBeGreaterThan(0)
    }
  })

  it("Skin of the Lords searches its socket colours: not a version's price until a chip turns them off", () => {
    const { filters, stats } = preset('items/unique-skin-of-the-lords.txt')
    const colours = Object.values(filters.socketColours ?? {}).filter(t => !t.disabled && t.value > 0)
    expect(colours.length).toBeGreaterThan(0)
    const quiet = { ...filters, linkedSockets: undefined }
    for (const r of stats) if (r.group) r.meta.disabled = true; else r.disabled = true
    expect(classifySearch(quiet, stats, 'poe1')).toBeNull()
    applyVariant({ key: 'corrupted' }, filters, stats)
    expect(createTradeRequest(filters, stats).query.filters.socket_filters).toBeUndefined()
    expect(classifySearch(filters, stats, 'poe1')).toEqual({ tag: 'corrupted' })
  })

  it("anything else the request asks for (quality, item level, an influence) is not a version's price; a 5-link search with no cap takes 6-links too", () => {
    const item = parseItem(fixture('items/unique-carcass-jack-6l.txt'))
    const filters = createFilters(item, OPTS)
    const none: StatFilter[] = []
    const plain = { ...filters, linkedSockets: undefined }
    expect(classifySearch(plain, none, 'poe1')).toEqual({ tag: 'plain' })
    expect(classifySearch({ ...plain, quality: { value: 20, disabled: false } }, none, 'poe1')).toBeNull()
    expect(classifySearch({ ...plain, itemLevel: { value: 84, disabled: false } }, none, 'poe1')).toBeNull()
    expect(classifySearch({ ...plain, whiteSockets: { value: 1, disabled: false } }, none, 'poe1')).toBeNull()
    expect(classifySearch({ ...filters, linkedSockets: { value: 5, disabled: false } }, none, 'poe1')).toBeNull()
    expect(classifySearch({ ...filters, linkedSockets: { value: 5, max: 5, disabled: false } }, none, 'poe1')).toEqual({ tag: '5L' })
  })

  it('Foulborn rows match the whole base variant, not its last part', () => {
    const rows: NinjaRow[] = [
      { name: 'Foulborn Lightpoacher', variant: 'Mod A, 2 Jewels', chaos: 40 },
      { name: 'Foulborn Lightpoacher', variant: 'Mod A, 1 Jewel', chaos: 10 },
      { name: "Foulborn Atziri's Splendour", variant: 'Mod A, Armour/Energy Shield, Life', chaos: 8 },
      { name: "Foulborn Atziri's Splendour", variant: 'Mod A, Armour/Evasion, Life', chaos: 9 }
    ]
    expect(foulbornRows(rows, '2 Jewels').map(r => r.chaos)).toEqual([40])
    expect(foulbornRows(rows, 'Armour/Energy Shield, Life').map(r => r.chaos)).toEqual([8])
  })
})
