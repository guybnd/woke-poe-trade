// Upstream catch-up before 1.330.36: the upstream app's November parser fixes
// (PoE 1) and the PoE 2 1.0 items, uniques and stats the trade site lists.
import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { loadGameData, fixture, parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { createFilters } from '@/web/price-check/filters/create-item-filters'
import { initUiModFilters } from '@/web/price-check/filters/create-stat-filters'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
/* eslint-enable import-x/first */

const OPTS = { league: 'Mirage', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }

const SHIELD = `Item Class: Shields
Rarity: Rare
Test Sanctuary
Steel Kite Shield
--------
Chance to Block: 26% (augmented)
Armour: 304 (augmented)
--------
Requirements:
Level: 48
--------
Item Level: 73
--------
{ Prefix Modifier "Consecrated" (Tier: 2) — Defences, Armour }
+155(146-220) to Armour
{ Suffix Modifier "of Intercepting" (Tier: 1) — Block }
8(7-9)% increased Chance to Block
`

describe('PoE 1: upstream parser fixes', () => {
  beforeAll(() => loadGameData())

  it('reads copied text with zero-width spaces (gem icons)', () => {
    const plain = fixture('items/rare-shield-fractured-res.txt')
    const zwsp = plain.replace('to Armour', 'to​ Armour').replace('Steel Kite Shield', '​Steel Kite Shield')
    const a = parseItem(plain), b = parseItem(zwsp)
    expect(b.info.refName).toBe('Steel Kite Shield')
    expect(b.unknownModifiers).toEqual(a.unknownModifiers)
    expect(b.statsByType.map(s => s.stat.ref)).toEqual(a.statsByType.map(s => s.stat.ref))
  })

  it('searches a level 84 Chronicle of Atzoatl at 84+ (uber Atziri), 83 still at 80+', () => {
    const text = fixture('items/chronicle-atzoatl.txt')
    expect(createFilters(parseItem(text), OPTS).areaLevel?.value).toBe(80)
    const at84 = text.replace('Area Level: 83', 'Area Level: 84')
    expect(createFilters(parseItem(at84), OPTS).areaLevel?.value).toBe(84)
  })

  it('counts "increased Chance to Block" in a shield\'s Block range', () => {
    const item = parseItem(SHIELD)
    const block = initUiModFilters(item, { searchStatRange: 10 })
      .find((f): f is StatFilter => 'statRef' in f && f.statRef === 'Block: #%')!
    expect(block).toBeTruthy()
    expect(block.sources.map(s => s.stat.stat.ref)).toContain('#% increased Chance to Block')
  })

  it('reads a level 1 support line without "Level #"', () => {
    for (const name of ['Spell Echo', 'Inspiration', 'Annihilation']) {
      const found = Data.STAT_BY_MATCH_STR(`Socketed Gems are Supported by ${name} Support`)
      expect(found, name).toBeTruthy()
      expect(found!.matcher.value).toBe(1)
    }
  })
})

describe('PoE 2: 1.0 items, uniques and stats from the trade site', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })
  afterAll(() => {
    useGameReader(null)
    Data.useGameData('poe1')
  })

  it('knows the Runeforged bases and 1.0 uniques', () => {
    for (const name of ['Runeforged Strider Vest', 'Runeforged Bastard Sword', 'Runeforged Deified Crest Shield']) {
      expect(Data.ITEM_BY_REF('ITEM', name)?.[0]?.refName, name).toBe(name)
    }
    for (const name of ['Shiversting', 'Seven-League Step', 'The Sands of Time', 'Pale Sovereign\'s Demand']) {
      expect(Data.ITEM_BY_REF('UNIQUE', name)?.length, name).toBeGreaterThan(0)
    }
  })

  it('reads a 1.0 unique on its new Runeforged base (variants sit together in the data)', () => {
    const item = parseItem(`Item Class: Two Hand Swords
Rarity: Unique
Shiversting
Runeforged Bastard Sword
--------
Item Level: 80
`)
    expect(item.info.refName).toBe('Shiversting')
    expect(item.info.unique?.base).toBe('Runeforged Bastard Sword')
    const variants = Data.ITEM_BY_REF('UNIQUE', 'Zerphi\'s Serape')!.map(i => i.unique?.base)
    expect(variants).toContain('Reckoner Jacket')
  })

  it('reads a Runeforged rare and a new 1.0 stat', () => {
    const item = parseItem(`Item Class: Body Armours
Rarity: Rare
Doom Shell
Runeforged Strider Vest
--------
Evasion Rating: 379
--------
Item Level: 80
--------
{ Prefix Modifier "Hale" (Tier: 1) — Life }
+40(30-49) to maximum Life
{ Suffix Modifier "of Blood" — Trigger }
Trigger Blood Nova when you use a Life Flask
`)
    expect(item.info.refName).toBe('Runeforged Strider Vest')
    expect(item.unknownModifiers).toEqual([])
    expect(item.statsByType.map(s => s.stat.ref)).toContain('Trigger Blood Nova when you use a Life Flask')
  })
})
