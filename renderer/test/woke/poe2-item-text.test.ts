// scripts/game-data/poe2-item-text.mjs: Ctrl+Space's PoE 2 gem and stackable
// text from the game's tables, with what only the old (wiki-built) file has
// kept. A real run on 0.5.5.10 matched the wiki's gem tiers, attributes and
// help texts, and brought newer text where the wiki was behind (0.5's rune
// sockets, re-tagged gems).
import { describe, expect, it } from 'vitest'
import * as itemText from '../../../scripts/game-data/poe2-item-text.mjs'

const { poe2ItemText, mergeItemText, plain } = itemText as any

const rows = (list: Array<Record<string, unknown>>) => list.map((r, i) => ({ _index: i, ...r }))
const TABLES: Record<string, unknown[]> = {
  ItemClasses: rows([{ Id: 'Active Skill Gem' }, { Id: 'Support Skill Gem' }, { Id: 'StackableCurrency' }, { Id: 'SoulCore' }, { Id: 'Body Armour' },
    { Id: 'One Hand Sword', Name: 'One Hand Swords' }, { Id: 'TrapTool', Name: 'Traps' }, { Id: 'UtilityFlask', Name: 'Charms' }, { Id: 'LifeFlask', Name: 'Life Flasks' }, { Id: 'BrequelFruit' }]),
  BaseItemTypes: rows([
    { Id: 'Metadata/Items/Gem/SkillGemSpark', Name: 'Spark', ItemClass: 0 },
    { Id: 'Metadata/Items/Gem/SupportGemLineage', Name: 'Atziri\'s Communion', ItemClass: 1 },
    { Id: 'Metadata/Items/Currency/CurrencyAddModToRare', Name: 'Exalted Orb', ItemClass: 2 },
    { Id: 'Metadata/Items/SoulCores/RuneDexterity', Name: 'Adept Rune', ItemClass: 3 },
    { Id: 'Metadata/Items/Armours/Body', Name: 'Rusted Cuirass', ItemClass: 4 },
    { Id: 'Metadata/Items/Gem/SkillGemSparkFromItem', Name: 'Spark', ItemClass: 0 },
    { Id: 'Metadata/Items/Currency/Hidden', Name: '[DNT] Test', ItemClass: 2 },
    { Id: 'Metadata/Items/SoulCores/AldurLegacy7', Name: 'Legacy of Bluetongue', ItemClass: 3 },
    { Id: 'Metadata/Items/Weapons/TwoHandWeapons/Traps/FourTrap4', Name: 'Urn Trap', ItemClass: 6 },
    { Id: 'Metadata/Items/Gem/SkillGemReleaseToxins', Name: 'Release Toxins', ItemClass: 0 },
    { Id: 'Metadata/Items/Weapons/TwoHandWeapons/Traps/FourTrap1', Name: 'Basket Trap', ItemClass: 6 },
    { Id: 'Metadata/Items/Flasks/FourCharm4', Name: 'Dousing Charm', ItemClass: 7, Width: 1, Height: 1, DropLevel: 32, Implicit_Mods: [0] },
    { Id: 'Metadata/Items/Flasks/FourCharm7', Name: 'Ruby Charm', ItemClass: 7, Width: 1, Height: 1, DropLevel: 33, Implicit_Mods: [] },
    { Id: 'Metadata/Items/Flasks/FourFlaskLife9', Name: 'Ultimate Life Flask', ItemClass: 8, Width: 1, Height: 2, DropLevel: 60, Implicit_Mods: [] },
    { Id: 'Metadata/Items/Currency/BreachFruit3', Name: 'Banded Wombgift', ItemClass: 9 },
    { Id: 'Metadata/Items/Currency/EssenceStrength', Name: 'Essence of Might', ItemClass: 2 }
  ]),
  // An essence's outcomes: one row per kind of gear, a mod or its own words.
  Essences: rows([{ BaseItemType: 15 }]),
  EssenceMods: rows([
    { Essence: 0, TargetItemCategory: 0, Mod: 1, DisplayMod: null, Text: '' },
    { Essence: 0, TargetItemCategory: 1, Mod: 0, DisplayMod: null, Text: '[Mark] of the Abyssal Lord' }
  ]),
  EssenceTargetItemCategories: rows([{ Text: 'Quarterstaff or Ranged Weapon' }, { Text: 'Ring' }]),
  // A Wombgift's text: its reward type's (no CurrencyItems row), 1.0.0.5.3's.
  BrequelFruitTypes: rows([{ BaseItemType: 14, Reward: 0 }]),
  BrequelFruitRewardTypes: rows([{ Description: 'Can grow into a Belt on the Genesis Tree', PCPrompt: 'Place this item into the belt womb on the Genesis Tree. Right click to retrieve from the Genesis Tree.' }]),
  // 1.0's flask tables (a real run's values): a charm's buff is a flag
  // (immunity) or stats; a life flask recovers over RecoveryTime tenths of a second.
  Flasks: rows([
    { BaseItemType: 11, Type: 3, LifePerUse: 0, ManaPerUse: 0, RecoveryTime: 30, UtilityBuff: [0] },
    { BaseItemType: 12, Type: 3, LifePerUse: 0, ManaPerUse: 0, RecoveryTime: 40, UtilityBuff: [1] },
    { BaseItemType: 13, Type: 1, LifePerUse: 920, ManaPerUse: 0, RecoveryTime: 30, UtilityBuff: [] }
  ]),
  ComponentCharges: rows([
    { BaseItemTypesKey: 'Metadata/Items/Flasks/FourCharm4', MaxCharges: 40, PerCharge: 30 },
    { BaseItemTypesKey: 'Metadata/Items/Flasks/FourCharm7', MaxCharges: 40, PerCharge: 30 },
    { BaseItemTypesKey: 'Metadata/Items/Flasks/FourFlaskLife9', MaxCharges: 75, PerCharge: 10 }
  ]),
  UtilityFlaskBuffs: rows([{ BuffDefinition: 0, StatValues: [] }, { BuffDefinition: 1, StatValues: [25] }]),
  BuffDefinitions: rows([
    { Description: 'All Ignite has been removed from you.', Stats: [], GrantedFlags: [7] },
    { Description: 'You have additional Fire Resistance.', Stats: [8], GrantedFlags: [] }
  ]),
  Mods: rows([{ Id: 'CharmImplicitUseOnIgnite1', Stat1: 6, Stat1Value: 1 }, { Id: 'EssenceDex', Stat1: 0, Stat1Value: 12 }]),
  SkillGems: rows([
    { BaseItemType: 0, GemEffects: [0], GemType: 0, GemColour: 3, CraftingLevel: 1, MinLevelReq: 1 },
    { BaseItemType: 1, GemEffects: [1], GemType: 1, GemColour: 2, CraftingLevel: 0, MinLevelReq: 65 },
    // A unique's own copy of Spark: no tier, no colour; the real gem wins.
    { BaseItemType: 5, GemEffects: [0], GemType: 0, GemColour: 4, CraftingLevel: 0, MinLevelReq: 1 },
    // A trap's own skill: read as a gem too (the build keeps it out, the app's item list lacks it).
    { BaseItemType: 9, GemEffects: [2], GemType: 0, GemColour: 4, CraftingLevel: 0, MinLevelReq: 1 }
  ]),
  GemEffects: rows([
    { GrantedEffect: 0, SupportText: '', GemTags: [0, 1] },
    { GrantedEffect: 1, SupportText: 'Supports [Persistent] Buff Skills.', GemTags: [2, 3] },
    { GrantedEffect: 2, SupportText: '', GemTags: [] }
  ]),
  GemTags: rows([{ Name: '[Spell]' }, { Name: '[Lightning|Lightning]' }, { Name: 'Support' }, { Name: '' }]),
  GrantedEffects: rows([{ ActiveSkill: 0, IsSupport: false }, { ActiveSkill: null, IsSupport: true }, { ActiveSkill: 1, IsSupport: false }]),
  ActiveSkills: rows([{ Description: 'Launch a spray of sparking\nProjectiles.' }, { Description: 'Releases a cloud of [Poison|Poisonous] gas when a [Trap] is Triggered.' }]),
  CurrencyItems: rows([
    { BaseItemType: 2, Description: 'Augments a [ItemRarity|Rare] item with a new random modifier', Directions: 'Right click this item then left click a rare item to apply it.' },
    { BaseItemType: 3, Description: 'Place into an empty [Augment] Socket in any Equipment.', Directions: '' },
    { BaseItemType: 15, Description: 'Upgrades a [ItemRarity|Magic] item', Directions: '' }
  ]),
  ItemInherentSkills: rows([{ BaseItemType: 8, SkillsGranted: [3] }]),
  // 1.0's tables (the values of a real run): Adept Rune on all gear with
  // bonded lines on two slots; a Legacy rune on its one weapon class, with a
  // limit of its own.
  SoulCores: rows([{ BaseItemType: 3, Limit: null, Type: 0 }, { BaseItemType: 7, Limit: 1, Type: 0 }]),
  SoulCoreStats: rows([
    { SoulCore: 0, StatCategory: 0, Stats: [0], StatsValues: [9], BondedStats: [], BondedStatsValues: [] },
    { SoulCore: 0, StatCategory: 1, Stats: [], StatsValues: [], BondedStats: [1, 2], BondedStatsValues: [20, 20] },
    { SoulCore: 1, StatCategory: 2, Stats: [3], StatsValues: [75], BondedStats: [4], BondedStatsValues: [5] },
    // A stat no wording covers: left out, and listed.
    { SoulCore: 1, StatCategory: 2, Stats: [5], StatsValues: [1], BondedStats: [], BondedStatsValues: [] }
  ]),
  SoulCoreStatCategories: rows([
    { Id: 'All', TargetItemClasses: [], Display: 'All Equipment' },
    { Id: 'Armour', TargetItemClasses: [], Display: 'Armour' },
    { Id: 'One Hand Sword', TargetItemClasses: [5], Display: '' }
  ]),
  SoulCoreTypes: rows([{ Name: '[Rune|Rune]' }]),
  SoulCoreLimits: rows([{ Limit: 1, Text: '' }, { Limit: 1, Text: '{0} [AldursLegacy|Aldur\'s Legacy]' }]),
  Stats: rows([{ Id: 'additional_dexterity' }, { Id: 'base_maximum_life' }, { Id: 'base_maximum_mana' }, { Id: 'damage_+%_while_on_low_mana' }, { Id: 'maximum_mana_+%' }, { Id: 'hidden_flag' },
    { Id: 'local_flask_use_on_affected_by_ignite' }, { Id: 'base_immune_to_ignite' }, { Id: 'base_fire_damage_resistance_%' }])
}
const WORDS: Record<string, (v: number) => string> = {
  'additional_dexterity': v => `+${v} to [Dexterity|Dexterity]`,
  'base_maximum_life': v => `+${v} to maximum Life`,
  'base_maximum_mana': v => `+${v} to maximum Mana`,
  'damage_+%_while_on_low_mana': v => `${v}% increased Damage while on [LowMana|Low Mana]`,
  'maximum_mana_+%': v => `${v}% increased maximum Mana`,
  'local_flask_use_on_affected_by_ignite': () => 'Used when you become [Ignite|Ignited]',
  'base_immune_to_ignite': () => 'Immune to [Ignite]',
  'base_fire_damage_resistance_%': v => `+${v}% to [Fire] Resistance`
}
// stat-text.mjs's lines(): one line per worded stat, none for the rest.
const words = { lines: (values: Record<string, number>) => Object.entries(values).flatMap(([id, v]) => WORDS[id] ? [WORDS[id](v)] : []) }
const fakeGame = () => ({ game: 'poe2', table: async (name: string) => TABLES[name] })

