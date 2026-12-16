// scripts/game-data/poe2-sources.mjs: PoE 2's tables in RePoE's shape, so the
// PoE 2 data build (refresh-poe2-data.mjs) reads the game itself. A real run
// on 0.5.5.10 gave the same items.ndjson as RePoE's files and the same
// stats.ndjson but one gem quality wording (see the last test).
import { describe, expect, it } from 'vitest'
import * as sources from '../../../scripts/game-data/poe2-sources.mjs'

const { poe2Sources } = sources as any

const rows = (list: Array<Record<string, unknown>>) => list.map((r, i) => ({ _index: i, ...r }))
const noFile = () => Object.assign(new Error('no file'), { name: 'NoFileInfoError' })

function fakeGame (files: Record<string, string>) {
  const tables: Record<string, unknown[]> = {
    Mods: rows([
      { Id: 'MapMonsterLife1', Domain: 6, GenerationType: 1, Stat1: 0, Stat1Value: [20, 29] },
      { Id: 'CorruptionLife1', Domain: 1, GenerationType: 5, Stat1: 1, Stat1Value: [40, 30], SpawnWeight_Tags: [0, 2], SpawnWeight_Values: [0, 1] },
      { Id: 'IncreasedLife1', Domain: 1, GenerationType: 1, Stat1: 1 },
      { Id: 'MapStrongbox1', Domain: 5, GenerationType: 1, Stat1: 0 }
    ]),
    Stats: rows([{ Id: 'map_monster_life_+%' }, { Id: 'base_maximum_life' }, { Id: 'spirit_+%' }]),
    Tags: rows([{ Id: 'str_armour' }, { Id: 'rune' }, { Id: 'default' }]),
    BaseItemTypes: rows([
      { Id: 'Metadata/Items/Armours/BodyArmours/FourBodyStr1', Name: 'Rusted Cuirass', ItemClass: 0, Width: 2, Height: 3, Tags: [0], InheritsFrom: 'Metadata/Items/Armours/BodyArmours/AbstractBodyArmour', DropLevel: 1, ModDomain: 1, Implicit_Mods: [2] },
      { Id: 'Metadata/Items/SoulCores/RuneLife', Name: 'Body Rune', ItemClass: 1, Width: 1, Height: 1, Tags: [1], InheritsFrom: '' },
      { Id: 'Metadata/Items/Currency/Hidden', Name: '[DNT] Not Shown To Players', ItemClass: 1, Width: 1, Height: 1, Tags: [], InheritsFrom: '' },
      { Id: 'Metadata/Items/Nothing', Name: '', ItemClass: 1, Width: 1, Height: 1, Tags: [], InheritsFrom: '' },
      { Id: 'Metadata/Items/Weapons/TwoHandWeapons/Crossbows/FourCrossbow8', Name: 'Flexed Crossbow', ItemClass: 1, Width: 2, Height: 4, Tags: [], InheritsFrom: '', DropLevel: 67, ModDomain: 1 }
    ]),
    ItemClasses: rows([{ Id: 'Body Armour', ItemClassCategory: 0 }, { Id: 'SoulCore', ItemClassCategory: 1 }, { Id: 'DONOTUSE5', ItemClassCategory: null }]),
    ItemClassCategories: rows([{ Id: 'BodyArmour' }, { Id: 'SoulCore' }]),
    ArmourTypes: rows([{ BaseItemType: 0, Armour: 45, Evasion: 0, EnergyShield: 0 }]),
    SoulCores: rows([{ BaseItemType: 1 }]),
    SoulCoreStats: rows([
      { SoulCore: 0, StatCategory: 1, Stats: [2], StatsValues: [-25] },
      { SoulCore: 0, StatCategory: 0, Stats: [1], StatsValues: [45] }
    ]),
    SoulCoreStatCategories: rows([{ Id: 'Armour' }, { Id: 'Martial Weapon Wand or Staff' }]),
    AttributeRequirements: rows([{ BaseItemType: 0, ReqStr: 7, ReqDex: 0, ReqInt: 0 }]),
    WeaponTypes: rows([{ BaseItemType: 4, CritChance: 500, Speed: 625, DamageMin: 24, DamageMax: 111 }])
  }
  return {
    game: 'poe2',
    table: async (name: string) => tables[name],
    text: async (p: string) => { if (p in files) return files[p]; throw noFile() }
  }
}

const STATS = [
  'description', '\t1 base_maximum_life', '\t1', '\t\t# "{0:+d} to maximum [Life]"', '',
  'description', '\t1 spirit_+%', '\t3',
  '\t\t# gem_quality "{0}% increased [Spirit]"',
  '\t\t1|# "{0}% increased [Spirit]"',
  '\t\t#|-1 "{0}% reduced [Spirit]" negate 1', ''
].join('\n')
const FILES = {
  'data/statdescriptions/stat_descriptions.csd': STATS,
  'data/statdescriptions/tablet_stat_descriptions.csd': ['description', '\t1 map_monster_life_+%', '\t1', '\t\t# "{0}% more Monster Life"', ''].join('\n'),
  'Metadata/Items/Armours/BodyArmours/AbstractBodyArmour.it': 'extends "Metadata/Items/Armours/AbstractArmour"\n\ttag = "body_armour"\n',
  'Metadata/Items/Armours/AbstractArmour.it': 'extends "nothing"\n\ttag = "armour"\n\ttag = "default"\n'
}

