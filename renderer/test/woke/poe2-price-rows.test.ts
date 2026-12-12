// PoE 2 price check rows and requests: the fixes from the PoE 2 price check
// audit (Dec 2026). Copies in testing/fixtures/poe2.
import { describe, it, expect, beforeAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { parseClipboard } from '@/parser'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { ModifierType } from '@/parser/modifiers'
import { createPresets } from '@/web/price-check/filters/create-presets'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }

interface Req { query: { stats: Array<{ filters: Array<{ id: string, value?: { min?: number } }> }>, filters?: Record<string, { filters: Record<string, { option?: string, min?: number }> }> } }

function rowsOf (file: string) {
  const item = parseItem(fixture(`poe2/${file}`))
  const { presets, active } = createPresets(item, OPTS)
  const preset = presets.find(p => p.id === active)!
  return { item, preset, stats: preset.stats as StatFilter[] }
}
function requestOf (file: string): Req {
  const { preset, stats } = rowsOf(file)
  return toPoe2Request(createTradeRequest(preset.filters, stats)) as unknown as Req
}
const row = (stats: StatFilter[], tradeId: string) => stats.find(s => s.tradeId?.[0] === tradeId)

describe('PoE 2 price check rows', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })

  // A1
  it('reads a unique the data lists more than once on one base', () => {
    expect(parseItem(fixture('poe2/UniqueVariantRing.txt')).info.name).toBe("Berek's Grip")
    expect(parseItem(fixture('poe2/UniqueVariantSceptre.txt')).info.name).toBe('Guiding Palm of the Eye')
    // Mjölner is on a Torment Club and on Runemastered ones: the copy's base picks.
    const text = (base: string) => ['Item Class: One Hand Maces', 'Rarity: Unique', 'Mjölner', base, '--------', 'Item Level: 80'].join('\n')
    const rune = parseClipboard(text('Runemastered Torment Club'))._unsafeUnwrap()
    expect(rune.info.unique?.base).toBe('Runemastered Torment Club')
    expect(rune.uniqueBase?.name).toBe('Runemastered Torment Club')
    expect(parseClipboard(text('Torment Club'))._unsafeUnwrap().info.unique?.base).toBe('Torment Club')
  })

  // A2
  it.each([
    ['RareSpear.txt', 'weapon.spear', 'item.physical_dps'],
    ['RareFlail.txt', 'weapon.flail', 'item.physical_dps'],
    ['RareTalisman.txt', 'weapon.talisman', 'item.physical_dps'],
    ['HighDamageRareItem.txt', 'weapon.crossbow', 'item.physical_dps'],
    // 1.0's traps (class TrapTool), from a Conquerors of Wraeclast listing.
    ['RareTrap.txt', 'weapon.trap', 'item.physical_dps'],
    ['RareFocus.txt', 'armour.focus', 'item.energy_shield'],
    ['RareBuckler.txt', 'armour.buckler', 'item.evasion_rating']
  ])('%s gets its class rows and category chip', (file, category, prop) => {
    const { preset, stats } = rowsOf(file)
    expect(row(stats, prop), prop).toBeTruthy()
    expect(preset.filters.searchRelaxed?.category).toBeTruthy()
    expect(preset.filters.quality).toBeTruthy()
    const relaxed = { ...preset.filters, searchRelaxed: { ...preset.filters.searchRelaxed!, disabled: false } }
    const req = toPoe2Request(createTradeRequest(relaxed, stats)) as unknown as Req
    expect(req.query.filters!.type_filters.filters.category.option).toBe(category)
  })

  it('reads thousands with a comma: the crossbow\'s "414-1,043" physical damage', () => {
    const { item, stats } = rowsOf('HighDamageRareItem.txt')
    expect(item.weaponPHYSICAL).toBe(728.5)
    expect(Math.round(row(stats, 'item.physical_dps')!.roll!.value)).toBe(1507)
  })

  it('picks the repeated base that fits the copy, of its item class', () => {
    // Ornate Buckler is in the data with 120 and with 148 Evasion: 412 with 120% increased is the 148 one.
    expect(parseItem(fixture('poe2/RareBuckler.txt')).info.armour).toEqual({ ev: [148, 148] })
    // Expedition Logbook is also a Map Fragment in the data.
    expect(parseItem(fixture('poe2/Logbook.txt')).category).toBe('Expedition Logbook')
  })

  it('no default range starts above or ends below its value', () => {
    for (const file of ['RareSpear.txt', 'RareFlail.txt', 'RareTalisman.txt', 'RareFocus.txt', 'RareBuckler.txt', 'RareBucklerRunicWard.txt', 'RareRingResLife.txt', 'HighDamageRareItem.txt', 'ArmourHighValueRareItem.txt', 'UniqueRelic.txt', 'MagicRelic.txt', 'FracturedItem.txt', 'FracturedItemNoModMarked.txt']) {
      for (const s of rowsOf(file).stats) {
        const r = s.roll
        if (!r || typeof r.value !== 'number') continue
        const { min, max } = r.default
        if (typeof min === 'number') expect(min, `${file} ${s.text} min`).toBeLessThanOrEqual(r.value)
        if (typeof max === 'number') expect(max, `${file} ${s.text} max`).toBeGreaterThanOrEqual(r.value)
      }
    }
  })

  it('reads Runic Ward and searches it as ward', () => {
    // RareBuckler.txt with a "Runic Ward: 36" line added by hand.
    const { item, preset, stats } = rowsOf('RareBucklerRunicWard.txt')
    expect(item.armourWARD).toBe(36)
    const on = stats.map(s => s.tradeId[0] === 'item.ward' ? { ...s, disabled: false } : s)
    expect(row(stats, 'item.ward')).toBeTruthy()
    const req = toPoe2Request(createTradeRequest(preset.filters, on)) as unknown as Req
    expect(req.query.filters!.equipment_filters.filters.ward).toMatchObject({ min: expect.any(Number) })
  })

  it('a spear and a crossbow show APS and crit like a bow', () => {
    const spear = rowsOf('RareSpear.txt').stats
    expect(row(spear, 'item.aps')).toBeTruthy()
    // A10: PoE 2's wording, and the local "+#% to Critical Hit Chance" mod in its bounds.
    const crit = row(spear, 'item.crit')!
    expect(crit.text).toBe('Critical Hit Chance: #%')
    expect(crit.roll!.min).toBeLessThan(crit.roll!.value)
  })

  it('reads a trap as a weapon: dps rows and its own damage', () => {
    const { item, stats } = rowsOf('RareTrap.txt')
    expect(item.category).toBe('TrapTool')
    expect(item.weaponPHYSICAL).toBeGreaterThan(0)
    expect(item.weaponAS).toBe(1.65)
    for (const id of ['item.physical_dps', 'item.elemental_dps', 'item.total_dps', 'item.aps']) expect(row(stats, id), id).toBeTruthy()
  })

  // A3
  it('shows no base percentile, and never sends one', () => {
    for (const file of ['NormalItem.txt', 'NormalShield.txt', 'RareBuckler.txt', 'ArmourHighValueRareItem.txt']) {
      const { item, stats } = rowsOf(file)
      expect(item.basePercentile, file).toBeUndefined()
      expect(row(stats, 'item.base_percentile'), file).toBeUndefined()
    }
    const req = toPoe2Request({ query: { status: { option: 'online' }, stats: [], filters: { armour_filters: { filters: { base_defence_percentile: { min: 50 }, ward: { min: 10 } } }, misc_filters: { filters: { stack_size: { min: 3 } } } } } } as never) as unknown as Req
    // A9: ward and stack size go through.
    expect(req.query.filters).toEqual({
      equipment_filters: { filters: { ward: { min: 10 } } },
      misc_filters: { filters: { stack_size: { min: 3 } } }
    })
  })

  // A4
  it('a rare ring with resistances and life gets the totals', () => {
    const { stats } = rowsOf('RareRingResLife.txt')
    const ele = row(stats, 'pseudo.pseudo_total_elemental_resistance')!
    expect(ele.roll!.value).toBe(104)
    expect(ele.disabled).toBe(false)
    expect(row(stats, 'pseudo.pseudo_total_life')!.roll!.value).toBe(94)
    expect(stats.some(s => s.statRef === '#% to Fire Resistance')).toBe(false)
  })

  // A5
  it('an unidentified unique searches uniques only', () => {
    const req = requestOf('UnidentifiedUnique.txt')
    expect(req.query.filters!.type_filters.filters.rarity.option).toBe('unique')
  })

  // A6
  it("a waystone's Monster Rarity, Effectiveness and Revives are rows, off", () => {
    const ws = rowsOf('RareWaystoneT15Corrupted.txt')
    const map = rowsOf('RareMap.txt')
    const rows = [row(ws.stats, 'item.map_rare_monsters'), row(ws.stats, 'item.map_magic_monsters'), row(map.stats, 'item.map_revives')]
    expect(rows.map(r => [r?.text, r?.roll?.value, r?.disabled])).toEqual([
      ['Monster Rarity: +#%', 23, true],
      ['Monster Effectiveness: +#%', 13, true],
      ['Revives Available: #', 2, true]
    ])
    const on = (stats: StatFilter[]) => stats.map(s => s.tradeId[0].startsWith('item.map_') ? { ...s, disabled: false } : s)
    const req = (x: typeof ws) => toPoe2Request(createTradeRequest(x.preset.filters, on(x.stats))) as unknown as Req
    expect(Object.keys(req(ws).query.filters!.map_filters.filters)).toEqual(expect.arrayContaining(['map_rare_monsters', 'map_magic_monsters']))
    expect(req(map).query.filters!.map_filters.filters.map_revives).toEqual({ min: expect.any(Number) })
  })

  // Bug hunt follow-up (WOKEPOET-869): the in-game copy reads "+26% to Monster
  // Critical Damage Bonus", trade2 lists the stat as "Monsters have #% Critical
  // Damage Bonus". The line was unread, so it could not be searched.
  it("reads a waystone's Monster Critical Damage Bonus line and searches it", () => {
    const { item, stats } = rowsOf('RareMap.txt')
    expect(item.unknownModifiers).toEqual([])
    const crit = row(stats, 'explicit.stat_57326096')
    expect(crit?.roll?.value).toBe(26)
    const req = toPoe2Request(createTradeRequest(rowsOf('RareMap.txt').preset.filters, stats.map(s => s === crit ? { ...s, disabled: false } : s))) as unknown as Req
    expect(req.query.stats.flatMap(g => g.filters.map(f => f.id))).toContain('explicit.stat_57326096')
  })

  // A copy never has both the older (Magic/Rare Monsters) and newer (Monster
  // Effectiveness/Rarity) lines, which share trade2 filters. Should one ever:
  // one row per filter, the newer line's number.
  it('a waystone with old and new monster lines gets one row per filter', () => {
    const { stats } = rowsOf('RareMapFakeAllProps.txt')
    const ids = stats.map(s => s.tradeId[0]).filter(id => id.startsWith('item.map_'))
    expect(ids.length).toBe(new Set(ids).size)
    expect(row(stats, 'item.map_rare_monsters')?.roll?.value).toBe(32)
    expect(row(stats, 'item.map_magic_monsters')?.roll?.value).toBe(45)
  })

  // A7
  it('relic mods search by their sanctum ids', () => {
    for (const file of ['MagicRelic.txt', 'UniqueRelic.txt']) {
      const { item, stats } = rowsOf(file)
      expect(item.unknownModifiers, file).toEqual([])
      expect(stats.length, file).toBeGreaterThan(0)
      expect(stats.every(s => s.tradeId[0].startsWith('sanctum.')), file).toBe(true)
    }
    const req = requestOf('MagicRelic.txt')
    expect(req.query.filters!.type_filters.filters.category.option).toBe('sanctum.relic')
  })

  // A8
  it('lines the trade site has no id for neither throw nor break the search', () => {
    const item = parseItem(fixture('poe2/Logbook.txt'))
    const { presets } = createPresets(item, OPTS)
    for (const p of presets) {
      const req = toPoe2Request(createTradeRequest(p.filters, p.stats as StatFilter[])) as unknown as Req
      expect(req.query.stats.flatMap(g => g.filters).every(f => typeof f.id === 'string')).toBe(true)
    }
    const spear = parseItem(fixture('poe2/RareSpear.txt'))
    expect(spear.grantedSkills).toEqual(['Spear Throw'])
    // "Grants Skill: Spear Throw" under a mod header is an unread line, not a crash.
    expect(() => parseItem(['Item Class: Spears', 'Rarity: Rare', 'Agony Impaler', 'Spiked Spear', '--------', 'Item Level: 81', '--------',
      '{ Implicit Modifier }', 'Grants Skill: Spear Throw'].join('\n'))).not.toThrow()
  })

  // A10
  it('a caster weapon has no attacks per second row', () => {
    for (const file of ['WandRareItem.txt', 'SpectreIncSpirit.txt', 'UniqueVariantSceptre.txt']) {
      expect(row(rowsOf(file).stats, 'item.aps'), file).toBeUndefined()
    }
  })

  // A11
  it("reads a charm's quality", () => {
    const { item, preset } = rowsOf('CharmQuality.txt')
    expect(item.quality).toBe(14)
    expect(preset.filters.quality).toMatchObject({ value: 20, disabled: true })
  })

  // A12
  it('PoE 1 mod names tag nothing in PoE 2', () => {
    const bow = parseItem(fixture('poe2/HunterPrefixBow.txt'))
    expect(bow.influences).toEqual([])
    expect(bow.newMods.every(m => m.info.mechanic == null)).toBe(true)
    const crossbow = parseItem(fixture('poe2/HighDamageRareItem.txt'))
    expect(crossbow.newMods.every(m => m.info.mechanic == null)).toBe(true)
    expect(rowsOf('HighDamageRareItem.txt').stats.every(s => !String(s.tag).includes('infamous'))).toBe(true)
  })

  // A13
  it("a rune's bonus counts toward the property it raises", () => {
    const armour = row(rowsOf('ArmourHighValueRareItem.txt').stats, 'item.armour')!
    expect(armour.roll!.value).toBe(3075)
    expect(armour.roll!.min).toBeLessThanOrEqual(3075)
    expect(armour.roll!.min).toBeGreaterThan(2900)
    // The weapon's own rune-raised physical damage sits inside its bounds too.
    const pdps = row(rowsOf('BowThreeAugments.txt').stats, 'item.physical_dps')!
    expect(pdps.roll!.min).toBeLessThanOrEqual(pdps.roll!.value)
  })

  // Bug hunt (Dec 2026): 1.15 attacks per second read as 1.14 (float truncation),
  // under its own default min.
  it('attacks per second keeps its value: 1.15 is 1.15', () => {
    const aps = row(rowsOf('FracturedItem.txt').stats, 'item.aps')!
    expect(aps.roll!.value).toBe(1.15)
  })

  it('a mod marked " (fractured)" leads the search as the fractured mod', () => {
    const { stats } = rowsOf('FracturedItem.txt')
    const lead = stats.filter(s => s.fracLead)
    expect(lead.map(s => s.tradeId[0])).toEqual(['fractured.stat_1940865751'])
    expect(lead[0].disabled).toBe(false)
    const req = requestOf('FracturedItem.txt')
    const on = req.query.stats.flatMap(g => g.filters).filter(f => !(f as { disabled?: boolean }).disabled)
    expect(on.map(f => f.id)).toEqual(['fractured.stat_1940865751'])
  })

  it('a fractured item with no mod marked searches fractured items', () => {
    const req = requestOf('FracturedItemNoModMarked.txt')
    expect(req.query.filters!.misc_filters.filters.fractured_item).toEqual({ option: 'true' })
    // The marked copy searches its fractured mod instead; a plain rare asks nothing.
    expect(requestOf('FracturedItem.txt').query.filters!.misc_filters?.filters.fractured_item).toBeUndefined()
    expect(requestOf('RareSpear.txt').query.filters!.misc_filters?.filters.fractured_item).toBeUndefined()
  })

  it("Pricier's floor reaches a waystone's search, which starts on any currency", () => {
    for (const file of ['WaystoneMagic.txt', 'RareWaystoneT15Corrupted.txt', 'Logbook.txt']) {
      const { preset, stats } = rowsOf(file)
      expect(preset.filters.trade.currency, file).toBe('chaos_divine')
      const plain = toPoe2Request(createTradeRequest(preset.filters, stats)) as unknown as Req
      expect(plain.query.filters!.trade_filters?.filters.price, file).toBeUndefined()
      // As loadPricier (TradeListing.vue) sets it.
      const request = createTradeRequest(preset.filters, stats)
      const price = (request.query.filters.trade_filters ??= { filters: {} }).filters
      price.price = { ...price.price, min: 12 } as typeof price.price
      const req = toPoe2Request(request) as unknown as Req
      expect(req.query.filters!.trade_filters.filters.price, file).toEqual({ min: 12 })
    }
  })

  it('PoE 2 data has no null trade ids', () => {
    // A stat the trade site can't search has "ids": {}, never null (refresh-poe2-data.mjs).
    expect(Data.STAT_BY_MATCH_STR('Knights of the Sun')?.stat.trade.ids).toEqual({})
    expect(ModifierType.Explicit in (Data.STAT_BY_MATCH_STR('Knights of the Sun')?.stat.trade.ids ?? {})).toBe(false)
  })
})
