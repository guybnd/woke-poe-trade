// Bug report (Guy, 2026-12-22): a PoE 2 price check with "#% increased Attack Speed"
// added under "Add a mod to search for" showed no Attack Speed column in the
// listings. Columns came only from the item's own rows, never the added mods.
// Every kind of searched mod is checked here, on real items from each game:
// added mods (each kind, each group type), ticked rune rows, pseudo totals,
// fractured and desecrated listing mods, hybrid lines, and local against global wording.
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', widgets: [], woke: { off: [] } }),
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import type { ParsedItem } from '@/parser'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { POE2_PRICE_ROWS } from '@/web/price-check/filters/poe2/rows'
import { addGroup } from '@/web/price-check/filters/added-groups'
import type { AddedGroupType, AddedModKind, ItemFilters, FilterOrGroup, StatFilter } from '@/web/price-check/filters/interfaces'
import { addedModFrom, buildAddIndex, type AddEntry } from '@/web/woke/price-insight/add-mod-search'
import { pickAllColumns, pickAddedColumns, listingStatValue, formatStatValue, statTone, type StatColumn } from '@/web/woke/price-insight/stat-columns'
import type { ListingItem } from '@/web/woke/price-insight/listing-tip'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }

interface Setup { item: ParsedItem, filters: ItemFilters, stats: FilterOrGroup[], index: AddEntry[] }

function setup (path: string): Setup {
  const item = parseItem(fixture(path))
  const presets = createPresets(item, OPTS)
  const preset = presets.presets.find(p => p.id === presets.active)!
  return { item, filters: preset.filters, stats: preset.stats, index: buildAddIndex(Data.STATS_ITERATOR('')) }
}

// Adds a mod the way the "Add a mod" line does (its ids picked for the item's class).
function add (s: Setup, ref: string, kind: AddedModKind, min: number | '' = '', groupType: AddedGroupType = 'and') {
  const entry = s.index.find(e => e.ref === ref && e.ids[kind]?.length)
  expect(entry, `${kind} ${ref} in the add index`).toBeDefined()
  const mod = addedModFrom(entry!, kind, { group: Data.STAT_BY_REF_V2(ref), category: s.item.category })
  mod.min = min
  if (groupType !== 'and') mod.group = addGroup(s.filters, groupType).id
  ;(s.filters.addedMods ??= []).push(mod)
  return mod
}

function addedColumn (s: Setup): StatColumn {
  const columns = pickAddedColumns(s.filters, s.stats, s.item)
  expect(columns).toHaveLength(1)
  return columns[0]
}

const read = (s: Setup, col: StatColumn, listing: ListingItem) => listingStatValue(listing, col, s.item.category)

