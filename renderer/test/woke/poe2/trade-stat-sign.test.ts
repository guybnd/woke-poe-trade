// The trade site stores a stat's number the way its own wording shows it: "#% reduced
// Effect of Shock on you" is 40, never -40, in both games (checked on the live sites
// 2026-12-23). `inverted` in stats.ndjson says that wording is the game's negated one,
// and an added mod, whose text is the site's wording, is sent as typed.
import fs from 'fs'
import path from 'path'
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import type { Stat, StatOrGroup } from '@/assets/data'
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
import type { FilterOrGroup, ItemFilters, StatFilter } from '@/web/price-check/filters/interfaces'
import { createTradeRequest, type TradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
import { addedModFrom, buildAddIndex } from '@/web/woke/price-insight/add-mod-search'
import { listingStatValue, pickAddedColumns } from '@/web/woke/price-insight/stat-columns'
import type { ListingItem } from '@/web/woke/price-insight/listing-tip'
import { describe as describeStat, storedInverted } from '../../../scripts/poe2-stat-build.mjs'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 0, useEn: false }
const ROOT = path.join(FIXTURES, '../..')
const json = (p: string) => JSON.parse(fs.readFileSync(path.join(ROOT, p), 'utf8'))
const shipped = (p: string): Stat[] => fs.readFileSync(path.join(ROOT, 'renderer/public/data', p), 'utf8').split(/\r?\n/).filter(Boolean)
  .flatMap(l => { const s = JSON.parse(l) as StatOrGroup; return 'stats' in s ? s.stats : [s] })

// Stats whose flag isn't what the site's wording says.
function wrongFlags (stats: Stat[], trade: Map<string, string>): string[] {
  const out = new Set<string>()
  for (const s of stats) {
    for (const id of Object.values(s.trade.ids).flat()) {
      const text = trade.get(id)?.replace(/\[(?:[^\]|]*\|)?([^\]]*)\]/g, '$1')
      if (!text || !s.matchers.some(m => m.string.replace(/\+#/g, '#').toLowerCase() === text.replace(/\+#/g, '#').toLowerCase())) continue
      if (storedInverted(s.matchers, text) !== Boolean(s.trade.inverted)) out.add(s.ref)
    }
  }
  return [...out].sort()
}

// What a search of the copy sends for this trade id: its own row, and an added mod with the same words.
function both (text: string, ref: string, id: string, n: number, wrap: (r: TradeRequest) => TradeRequest = r => r) {
  const out = createPresets(parseItem(text), OPTS)
  const preset = out.presets.find(p => p.id === out.active)!
  const read = (filters: ItemFilters, stats: FilterOrGroup[]) => wrap(createTradeRequest(filters, stats)).query.stats
    .flatMap(g => g.filters).filter(f => f.id === id)
    .map(f => ({ min: f.value?.min, max: f.value?.max }))[0]
  const rows = preset.stats.filter((s): s is StatFilter => !s.group).map(s => ({ ...s, disabled: false }))
  const own = read(preset.filters, rows)
  const mod = addedModFrom(buildAddIndex(Data.STATS_ITERATOR('')).find(e => e.ref === ref)!, 'explicit')
  mod.min = n
  return { own: own.min ?? own.max, added: read({ ...preset.filters, addedMods: [mod] }, []) }
}

function rowOf (text: string, id: string): StatFilter {
  const out = createPresets(parseItem(text), OPTS)
  return out.presets.find(p => p.id === out.active)!.stats.filter((s): s is StatFilter => !s.group).find(s => s.tradeId.includes(id))!
}

// The ends a check of the copy fills in for this trade id before anything is typed.
function defaults (text: string, id: string) {
  const row = rowOf(text, id)
  return { min: row.roll!.min, max: row.roll!.max }
}

// The added mod's column on a listing, and "yours".
function column (text: string, ref: string, listing: ListingItem) {
  const item = parseItem(text)
  const mod = addedModFrom(buildAddIndex(Data.STATS_ITERATOR('')).find(e => e.ref === ref)!, 'explicit')
  const col = pickAddedColumns({ addedMods: [mod] }, [], item)[0]
  return { yours: col.yours, listing: listingStatValue(listing, col, item.category) }
}

// A real listing's jewel, its mods under their headers as an advanced copy has them.
const CATACLYSM_EYE = 'Item Class: Jewels\nRarity: Rare\nCataclysm Eye\nViridian Jewel\n--------\nItem Level: 72\n--------\n{ Prefix Modifier "Evasive" (Tier: 1) }\n14(14-18)% increased Evasion Rating\n{ Suffix Modifier "of Venom" (Tier: 1) }\n18(16-20)% increased Damage with Poison\n{ Suffix Modifier "of the Stormdweller" (Tier: 1) }\n30(30-35)% reduced Effect of Shock on you\n--------\nPlace into an allocated Jewel Socket on the Passive Skill Tree. Right click to remove from the Socket.\n'
const boots = (mod: string) => `Item Class: Boots\nRarity: Rare\nWoe Loop\nTwo-Toned Boots\n--------\nItem Level: 84\n--------\n{ Suffix Modifier "of Testing" (Tier: 1) }\n${mod}\n`

describe('PoE 1: the number the trade site stores', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })

  it('every stat is flagged by the site\'s own wording', () => {
    const trade = new Map((json('scripts/trade-baseline/stats.json') as Array<{ id: string, text: string }>).map(e => [e.id, e.text]))
    expect(wrongFlags(shipped('en/stats.ndjson'), trade)).toEqual([])
  })
  it('"30% reduced Effect of Shock on you": item row and added mod ask for 30', () => {
    const { own, added } = both(CATACLYSM_EYE, '#% reduced Effect of Shock on you', 'explicit.stat_3801067695', 30)
    expect(own).toBe(30)
    expect(added).toEqual({ min: 30, max: undefined })
  })
  it('"10% increased Action Speed": both ask for 10', () => {
    const { own, added } = both(boots('10% increased Action Speed'), '#% increased Action Speed', 'explicit.stat_2878959938', 10)
    expect(own).toBe(10)
    expect(added).toEqual({ min: 10, max: undefined })
  })
  it('"10% reduced Physical Damage taken over time": the item row asks for 10', () => {
    expect(both(boots('10% reduced Physical Damage taken over time'), '#% reduced Physical Damage taken over time', 'explicit.stat_511024200', 10).own).toBe(10)
  })
  it('the added mod\'s column shows a "reduced" number as positive', () => {
    const listing = { explicitMods: ['30% reduced Effect of Shock on you'] } as unknown as ListingItem
    expect(column(CATACLYSM_EYE, '#% reduced Effect of Shock on you', listing)).toEqual({ yours: 30, listing: 30 })
  })
})