describe('poe2ItemText', async () => {
  const { gems, stackables, flasks, unworded } = await poe2ItemText(fakeGame(), { words })

  it('reads flasks and charms: recovery or duration, charges, the level, what uses a charm and its buff', () => {
    expect(flasks['Dousing Charm']).toEqual({ kind: 'charm', category: 'Charm', w: 1, h: 1, level: 32, class: 'Charms', seconds: 3, charges: [30, 40], lines: ['Used when you become Ignited'], buff: ['Immune to Ignite'] })
    expect(flasks['Ruby Charm'].buff).toEqual(['+25% to Fire Resistance'])
    expect(flasks['Ultimate Life Flask']).toEqual({ kind: 'life', category: 'Flask', w: 1, h: 2, level: 60, class: 'Life Flasks', recovers: 920, seconds: 3, charges: [10, 75] })
  })

  it('reads gems: class, tags, attribute, tier, level and what they do', () => {
    expect(gems.Spark).toEqual({ class: 'active', tags: ['Spell', 'Lightning'], attr: 'intelligence', tier: 1, level: 1, text: 'Launch a spray of sparking Projectiles.' })
    expect(gems["Atziri's Communion"]).toEqual({ class: 'support', tags: ['Support'], attr: 'dexterity', level: 65, text: 'Supports Persistent Buff Skills.' })
  })

  it('reads stackables: what they do and how, a rune\'s description as how', () => {
    expect(stackables['Exalted Orb']).toEqual({ class: 'StackableCurrency', text: 'Augments a Rare item with a new random modifier', help: 'Right click this item then left click a rare item to apply it.' })
    expect(stackables['Adept Rune'].help).toBe('Place into an empty Augment Socket in any Equipment.')
  })

  it('reads a rune\'s lines per slot from the SoulCores tables: the slot\'s name, else its item classes\'', () => {
    expect(stackables['Adept Rune'].augment).toEqual({
      type: 'Rune',
      stats: ['All Equipment: +9 to Dexterity'],
      bonded: ['Armour: +20 to maximum Life', '+20 to maximum Mana']
    })
    expect(stackables['Legacy of Bluetongue'].augment).toEqual({
      type: 'Rune',
      stats: ['One Hand Swords: 75% increased Damage while on Low Mana'],
      bonded: ['One Hand Swords: 5% increased maximum Mana'],
      limit: '1 Aldur\'s Legacy'
    })
    expect(unworded).toEqual(['Legacy of Bluetongue (One Hand Swords): hidden_flag'])
  })

  it('reads a Wombgift\'s text from its reward type', () => {
    expect(stackables['Banded Wombgift']).toEqual({ class: 'BrequelFruit', text: 'Can grow into a Belt on the Genesis Tree', help: 'Place this item into the belt womb on the Genesis Tree. Right click to retrieve from the Genesis Tree.' })
  })

  it('gives a trap the skill it grants, and nothing to one that grants none', () => {
    expect(stackables['Urn Trap']).toEqual({ class: 'TrapTool', stats: ['Grants Skill: Release Toxins'], text: 'Releases a cloud of Poisonous gas when a Trap is Triggered.' })
    expect(stackables['Basket Trap']).toEqual({ class: 'TrapTool' })
  })

  it('reads an essence\'s outcomes per kind of gear; released apps get them without Trap', () => {
    expect(stackables['Essence of Might']).toEqual({
      class: 'StackableCurrency',
      text: 'Upgrades a Magic item Quarterstaff or Bow or Crossbow: +12 to Dexterity Ring: Mark of the Abyssal Lord',
      now: 'Upgrades a Magic item Quarterstaff or Bow, Trap or Crossbow: +12 to Dexterity Ring: Mark of the Abyssal Lord'
    })
  })

  it('leaves out other classes and hidden names', () => {
    expect(Object.keys(gems)).toEqual(["Atziri's Communion", 'Release Toxins', 'Spark'])
    expect(Object.keys(stackables)).toEqual(['Adept Rune', 'Banded Wombgift', 'Basket Trap', 'Essence of Might', 'Exalted Orb', 'Legacy of Bluetongue', 'Urn Trap'])
  })

  it('refuses PoE 1', async () => {
    await expect(poe2ItemText({ game: 'poe1', table: async () => [] })).rejects.toThrow(/PoE 2 only/)
  })
})

