// PoE 2's Augment lines (socketed runes and soul cores) in the price check (Guy's
// picks 2026-12-19, WOKEPOET-1101): a rune chip can be excluded (a Not group on the
// trade site's rune.stat_* line), "Add a mod" offers Augment lines and finds them by
// the rune's name, and the hover names the runes behind a line. PoE 1 has none of it.
// Real items: ArmourHighValueRareItem (three Greater Iron Runes, "54% increased
// Armour, Evasion and Energy Shield (rune)").
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', widgets: [], woke: { off: [] } }),
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))

/* eslint-disable import-x/first */
import { ItemCategory } from '@/parser'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { POE2_PRICE_ROWS } from '@/web/price-check/filters/poe2/rows'
import { createFilters } from '@/web/price-check/filters/create-item-filters'
import { isChipRow, itemChip } from '@/web/price-check/filters/item-chips'
import { addGroup } from '@/web/price-check/filters/added-groups'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
import { addedModFrom, buildAddIndex, kindCounts, searchAddIndex, type AddEntry } from '@/web/woke/price-insight/add-mod-search'
import { augmentTip, runeLines, runesGiving } from '@/web/woke/price-insight/augment-runes'
import { exclude, include } from '@/web/woke/price-insight/pseudo-split'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }
const AES = '#% increased Armour, Evasion and Energy Shield'
const AES_RUNE = 'rune.stat_3523867985'

describe('PoE 1: no Augment lines', () => {
  beforeAll(async () => {
    Data.useGameData('poe1')
    await Data.init('en')
  })
  it('no stat has a rune id and no item gives a rune line, so Add a mod offers no Augment', () => {
    const index = buildAddIndex(Data.STATS_ITERATOR(''))
    expect(index.some(e => e.ids.rune)).toBe(false)
    expect(runeLines(ItemCategory.BodyArmour)).toEqual([])
    expect(kindCounts(index, 'armour evasion energy').rune).toBe(0)
    expect(searchAddIndex(index, 'iron rune', 'all', 12, runeLines(ItemCategory.BodyArmour))).toEqual([])
  })
})

describe('PoE 2: Augment lines', () => {
  let index: AddEntry[]
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
    usePoe2PriceRows(POE2_PRICE_ROWS)
    index = buildAddIndex(Data.STATS_ITERATOR(''))
  })
  afterAll(async () => {
    usePoe2PriceRows(null)
    useGameReader(null)
    Data.useGameData('poe1')
    await Data.init('en')
  })

  it('Add a mod lists the Augment copy of a line beside its Explicit one', () => {
    const hits = searchAddIndex(index, 'armour evasion energy', 'all')
    expect(hits.some(h => h.entry.ref === AES && h.kind === 'rune')).toBe(true)
    expect(hits.some(h => h.entry.ref === AES && h.kind === 'explicit')).toBe(true)
    expect(kindCounts(index, 'armour evasion energy').rune).toBeGreaterThan(0)
  })

  it('"iron rune" finds the line Iron Rune gives on this gear, plain rune first, its value as min', () => {
    const body = searchAddIndex(index, 'iron rune', 'all', 12, runeLines(ItemCategory.BodyArmour))
    expect(body[0]).toMatchObject({ kind: 'rune', entry: { ref: AES }, rune: { rune: 'Iron Rune', value: 16, line: '16% increased Armour, Evasion and Energy Shield' } })
    expect(body.filter(h => h.rune).map(h => h.rune!.rune)).toEqual(expect.arrayContaining(['Lesser Iron Rune', 'Greater Iron Rune', 'Perfect Iron Rune']))
    expect(addedModFrom(body[0].entry, 'rune').tradeId).toEqual([AES_RUNE])
    // On a mace the same rune gives Physical Damage, on a wand Spell Damage.
    const mace = searchAddIndex(index, 'iron rune', 'rune', 12, runeLines(ItemCategory.OneHandedMace))
    expect(mace[0].rune).toMatchObject({ rune: 'Iron Rune', ref: '#% increased Physical Damage' })
    const wand = searchAddIndex(index, 'iron rune', 'rune', 12, runeLines(ItemCategory.Wand))
    expect(wand[0].rune).toMatchObject({ rune: 'Iron Rune', ref: '#% increased Spell Damage' })
  })

  it('an Augment line in a Not group reaches the trade2 request', () => {
    const item = parseItem(fixture('poe2/ArmourHighValueRareItem.txt'))
    const filters = createFilters(item, OPTS)
    const hit = searchAddIndex(index, 'iron rune', 'rune', 12, runeLines(item.category))[0]
    const mod = addedModFrom(hit.entry, 'rune', { group: Data.STAT_BY_REF_V2(hit.entry.ref), category: item.category })
    const not = addGroup(filters, 'not')
    mod.group = not.id
    filters.addedMods = [mod]
    const req = toPoe2Request(createTradeRequest(filters, []))
    expect(req.query.stats.find(g => g.type === 'not')!.filters).toContainEqual(expect.objectContaining({ id: AES_RUNE }))
  })

  it('an excluded rune chip says Not and searches as a Not line, and comes back as it was', () => {
    const item = parseItem(fixture('poe2/ArmourHighValueRareItem.txt'))
    const out = createPresets(item, OPTS)
    const stats = out.presets.find(p => p.id === out.active)!.stats
    const rune = stats.filter(isChipRow).find(f => f.origin === 'rune')!
    expect(rune.tradeId).toEqual([AES_RUNE])
    expect(itemChip(rune).kind).toBe('Rune')

    exclude(rune)
    expect(itemChip(rune).kind).toBe('Not')
    // Unticked as a row it searches nothing, so the chip stops saying Not.
    rune.disabled = true
    expect(itemChip(rune).kind).toBe('Rune')
    rune.disabled = false
    const req = toPoe2Request(createTradeRequest(createFilters(item, OPTS), stats))
    const not = req.query.stats.find(g => g.type === 'not')!
    expect(not.filters).toContainEqual(expect.objectContaining({ id: AES_RUNE }))
    // Without a range: no listing with the line, however much of it.
    expect(not.filters.find(f => f.id === AES_RUNE)!.value?.min).toBeUndefined()
    expect(req.query.stats[0].filters.some(f => f.id === AES_RUNE)).toBe(false)

    include(rune)
    expect(rune.not).toBeUndefined()
    expect(rune.disabled).toBe(true)
    expect(itemChip(rune).kind).toBe('Rune')
  })

  it('the hover names every rune that gives the line on this gear', () => {
    const names = runesGiving(AES, ItemCategory.BodyArmour)
    expect(names).toEqual(expect.arrayContaining(['Lesser Iron Rune', 'Iron Rune', 'Greater Iron Rune', 'Perfect Iron Rune']))
    expect(augmentTip(AES, ItemCategory.BodyArmour, true)).toMatch(/^Leaves out listings with this line from a rune or soul core\.\nGiven by .*Iron Rune/)
    expect(augmentTip(AES, ItemCategory.BodyArmour, false)).toMatch(/^A line from a rune or soul core/)
  })
})
