// PoE 2 Market lists every category and item (Guy, 12 Dec, on 1.0's first
// day): poe.ninja's categories come from the trade site's exchange groups, so
// a new league's (Forgemarks) is downloaded and listed with no code change,
// and each category shows the items poe.ninja doesn't price yet, as day-one
// estimates or "no price".
import fs from 'fs'
import path from 'path'
import { describe, it, expect, afterAll, beforeAll } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, FIXTURES } from '../../helpers/game-data'
import { addPoe2ExchangeGroups, loadPoe2Overviews, poe2ExchangeTypes, POE2_EXCHANGE_TYPES, POE2_ITEM_TYPES, type DaysStore } from '@/web/background/poe2/ninja'
import type { Day1Table2 } from '@/web/background/poe2/day1'
import { categoryGroups, extraRows, sortRows, type MarketRow } from '@/web/woke/market/browser'
import { POE2_MARKET, poe2MarketLayout } from '@/web/woke/market/poe2/market'
import { marketExtras, uniqueType, uniqueVariant, type UniqueItem } from '@/web/woke/market/poe2/catalogue'
import { namespaceForType, slugForType } from '@/web/woke/market/types'
import type { DenseChunk } from '@/web/woke/market/parse'
import { BUNDLED_EXCHANGE_GROUPS } from '@/web/background/poe2/exchange-groups'

const GROUPS = { groups: BUNDLED_EXCHANGE_GROUPS }

const DATA = path.resolve(__dirname, '../../../public/data/poe2')
const store: DaysStore = { load: () => null, save: () => {} }
const noGroups = async () => null

function chunksOf (blob: string): DenseChunk[] {
  return blob.split('{"type":"').slice(1).map(part => {
    const type = part.slice(0, part.indexOf('"'))
    return { ns: namespaceForType(type), url: slugForType(type), lines: `{"type":"${part}` }
  })
}

// poe.ninja on 1.0's first day: the real Currency and Forgemarks replies,
// nothing in the other categories.
function launchDay (asked: string[]) {
  return async (url: string) => {
    const type = new URL(`https://${url}`).searchParams.get('type')!
    asked.push(type)
    if (type === 'Currency' || type === 'Forgemarks') return new Response(fixture(`poe2-ninja/${type}.json`))
    return new Response(JSON.stringify({ core: { primary: 'divine', rates: { chaos: 2.4, exalted: 250 } }, items: [], lines: [] }))
  }
}

const uniquesOf = (): UniqueItem[] => fs.readFileSync(path.join(DATA, 'en/items.ndjson'), 'utf8').split(/\r?\n/).filter(Boolean)
  .map(l => JSON.parse(l) as UniqueItem & { namespace: string }).filter(i => i.namespace === 'UNIQUE')

describe('PoE 2 poe.ninja categories from the trade site', () => {
  it('downloads every exchange group after its own list, in the same order', () => {
    const types = poe2ExchangeTypes(GROUPS.groups)
    expect(types.slice(0, 14)).toEqual(['Currency', 'Fragments', 'Runes', 'Essences', 'SoulCores', 'Abyss', 'UncutGems',
      'Delirium', 'Breach', 'Ritual', 'Expedition', 'LineageSupportGems', 'Idols', 'Verisium'])
    expect(types).toEqual(expect.arrayContaining(['Forgemarks', 'Vaal', 'Waystones']))
    expect(POE2_EXCHANGE_TYPES).toEqual(types)
    for (const g of GROUPS.groups) expect(types).toContain(g.id)
  })

  it('a group a newer data file brings is added to the same list', () => {
    const before = [...POE2_EXCHANGE_TYPES]
    addPoe2ExchangeGroups([{ id: 'Wombgifts' }, { id: 'Currency' }, { id: 'not a type' }])
    expect(POE2_EXCHANGE_TYPES).toEqual([...before, 'Wombgifts'])
    POE2_EXCHANGE_TYPES.splice(before.length)
  })

  it('the groups file lists what the trade sync saved (no group lost)', () => {
    const saved = JSON.parse(fixture('poe2-trade2/static.json')) as Array<[string, string, string]>
    const ids = new Set(GROUPS.groups.map(g => g.id))
    for (const id of new Set(saved.map(r => r[0]))) expect(ids).toContain(id)
    expect(GROUPS.groups.find(g => g.id === 'Forgemarks')?.label).toBe('Forgemarks & Bloodmarks')
  })
})

