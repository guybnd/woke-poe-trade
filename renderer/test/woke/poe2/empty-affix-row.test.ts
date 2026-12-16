// The open-affix search, one row per side with room (Guy's pick 2026-12-16:
// the mods sit under Prefixes and Suffixes, and a side with room has a
// "1 empty" chip that adds its row). Every uncorrupted rare gets a row for each
// open side, unticked, in both games; PoE 1 counts a crafted mod's slot as open.
import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { loadGameData, fixture, parseItem } from '../../helpers/game-data'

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
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { POE2_PRICE_ROWS } from '@/web/price-check/filters/poe2/rows'
import { ItemHasEmptyModifier, type StatFilter } from '@/web/price-check/filters/interfaces'
import { rowLabel } from '@/web/price-check/filters/row-label'
import { affixSlots } from '@/web/price-check/filters/create-stat-filters'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }

function openRows (text: string) {
  const out = createPresets(parseItem(text), OPTS)
  const active = out.presets.find(p => p.id === out.active)!
  const rows = active.stats.filter((f): f is StatFilter => !f.group && f.tradeId[0] === 'item.has_empty_modifier')
  const side = (v: ItemHasEmptyModifier) => rows.find(r => r.option?.value === v)
  return { active, rows, prefix: side(ItemHasEmptyModifier.Prefix), suffix: side(ItemHasEmptyModifier.Suffix) }
}

function sentIds (text: string, which: 'prefix' | 'suffix', min?: number) {
  const got = openRows(text)
  const open = got[which]!
  open.disabled = false
  if (min != null) open.roll!.min = min
  return toPoe2Request(createTradeRequest(got.active.filters, got.active.stats)).query.stats.flatMap(g => g.filters)
}

// The app's English string, as the price check has it.
const EN = { t: () => '1 Empty or Crafted Modifier', te: () => true }

// HighDamageRareItem: three prefixes and three suffixes; drop lines to open slots.
const FULL = 'poe2/HighDamageRareItem.txt'
function withoutBlock (text: string, header: RegExp) {
  const lines = text.split(/\r?\n/)
  const at = lines.findIndex(l => header.test(l))
  let end = at + 1
  while (end < lines.length && !lines[end].startsWith('{') && lines[end] !== '--------') end++
  lines.splice(at, end - at)
  return lines.join('\n')
}

