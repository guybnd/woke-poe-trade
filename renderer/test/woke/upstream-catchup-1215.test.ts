// Trade-site catch-up, 15 Dec 2026: what the PoE 2 and PoE 1 trade sites
// listed after the 1.0 catch-up (upstream-catchup.test.ts): new uniques and
// their bases, Impale / Sand Disk / Fissure / Affinity lines, exchange items,
// and PoE 1's reworded and re-numbered stats.
import { describe, it, expect, beforeAll, afterAll } from 'vitest'
import * as Data from '@/assets/data'
import { loadGameData, parseItem } from '../helpers/game-data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'

const ids = (text: string) => {
  const found = Data.STAT_BY_MATCH_STR(text)
  return found ? Object.values(found.stat.trade.ids ?? {}).flat() : undefined
}

describe('PoE 2: trade-site items and stats from 15 Dec', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })
  afterAll(() => {
    useGameReader(null)
    Data.useGameData('poe1')
  })

  it('reads Belmund\'s Bane on its Winged Dagger', () => {
    const item = parseItem(`Item Class: Daggers
Rarity: Unique
Belmund's Bane
Winged Dagger
--------
Item Level: 80
`)
    expect(item.info.refName).toBe('Belmund\'s Bane')
    expect(item.info.unique?.base).toBe('Winged Dagger')
  })

  it('reads Zerphi\'s Serape on its Runemastered Torment Jacket, next to its other bases', () => {
    const item = parseItem(`Item Class: Body Armours
Rarity: Unique
Zerphi's Serape
Runemastered Torment Jacket
--------
Item Level: 80
`)
    expect(item.info.refName).toBe('Zerphi\'s Serape')
    expect(item.info.unique?.base).toBe('Runemastered Torment Jacket')
    expect(Data.ITEM_BY_REF('UNIQUE', 'Zerphi\'s Serape')!.map(i => i.unique?.base)).toEqual(expect.arrayContaining(['Reckoner Jacket', 'Runemastered Torment Jacket']))
  })

  it('reads a Runeforged Assassin Garb rare with a fractured Impale line', () => {
    const item = parseItem(`Item Class: Body Armours
Rarity: Rare
Doom Shell
Runeforged Assassin Garb
--------
Evasion Rating: 124
Energy Shield: 38
--------
Item Level: 80
--------
{ Prefix Modifier "Hale" (Tier: 1) — Life }
+40(30-49) to maximum Life
{ Suffix Modifier "of Impaling" — Attack }
You can apply 2 Maximum Impales on targets (fractured)
`)
    expect(item.info.refName).toBe('Runeforged Assassin Garb')
    expect(item.unknownModifiers).toEqual([])
    expect(ids('You can apply # Maximum Impales on targets')).toContain('fractured.stat_3379340589')
  })

  it('has the trade ids the site added for lines we read', () => {
    expect(ids('Small Passive Skills in Radius also grant #% increased Damage with Swords')).toEqual(expect.arrayContaining(['fractured.stat_1417549986', 'desecrated.stat_1417549986']))
    expect(ids('Bleeding you inflict deals damage #% faster')).toContain('explicit.stat_3828375170')
    expect(ids('Every Rage also grants # Life Regeneration per second')).toContain('rune.stat_990861711')
  })

  it('reads the new 1.0 lines', () => {
    for (const text of [
      'Opening Blows Leech #% of Physical Attack Damage as Life',
      'Gain # Darkness on Hit with Chaos Skills',
      'Lunar Blessing remains active in Bear and Wyvern Forms',
      'Trigger Skittering Stone on Slam',
      'Extracting Impales causes you to recover #% of Extracted damage as life over 4 seconds'
    ]) expect(ids(text), text).toBeTruthy()
  })

  it('reads Mageblood\'s Legacy line as the one option stat, fractured too', () => {
    const found = Data.STAT_BY_MATCH_STR('Legacy of Gold')!
    expect(found.stat.ref).toBe('Legacy of #')
    expect(Object.values(found.stat.trade.ids).flat()).toEqual(expect.arrayContaining(['explicit.stat_264262054', 'fractured.stat_264262054']))
  })

  it('gives Lesser Charging Rune its socket effect', () => {
    const rune = Data.ITEM_BY_REF('ITEM', 'Lesser Charging Rune')?.[0] as { augment?: Array<{ string: string, values: number[] }> } | undefined
    expect(rune?.augment?.[0]).toMatchObject({ string: '#% increased Runic Ward Regeneration Rate', values: [8] })
  })

  it('knows the exchange-only items by their trade tag', () => {
    for (const [name, tag] of [
      ['Starlit Ore', 'starlit-ore'],
      ['Bloodstone of Sevira', 'bloodstone-of-sevira'],
      ['Lesser Charging Rune', 'lesser-charging-rune'],
      ['Zarokh\'s Reliquary Key: Sandstorm Visage', 'sandstorm-visage']
    ]) expect(Data.ITEM_BY_REF('ITEM', name)?.[0]?.tradeTag, name).toBe(tag)
    // A lineage support is known, but untagged: 1.0's exchange refuses its tag
    // (poe2-trade-sync.mjs STATIC_SKIPPED), so it's searched as an item.
    expect(Data.ITEM_BY_REF('GEM', 'Styrn\'s Anthem')?.[0]?.tradeTag).toBeUndefined()
  })
})

describe('PoE 1: trade-site stats from 15 Dec', () => {
  beforeAll(() => loadGameData())

  it('reads the reworded lines', () => {
    expect(ids('#% Surpassing Chance for Remnants in your Maps to have an additional Suffix Modifier')).toContain('explicit.stat_1871805225')
    expect(ids('#% increased Cost of Building and Upgrading Towers in your Maps')).toContain('explicit.stat_2078691497')
    // Still the area-mod stat, so map-mod ratings carry across its wordings.
    expect(Data.STAT_BY_MATCH_STR('#% increased Cost of Building and Upgrading Towers in your Maps')!.stat.fromAreaMods).toBe('yes')
  })

  it('has the new ids and drops the ones the site removed', () => {
    expect(ids('Area contains a buried Pandemonium Sentinel')).toContain('fractured.stat_70969043')
    expect(ids('Delirium Reward Type: Breach Items')).toContain('explicit.delirium_reward_breach')
    expect(ids('Modifiers to Item Quantity affect the amount of rewards dropped by the boss by #% of their value')).not.toContain('implicit.stat_989948703')
  })
})