describe('mergeItemText', () => {
  const game = {
    gems: { 'Spark': { class: 'active', tags: ['Spell'], text: 'Launch sparks.' }, 'New Gem': { class: 'active' }, 'Fossil Gem': { class: 'active' } },
    stackables: { 'Essence of Ice': { class: 'StackableCurrency', text: 'Upgrades a Normal item' }, 'Adept Rune': { class: 'SoulCore', help: 'Any Equipment.' } }
  }
  const old = {
    gems: { 'Spark': { class: 'active', tags: ['Spell', 'Old'], text: 'Old text.' }, 'Uncut Skill Gem': { class: 'active' } },
    stackables: {
      'Essence of Ice': { class: 'StackableCurrency', text: 'Upgrades a Normal item Gloves: +10% Cold Resistance', help: 'Right click it.' },
      'Adept Rune': { class: 'SoulCore', augment: { type: 'Rune', stats: ['+9 to Dexterity'] }, help: 'Weapon or Armour.' }
    }
  }
  const out = mergeItemText(game, old, new Set(['New Gem']))

  it('takes the game\'s fields over the old ones', () => {
    expect(out.gems.Spark).toEqual({ class: 'active', tags: ['Spell'], text: 'Launch sparks.' })
    expect(out.stackables['Adept Rune'].help).toBe('Any Equipment.')
  })

  it('keeps what the game lacks: augment lines, help, and outcomes after the game\'s text', () => {
    expect(out.stackables['Adept Rune'].augment).toEqual({ type: 'Rune', stats: ['+9 to Dexterity'] })
    expect(out.stackables['Essence of Ice']).toEqual({ class: 'StackableCurrency', text: 'Upgrades a Normal item Gloves: +10% Cold Resistance', help: 'Right click it.' })
  })

  it('lists a text the game reworded when the old one had more after it', () => {
    const r = mergeItemText({ gems: {}, stackables: { Essence: { class: 'StackableCurrency', text: 'New wording' } } },
      { gems: {}, stackables: { Essence: { class: 'StackableCurrency', text: 'Old wording Gloves: +10% Cold Resistance' } } })
    expect(r.stackables.Essence.text).toBe('New wording')
    expect(r.reworded).toEqual(['stackables: Essence'])
    expect(out.reworded).toEqual([])
  })

  it('drops an outcome the game took off an essence or alloy, and calls neither reworded', () => {
    const row = (text: string) => ({ class: 'StackableCurrency', text })
    const names = ['Essence of Ice', 'Swift Alloy']
    const all = (text: string) => ({ gems: {}, stackables: Object.fromEntries(names.map(n => [n, row(text)])) })
    const r = mergeItemText({ ...all('Upgrades it Gloves: +5 to Strength'), outcomes: new Set(names) }, all('Upgrades it Gloves: +5 to Strength Ring: +9 to Dexterity'))
    for (const n of names) expect(r.stackables[n].text).toBe('Upgrades it Gloves: +5 to Strength')
    expect(r.reworded).toEqual([])
  })

  it('adds a new name only when the app knows the item, and keeps old names the game lacks', () => {
    expect(out.gems['New Gem']).toEqual({ class: 'active' })
    expect(out.gems['Fossil Gem']).toBeUndefined()
    expect(out.gems['Uncut Skill Gem']).toEqual({ class: 'active' })
    expect(out.kept).toEqual(['gems: Uncut Skill Gem'])
  })
})

describe('plain', () => {
  it('drops the game\'s markup and line breaks', () => {
    expect(plain('[ItemRarity|Rare] <colour:yellow>{bold}\n[Fire]')).toBe('Rare bold Fire')
  })
})