describe('poe2Sources', async () => {
  const src = await poe2Sources(fakeGame(FILES), ['stat_descriptions', 'tablet_stat_descriptions', 'atlas_stat_descriptions'])

  it('reads the stat description files the game has, skipping the rest', () => {
    expect(Object.keys(src.statFiles)).toEqual(['stat_descriptions', 'tablet_stat_descriptions'])
    expect(src.statFiles.tablet_stat_descriptions[0].ids).toEqual(['map_monster_life_+%'])
  })

  it('leaves out gem quality wordings: no stat line takes one', () => {
    const spirit = src.statFiles.stat_descriptions.find((e: any) => e.ids[0] === 'spirit_+%')
    expect(spirit.English.map((w: any) => w.string)).toEqual(['{0}% increased [Spirit]', '{0}% reduced [Spirit]'])
  })

  it('gives bases their class, size, armour and inherited tags', () => {
    expect(src.baseItems['Metadata/Items/Armours/BodyArmours/FourBodyStr1']).toEqual({
      name: 'Rusted Cuirass',
      item_class: 'Body Armour',
      tags: ['str_armour', 'body_armour', 'armour', 'default'],
      inventory_width: 2,
      inventory_height: 3,
      drop_level: 1,
      domain: 'item',
      properties: { armour: { min: 45, max: 45 } },
      release_state: 'released',
      // What it needs (AttributeRequirements; the level it drops at) and its implicit mods by id.
      requirements: { level: 1, strength: 7, dexterity: 0, intelligence: 0 },
      implicits: ['IncreasedLife1']
    })
    // A base with no AttributeRequirements row needs no attributes.
    expect(src.baseItems['Metadata/Items/SoulCores/RuneLife'].requirements).toEqual({ level: undefined, strength: 0, dexterity: 0, intelligence: 0 })
  })

  it('gives a weapon its damage, attack time and crit (WeaponTypes), as RePoE names them', () => {
    expect(src.baseItems['Metadata/Items/Weapons/TwoHandWeapons/Crossbows/FourCrossbow8'].properties).toEqual({ physical_damage_min: 24, physical_damage_max: 111, attack_time: 625, critical_strike_chance: 500 })
    expect(src.baseItems['Metadata/Items/Armours/BodyArmours/FourBodyStr1'].properties).not.toHaveProperty('attack_time')
  })

  it('keeps placeholder bases the trade site may list, but not nameless ones', () => {
    expect(src.baseItems['Metadata/Items/Currency/Hidden'].name).toBe('[DNT] Not Shown To Players')
    expect(src.baseItems['Metadata/Items/Nothing']).toBeUndefined()
  })

  it('gives item classes their category, none for a class without one', () => {
    expect(src.itemClasses['Body Armour']).toEqual({ category_id: 'BodyArmour' })
    expect(src.itemClasses.DONOTUSE5).toEqual({})
  })

  it('words a rune\'s lines per kind of item, kinds in name order', () => {
    const rune = src.augments['Metadata/Items/SoulCores/RuneLife']
    expect(Object.keys(rune.categories)).toEqual(['Armour', 'Martial Weapon Wand or Staff'])
    expect(rune.categories.Armour).toEqual({ stats: [{ id: 'base_maximum_life' }], stat_text: ['+45 to maximum [Life]'] })
    expect(rune.categories['Martial Weapon Wand or Staff'].stat_text).toEqual(['25% reduced [Spirit]'])
  })

  it('names area mods so waystone mod stats are found, strongbox mods apart', () => {
    expect(src.mods.MapMonsterLife1).toEqual({ domain: 'area', generation_type: 'prefix', stats: [{ id: 'map_monster_life_+%', min: 20, max: 29 }], spawn_weights: [] })
    expect(src.mods.MapStrongbox1.domain).toBe('strongbox')
    expect(src.mods.IncreasedLife1.domain).toBe('item')
  })

  it('words a mod as the item shows it, with its roll range and spawn weights', () => {
    expect(src.mods.CorruptionLife1).toEqual({
      domain: 'item',
      generation_type: 'corrupted',
      stats: [{ id: 'base_maximum_life', min: 40, max: 30 }],
      spawn_weights: [{ tag: 'str_armour', weight: 0 }, { tag: 'default', weight: 1 }],
      text: '+(30-40) to maximum [Life]'
    })
  })

  it('refuses a game with no stat descriptions, and PoE 1', async () => {
    await expect(poe2Sources(fakeGame({}), ['stat_descriptions'])).rejects.toThrow(/no stat_descriptions/)
    await expect(poe2Sources({ ...fakeGame(FILES), game: 'poe1' }, [])).rejects.toThrow(/PoE 2 only/)
  })
})
