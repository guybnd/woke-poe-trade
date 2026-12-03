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
  ItemClasses: rows([{ Id: 'Active Skill Gem' }, { Id: 'Support Skill Gem' }, { Id: 'StackableCurrency' }, { Id: 'SoulCore' }, { Id: 'Body Armour' }]),
  BaseItemTypes: rows([
    { Id: 'Metadata/Items/Gem/SkillGemSpark', Name: 'Spark', ItemClass: 0 },
    { Id: 'Metadata/Items/Gem/SupportGemLineage', Name: 'Atziri\'s Communion', ItemClass: 1 },
    { Id: 'Metadata/Items/Currency/CurrencyAddModToRare', Name: 'Exalted Orb', ItemClass: 2 },
    { Id: 'Metadata/Items/SoulCores/RuneDexterity', Name: 'Adept Rune', ItemClass: 3 },
    { Id: 'Metadata/Items/Armours/Body', Name: 'Rusted Cuirass', ItemClass: 4 },
    { Id: 'Metadata/Items/Gem/SkillGemSparkFromItem', Name: 'Spark', ItemClass: 0 },
    { Id: 'Metadata/Items/Currency/Hidden', Name: '[DNT] Test', ItemClass: 2 }
  ]),
  SkillGems: rows([
    { BaseItemType: 0, GemEffects: [0], GemType: 0, GemColour: 3, CraftingLevel: 1, MinLevelReq: 1 },
    { BaseItemType: 1, GemEffects: [1], GemType: 1, GemColour: 2, CraftingLevel: 0, MinLevelReq: 65 },
    // A unique's own copy of Spark: no tier, no colour; the real gem wins.
    { BaseItemType: 5, GemEffects: [0], GemType: 0, GemColour: 4, CraftingLevel: 0, MinLevelReq: 1 }
  ]),
  GemEffects: rows([
    { GrantedEffect: 0, SupportText: '', GemTags: [0, 1] },
    { GrantedEffect: 1, SupportText: 'Supports [Persistent] Buff Skills.', GemTags: [2, 3] }
  ]),
  GemTags: rows([{ Name: '[Spell]' }, { Name: '[Lightning|Lightning]' }, { Name: 'Support' }, { Name: '' }]),
  GrantedEffects: rows([{ ActiveSkill: 0, IsSupport: false }, { ActiveSkill: null, IsSupport: true }]),
  ActiveSkills: rows([{ Description: 'Launch a spray of sparking\nProjectiles.' }]),
  CurrencyItems: rows([
    { BaseItemType: 2, Description: 'Augments a [ItemRarity|Rare] item with a new random modifier', Directions: 'Right click this item then left click a rare item to apply it.' },
    { BaseItemType: 3, Description: 'Place into an empty [Augment] Socket in any Equipment.', Directions: '' }
  ])
}
const fakeGame = () => ({ game: 'poe2', table: async (name: string) => TABLES[name] })

describe('poe2ItemText', async () => {
  const { gems, stackables } = await poe2ItemText(fakeGame())

  it('reads gems: class, tags, attribute, tier, level and what they do', () => {
    expect(gems.Spark).toEqual({ class: 'active', tags: ['Spell', 'Lightning'], attr: 'intelligence', tier: 1, level: 1, text: 'Launch a spray of sparking Projectiles.' })
    expect(gems["Atziri's Communion"]).toEqual({ class: 'support', tags: ['Support'], attr: 'dexterity', level: 65, text: 'Supports Persistent Buff Skills.' })
  })

  it('reads stackables: what they do and how, a rune\'s description as how', () => {
    expect(stackables['Exalted Orb']).toEqual({ class: 'StackableCurrency', text: 'Augments a Rare item with a new random modifier', help: 'Right click this item then left click a rare item to apply it.' })
    expect(stackables['Adept Rune']).toEqual({ class: 'SoulCore', help: 'Place into an empty Augment Socket in any Equipment.' })
  })

  it('leaves out other classes and hidden names', () => {
    expect(Object.keys(gems)).toEqual(["Atziri's Communion", 'Spark'])
    expect(Object.keys(stackables)).toEqual(['Adept Rune', 'Exalted Orb'])
  })

  it('refuses PoE 1', async () => {
    await expect(poe2ItemText({ game: 'poe1', table: async () => [] })).rejects.toThrow(/PoE 2 only/)
  })
})

describe('mergeItemText', () => {
  const game = {
    gems: { Spark: { class: 'active', tags: ['Spell'], text: 'Launch sparks.' }, 'New Gem': { class: 'active' }, 'Fossil Gem': { class: 'active' } },
    stackables: { 'Essence of Ice': { class: 'StackableCurrency', text: 'Upgrades a Normal item' }, 'Adept Rune': { class: 'SoulCore', help: 'Any Equipment.' } }
  }
  const old = {
    gems: { Spark: { class: 'active', tags: ['Spell', 'Old'], text: 'Old text.' }, 'Uncut Skill Gem': { class: 'active' } },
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