describe('PoE 1: added mods get a column', () => {
  beforeAll(async () => {
    Data.useGameData('poe1')
    await Data.init('en')
  })

  it('an added explicit mod: its column reads each listing, and Yours shows none', () => {
    const s = setup('items/rare-ring.txt')
    add(s, '#% increased Attack Speed', 'explicit', 5)
    const col = addedColumn(s)
    expect(col.label).toBe('AS')
    expect(col.yours).toBeNull()
    expect(col.title).toContain('Added mod (explicit), 5 or more')
    const listing = { explicitMods: [{ description: '7% increased Attack Speed', domain: 'explicit', hash: 'stat.explicit.stat_681332047' }] } as ListingItem
    expect(read(s, col, listing)).toBe(7)
    // With no number of yours, no colour against it.
    expect(statTone(7, col)).toBeNull()
    // And it sits after the item's own columns.
    const all = pickAllColumns(s.stats, s.filters, s.item)
    expect(all[all.length - 1].key).toBe(col.key)
  })

  it('a fractured copy on the listing counts for an explicit search', () => {
    const s = setup('items/rare-ring.txt')
    add(s, '#% increased Attack Speed', 'explicit')
    const col = addedColumn(s)
    const listing = { explicitMods: [{ description: '6% increased Attack Speed', domain: 'fractured', hash: 'stat.fractured.stat_681332047', flags: { fractured: true } }] } as ListingItem
    expect(read(s, col, listing)).toBe(6)
  })

  it('local against global: a weapon search reads the local stat, not a global line worded the same', () => {
    const s = setup('items/rare-sword-local-phys.txt')
    const mod = add(s, '#% increased Attack Speed', 'explicit')
    expect(mod.tradeId).toEqual(['explicit.stat_210067635'])
    const col = addedColumn(s)
    // The sword has the mod itself: Yours shows its number.
    expect(col.yours).toBe(26)
    const local = { explicitMods: [{ description: '25% increased Attack Speed', domain: 'explicit', hash: 'stat.explicit.stat_210067635' }] } as ListingItem
    const global = { explicitMods: [{ description: '25% increased Attack Speed', domain: 'explicit', hash: 'stat.explicit.stat_681332047' }] } as ListingItem
    expect(read(s, col, local)).toBe(25)
    expect(read(s, col, global)).toBeNull()
    // A listing that doesn't name its stats is read by wording, as before.
    expect(read(s, col, { explicitMods: ['25% increased Attack Speed'] } as ListingItem)).toBe(25)
  })

  it('an added implicit reads the implicit lines only', () => {
    const s = setup('items/rare-ring.txt')
    add(s, '#% increased Energy Shield', 'implicit')
    const col = addedColumn(s)
    expect(read(s, col, { implicitMods: ['12% increased Energy Shield'] } as ListingItem)).toBe(12)
    expect(read(s, col, { explicitMods: ['12% increased Energy Shield'] } as ListingItem)).toBeNull()
  })

  it('an added pseudo total: the trade site\'s own total when sent, else the lines added up', () => {
    const s = setup('items/rare-ring.txt')
    add(s, '+#% total to Fire Resistance', 'pseudo', 40)
    const col = addedColumn(s)
    expect(col.label).toBe('Fire')
    const lines = { explicitMods: ['+30% to Fire Resistance', '+10% to all Elemental Resistances'] } as ListingItem
    expect(read(s, col, lines)).toBe(40)
    expect(read(s, col, { ...lines, pseudoMods: ['+45% total to Fire Resistance'] } as ListingItem)).toBe(45)
  })

  it('a hybrid mod line still reads by its wording', () => {
    const s = setup('items/rare-ring.txt')
    add(s, '+# to maximum Life', 'explicit')
    const col = addedColumn(s)
    // The ring has Life itself: Yours is its number.
    expect(col.yours).toBe(64)
    const listing = { explicitMods: [{ description: '+20 to Armour\n+15 to maximum Life', domain: 'explicit', hash: 'stat.explicit.stat_809229260' }] } as ListingItem
    expect(read(s, col, listing)).toBe(15)
  })

  it('groups: Count, If and Weighted get columns, Not and unticked mods don\'t', () => {
    for (const type of ['count', 'if', 'weight', 'weight2'] as const) {
      const s = setup('items/rare-ring.txt')
      add(s, '#% increased Attack Speed', 'explicit', '', type)
      expect(pickAddedColumns(s.filters, s.stats), type).toHaveLength(1)
    }
    const not = setup('items/rare-ring.txt')
    add(not, '#% increased Attack Speed', 'explicit', '', 'not')
    expect(pickAddedColumns(not.filters, not.stats)).toHaveLength(0)
    const off = setup('items/rare-ring.txt')
    add(off, '#% increased Attack Speed', 'explicit').disabled = true
    expect(pickAddedColumns(off.filters, off.stats)).toHaveLength(0)
  })

  // From the separate bug review.
  it('scourge lines don\'t add into an explicit column', () => {
    const s = setup('items/rare-ring.txt')
    add(s, '#% increased Attack Speed', 'explicit')
    const col = addedColumn(s)
    expect(read(s, col, { explicitMods: ['7% increased Attack Speed'], scourgeMods: ['5% increased Attack Speed'] } as ListingItem)).toBe(7)
  })

  it('Yours is only the item\'s number of the same kind', () => {
    const s = setup('items/rare-ring.txt')
    // The ring's Fire and Cold res is an implicit: added as explicit, Yours has none.
    add(s, '+#% to Fire and Cold Resistances', 'explicit')
    expect(addedColumn(s).yours).toBeNull()
    const imp = setup('items/rare-ring.txt')
    add(imp, '+#% to Fire and Cold Resistances', 'implicit')
    expect(addedColumn(imp).yours).toBe(14)
  })

  it('a stat with decimals keeps them with a whole-number range', () => {
    const s = setup('items/rare-ring.txt')
    add(s, 'Regenerate #% of Life per second', 'explicit', 1)
    const col = addedColumn(s)
    expect(col.dp).toBe(true)
    const v = read(s, col, { explicitMods: ['Regenerate 1.6% of Life per second'] } as ListingItem)
    expect(formatStatValue(v, col)).toBe('1.6')
  })

  it('the same mod twice gets two columns with their own keys', () => {
    const s = setup('items/rare-ring.txt')
    add(s, '#% increased Attack Speed', 'explicit')
    add(s, '#% increased Attack Speed', 'explicit')
    const keys = pickAddedColumns(s.filters, s.stats, s.item).map(c => c.key)
    expect(new Set(keys).size).toBe(2)
  })

  it('the Yours cell shows a dash for a mod the item hasn\'t got', () => {
    const s = setup('items/rare-ring.txt')
    add(s, '#% increased Attack Speed', 'explicit')
    const col = addedColumn(s)
    expect(formatStatValue(col.yours, col)).toBe('–')
  })
})

