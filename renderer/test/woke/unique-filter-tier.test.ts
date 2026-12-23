// The price check side list's Loot filter line: which tier the active filter
// puts a checked unique in.
import fs from 'fs'
import path from 'path'
import { describe, it, expect, beforeAll } from 'vitest'
import { shallowRef } from 'vue'
import { parseClipboard } from '@/parser'
import type { ParsedItem } from '@/parser'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import { atPlace, uniqueTier } from '@/web/woke/loot-filter/unique-tier'
import { dropTierWord, rankOnBase } from '@/web/woke/loot-filter/drop-tier'
import type { LootFilterStore } from '@/web/woke/loot-filter/store'
import { loadGameData } from '../helpers/game-data'

const ITEMS = path.join(__dirname, '../../../testing/fixtures/items')
const item = (file: string): ParsedItem => parseClipboard(fs.readFileSync(path.join(ITEMS, file), 'utf8').replace(/\r\n/g, '\n'))._unsafeUnwrap()

const fakeStore = (doc: FilterDoc): LootFilterStore => ({
  doc: shallowRef(doc),
  areaLevel: shallowRef(null),
  config: { fallbackAreaLevel: 83 }
}) as unknown as LootFilterStore

const SMALL = parseFilter([
  'Show # $type->woke->rest $tier->uniques',
  '\tRarity Unique',
  '\tSetFontSize 45',
  '\tSetBackgroundColor 175 96 37 255',
  ''
].join('\n'))

beforeAll(async () => { await loadGameData() })

describe('drop tier words and rank on a base', () => {
  const tiers = { A: 0, B: 3, C: 5, D: 3 }
  it('names tiers as the game labels them', () => {
    expect(dropTierWord(0)).toBe('extremely rare')
    expect(dropTierWord(2)).toBe('very rare')
    expect(dropTierWord(5)).toBe('common')
  })
  it('says where a unique stands among its base\'s uniques', () => {
    expect(rankOnBase('A', 'Ring', ['A', 'B', 'C'], tiers)).toBe('rarest of 3 on Ring')
    expect(rankOnBase('C', 'Ring', ['A', 'B', 'C'], tiers)).toBe('most common of 3 on Ring')
    expect(rankOnBase('B', 'Ring', ['A', 'B', 'C'], tiers)).toBe('3 on Ring: T0 to T5')
    expect(rankOnBase('B', 'Ring', ['B', 'D'], tiers)).toBe('all 2 on Ring are T3')
    expect(rankOnBase('B', 'Ring', ['B', 'X'], tiers)).toBeNull()
  })
  it('the shipped table names real uniques with tiers 0 to 5', () => {
    const table = JSON.parse(fs.readFileSync(path.join(__dirname, '../../public/data/tips/unique-drop-tiers.json'), 'utf8')) as Record<string, number>
    expect(Object.keys(table).length).toBeGreaterThan(600)
    expect(table.Headhunter).toBe(0)
    expect(table["Wurm's Molt"]).toBe(5)
    expect(Object.values(table).every(t => Number.isInteger(t) && t >= 0 && t <= 5)).toBe(true)
  })
})

describe('unique filter tier', () => {
  it('reads the rule from the filter, with its look', () => {
    const t = uniqueTier(fakeStore(SMALL), item('unique-kaoms-heart.txt'))!
    expect(t.short).toBe('Everything else')
    expect(t.where).toBe('Everything else › Uniques')
    expect(t.rule).toEqual({ type: 'woke->rest', tier: 'uniques' })
    expect(t.actions.some(a => a.key === 'SetBackgroundColor')).toBe(true)
  })

  it('a rule of the filter itself is never "Your rule": a step reads by its name and place', () => {
    const of = (type: string, tier: string) => uniqueTier(fakeStore(parseFilter([`Show # $type->${type} $tier->${tier}`, '\tRarity Unique', ''].join('\n'))), item('unique-kaoms-heart.txt'))!
    const step = of('woke->currency', 's3')
    expect(step.short).toBe('Decent')
    const placed = atPlace(step, { cat: 'uniques', catName: 'Uniques', name: "Kaom's Heart", label: 'Loot › Uniques, Decent' })
    expect(placed.where).toBe('Loot › Uniques, Decent')
    expect(placed.rule).toEqual({ type: 'woke->currency', tier: "cat:uniques:Kaom's Heart" })
    expect(atPlace(step, null)).toBe(step)
    for (const type of ['woke->rest', 'woke->levelling', 'woke->weights', 'woke->preset']) expect(of(type, 'x').short, type).not.toBe('Your rule')
    expect(of('woke->rule', 'r1').short).toBe('Your rule')
  })

  it('an own rule and the safety net read as such, and keep Go to rule', () => {
    const own = parseFilter(['Show # $type->woke->own $tier->e1', '\tRarity Unique', '\tBaseType == "Glorious Plate"', ''].join('\n'))
    const t = uniqueTier(fakeStore(own), item('unique-kaoms-heart.txt'))!
    expect(t.short).toBe('Your rule')
    expect(t.rule).toEqual({ type: 'woke->own', tier: 'e1' })
    const net = parseFilter(['Show # $type->woke->safety $tier->net', '\tRarity Unique', ''].join('\n'))
    const s = uniqueTier(fakeStore(net), item('unique-kaoms-heart.txt'))!
    expect(s.short).toBe('Safety net')
    expect(s.safety).toBe(true)
  })

  it('a unique checked by name (no copied text) still reads its rule', () => {
    const real = item('unique-kaoms-heart.txt')
    const byName = { ...real, rawText: 'VIRTUAL_ITEM' } as ParsedItem
    const t = uniqueTier(fakeStore(SMALL), byName)!
    expect(t.rule).toEqual({ type: 'woke->rest', tier: 'uniques' })
  })

  it('shows nothing without a filter or for an item that is not unique', () => {
    expect(uniqueTier(null, item('unique-kaoms-heart.txt'))).toBeNull()
    const rare = parseClipboard('Item Class: Rings\nRarity: Rare\nDoom Loop\nRuby Ring\n--------\nItem Level: 80\n')._unsafeUnwrap()
    expect(uniqueTier(fakeStore(SMALL), rare)).toBeNull()
  })
})
