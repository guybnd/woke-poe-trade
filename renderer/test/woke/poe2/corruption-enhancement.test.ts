// PoE 2's advanced copy (Ctrl+Alt+C) heads a Vaal Orb outcome with
// "{ Corruption Enhancement }". The reader took it for an implicit, but trade2
// lists Vaal outcomes only as enchantments, so "19% reduced Attribute
// Requirements" on a corrupted helmet showed "implicit — Not recognized
// modifier" and got no filter. PoE 1's "Corruption Implicit Modifier" checked
// unchanged.
import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', widgets: [], woke: { off: [] } }),
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { ModifierType, ModifierMechanic } from '@/parser/modifiers'
import { createPresets } from '@/web/price-check/filters/create-presets'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }
const ATTR_REQ = 'stat_3639275092'

function statRows (text: string) {
  const item = parseItem(text)
  const { presets, active } = createPresets(item, OPTS)
  const preset = presets.find(p => p.id === active)!
  return { item, stats: preset.stats.filter((f): f is StatFilter => !f.group) }
}

describe('PoE 2: a Vaal outcome under "{ Corruption Enhancement }"', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })
  afterAll(async () => {
    useGameReader(null)
    Data.useGameData('poe1')
    await Data.init('en')
  })

  it('reads as a corruption enchantment, not an unknown implicit', () => {
    const item = parseItem(fixture('poe2/CorruptedHelmetVaalAdvanced.txt'))
    expect(item.unknownModifiers).toEqual([])
    const mod = item.newMods.find(m => m.stats.some(s => s.stat.ref === '#% increased Attribute Requirements'))!
    expect(mod.info.type).toBe(ModifierType.Enchant)
    expect(mod.info.mechanic).toBe(ModifierMechanic.Corruption)
  })

  it('gets a filter searched by trade2\'s enchant id', () => {
    const { stats } = statRows(fixture('poe2/CorruptedHelmetVaalAdvanced.txt'))
    const row = stats.find(f => f.tradeId[0].endsWith(ATTR_REQ))
    expect(row?.tradeId).toEqual(['enchant.' + ATTR_REQ])
    expect(row?.text).toBe('#% reduced Attribute Requirements')
  })

  it('reads the same as the plain copy\'s " (enchant)" line', () => {
    const plain = fixture('poe2/CorruptedHelmetVaalAdvanced.txt')
      .replace('{ Corruption Enhancement }\n19(20-10)% reduced Attribute Requirements', '19% reduced Attribute Requirements (enchant)')
    expect(plain).not.toContain('Corruption Enhancement')
    const { item, stats } = statRows(plain)
    expect(item.unknownModifiers).toEqual([])
    expect(stats.find(f => f.tradeId[0].endsWith(ATTR_REQ))?.tradeId).toEqual(['enchant.' + ATTR_REQ])
  })
})

describe('PoE 1: a corruption implicit is still an implicit', () => {
  it('"{ Corruption Implicit Modifier }" reads as an implicit', () => {
    const text = [
      'Item Class: Helmets', 'Rarity: Rare', 'Doom Crown', 'Eternal Burgonet', '--------',
      'Armour: 600', '--------',
      'Item Level: 84', '--------',
      '{ Corruption Implicit Modifier — Life }', '+24(21-25) to maximum Life', '--------',
      '{ Prefix Modifier "Fortified" (Tier: 3) — Defences }', '81(80-91)% increased Armour', '--------',
      'Corrupted'
    ].join('\n')
    const item = parseItem(text)
    const mod = item.newMods.find(m => m.stats.some(s => s.stat.ref === '+# to maximum Life'))!
    expect(mod.info.type).toBe(ModifierType.Implicit)
    expect(mod.info.mechanic).toBe(ModifierMechanic.Corruption)
  })
})
