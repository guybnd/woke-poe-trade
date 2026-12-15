// Bug hunt 13 Dec, pick A (unknown-lines): since #1521 every unique explicit
// line the parser couldn't read showed plain grey "no trade filter". Now only
// the lines on the shipped list (data/unique-no-trade.json and
// data/poe2/unique-no-trade.json, written by unique-mod-sweep.test.ts) do.
// An unknown rewording and a Foulborn mutated line keep the orange warning.
import { afterAll, describe, expect, it, vi } from 'vitest'
import fs from 'fs'
import path from 'path'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../helpers/game-data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { ModifierMechanic } from '@/parser/modifiers'
import type { ParsedItem } from '@/parser'
import { isKnownNoTrade, noTradeKey, noTradeList } from '@/web/price-check/filters/unique-no-trade'

const list = (game: 'poe1' | 'poe2') => new Set<string>(JSON.parse(fs.readFileSync(
  path.resolve(__dirname, '../../public/data', game === 'poe2' ? 'poe2' : '', 'unique-no-trade.json'), 'utf8')).lines)
// Each unread line: plain (grey) or a warning (orange), as FiltersBlock passes it.
const looks = (item: ParsedItem, set: ReadonlySet<string>) =>
  item.unknownModifiers.map(u => [u.text, isKnownNoTrade(item, u, set) ? 'grey' : 'orange'])

// Real Foulborn Kaom's Heart (testing/fixtures/items), with a unique line
// added under a header: `head` is "Unique Modifier" or "Foulborn Unique Modifier".
const KAOM = fixture('items/unique-kaoms-heart-foulborn.txt')
const kaomWith = (head: string, line: string) => KAOM.replace('{ Unique Modifier — Life }', `{ ${head} }\n${line}\n{ Unique Modifier — Life }`)

describe('PoE 1', () => {
  const set = list('poe1')
  afterAll(() => { Data.useGameData('poe1') })

  it('reads the list', async () => {
    Data.useGameData('poe1')
    await Data.init('en')
    useGameReader(null)
    expect(set.size).toBeGreaterThan(100)
    // A unique line the game has (MeleeDamageTakenUniqueAmulet12) and the trade site has no stat for.
    expect(set.has('#% increased Damage taken from Melee Attacks')).toBe(true)
  })

  it('a known no-trade line shows grey, at any roll', () => {
    for (const line of ['60% increased Damage taken from Melee Attacks', '45(40-60)% increased Damage taken from Melee Attacks']) {
      const item = parseItem(kaomWith('Unique Modifier', line))
      expect(looks(item, set)).toEqual([[line, 'grey']])
    }
  })

  it('an unknown rewording of it shows orange', () => {
    const item = parseItem(kaomWith('Unique Modifier', '60% increased Damage taken from Melee Hits'))
    expect(looks(item, set)).toEqual([['60% increased Damage taken from Melee Hits', 'orange']])
  })

  it('a Foulborn mutated line shows orange, even one on the list', () => {
    const item = parseItem(kaomWith('Foulborn Unique Modifier', '60% increased Damage taken from Melee Attacks'))
    expect(item.unknownModifiers.map(u => u.mechanic)).toEqual([ModifierMechanic.Foulborn])
    expect(looks(item, set)).toEqual([['60% increased Damage taken from Melee Attacks', 'orange']])
  })

  it('a rare\'s unread line is never grey', () => {
    const item = parseItem(fixture('items/map-valdo.txt'))
    expect(item.unknownModifiers.length).toBeGreaterThan(0)
    expect(looks(item, set).every(([, look]) => look === 'orange')).toBe(true)
  })
})

describe('PoE 2', () => {
  const set = list('poe2')
  afterAll(() => { Data.useGameData('poe1'); useGameReader(null) })
  // Real Berek's Grip (testing/fixtures/poe2): two lines in its old wording,
  // which 1.0 no longer has. Before, both showed grey.
  const BEREK = fixture('poe2/UniqueVariantRing.txt')

  it('Berek\'s Grip\'s old-wording lines show orange', async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
    const item = parseItem(BEREK)
    expect(looks(item, set)).toEqual([
      ['25% of Cold Damage taken as Lightning Damage', 'orange'],
      ['Gain 3(1-4)% of Cold Damage as Extra Lightning Damage', 'orange']
    ])
  })

  it('a known no-trade line shows grey', () => {
    // A unique line the trade site has no stat for (Attack Speed while Leeching got one on 15 Dec 2026).
    expect(set.has('#% increased Grenade Area of Effect')).toBe(true)
    const item = parseItem(BEREK + '\n{ Unique Modifier }\n25% increased Grenade Area of Effect')
    expect(looks(item, set)).toEqual([
      ['25% of Cold Damage taken as Lightning Damage', 'orange'],
      ['Gain 3(1-4)% of Cold Damage as Extra Lightning Damage', 'orange'],
      ['25% increased Grenade Area of Effect', 'grey']
    ])
  })
})

describe('the list file', () => {
  it('keys drop numbers, roll ranges and " — Unscalable Value"', () => {
    expect(noTradeKey('22(15-30)% increased x')).toBe('#% increased x')
    expect(noTradeKey('-5(-10--1) to y — Unscalable Value')).toBe('-# to y')
  })

  it('is fetched once per game, from that game\'s data folder', async () => {
    const urls: string[] = []
    const fetchMock = vi.fn(async (url: string) => {
      urls.push(url)
      return { ok: true, json: async () => ({ built: '', lines: [url.includes('poe2') ? 'two' : 'one'] }) }
    })
    vi.stubGlobal('fetch', fetchMock)
    try {
      Data.useGameData('poe1')
      expect(noTradeList()).toBeNull()
      await vi.waitFor(() => expect(noTradeList()?.has('one')).toBe(true))
      Data.useGameData('poe2')
      await vi.waitFor(() => expect(noTradeList()?.has('two')).toBe(true))
      expect(urls.map(u => u.replace(/^.*data\//, ''))).toEqual(['unique-no-trade.json', 'poe2/unique-no-trade.json'])
    } finally {
      vi.unstubAllGlobals()
      Data.useGameData('poe1')
    }
  })
})