describe('PoE 2: the open-affix rows', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
    usePoe2PriceRows(POE2_PRICE_ROWS)
  })
  afterAll(async () => {
    usePoe2PriceRows(null)
    useGameReader(null)
    Data.useGameData('poe1')
    await Data.init('en')
  })

  it('two prefixes and three suffixes: a "1 Empty Prefix" row, unticked, and no suffix row', () => {
    const text = fixture('poe2/RareRingResLife.txt')
    expect(affixSlots(parseItem(text))).toEqual({ prefix: { used: 2, max: 3, open: 1 }, suffix: { used: 3, max: 3, open: 0 } })
    const { rows, prefix } = openRows(text)
    expect(rows).toHaveLength(1)
    expect(prefix).toMatchObject({ text: '1 Empty Prefix', disabled: true })
    expect(prefix!.hidden).toBeFalsy()
  })

  it('a fractured rare with a prefix open gets the prefix row', () => {
    expect(openRows(fixture('poe2/FracturedFireResBody.txt')).prefix).toBeDefined()
  })

  it('three prefixes, one suffix: "1 Empty Suffix", sent as at least one empty suffix', () => {
    const { rows, suffix } = openRows(fixture('poe2/RareItem.txt'))
    expect(rows.map(r => r.text)).toEqual(['1 Empty Suffix'])
    expect(affixSlots(parseItem(fixture('poe2/RareItem.txt')))!.suffix).toEqual({ used: 1, max: 3, open: 2 })
    expect(suffix?.roll).toMatchObject({ min: 1 })
    const sent = sentIds(fixture('poe2/RareItem.txt'), 'suffix').find(f => f.id === 'pseudo.pseudo_number_of_empty_suffix_mods')
    expect(sent).toMatchObject({ value: { min: 1 }, disabled: false })
  })

  // Guy, 2026-12-16: "doesnt let me change the number either".
  it('the count is the min box: 2 searches at least two empty suffixes, and the row says so', () => {
    const { suffix } = openRows(fixture('poe2/RareItem.txt'))
    expect(rowLabel(EN, suffix!.tradeId[0], suffix!.text, suffix!.roll)).toBe('1 Empty Suffix')
    suffix!.roll!.min = 2
    expect(rowLabel(EN, suffix!.tradeId[0], suffix!.text, suffix!.roll)).toBe('2 Empty Suffixes')
    const sent = sentIds(fixture('poe2/RareItem.txt'), 'suffix', 2).find(f => f.id === 'pseudo.pseudo_number_of_empty_suffix_mods')
    expect(sent).toMatchObject({ value: { min: 2 }, disabled: false })
  })

  it('an emptied min box searches one, as before', () => {
    const sent = sentIds(fixture('poe2/RareItem.txt'), 'suffix', '' as unknown as number).find(f => f.id === 'pseudo.pseudo_number_of_empty_suffix_mods')
    expect(sent).toMatchObject({ value: { min: 1 } })
  })

  // Guy's pick: one line per side, so both can be searched for at once.
  it('both sides open: a prefix row and a suffix row; ticking both sends both counts, no either-side count', () => {
    let text = fixture(FULL)
    text = withoutBlock(text, /^\{ Prefix Modifier/)
    text = withoutBlock(text, /^\{ Suffix Modifier/)
    const { active, rows, prefix, suffix } = openRows(text)
    expect(rows.map(r => r.text)).toEqual(['1 Empty Prefix', '1 Empty Suffix'])
    prefix!.disabled = false
    suffix!.disabled = false
    const ids = toPoe2Request(createTradeRequest(active.filters, active.stats)).query.stats.flatMap(g => g.filters).map(f => f.id)
    expect(ids).toContain('pseudo.pseudo_number_of_empty_prefix_mods')
    expect(ids).toContain('pseudo.pseudo_number_of_empty_suffix_mods')
    expect(ids).not.toContain('pseudo.pseudo_number_of_empty_affix_mods')
  })

  it('unticked rows send nothing', () => {
    const { active } = openRows(fixture('poe2/RareItem.txt'))
    const ids = toPoe2Request(createTradeRequest(active.filters, active.stats)).query.stats.flatMap(g => g.filters)
    expect(ids.filter(f => f.id.includes('empty') && !f.disabled)).toEqual([])
  })

  it('a full rare (3 + 3) has no row', () => {
    expect(openRows(fixture(FULL)).rows).toEqual([])
  })

  it('a corrupted rare with room has no row, but still counts its sides', () => {
    const text = fixture('poe2/RareRingResLife.txt') + '\n--------\nCorrupted'
    expect(openRows(text).rows).toEqual([])
    expect(affixSlots(parseItem(text))?.prefix.used).toBe(2)
  })
  // Bug hunt 16 Dec: a rare jewel or tablet holds 2 prefixes and 2 suffixes, not 3 and 3.
  it('a full rare tablet (2 + 2) has no row; one suffix off opens the suffix side', () => {
    const full = fixture('poe2/TabletRareRemnant.txt')
    expect(openRows(full).rows).toEqual([])
    expect(openRows(withoutBlock(full, /^\{ Suffix Modifier/)).rows.map(r => r.text)).toEqual(['1 Empty Suffix'])
  })

  it('a full rare jewel (2 + 2) has no row; 2 prefixes and 1 suffix opens the suffix side', () => {
    const jewel = (suffixes: string) => `Item Class: Jewels
Rarity: Rare
Grim Glimmer
Sapphire
--------
Item Level: 80
--------
{ Prefix Modifier "Hale" (Tier: 1) }
10(8-12)% increased maximum Life
{ Prefix Modifier "Mystic" (Tier: 1) }
12(10-15)% increased maximum Mana
${suffixes}`
    const fire = '{ Suffix Modifier "of the Kiln" (Tier: 1) }\n+15(12-16)% to Fire Resistance'
    const cold = '{ Suffix Modifier "of the Floe" (Tier: 1) }\n+15(12-16)% to Cold Resistance'
    const two = parseItem(jewel(`${fire}\n${cold}`))
    expect(two.newMods.filter(m => m.info.generation).length, 'all four mods read').toBe(4)
    expect(openRows(jewel(`${fire}\n${cold}`)).rows).toEqual([])
    expect(openRows(jewel(fire)).rows.map(r => r.text)).toEqual(['1 Empty Suffix'])
  })
})

describe('PoE 1: the open-affix rows', () => {
  beforeAll(loadGameData)

  it('a rare with its prefix open shows a "1 Empty or Crafted Prefix" row, unticked', () => {
    const { rows, prefix } = openRows(fixture('items/rare-ring.txt'))
    expect(rows).toHaveLength(1)
    expect(prefix?.text).toBe('1 Empty or Crafted Prefix')
    expect(prefix?.hidden).toBeFalsy()
    expect(prefix?.disabled).toBe(true)
    expect(rowLabel(EN, prefix!.tradeId[0], prefix!.text, prefix!.roll)).toBe('1 Empty or Crafted Prefix')
  })

  it('two slots open, one each side: a row for each (before, PoE 1 offered nothing then)', () => {
    const text = withoutBlock(fixture('items/rare-ring.txt'), /^\{ Suffix Modifier "of Tzteosh"/)
    expect(affixSlots(parseItem(text))).toEqual({ prefix: { used: 2, max: 3, open: 1 }, suffix: { used: 2, max: 3, open: 1 } })
    expect(openRows(text).rows.map(r => r.text)).toEqual(['1 Empty or Crafted Prefix', '1 Empty or Crafted Suffix'])
  })

  it('a crafted mod\'s slot counts as open', () => {
    const text = fixture('items/rare-ring.txt').replace('{ Prefix Modifier "Rotund" (Tier: 3) — Life }', '{ Master Crafted Prefix Modifier "Upgraded" (Rank: 1) — Life }')
    const item = parseItem(text)
    expect(item.newMods.some(m => m.info.type === 'crafted'), 'read as crafted').toBe(true)
    expect(affixSlots(item)!.prefix).toEqual({ used: 2, max: 3, open: 2 })
  })

  function sent (min?: number) {
    const { active, prefix } = openRows(fixture('items/rare-ring.txt'))
    prefix!.disabled = false
    if (min != null) prefix!.roll!.min = min
    return { open: prefix!, stats: createTradeRequest(active.filters, active.stats).query.stats }
  }
  // rare-ring.txt's open slot is a prefix: the search counts prefixes.
  const EMPTY = 'pseudo.pseudo_number_of_empty_prefix_mods'
  const CRAFTED = 'pseudo.pseudo_number_of_crafted_prefix_mods'

  it('a count of 1 sends the same search as before (one slot open, or a craft to take off)', () => {
    const groups = sent().stats.filter(g => g.filters.some(f => f.id === EMPTY))
    expect(groups).toHaveLength(2)
    expect(groups.every(g => g.type === 'count' && g.value?.min === 1 && g.value?.max === 1)).toBe(true)
  })

  it('a count of 2: two empty, or one empty and a craft; the row reads 2', () => {
    const { open, stats } = sent(2)
    expect(rowLabel(EN, open.tradeId[0], open.text, open.roll)).toBe('2 Empty or Crafted Prefixes')
    const groups = stats.filter(g => g.filters.some(f => f.id === EMPTY))
    expect(groups).toHaveLength(2)
    const either = groups.find(g => g.type === 'count')!
    expect(either.value).toMatchObject({ min: 1 })
    expect(either.filters).toEqual([
      expect.objectContaining({ id: EMPTY, value: { min: 2 } }),
      expect.objectContaining({ id: CRAFTED, value: { min: 1 } })
    ])
    expect(groups.find(g => g.type === 'and')!.filters).toEqual([expect.objectContaining({ id: EMPTY, value: { min: 1, max: undefined } })])
  })

  // The one-slot search matches copies with exactly one open slot: an item with
  // more room on that side searches for at least one instead.
  it('a crafted prefix and an empty one (2 open): at least one empty or crafted prefix', () => {
    const text = fixture('items/rare-ring.txt').replace('{ Prefix Modifier "Rotund" (Tier: 3) — Life }', '{ Master Crafted Prefix Modifier "Upgraded" (Rank: 1) — Life }')
    const { active, prefix } = openRows(text)
    expect(prefix?.roll?.default.max).toBe(2)
    prefix!.disabled = false
    const groups = createTradeRequest(active.filters, active.stats).query.stats.filter(g => g.filters.some(f => f.id === EMPTY))
    expect(groups).toHaveLength(1)
    expect(groups[0]).toMatchObject({ type: 'count', value: { min: 1 } })
    expect(groups[0].value?.max).toBeUndefined()
    expect(groups[0].filters).toEqual([
      expect.objectContaining({ id: EMPTY, value: { min: 1 } }),
      expect.objectContaining({ id: CRAFTED, value: { min: 1 } })
    ])
  })

  it("a Korean or Russian label's count changes too", () => {
    const ko = { t: () => '비었거나 작업대 모드 1', te: () => true }
    const ru = { t: () => '1 свободное или ремесленное свойство', te: () => true }
    expect(rowLabel(ko, 'item.has_empty_modifier', '1 Empty or Crafted Modifier', { min: 3 })).toBe('비었거나 작업대 모드 3')
    expect(rowLabel(ru, 'item.has_empty_modifier', '1 Empty or Crafted Modifier', { min: 3 })).toBe('3 свободное или ремесленное свойство')
  })
})