describe('PoE 2: the number the trade site stores', () => {
  const WAYSTONE = 'poe2/RareWaystoneT15Corrupted.txt'
  beforeAll(async () => { Data.useGameData('poe2'); await Data.init('en'); useGameReader(POE2_READER) })
  afterAll(async () => { useGameReader(null); Data.useGameData('poe1'); await Data.init('en') })

  it('every stat is flagged by the site\'s own wording', () => {
    expect(wrongFlags(shipped('poe2/en/stats.ndjson'), new Map(json('testing/fixtures/poe2-trade2/stats.json')))).toEqual([])
  })
  it('a waystone\'s "40% less Recovery Rate" and "32% reduced Flask Charges" ask for 40 and 32', () => {
    const recovery = both(fixture(WAYSTONE), 'Players have #% less Recovery Rate of Life and Energy Shield', 'explicit.stat_4181072906', 40, toPoe2Request)
    expect(recovery).toEqual({ own: 40, added: { min: 40, max: undefined } })
    const flask = both(fixture(WAYSTONE), 'Players gain #% reduced Flask Charges', 'explicit.stat_2549889921', 32, toPoe2Request)
    expect(flask).toEqual({ own: 32, added: { min: 32, max: undefined } })
  })
  it('"20% reduced Flask Charges used": both ask for 20', () => {
    const belt = boots('20% reduced Flask Charges used').replace('Class: Boots', 'Class: Belts').replace('Two-Toned Boots', 'Heavy Belt')
    expect(both(belt, '#% reduced Flask Charges used', 'explicit.stat_644456512', 20, toPoe2Request)).toEqual({ own: 20, added: { min: 20, max: undefined } })
  })
  it('the added mod\'s column shows a listing\'s "less" number as positive', () => {
    const listing = (json('testing/fixtures/poe2-trade2/listings-properties.json') as Array<ListingItem & { name: string }>).find(l => l.name === 'Secluded Choice')!
    expect(column(fixture(WAYSTONE), 'Players have #% less Recovery Rate of Life and Energy Shield', listing)).toEqual({ yours: 40, listing: 40 })
  })

  // Directions on purpose the other way: a "you take more" line is worse the higher it
  // is, and PoE 2's Cold Exposure line counts up ("lowering ... by 20%").
  const OWN_WAY = new Set(['#% increased Block chance', '#% increased Damage taken', '#% increased Duration of Bleeding on You',
    '#% increased Duration of Curses on you', '#% increased Merchant Prices', 'Inflict Cold Exposure on Hit',
    'Deferring Favours at Ritual Altars in Map costs #% increased Tribute', 'Rerolling Favours at Ritual Altars in Map costs #% increased Tribute',
    'You take #% of damage from Blocked Hits'])
  it('a stat PoE 1 has too is sought in the same direction', () => {
    const key = (id: string) => id.split('.').pop()!
    const one = new Map(shipped('en/stats.ndjson').flatMap(s => Object.values(s.trade.ids).flat().map(id => [key(id), s.better] as const)))
    const other = shipped('poe2/en/stats.ndjson').filter(s => !OWN_WAY.has(s.ref) &&
      Object.values(s.trade.ids).flat().some(id => one.has(key(id)) && one.get(key(id)) !== s.better))
    expect(other.map(s => s.ref)).toEqual([])
  })
  it.each([
    ['30(28-30)% reduced effect of Curses on you', 'explicit.stat_3407849389', 'Helmets', 'Iron Crown'],
    ['30(30-35)% reduced effect of Shock on you', 'explicit.stat_3801067695', 'Boots', 'Rawhide Boots'],
    ['20(18-20)% reduced Flask Charges used', 'explicit.stat_644456512', 'Belts', 'Heavy Belt'],
    ['58(56-60)% reduced Poison Duration on you', 'explicit.stat_3301100256', 'Boots', 'Rawhide Boots'],
    ['15(10-20)% faster Curse Activation', 'explicit.stat_1104825894', 'Rings', 'Sapphire Ring']
  ])('"%s" is searched as at least that much', (mod, id, cls, base) => {
    const { min, max } = defaults(boots(mod).replace('Class: Boots', `Class: ${cls}`).replace('Two-Toned Boots', base), id)
    expect(min).toBeGreaterThan(0)
    expect(max).toBeUndefined()
  })
  // The game's own entry for curse_delay_+%: a delay, so "faster" is the negated wording.
  it('"faster Curse Activation" keeps its word on the row', () => {
    const built = describeStat({ ids: ['curse_delay_+%'], English: [
      { condition: [{ min: 1 }], format: ['#'], index_handlers: [[]], string: '{0}% slower [Curse] Activation' },
      { condition: [{ max: -1 }], format: ['#'], index_handlers: [['negate']], string: '{0}% faster [Curse] Activation' }
    ] }).matchers
    expect(built).toEqual([{ string: '#% slower Curse Activation' }, { string: '#% faster Curse Activation', negate: true }])
    expect(shipped('poe2/en/stats.ndjson').find(s => s.ref === '#% faster Curse Activation')!.matchers).toEqual(built)
    const ring = boots('15(10-20)% faster Curse Activation').replace('Class: Boots', 'Class: Rings').replace('Two-Toned Boots', 'Sapphire Ring')
    expect(rowOf(ring, 'explicit.stat_1104825894').text).toBe('#% faster Curse Activation')
  })
  it('a waystone\'s "less Recovery Rate" and "reduced Flask Charges" are searched as at least that much', () => {
    for (const id of ['explicit.stat_4181072906', 'explicit.stat_2549889921']) {
      const { min, max } = defaults(fixture(WAYSTONE), id)
      expect(min).toBeGreaterThan(0)
      expect(max).toBeUndefined()
    }
  })
})
