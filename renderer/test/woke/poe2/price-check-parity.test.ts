// PoE 2 parity hunt (12 Dec 2026), price check: weapon elemental damage lines,
// physical maces/flails/talismans, Vaal Orb enchantments, the open-affix row,
// magic tablets, Mageblood's charm slots and the Sanctified chip on the base
// preset. Each on a real PoE 2 copy, with PoE 1 checked unchanged.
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
import type { FilterPreset, StatFilter } from '@/web/price-check/filters/interfaces'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }

function presetsOf (text: string) {
  const item = parseItem(text)
  const out = createPresets(item, OPTS)
  return { item, presets: out.presets, active: out.presets.find(p => p.id === out.active)! }
}
const statsOf = (p: FilterPreset) => p.stats.filter((f): f is StatFilter => !f.group)
const row = (p: FilterPreset, ref: string) => statsOf(p).find(f => f.statRef === ref)

describe('PoE 2 price check parity', () => {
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

  it('PC-1: reads "Fire/Cold/Lightning Damage:" lines, so the weapon gets eDPS and total DPS', () => {
    const bow = presetsOf(fixture('poe2/BowThreeAugments.txt'))
    expect(bow.item.weaponELEMENTAL).toBe((47 + 92) / 2)
    expect(row(bow.active, 'Elemental DPS: #')).toBeDefined()
    expect(row(bow.active, 'Total DPS: #')).toBeDefined()
    const crossbow = parseItem(fixture('poe2/ItemAllTheModifierTypes.txt'))
    expect(crossbow.weaponELEMENTAL).toBe((10 + 273) / 2)
    // Two elements on one weapon add up.
    const maul = parseItem(fixture('poe2/MagicItem.txt').replace('Lightning Damage: 1-50 (lightning)', 'Lightning Damage: 1-50 (lightning)\nCold Damage: 10-20 (cold)'))
    expect(maul.weaponELEMENTAL).toBe(25.5 + 15)
  })

  it('PC-2: a rare physical flail or talisman searches its physical DPS', () => {
    for (const name of ['RareFlail', 'RareTalisman']) {
      const { active } = presetsOf(fixture(`poe2/${name}.txt`))
      expect(row(active, 'Physical DPS: #')?.disabled, name).toBe(false)
    }
  })

  it('PC-3: a corrupted item\'s Vaal Orb enchantment searches corrupted copies with it', () => {
    // The real copy is fractured too, so it starts as its fractured mod alone.
    const real = presetsOf(fixture('poe2/ItemAllTheModifierTypes.txt'))
    expect(real.active.filters.corrupted?.search).toBe('corrupted')
    const plain = presetsOf(fixture('poe2/ItemAllTheModifierTypes.txt')
      .replace('{ Fractured Prefix Modifier', '{ Prefix Modifier')
      .replace('\n--------\nFractured Item', ''))
    expect(plain.item.isFractured).toBeFalsy()
    expect(plain.active.filters.corrupted?.search).toBe('corrupted')
    const enchant = statsOf(plain.active).find(f => f.tradeId[0] === 'enchant.stat_387439868')!
    expect(enchant.disabled).toBe(false)
    // An anointment is an enchantment too, but not the Vaal Orb's.
    const anointed = presetsOf(fixture('poe2/NewExplicitTypeDefinitions.txt') + '\n--------\nCorrupted')
    expect(anointed.item.isCorrupted).toBe(true)
    expect(anointed.active.filters.corrupted?.search).toBe('any')
  })

  it('PC-4: a rare with an open prefix offers the open-affix row, sent as trade2\'s empty prefix count', () => {
    const { active } = presetsOf(fixture('poe2/TwoImplicitItem.txt'))
    const open = statsOf(active).find(f => f.tradeId[0] === 'item.has_empty_modifier')!
    expect(open.text).toBe('1 Empty Modifier')
    expect(open.option?.value).toBe(1)
    open.disabled = false
    const req = toPoe2Request(createTradeRequest(active.filters, active.stats))
    const sent = req.query.stats.flatMap(g => g.filters).find(f => f.id === 'pseudo.pseudo_number_of_empty_prefix_mods')
    expect(sent).toMatchObject({ value: { min: 1 }, disabled: false })
  })

  it('PC-5: a magic tablet searches its two mods', () => {
    const { active } = presetsOf(fixture('poe2/TabletMagic.txt'))
    const explicit = statsOf(active).filter(f => f.tag === 'explicit')
    expect(explicit).toHaveLength(2)
    expect(explicit.every(f => !f.disabled)).toBe(true)
  })

  it('PC-6: Mageblood shows its charm slots, on above the lowest roll', () => {
    const three = presetsOf(fixture('poe2/UniqueMageblood.txt'))
    const slots = row(three.active, 'Has # Charm Slot')!
    expect(slots.hidden).toBeFalsy()
    expect(slots.disabled).toBe(false)
    const one = presetsOf(fixture('poe2/UniqueMageblood.txt').replace('Has 3(1-3) Charm Slots', 'Has 1(1-3) Charm Slot'))
    const low = row(one.active, 'Has # Charm Slot')!
    expect(low.hidden).toBeFalsy()
    expect(low.disabled).toBe(true)
  })

  it('PC-10: the Sanctified chip is off on the base item preset', () => {
    const { presets } = presetsOf(fixture('poe2/RareStaffSanctified.txt'))
    const base = presets.find(p => p.id === 'filters.preset_base_item')
    const pseudo = presets.find(p => p.id === 'filters.preset_pseudo')!
    expect(pseudo.filters.sanctified?.disabled).toBe(false)
    expect(base?.filters.sanctified?.disabled).toBe(true)
  })
})

describe('PoE 1 unchanged', () => {
  beforeAll(loadGameData)

  it('"Elemental Damage:" still adds up, and a mace still leaves physical DPS off', () => {
    expect(parseItem(fixture('items/rare-sword-ele-chaos.txt')).weaponELEMENTAL).toBe(105.5 + 116)
    const sword = presetsOf(fixture('items/rare-sword-local-phys.txt'))
    expect(row(sword.active, 'Physical DPS: #')?.disabled).toBe(false)
    const mace = presetsOf(fixture('items/rare-sword-local-phys.txt')
      .replace('Two Hand Swords', 'Two Hand Maces').replace('Reaver Sword', 'Coronal Maul').replace('\nTwo Hand Sword\n', '\nTwo Hand Mace\n'))
    expect(row(mace.active, 'Physical DPS: #')?.disabled).toBe(true)
  })

  it('the open-affix row keeps its PoE 1 wording and crafted-mod search', () => {
    const { active } = presetsOf(fixture('items/rare-ring.txt'))
    const open = statsOf(active).find(f => f.tradeId[0] === 'item.has_empty_modifier')!
    expect(open.text).toBe('1 Empty or Crafted Modifier')
    open.disabled = false
    const req = createTradeRequest(active.filters, active.stats)
    const ids = req.query.stats.filter(g => g.type === 'count').flatMap(g => g.filters.map(f => f.id))
    expect(ids.some(id => id.includes('crafted'))).toBe(true)
  })
})
