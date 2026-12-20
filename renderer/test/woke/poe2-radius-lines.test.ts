// Time-Lost jewel radius lines ("Notable Passive Skills in Radius also grant
// ...") read by the base stat's every wording, not just the trade site's: a
// mod that only rolls negative copies as "reduced", and some read in the
// plural. Real lines from Conquerors of Wraeclast listings (data hunt,
// 2026-12-20): stats.ndjson had only the trade wording for 171 radius lines.
// The copies are the advanced ones (Ctrl+Alt+C) the price check reads.
import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { buildStats } from '../../scripts/poe2-stat-build.mjs'
/* eslint-enable import-x/first */

const jewel = (base: string, mods: string[]) => [
  'Item Class: Jewels',
  'Rarity: Rare',
  'Entropy Wound',
  base,
  '--------',
  'Item Level: 80',
  '--------',
  ...mods,
  '--------',
  'Place into an allocated Jewel Socket on the Passive Skill Tree. Right click to remove from the Socket.',
  ''
].join('\n')

describe('PoE 2 radius jewel lines', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })
  afterAll(() => { useGameReader(null); Data.useGameData('poe1') })

  // A Time-Lost Sapphire listed on trade2 (desecrated "of the Lightless", -5..-3).
  it('reads "Hits have 5% reduced Critical Hit Chance against you" on a Time-Lost Sapphire', () => {
    const item = parseItem(jewel('Time-Lost Sapphire', [
      '{ Prefix Modifier "Authoritative" (Tier: 1) }',
      'Small Passive Skills in Radius also grant Minions deal 1(1-2)% increased Damage',
      '{ Suffix Modifier "of the Lightless" (Tier: 1) }',
      'Notable Passive Skills in Radius also grant Hits have 5(5-3)% reduced Critical Hit Chance against you (desecrated)'
    ]))
    expect(item.unknownModifiers.map(u => u.text)).toEqual([])
    const line = item.statsByType.find(s => s.stat.trade.ids.desecrated?.includes('desecrated.stat_2135541924'))
    expect(line?.sources[0].contributes?.value).toBe(-5)
  })

  // 878 listings of the Time-Lost Emerald line; it only ever rolls negative.
  it('reads "2% reduced Slowing Potency of Debuffs on You" on a Time-Lost Emerald', () => {
    const item = parseItem(jewel('Time-Lost Emerald', [
      '{ Suffix Modifier "of Freedom" (Tier: 1) }',
      'Notable Passive Skills in Radius also grant 2(2-1)% reduced Slowing Potency of Debuffs on You'
    ]))
    expect(item.unknownModifiers.map(u => u.text)).toEqual([])
    const line = item.statsByType.find(s => s.stat.trade.ids.explicit?.includes('explicit.stat_2580617872'))
    expect(line?.sources[0].contributes?.value).toBe(-2)
  })

  // The game writes "charges"; the trade site's wording says "charge".
  it('reads "Charms gain 0.1 charges per Second" as a radius line', () => {
    const item = parseItem(jewel('Time-Lost Emerald', [
      '{ Prefix Modifier "of the Abyss" (Tier: 1) }',
      'Notable Passive Skills in Radius also grant Charms gain 0.1 charges per Second (desecrated)'
    ]))
    expect(item.unknownModifiers.map(u => u.text)).toEqual([])
    const line = item.statsByType.find(s => s.stat.trade.ids.desecrated?.includes('desecrated.stat_1034611536'))
    expect(line?.sources[0].contributes?.value).toBe(0.1)
  })

  it('still reads a radius line in its trade wording', () => {
    const item = parseItem(jewel('Time-Lost Sapphire', [
      '{ Prefix Modifier "Blasting" (Tier: 1) }',
      'Notable Passive Skills in Radius also grant 2(2-3)% increased Area of Effect'
    ]))
    expect(item.unknownModifiers.map(u => u.text)).toEqual([])
    const line = item.statsByType.find(s => s.stat.trade.ids.explicit?.includes('explicit.stat_3391917254'))
    expect(line?.sources[0].contributes?.value).toBe(2)
  })

  it('builds a radius line with its base stat\'s wordings behind the radius words, the trade wording first', () => {
    const stats = buildStats([
      ['explicit.stat_1', '#% increased Slowing Potency of Debuffs on You'],
      ['explicit.stat_2', 'Notable Passive Skills in Radius also grant #% increased Slowing Potency of Debuffs on You']
    ], [{ id: 'base_slow_potency_+%', hash: 1, better: -1, matchers: [{ string: '#% increased Slowing Potency of Debuffs on You' }, { string: '#% reduced Slowing Potency of Debuffs on You', negate: true }] }]) as Array<{ ref: string, matchers: unknown[] }>
    expect(stats.find(s => s.ref.startsWith('Notable'))!.matchers).toEqual([
      { string: 'Notable Passive Skills in Radius also grant #% increased Slowing Potency of Debuffs on You' },
      { string: 'Notable Passive Skills in Radius also grant #% reduced Slowing Potency of Debuffs on You', negate: true }
    ])
  })
})
