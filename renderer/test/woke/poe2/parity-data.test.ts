// PoE 2 1.0 data fixes (parity hunt, Dec 2026): the item list's last pass
// (finishItems in scripts/poe2-item-build.mjs: exact repeats out, a renamed
// item's old art, the wiki's uniques the trade site doesn't list yet) and
// corruption.json's shields and traps (1.0's TowerShield / CrestShield /
// Targe / TrapTool item classes). The trade site's placeholder rows stay in
// the data (the trade sync checks it against the site) but out of the lists
// players see: the loot filter's item search and Ctrl+Space.
import { beforeAll, describe, expect, it } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { ItemRarity } from '@/parser'
import { corruptionLookup, readAsk } from '@/web/woke/search/poe2/corruption'
import type { CorruptionFile } from '@/web/woke/search/poe2/corruption'
import type { LookupContext } from '@/web/woke/search/lookups/types'
import { buildCatalog } from '@/web/woke/loot-filter/item-search'
import { buildPoe2Index } from '@/web/woke/search/poe2/cards'
import type { BaseType } from '@/assets/data'
import { finishItems } from '../../../scripts/poe2-item-build.mjs'
import { gearClass } from '../../../scripts/build-poe2-corruption.mjs'
import { parseItem } from '../../helpers/game-data'

const P2 = path.join(__dirname, '../../../public/data/poe2')
const lines = fs.readFileSync(path.join(P2, 'en/items.ndjson'), 'utf8').split(/\r?\n/).filter(Boolean)
const items = lines.map(l => JSON.parse(l))
const json = (f: string) => JSON.parse(fs.readFileSync(path.join(P2, f), 'utf8'))

const row = (name: string, extra: Record<string, unknown> = {}) => ({ name, refName: name, namespace: 'ITEM', icon: '%NOT_FOUND%', tags: [], w: 1, h: 1, ...extra })

