// The price check's shared code in PoE 2 (filters, mod filters, the trade
// request and the listing rows) on every real PoE 2 item copy in
// testing/fixtures/poe2, checked against trade2's own lists
// (testing/fixtures/poe2-trade2: /data/stats, /data/items). With every mod
// filter ticked, each stat a search sends is one trade2 knows, and the base or
// unique it names is one trade2 lists, so no search comes back empty for a wrong
// id. The fake-game specs (poe2-price-check.spec.ts) show the window on one item
// of each kind; PoE 1's requests are checked in the PoE 1 price check tests.
import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest'
import { readFileSync } from 'node:fs'
import path from 'node:path'
import * as Data from '@/assets/data'
import { fixture, fixtureFiles, parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import type { ParsedItem } from '@/parser'
import { createPresets } from '@/web/price-check/filters/create-presets'
import type { ItemFilters, StatFilter } from '@/web/price-check/filters/interfaces'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
/* eslint-enable import-x/first */

interface Req { query: { type?: string | { option: string }, name?: string | { option: string }, stats: Array<{ filters: Array<{ id: string }> }>, filters?: Record<string, { filters: Record<string, unknown> }> } }

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }
// The reader can't read this old Delirium tablet yet (poe2-reader.test.ts).
const KNOWN_GAPS = new Set(['TwoLineOneImplicitItem.txt'])

// trade2's stat ids ("explicit.stat_123", "explicit.stat_123|4" for an option),
// and its bases and uniques by name.
const STAT_IDS = new Set((JSON.parse(fixture('poe2-trade2/stats.json')) as Array<[string, string]>).map(([id]) => id))
// An option stat ("Allocates #") is also searched by its bare id with the
// option as its value: trade2 takes that too (megalo/poe2/pool.ts).
const OPTION_STATS = new Set([...STAT_IDS].filter(id => id.includes('|')).map(id => id.slice(0, id.indexOf('|'))))
const ITEMS = JSON.parse(fixture('poe2-trade2/items.json')) as Array<[string, string | null, string, string | null]>
const TYPES = new Set(ITEMS.map(i => i[2]))
const NAMES = new Set(ITEMS.map(i => i[1]).filter((n): n is string => !!n))
// 1.0's renames by base id (old name -> new), from the game's tables.
const RENAMED = (JSON.parse(readFileSync(path.join(__dirname, '../../public/data/poe2/filter-names.json'), 'utf8')) as { renamed?: Record<string, string> }).renamed ?? {}
// Read off the item itself, not from the trade site's stat list.
const ITEM_PROPS = /^(item|pseudo)\./
const optionOf = (v: unknown) => typeof v === 'object' && v ? (v as { option?: string }).option : v as string | undefined

function request (item: ParsedItem, preset = 0) {
  const { presets } = createPresets(item, OPTS)
  const p = presets[Math.min(preset, presets.length - 1)]
  const stats = (p.stats as StatFilter[]).map(s => ({ ...s, disabled: false }))
  return toPoe2Request(createTradeRequest(p.filters as ItemFilters, stats)) as unknown as Req
}

describe('PoE 2 price check on real items, against trade2', () => {
  const items = new Map<string, ParsedItem>()
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
    for (const f of fixtureFiles('poe2', '.txt')) if (!KNOWN_GAPS.has(f)) items.set(f, parseItem(fixture(`poe2/${f}`)))
  })
  afterAll(() => { useGameReader(null); Data.useGameData('poe1') })

  it('trade2 lists are in', () => {
    expect(STAT_IDS.size).toBeGreaterThan(3000)
    expect(TYPES.has('Gold Ring')).toBe(true)
    expect(NAMES.has('Mageblood')).toBe(true)
  })

  it('every mod filter, all ticked, searches a stat trade2 knows', () => {
    const unknown: string[] = []
    for (const [f, item] of items) {
      const { presets } = createPresets(item, OPTS)
      for (let i = 0; i < presets.length; i++) {
        for (const g of request(item, i).query.stats) {
          for (const s of g.filters) {
            if (!ITEM_PROPS.test(s.id) && !STAT_IDS.has(s.id) && !OPTION_STATS.has(s.id)) unknown.push(`${f}: ${s.id}`)
          }
        }
      }
    }
    expect([...new Set(unknown)]).toEqual([])
  })

  it('the base or unique a search names is one trade2 lists', () => {
    const unknown: string[] = []
    for (const [f, item] of items) {
      const q = request(item).query
      const type = optionOf(q.type)
      const name = optionOf(q.name)
      // A 0.5 copy of a gem 1.0 renamed (Mirage Archer is Projected Mirage): the
      // game writes the new name on every copy now.
      if (type && !TYPES.has(type) && !RENAMED[type]) unknown.push(`${f}: type ${type}`)
      if (name && !NAMES.has(name)) unknown.push(`${f}: name ${name}`)
    }
    expect(unknown).toEqual([])
  })

  it('a unique searches by its name and base; a rare by its base alone', () => {
    const mageblood = request(items.get('UniqueMageblood.txt')!).query
    expect([optionOf(mageblood.name), optionOf(mageblood.type)]).toEqual(['Mageblood', 'Utility Belt'])
    const ring = request(items.get('RareRingResLife.txt')!).query
    expect(optionOf(ring.name)).toBeUndefined()
  })
})
