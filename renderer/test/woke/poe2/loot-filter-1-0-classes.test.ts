// PoE 2 1.0's gear classes and item lists in the loot filter: shields split
// into Tower Shields, Targes and Crest Shields, and swords, daggers and axes
// drop. The lists come from the item data (item-lists2.ts); every class and
// ranked base in them must be one the 1.0 game has (filter-names.json, read
// from its files).
import fs from 'fs'
import path from 'path'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { readLists2 } from '@/web/woke/loot-filter/item-lists2'
import type { Poe2DataItem } from '@/web/woke/loot-filter/item-lists2'
import { gearClassOf } from '@/web/woke/loot-filter/gear-classes2'
import ranks from '@/web/woke/loot-filter/poe2/shadow/base-ranks2.json'
import { NAMES as names, poe2Filter, setupPoe2Filter, teardownPoe2Filter, verdict } from '../../helpers/poe2/poe2-filter'

const DATA = path.join(__dirname, '../../../public/data/poe2')
const items = fs.readFileSync(path.join(DATA, 'en/items.ndjson'), 'utf8').trim().split('\n').map(l => JSON.parse(l) as Poe2DataItem)
const lists = readLists2(items)

beforeAll(setupPoe2Filter, 60_000)
afterAll(teardownPoe2Filter)

describe('PoE 2 1.0 gear classes', () => {
  it('shields go by their 1.0 class, from the base tags', () => {
    const tagsOf = (n: string) => items.find(i => i.name === n)!.tags
    expect(gearClassOf('Shield', 'Aged Tower Shield', tagsOf('Aged Tower Shield'))).toBe('Tower Shields')
    expect(gearClassOf('Shield', 'Aureate Targe', tagsOf('Aureate Targe'))).toBe('Targes')
    expect(gearClassOf('Shield', 'Blacksteel Crest Shield', tagsOf('Blacksteel Crest Shield'))).toBe('Crest Shields')
    expect(lists.gear.has('Shields')).toBe(false)
    expect(lists.gear.get('Tower Shields')).toContain('Aged Tower Shield')
    expect(lists.gear.get('Targes')).toContain('Aureate Targe')
    expect(lists.gear.get('Crest Shields')).toContain('Blacksteel Crest Shield')
  })

  it('swords, daggers and axes are gear classes (they drop in 1.0)', () => {
    expect(lists.gear.get('Daggers')).toContain('Arcane Dirk')
    expect(lists.gear.get('One Hand Swords')).toContain('Broadsword')
    expect(lists.gear.get('Two Hand Swords')).toContain('Ancestral Sword')
    expect(lists.gear.get('One Hand Axes')).toContain('Battle Axe')
    expect(lists.gear.get('Two Hand Axes')).toContain('Arched Greataxe')
  })

  it('every gear class the pages use is a class the 1.0 game has', () => {
    const unknown = [...lists.gear.keys()].filter(c => !names.classes.has(c))
    expect(unknown).toEqual([])
  })

  it('a rare Tower Shield is taken by the rares rule', () => {
    const tower = ['Item Class: Tower Shields', 'Rarity: Rare', 'Doom Ward', 'Aged Tower Shield', '--------', 'Item Level: 82']
    expect(verdict(poe2Filter('3-STRICT'), tower, 79)).toMatchObject({ visibility: 'Show', type: 'woke->rest', tier: 'rares' })
  })

  it("ranks only bases the PoE 2 data or the game's own base list knows", () => {
    // The game refuses a filter naming a base it doesn't have.
    const known = new Set([...items.map(i => i.name), ...names.bases])
    for (const [k, list] of Object.entries(ranks)) {
      if (Array.isArray(list)) expect((list as string[]).filter(n => !known.has(n)), k).toEqual([])
    }
  })
})

describe('PoE 2 item lists', () => {
  it('reads PoE 2 items into groups', () => {
    expect(lists.currency).toContain('Divine Orb')
    expect(lists.currency).not.toContain('Breach Splinter')
    expect(lists.splinters).toContain('Breach Splinter')
    expect(lists.omens.length).toBeGreaterThan(20)
    expect(lists.lineage).toContain("Ailith's Chimes")
    expect(lists.wombgifts).toEqual(expect.arrayContaining(['Banded Wombgift', 'Revelatory Wombgift']))
    expect(lists.uncut).toContain('Uncut Skill Gem')
    expect(lists.uncut.some(n => /Level/.test(n))).toBe(false)
    expect(lists.waystoneTiers).toEqual(Array.from({ length: 16 }, (_, i) => i + 1))
    expect(lists.gear.get('Body Armours')?.length).toBeGreaterThan(50)
    expect(lists.uniquesOn.get('Grand Cuisses')).toContain('Ab Aeterno')
  })
})
