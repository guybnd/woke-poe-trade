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
import { augmentClasses, augmentIdsOffItem, augmentTip, runeIcon, runeLines, runesGiving } from '@/web/woke/price-insight/augment-runes'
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
    expect(augmentIdsOffItem(ItemCategory.Shield).size).toBe(0)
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

  it('a rune tile wears the art of a rune that gives its number, alone or a few of it', () => {
    const item = { category: ItemCategory.BodyArmour }
    const a = (rune: string, value: number) => ({ name: rune, icon: rune, augment: [{ categories: ['Body Armour'], string: AES, values: [value] }] })
    const all = [a('small', 14), a('mid', 16), a('big', 18)]
    expect(runeIcon(AES, 16, item, all)).toBe('mid')
    expect(runeIcon(AES, 54, item, all)).toBe('big')
    expect(runeIcon(AES, 33, item, all)).toBe('small') // mixed runes: any that gives the line
    expect(runeIcon('nothing gives this', 5, item, all)).toBeUndefined()
    expect(runeIcon(AES, 54, item)).toMatch(/^https:/)
  })

  // Rune lines by the item: the game's "Shields" are bucklers too, and some lines
  // name a shield's kind (Parrying: bucklers + targes; Other: tower + crest).
  // Each checked on the live trade site (22 Dec 2026): Rune of Vitality's block
  // line on bucklers (2 listings), Idol of Greust's Deflection on bucklers (44)
  // and Armour to Elemental on shields (372); a weapon rune line on shields (0).
  describe('Augment lines fit the item', () => {
    const BLOCK = 'rune.stat_1678831767' // Rune of Vitality, Shields
    const ARMOUR_ELE = 'rune.stat_3362812763' // Idol of Greust, tower + crest
    const DEFLECT = 'rune.stat_3033371881' // Idol of Greust, buckler + targe
    const COLD_HIT = 'rune.stat_1037193709' // Glacial Rune, martial weapons
    const ids = (lines: ReturnType<typeof runeLines>) => new Set(lines.flatMap(l => l.tradeId ?? []))
    const svalinn = () => parseItem(fixture('poe2/SvalinnTowerShield.txt'))

    it('a shield\'s kind comes from its base, a unique\'s from its base too', () => {
      expect(augmentClasses(svalinn())).toEqual(['Shield', 'Tower Shield'])
      expect(augmentClasses(parseItem(fixture('poe2/RareGoldenTarge.txt')))).toEqual(['Shield', 'Targe'])
      expect(augmentClasses(parseItem(fixture('poe2/RareBlazonCrestShield.txt')))).toEqual(['Shield', 'Crest Shield'])
      // No base to read: every kind, so nothing is hidden wrongly.
      expect(augmentClasses(ItemCategory.Shield)).toEqual(['Shield', 'Targe', 'Tower Shield', 'Crest Shield'])
      expect(augmentClasses(parseItem(fixture('poe2/RareBuckler.txt')))).toEqual(['Buckler'])
    })

    it('Svalinn (tower shield) gets shield and tower lines, not parrying or weapon ones', () => {
      const got = ids(runeLines(svalinn()))
      expect(got.has(BLOCK)).toBe(true)
      expect(got.has(ARMOUR_ELE)).toBe(true)
      expect(got.has(DEFLECT)).toBe(false)
      expect(got.has(COLD_HIT)).toBe(false)
      // Each rune shows the line it gives on a shield, with the game's sign.
      const lines = runeLines(svalinn())
      expect(lines.find(l => l.rune === 'Rune of Vitality')!.line).toBe('Recover 15 Life when you Block')
      expect(lines.find(l => l.rune === 'Glacial Rune')!.line).toBe('+14% to Cold Resistance')
      expect(lines.find(l => l.rune === 'Adept Rune')!.line).toBe('+9 to Dexterity')
    })

    it('a targe gets the parrying line, not the tower one; a buckler gets the shields\' lines', () => {
      const targe = ids(runeLines(parseItem(fixture('poe2/RareGoldenTarge.txt'))))
      expect([targe.has(DEFLECT), targe.has(ARMOUR_ELE), targe.has(BLOCK)]).toEqual([true, false, true])
      const buckler = ids(runeLines(parseItem(fixture('poe2/RareBuckler.txt'))))
      expect([buckler.has(DEFLECT), buckler.has(ARMOUR_ELE), buckler.has(BLOCK)]).toEqual([true, false, true])
    })

    it('Add a mod leaves out Augment lines no rune gives on this gear, keeps the rest', () => {
      const item = svalinn()
      const off = augmentIdsOffItem(item)
      expect(off.has(COLD_HIT)).toBe(true)
      expect(off.has(BLOCK)).toBe(false)
      const cold = searchAddIndex(index, 'adds cold damage', 'all', 50, [], off)
      expect(cold.some(h => h.kind === 'rune' && h.entry.ids.rune!.includes(COLD_HIT))).toBe(false)
      // Its explicit copy stays: only the Augment kind is gone.
      expect(cold.some(h => h.kind === 'explicit')).toBe(true)
      expect(kindCounts(index, 'adds cold damage', [], off).rune).toBeLessThan(kindCounts(index, 'adds cold damage').rune)
      const block = searchAddIndex(index, 'life when you block', 'rune', 50, [], off)
      expect(block.some(h => h.entry.ids.rune!.includes(BLOCK))).toBe(true)
      // A line no rune in the data gives stays: unknown is never hidden.
      const known = new Set(runeLines(undefined).flatMap(l => l.tradeId ?? []))
      const unknown = index.find(e => e.ids.rune && !e.ids.rune.some(id => known.has(id)))!
      expect(unknown).toBeDefined()
      expect(unknown.ids.rune!.some(id => off.has(id))).toBe(false)
      // On a weapon the cold line is back.
      expect(augmentIdsOffItem(ItemCategory.OneHandedMace).has(COLD_HIT)).toBe(false)
      // Uniques whose sockets count as other gear (live trade: Atziri's
      // Splendours carry helmet and boots soul core lines).
      const splendour = { category: ItemCategory.BodyArmour, rawText: 'This item gains bonuses from Socketed Soul Cores as though it was also Gloves' }
      expect(augmentClasses(splendour)).toEqual(['Body Armour', 'Gloves'])
      const random = { category: ItemCategory.BodyArmour, rawText: 'This item gains bonuses from Socketed Soul Cores as though it was also a <Random socketable equipment type>' }
      expect(augmentIdsOffItem(random).size).toBe(0)
      expect(augmentClasses({ category: ItemCategory.Helmet, rawText: 'This item gains bonuses from Socketed Items as though it was a Body Armour' })).toEqual(['Helmet', 'Body Armour'])
      // Gear the rune data barely covers (traps, rings) leaves nothing out.
      expect(augmentIdsOffItem(ItemCategory.Trap).size).toBe(0)
      expect(augmentIdsOffItem(ItemCategory.Ring).size).toBe(0)
    })
  })
})
