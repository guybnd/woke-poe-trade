// PoE 2 price check picks (Dec 2026, option A of each): granted skill, Spirit,
// sockets and rune rows, desecrated and crafted looks, trial items, magic
// waystones, Sanctified, PoE 2 families. Copies in testing/fixtures/poe2.
import { describe, it, expect, beforeAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { FilterTag, type StatFilter } from '@/web/price-check/filters/interfaces'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { POE2_PRICE_ROWS } from '@/web/price-check/filters/poe2/rows'
import { familiesOf, usePoe2FamilyRules } from '@/web/woke/related-family/family'
import { POE2_FAMILY_RULES } from '@/web/woke/related-family/poe2/family'
import { poeLook } from '@/web/woke/price-insight/poe-kind'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }

interface Req { query: { stats: Array<{ filters: Array<{ id: string, value?: { min?: number }, disabled?: boolean }> }>, filters?: Record<string, { filters: Record<string, { option?: string, min?: number }> }> } }

function rowsOf (file: string, text = fixture(`poe2/${file}`)) {
  const item = parseItem(text)
  const out = createPresets(item, OPTS)
  const preset = out.presets.find(p => p.id === out.active)!
  return { item, out, preset, stats: preset.stats as StatFilter[] }
}
// The request with every row ticked that `tick` names.
function requestOf (file: string, tick: (s: StatFilter) => boolean = () => false): Req {
  const { preset, stats } = rowsOf(file)
  const on = stats.map(s => tick(s) ? { ...s, disabled: false } : s)
  return toPoe2Request(createTradeRequest(preset.filters, on)) as unknown as Req
}
const row = (stats: StatFilter[], tradeId: string) => stats.find(s => s.tradeId?.[0] === tradeId)
const statIds = (req: Req) => req.query.stats.flatMap(g => g.filters).filter(f => !f.disabled)