describe('PoE 2: added mods and rune rows get a column', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
    usePoe2PriceRows(POE2_PRICE_ROWS)
  })
  afterAll(async () => {
    usePoe2PriceRows(null)
    Data.useGameData('poe1')
    await Data.init('en')
    useGameReader(null)
  })

  it('Guy\'s case: Attack Speed added on a PoE 2 item gets an AS column', () => {
    const s = setup('poe2/BowThreeAugments.txt')
    add(s, '#% increased Attack Speed', 'explicit', 8)
    const col = addedColumn(s)
    expect(col.label).toBe('AS')
    // The bow rolled it too: its own number.
    expect(col.yours).toBe(15)
    const listing = { explicitMods: [{ description: '12% increased Attack Speed', domain: 'explicit', hash: 'stat.explicit.stat_210067635' }] } as ListingItem
    expect(read(s, col, listing)).toBe(12)
  })

  it('the same on gear that hasn\'t got it: Yours shows none', () => {
    const s = setup('poe2/RareRingResLife.txt')
    add(s, '#% increased Attack Speed', 'explicit', 8)
    const col = addedColumn(s)
    expect(col.yours).toBeNull()
    expect(read(s, col, { explicitMods: [{ description: '9% increased Attack Speed', domain: 'explicit', hash: 'stat.explicit.stat_681332047' }] } as ListingItem)).toBe(9)
  })

  it('a desecrated copy on the listing counts for an explicit search', () => {
    const s = setup('poe2/BowThreeAugments.txt')
    add(s, '#% increased Attack Speed', 'explicit')
    const col = addedColumn(s)
    const listing = { explicitMods: [{ description: '14% increased Attack Speed', domain: 'desecrated', hash: 'stat.desecrated.stat_210067635' }] } as ListingItem
    expect(read(s, col, listing)).toBe(14)
  })

  it('an added Augment (rune) mod reads the listing\'s rune lines', () => {
    const s = setup('poe2/BowThreeAugments.txt')
    add(s, '#% increased Physical Damage', 'rune', 30)
    const col = addedColumn(s)
    const listing = {
      runeMods: ['32% increased Physical Damage'],
      explicitMods: [{ description: '150% increased Physical Damage', domain: 'explicit', hash: 'stat.explicit.stat_1805374733' }]
    } as ListingItem
    expect(read(s, col, listing)).toBe(32)
  })

  it('an added enchant reads the enchant lines', () => {
    const s = setup('poe2/BowThreeAugments.txt')
    add(s, '#% increased Attack Speed', 'enchant')
    const col = addedColumn(s)
    expect(read(s, col, { enchantMods: ['10% increased Attack Speed'] } as ListingItem)).toBe(10)
  })

  it('a ticked rune row (the item\'s own socketed rune) reads the listing\'s rune lines', () => {
    const s = setup('poe2/BowThreeAugments.txt')
    const row = s.stats.find(f => !f.group && f.origin === 'rune' && f.statRef === '#% increased Physical Damage') as StatFilter
    expect(row).toBeDefined()
    row.disabled = false
    const col = pickAllColumns(s.stats, s.filters, s.item).find(c => c.title === row.text)!
    expect(col).toBeDefined()
    expect(col.yours).toBe(38)
    expect(read(s, col, { runeMods: ['38% increased Physical Damage'] } as ListingItem)).toBe(38)
  })
})
