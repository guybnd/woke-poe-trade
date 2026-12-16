// Player request (2026-12-16): PoE 2's price check should always offer the
// open-affix search ("meta search for empty pre / suff / mods"), not only on a
// rare with exactly one slot open, and not folded away with the hidden rows.
// PoE 2: shown on any uncorrupted rare with room, on the open side, unticked.
// PoE 1 keeps its one-open-slot, crafted-counting row, now shown too.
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
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }

function openRow (text: string) {
  const out = createPresets(parseItem(text), OPTS)
  const active = out.presets.find(p => p.id === out.active)!
  const open = active.stats.find((f): f is StatFilter => !f.group && f.tradeId[0] === 'item.has_empty_modifier')
  return { active, open }
}

function sentIds (text: string) {
  const { active, open } = openRow(text)
  open!.disabled = false
  return toPoe2Request(createTradeRequest(active.filters, active.stats)).query.stats.flatMap(g => g.filters)
}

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

describe('PoE 2: the open-affix row', () => {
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

  it('one prefix open: shown, unticked, on prefix', () => {
    const { open } = openRow(fixture('poe2/RareRingResLife.txt'))
    expect(open).toBeDefined()
    expect(open!.hidden).toBeFalsy()
    expect(open!.disabled).toBe(true)
    expect(open!.option?.value).toBe(ItemHasEmptyModifier.Prefix)
  })

  it('a fractured rare with a prefix open gets it too', () => {
    const { open } = openRow(fixture('poe2/FracturedFireResBody.txt'))
    expect(open?.option?.value).toBe(ItemHasEmptyModifier.Prefix)
  })

  it('two suffixes open (3 prefixes, 1 suffix): on suffix, sent as at least one empty suffix', () => {
    const { open } = openRow(fixture('poe2/RareItem.txt'))
    expect(open?.hidden).toBeFalsy()
    expect(open?.option?.value).toBe(ItemHasEmptyModifier.Suffix)
    const sent = sentIds(fixture('poe2/RareItem.txt')).find(f => f.id === 'pseudo.pseudo_number_of_empty_suffix_mods')
    expect(sent).toMatchObject({ value: { min: 1 }, disabled: false })
  })

  it('both sides open: either side, sent as at least one empty affix', () => {
    let text = fixture(FULL)
    text = withoutBlock(text, /^\{ Prefix Modifier/)
    text = withoutBlock(text, /^\{ Suffix Modifier/)
    const { open } = openRow(text)
    expect(open?.option?.value).toBe(ItemHasEmptyModifier.Any)
    const sent = sentIds(text).find(f => f.id === 'pseudo.pseudo_number_of_empty_affix_mods')
    expect(sent).toMatchObject({ value: { min: 1 }, disabled: false })
  })

  it('a full rare (3 + 3) has no row', () => {
    expect(openRow(fixture(FULL)).open).toBeUndefined()
  })

  it('a corrupted rare with room has no row', () => {
    expect(openRow(fixture('poe2/RareRingResLife.txt') + '\n--------\nCorrupted').open).toBeUndefined()
  })
  // Bug hunt 16 Dec: a rare jewel or tablet holds 2 prefixes and 2 suffixes, not 3 and 3.
  it('a full rare tablet (2 + 2) has no row; one suffix off opens the suffix side', () => {
    const full = fixture('poe2/TabletRareRemnant.txt')
    expect(openRow(full).open).toBeUndefined()
    const { open } = openRow(withoutBlock(full, /^\{ Suffix Modifier/))
    expect(open?.option?.value).toBe(ItemHasEmptyModifier.Suffix)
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
    expect(openRow(jewel(`${fire}\n${cold}`)).open).toBeUndefined()
    expect(openRow(jewel(fire)).open?.option?.value).toBe(ItemHasEmptyModifier.Suffix)
  })
})

describe('PoE 1: the open-affix row', () => {
  beforeAll(loadGameData)

  it('a rare with one slot open shows its "1 Empty or Crafted Modifier" row, unticked', () => {
    const { open } = openRow(fixture('items/rare-ring.txt'))
    expect(open?.text).toBe('1 Empty or Crafted Modifier')
    expect(open?.hidden).toBeFalsy()
    expect(open?.disabled).toBe(true)
  })
})