describe('PoE 2 Market on a league\'s first day', () => {
  beforeAll(() => Data.useGameData('poe2'))
  afterAll(() => Data.useGameData('poe1'))

  it('downloads and lists Forgemarks under the trade site\'s name', async () => {
    const asked: string[] = []
    const blob = await loadPoe2Overviews('Conquerors of Wraeclast', launchDay(asked), store, Date.now(), async () => null, noGroups)
    expect(asked).toContain('Forgemarks')
    expect(asked).toHaveLength(POE2_EXCHANGE_TYPES.length + Object.keys(POE2_ITEM_TYPES).length)
    const groups = categoryGroups(chunksOf(blob), POE2_MARKET)
    const forge = groups.flatMap(g => g.categories).find(c => c.type === 'Forgemarks')!
    expect(forge.label).toBe('Forgemarks & Bloodmarks')
    expect(forge.count).toBe(9)
  })

  it('lists every item of every category: poe.ninja\'s, estimated, or no price', async () => {
    const table = JSON.parse(fs.readFileSync(path.join(DATA, 'day1-prices.json'), 'utf8')) as Day1Table2
    // The stand-ins as background/Prices.ts keeps them: est blocks, lookups only.
    const blob = await loadPoe2Overviews('Conquerors of Wraeclast', launchDay([]), store, Date.now(), async () => table, noGroups)
    const all = chunksOf(blob)
    const est = all.filter(c => c.lines.includes('","est":1,'))
    const live = all.filter(c => !c.lines.includes('","est":1,'))
    const extras = marketExtras(live, est, GROUPS.groups, uniquesOf())
    const groups = categoryGroups(live, POE2_MARKET, extras)
    const byType = new Map(groups.flatMap(g => g.categories).map(c => [c.type, c]))

    // Currency: poe.ninja's 29 rows (and the divine/exalt it adds), then the rest of the 38.
    const currency = byType.get('Currency')!
    const names = new Set([...currency.extra!.map(r => r.name)])
    for (const n of GROUPS.groups.find(g => g.id === 'Currency')!.names) {
      expect(names.has(n) || currency.chunk.lines.includes(`"name":${JSON.stringify(n)}`)).toBe(true)
    }
    // Categories poe.ninja prices nothing in yet are listed too.
    for (const t of ['UniqueArmour', 'UniqueWeapon', 'Breach', 'Ritual', 'Idols', 'Fragment', 'Waystones']) {
      expect({ t, listed: byType.has(t) }).toEqual({ t, listed: true })
    }
    // A unique poe.ninja doesn't price: its estimate, by base like poe.ninja's row.
    const armour = extraRows('UniqueArmour', byType.get('UniqueArmour')!.extra!)
    const aeterno = armour.find(r => r.name === 'Ab Aeterno' && r.variant === 'Grand Cuisses')!
    expect(aeterno.est).toBe(true)
    expect(aeterno.chaos).toBeGreaterThan(0)
    // Idols the stand-ins price sit with poe.ninja's Idols, not the trade site's Ritual group.
    expect(byType.get('Idols')!.extra!.some(r => r.name === 'Bear Idol')).toBe(true)
    expect(byType.get('Ritual')!.extra!.some(r => r.name === 'Bear Idol')).toBe(false)
    // Nothing twice, and nothing poe.ninja prices again as an extra.
    for (const c of byType.values()) {
      const keys = (c.extra ?? []).map(r => `${r.name}|${r.variant}`)
      expect(new Set(keys).size).toBe(keys.length)
      for (const r of c.extra ?? []) expect(c.chunk.lines.includes(`{"name":${JSON.stringify(r.name)},"chaos"`) && !r.variant).toBe(false)
    }
    // Some items have no price at all.
    expect([...extras.values()].flat().some(r => r.chaos == null)).toBe(true)
  })

  it('files every unique where poe.ninja did last league, by base', () => {
    const table = JSON.parse(fs.readFileSync(path.join(DATA, 'day1-prices.json'), 'utf8')) as Day1Table2
    const ours = new Map<string, string>()
    for (const u of uniquesOf()) {
      const type = uniqueType(u.tags ?? [])
      if (type && u.unique?.base) ours.set(`${u.name}|${uniqueVariant(type, u.unique.base)}`, type)
    }
    const wrong: string[] = []
    let checked = 0
    for (const [type, name, variant] of table.items) {
      if (!type.startsWith('Unique')) continue
      const got = ours.get(`${name}|${variant}`)
      if (got == null) continue
      checked++
      if (got !== type) wrong.push(`${name} (${variant}): ${got}, poe.ninja ${type}`)
    }
    expect(checked).toBeGreaterThan(500)
    expect(wrong).toEqual([])
  })

  it('a unique estimated under an older base is not listed again under its new one', () => {
    // Alpha's Howl is on a new base in 1.0; the day-one table still has the old one.
    const est = [{ ns: 'UNIQUE', url: slugForType('UniqueArmour'), lines: '{"type":"UniqueArmour","est":1,"lines":[{"name":"Alpha\'s Howl","variant":"Armoured Cap","chaos":5,"graph":[]}]}' }]
    const howl = uniquesOf().filter(u => u.name === "Alpha's Howl")
    expect(howl.length).toBeGreaterThan(0)
    const rows = marketExtras([], est, [], howl).get('UniqueArmour')!
    expect(rows.map(r => [r.name, r.variant, r.chaos])).toEqual([["Alpha's Howl", 'Armoured Cap', 5]])
  })

  it('a newer groups file names the categories it brings', () => {
    const layout = poe2MarketLayout([...GROUPS.groups, { id: 'Wombgifts', label: 'Wombgifts & Graft Seeds', names: [] }])
    expect(layout.labels.Wombgifts).toBe('Wombgifts & Graft Seeds')
    expect(layout.labels.Forgemarks).toBe('Forgemarks & Bloodmarks')
    // The Market's own names still win over the trade site's.
    expect(layout.labels.Ritual).toBe('Omens')
    expect(layout.groups).toBe(POE2_MARKET.groups)
  })

  it('puts rows with no price after the priced ones, whatever the sort', () => {
    const row = (name: string, chaos: number, extra: Partial<MarketRow> = {}): MarketRow => ({ key: name, type: 'Currency', name, variant: '', chaos, trend: [], change: null, dayChange: null, gaps: 0, ...extra })
    const rows = [row('Z none', 0, { noPrice: true }), row('Cheap', 1), row('A none', 0, { noPrice: true }), row('Dear', 9), row('Est', 5, { est: true })]
    expect(sortRows(rows, 'value', true).map(r => r.name)).toEqual(['Dear', 'Est', 'Cheap', 'A none', 'Z none'])
    expect(sortRows(rows, 'value', false).map(r => r.name)).toEqual(['Cheap', 'Est', 'Dear', 'A none', 'Z none'])
  })
})

describe('PoE 1 Market is untouched', () => {
  it('lists PoE 1 categories as before, with no extras', () => {
    Data.useGameData('poe1')
    const lines = '{"type":"Currency","lines":[{"name":"Divine Orb","chaos":200,"graph":[0,0,0,0,0,0,0]}]}'
    const groups = categoryGroups([{ ns: 'ITEM', url: 'currency', lines }])
    expect(groups.map(g => [g.label, g.categories.map(c => [c.type, c.count, c.extra])])).toEqual([['General', [['Currency', 1, undefined]]]])
    expect(fs.existsSync(path.join(FIXTURES, 'poe2-ninja/Forgemarks.json'))).toBe(true)
  })
})