describe('PoE 2 price check picks', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
    usePoe2PriceRows(POE2_PRICE_ROWS)
    usePoe2FamilyRules(POE2_FAMILY_RULES)
  })

  // P4
  it('a sceptre searches the skill it grants from its level, ticked', () => {
    const { stats } = rowsOf('SpectreIncSpirit.txt')
    const skill = row(stats, 'skill.purity_of_lightning')!
    expect(skill.text).toBe('Grants Skill: Purity of Lightning')
    expect(skill.itemTip).toBe('Purity of Lightning')
    expect([skill.roll!.value, skill.roll!.min, skill.disabled]).toEqual([17, 17, false])
    expect(poeLook(skill).label).toMatch(/Purity of Lightning, level 17/)
    expect(statIds(requestOf('SpectreIncSpirit.txt'))).toContainEqual(expect.objectContaining({ id: 'skill.purity_of_lightning', value: expect.objectContaining({ min: 17 }) }))
  })

  it("a staff's granted skill is a row, unticked; a spear's levelless one is none", () => {
    expect(row(rowsOf('RareStaffSanctified.txt').stats, 'skill.sigil_of_power')).toMatchObject({ disabled: true, roll: { value: 18 } })
    expect(rowsOf('RareSpear.txt').stats.some(s => s.tradeId[0].startsWith('skill.'))).toBe(false)
  })

  // P5
  it('Spirit is a row, ticked on a sceptre its mods raised, searched on equipment filters', () => {
    const { stats } = rowsOf('SpectreIncSpirit.txt')
    // 152 with 52% increased, as the item shows it: quality doesn't raise Spirit in PoE 2.
    const spirit = row(stats, 'item.spirit')!
    expect(spirit).toMatchObject({ text: 'Spirit: #', disabled: false, roll: { value: 152 } })
    // The usual search range, not the exact number.
    expect(spirit.roll!.min).toBeLessThan(152)
    // The increased Spirit mod it counts starts unticked: no narrowing twice.
    expect(stats.find(s => s.statRef === '#% increased Spirit')?.disabled).toBe(true)
    const req = requestOf('SpectreIncSpirit.txt')
    expect(req.query.filters!.equipment_filters.filters.spirit).toMatchObject({ min: expect.any(Number) })
    expect(statIds(req).some(f => f.id.startsWith('item.'))).toBe(false)
  })

  // Guy, 13 Dec: a magic Omen Sceptre with Spirit 100 and no Spirit mod read
  // 120 (20% quality added) and its row was ticked as if raised.
  it("an unmodded sceptre's Spirit is as shown and unticked, with or without quality", () => {
    const spirit = row(rowsOf('MagicOmenSceptre.txt').stats, 'item.spirit')!
    expect([spirit.roll!.value, spirit.disabled]).toEqual([100, true])
    const q = fixture('poe2/MagicOmenSceptre.txt').replace('Spirit: 100\n', 'Quality: +20% (augmented)\nSpirit: 100\n')
    const withQ = row(rowsOf('', q).stats, 'item.spirit')!
    expect([withQ.roll!.value, withQ.disabled]).toEqual([100, true])
  })

  it('a flat Spirit mod ticks the row at the shown Spirit', () => {
    const text = fixture('poe2/MagicOmenSceptre.txt')
      .replace('Spirit: 100\n', 'Spirit: 130 (augmented)\n')
      .replace('{ Suffix Modifier "of Excitement" (Tier: 6) — Mana }\n10(10-19)% increased Mana Regeneration Rate', '{ Prefix Modifier "Lord\'s" (Tier: 5) }\n+30(30-33) to Spirit')
    expect(row(rowsOf('', text).stats, 'item.spirit')).toMatchObject({ disabled: false, roll: { value: 130 } })
  })

  it('the base item preset has no Spirit or rune rows', () => {
    // An item level 82+ rare with no finished-item sign gets a base item preset.
    const text = fixture('poe2/SpectreIncSpirit.txt').replace('Item Level: 79', 'Item Level: 82')
    const out = createPresets(parseItem(text), OPTS)
    const base = out.presets.find(p => p.id === 'filters.preset_base_item')!
    expect(base).toBeTruthy()
    const ids = (base.stats as StatFilter[]).map(s => s.tradeId[0])
    expect(ids).not.toContain('item.spirit')
    expect(ids).toContain('skill.purity_of_lightning')
    expect(ids.some(id => id.startsWith('rune.'))).toBe(false)
  })

  it('augmentable sockets and rune lines are rows; a corrupted third socket on a bow is ticked', () => {
    const { stats } = rowsOf('BowThreeAugments.txt')
    expect(row(stats, 'item.rune_sockets')).toMatchObject({ disabled: false, roll: { value: 3, min: 3 } })
    const runes = stats.filter(s => s.origin === 'rune')
    expect(runes.map(s => [s.tradeId[0], s.roll?.value, s.disabled])).toEqual([
      ['rune.stat_1509134228', 38, true],
      ['rune.stat_3885405204', 1, true]
    ])
    expect(poeLook(runes[0]).label).toMatch(/rune or soul core/i)
    const req = requestOf('BowThreeAugments.txt', s => s.origin === 'rune' || s.tradeId[0] === 'item.rune_sockets')
    expect(statIds(req).map(f => f.id)).toEqual(expect.arrayContaining(['rune.stat_1509134228', 'rune.stat_3885405204']))
    expect(req.query.filters!.equipment_filters.filters.rune_sockets).toEqual({ min: 3 })
  })

  it("a skill gem's support sockets are a row, off, searched as gem sockets", () => {
    const { item, stats } = rowsOf('SkillGemSockets.txt')
    expect(item.gemSockets).toBe(5)
    expect(item.runeSockets).toBeUndefined()
    expect(row(stats, 'item.gem_sockets')).toMatchObject({ disabled: true, roll: { value: 5 } })
    expect(requestOf('SkillGemSockets.txt', s => s.tradeId[0] === 'item.gem_sockets').query.filters!.misc_filters.filters.gem_sockets).toEqual({ min: 5 })
  })

  // P6
  it('desecrated and crafted mods look so, and search as explicit', () => {
    const { item, stats } = rowsOf('RareStaffSanctified.txt')
    const fire = stats.find(s => s.statRef === '#% increased Fire Damage')!
    expect(fire.origin).toBe('desecrated')
    expect(fire.tradeId[0]).toMatch(/^explicit\./)
    expect(poeLook(fire)).toEqual({ kind: 'desecrated', label: 'Desecrated modifier' })
    const cast = stats.find(s => s.statRef === '#% increased Cast Speed')!
    expect(cast.origin).toBe('crafted')
    expect(cast.tradeId[0]).toMatch(/^explicit\./)
    expect(poeLook(cast)).toEqual({ kind: 'crafted', label: 'Crafted modifier' })
    // The crafted suffix counts as a suffix.
    expect(item.newMods.find(m => m.info.origin === 'crafted')?.info.generation).toBe('suffix')
    expect(stats.find(s => s.statRef === '#% increased Spell Damage')!.origin).toBeUndefined()
  })

  it('a crafted mod with a tier (BowThreeAugments "of Calamity") is crafted too', () => {
    const { item } = rowsOf('BowThreeAugments.txt')
    expect(item.newMods.filter(m => m.info.origin).map(m => [m.info.name, m.info.origin])).toEqual([
      ['Razor-sharp', 'desecrated'],
      ['of Calamity', 'crafted']
    ])
  })

  // P7
  it.each(['DjinnBarya.txt', 'InscribedUltimatum.txt'])('%s searches its area level, not its item level', (file) => {
    const { item, preset } = rowsOf(file)
    expect(item.areaLevel).toBeGreaterThan(0)
    expect(item.trialCount).toBeGreaterThan(0)
    expect(preset.filters.itemLevel?.disabled).toBe(true)
    expect(preset.filters.areaLevel).toEqual({ value: item.areaLevel, disabled: false })
    const req = requestOf(file)
    expect(req.query.filters!.misc_filters.filters.area_level).toEqual({ min: item.areaLevel })
    expect(req.query.filters!.type_filters?.filters.ilvl).toBeUndefined()
  })

  it('a trial item with no area level read keeps its item level', () => {
    const text = fixture('poe2/DjinnBarya.txt').replace(/^Area Level: \d+\n/m, '')
    const preset = createPresets(parseItem(text), OPTS).presets[0]
    expect(preset.filters.areaLevel).toBeUndefined()
    expect(preset.filters.itemLevel?.disabled).toBe(false)
  })

  // P8
  it('a magic waystone gets the waystone rows, and no quality chip', () => {
    const { out, preset, stats } = rowsOf('WaystoneMagic.txt')
    expect(out.presets.map(p => p.id)).toEqual(['filters.preset_pseudo', 'filters.preset_bulk'])
    expect(stats.filter(s => s.tag === FilterTag.Property).map(s => [s.tradeId[0], s.roll?.value, s.disabled])).toEqual([
      ['item.map_item_rarity', 7, false],
      ['item.map_drop_chance', 68, false],
      ['item.map_revives', 5, true]
    ])
    for (const p of out.presets) expect(p.filters.quality).toBeUndefined()
    expect(preset.filters.mapTier).toMatchObject({ value: 16, disabled: false })
    expect(rowsOf('RareWaystoneT15Corrupted.txt').preset.filters.quality).toBeUndefined()
  })

  // P9
  it('a sanctified item gets a Sanctified chip, on', () => {
    const { item, preset } = rowsOf('RareStaffSanctified.txt')
    expect(item.isSanctified).toBe(true)
    expect(preset.filters.sanctified).toEqual({ disabled: false })
    expect(requestOf('RareStaffSanctified.txt').query.filters!.misc_filters.filters.sanctified).toEqual({ option: 'true' })
    expect(rowsOf('BowThreeAugments.txt').preset.filters.sanctified).toBeUndefined()
  })

  // P10
  describe('families', () => {
    const byRef = (ref: string) => Data.ITEM_BY_REF('ITEM', ref)?.[0]
    const search = (needle: string) => Data.ITEMS_ITERATOR(needle)
    const fam = (ref: string) => familiesOf(byRef(ref)!, search, byRef)[0]
    const names = (ref: string) => fam(ref)?.members.map(m => m.refName) ?? []

    it.each([
      ['Greater Iron Rune', 'Greater runes', 'Greater Body Rune', 'Iron Rune'],
      ['Iron Rune', 'Runes', 'Body Rune', 'Greater Iron Rune'],
      ['Lesser Iron Rune', 'Lesser runes', 'Lesser Body Rune', 'Iron Rune'],
      ['Rune of Vitality', 'Rune of… runes', 'Rune of Reach', 'Greater Rune of Alacrity'],
      ['Greater Essence of Haste', 'Greater essences', 'Greater Essence of Ice', 'Essence of Haste'],
      ['Essence of Haste', 'Essences', 'Essence of Ice', 'Essence of Delirium'],
      ['Perfect Essence of Haste', 'Perfect essences', 'Perfect Essence of Ice', 'Greater Essence of Haste'],
      ["Atziri's Soul Core of Alacrity", 'Soul Cores', 'Soul Core of Tacati', null],
      ['Liquid Envy', 'Distilled emotions', 'Diluted Liquid Ire', 'Liquid Verisium'],
      ['Weathered Crisis Fragment', 'Crisis fragments', 'Faded Crisis Fragment', 'Primary Calamity Fragment'],
      ['Primary Calamity Fragment', 'Calamity fragments', 'Secondary Calamity Fragment', 'Faded Crisis Fragment'],
      ['Warding Rune of Courage', 'Warding runes', 'Warding Rune of Heart', 'Rune of Vitality'],
      ['Verisium', 'Verisium', 'Exceptional Verisium', null],
      ['Breach Splinter', 'Breach', 'Breachstone', null],
      ['Crimson Leather', 'Forgemarks & Bloodmarks', 'Bloodvial of Sevira', 'Crimson Amulet'],
      ['Scarlet Hide', 'Forgemarks & Bloodmarks', 'Crimson Iron', null],
      ['Refined Esh\'s Catalyst', 'Refined catalysts', "Refined Tul's Catalyst", "Esh's Catalyst"]
    ])('%s: %s', (ref, label, member, not) => {
      expect(fam(ref)?.label).toBe(label)
      expect(names(ref)).toContain(member)
      if (not) expect(names(ref)).not.toContain(not)
    })

    it('idols, by kind', () => {
      const idol = [...search(' Idol","namespace":"ITEM"')].find(i => i.tradeTag)!
      expect(fam(idol.refName)?.label).toBe('Idols')
    })

    it('PoE 1 never uses them', () => {
      const rune = byRef('Greater Iron Rune')!
      Data.useGameData('poe1')
      try {
        expect(familiesOf(rune, search, byRef).map(f => f.label)).not.toContain('Greater runes')
      } finally { Data.useGameData('poe2') }
    })
  })
})