describe('PoE 2 item list: last pass', () => {
  it("adds a flask or charm the game has and the trade site doesn't list, with its kind's tags", () => {
    const charm = { kind: 'charm', category: 'Charm', w: 1, h: 1 }
    const out = finishItems([
      row('Dousing Charm', { tags: ['utility_flask', 'flask'], craftable: { category: 'Charm' } }),
      row('Lesser Life Flask', { tags: ['life_flask', 'flask'], craftable: { category: 'Flask' }, h: 2 })
    ], { flasks: { 'Dousing Charm': charm, 'Cleansing Charm': charm, 'Giant Life Flask': { kind: 'life', category: 'Flask', w: 1, h: 2 } } })
    expect(out.find(i => i.name === 'Cleansing Charm')).toEqual({ name: 'Cleansing Charm', refName: 'Cleansing Charm', namespace: 'ITEM', icon: '%NOT_FOUND%', tags: ['utility_flask', 'flask'], craftable: { category: 'Charm' }, w: 1, h: 1 })
    expect(out.find(i => i.name === 'Giant Life Flask')?.tags).toEqual(['life_flask', 'flask'])
    expect(out.filter(i => i.name === 'Dousing Charm')).toHaveLength(1)
  })

  it('drops exact repeats, keeps look-alike lines and the trade site\'s placeholders', () => {
    const dup = row('Spark', { namespace: 'GEM', icon: 'a.png' })
    const out = finishItems([
      row('INCOMPLETE', { namespace: 'UNIQUE', unique: { base: 'Hook Axe' } }),
      row('[DNT] Not Shown To Players'),
      dup, { ...dup },
      row('Ornate Buckler', { armour: { ev: [120, 120] } }),
      row('Ornate Buckler', { armour: { ev: [148, 148] } })
    ])
    expect(out.map(i => i.name)).toEqual(['INCOMPLETE', '[DNT] Not Shown To Players', 'Spark', 'Ornate Buckler', 'Ornate Buckler'])
  })

  it('gives a renamed item its old name\'s art, unless old names disagree', () => {
    const out = finishItems([
      row('Arcane Dirk', { icon: 'dirk.png' }),
      row('Charged Dirk'),
      row('Cold Penetration', { namespace: 'GEM', icon: 'cold.png' }),
      row('Fire Penetration I', { namespace: 'GEM', icon: 'fire.png' }),
      row('Elemental Penetration', { namespace: 'GEM' })
    ], { renamed: { 'Arcane Dirk': 'Charged Dirk', 'Cold Penetration': 'Elemental Penetration', 'Fire Penetration I': 'Elemental Penetration' } })
    expect(out.find(i => i.name === 'Charged Dirk')!.icon).toBe('dirk.png')
    expect(out.find(i => i.name === 'Elemental Penetration')!.icon).toBe('%NOT_FOUND%')
    // The old name stays: the trade site still lists it.
    expect(out.find(i => i.name === 'Arcane Dirk')!.icon).toBe('dirk.png')
  })

  it('adds a wiki unique on a known base, not a removed one or one already listed', () => {
    const base = row('Monument Greaves', { tags: ['str_armour', 'boots'], w: 2, h: 2, craftable: { category: 'Boots' } })
    const listed = row('Ab Aeterno', { namespace: 'UNIQUE', unique: { base: 'Monument Greaves' } })
    const out = finishItems([base, listed], {
      wikiUniques: {
        "Kaom's Roots": { base: 'Monument Greaves' },
        'Ab Aeterno': { base: 'Monument Greaves' },
        'Solar Lance': { base: 'Monument Greaves', removed: true },
        'Nowhere': { base: 'Unknown Base' }
      }
    })
    expect(out.filter(i => i.namespace === 'UNIQUE').map(i => i.name)).toEqual(['Ab Aeterno', "Kaom's Roots"])
    expect(out.find(i => i.name === "Kaom's Roots")).toEqual({
      name: "Kaom's Roots", refName: "Kaom's Roots", namespace: 'UNIQUE', unique: { base: 'Monument Greaves' }, icon: '%NOT_FOUND%', tags: ['str_armour', 'boots'], w: 2, h: 2
    })
  })

  it('the shipped list has no repeats, art across renames, and the wiki\'s 1.0 uniques', () => {
    expect(new Set(lines).size).toBe(lines.length)
    expect(items.find(i => i.name === 'Charged Dirk').icon).toMatch(/^https:\/\/web\.poecdn\.com\//)
    const uniques = json('uniques.json').uniques as Record<string, { base: string, removed?: true }>
    const listed = new Set(items.filter(i => i.namespace === 'UNIQUE').map(i => i.refName))
    const bases = new Set(items.filter(i => i.namespace === 'ITEM').map(i => i.name))
    const missing = Object.entries(uniques).filter(([n, u]) => !u.removed && bases.has(u.base) && !listed.has(n)).map(([n]) => n)
    expect(missing).toEqual([])
    expect(listed.has("Kaom's Roots")).toBe(true)
  })

  it('players never see the placeholders: loot filter item search and Ctrl+Space leave them out', () => {
    const placeholder = (n: string) => n === 'INCOMPLETE' || n.startsWith('[DNT]')
    // They are in the data (the trade site lists them).
    expect(items.filter(i => placeholder(i.name)).length).toBeGreaterThan(20)
    expect(buildCatalog(items as BaseType[]).filter(i => placeholder(i.name))).toEqual([])
    expect(buildPoe2Index(items).entries.filter(e => placeholder(e.name))).toEqual([])
  })
})

describe('PoE 2 price check reads a 1.0 unique the trade site doesn\'t list yet', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })

  it("Kaom's Roots reads as the unique, not an unknown item", () => {
    const item = parseItem([
      'Item Class: Boots',
      'Rarity: Unique',
      "Kaom's Roots",
      'Monument Greaves',
      '--------',
      'Armour: 206',
      '--------',
      'Requires: Level 52, 86 Str',
      '--------',
      'Item Level: 79',
      '--------',
      '+302 to maximum Life',
      'Cannot be Knocked Back',
      'Cannot be Light Stunned',
      'Your speed is unaffected by Slows',
      'Gain 1 Crushing Pressure every 0.25 seconds while stationary, up to a maximum of 10',
      "Consume 1 Crushing Pressure to Trigger Mountain's Wake every 0.20 seconds while moving",
      '--------',
      '"The sky breaks. The wind bends. Water bows before us.',
      'We are of earth and fire. When we move, all else stands still."',
      '- Kaom, the Conqueror'
    ].join('\n'))
    expect(item.rarity).toBe(ItemRarity.Unique)
    expect(item.info).toMatchObject({ namespace: 'UNIQUE', refName: "Kaom's Roots", unique: { base: 'Monument Greaves' } })
    expect(item.category).toBe('Boots')
  })
})

describe('PoE 2 Vaal Orb outcomes on 1.0 shields and traps', () => {
  const file = json('corruption.json') as CorruptionFile
  const look = corruptionLookup(file.enchants)
  const ctx: LookupContext = { price: () => null, items: [], tools: new Set(), divine: 200, now: 0, league: null }

  it("reads 1.0's three shield classes as Shield, and traps", () => {
    expect(['TowerShield', 'CrestShield', 'Targe', 'TrapTool', 'Shield', 'HiddenItem'].map(gearClass)).toEqual(['Shield', 'Shield', 'Shield', 'TrapTool', 'Shield', null])
  })

  it('the shipped file has shield and trap enchantments', () => {
    const on = (cls: string) => file.enchants.filter(e => cls in e.on).map(e => e.text)
    expect(on('Shield')).toContain('+3% to maximum Block chance')
    expect(on('Shield').length).toBeGreaterThanOrEqual(5)
    expect(on('TrapTool')).toContain('(6-8)% increased Attack Speed')
  })

  it('"vaal tower shield" and "vaal trap" answer', () => {
    expect(readAsk('vaal tower shield')?.slot?.id).toBe('shield')
    expect(readAsk('vaal targe')?.slot?.id).toBe('shield')
    const [shield] = look('vaal shield', ctx)
    expect(shield.sections[0].rows!.map(r => r.label)).toContain('+3% to maximum Block chance')
    const [trap] = look('vaal trap', ctx)
    expect(trap.name).toBe('Vaal Orb on Trap')
  })
})
