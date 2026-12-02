// scripts/build-base-tips.mjs: base and currency tooltips (tips/bases.json,
// tips/items.json) from the game's own tables, item files and strings.
// Fixture rows stand in for the game; the last block reads the built files.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import * as script from '../../scripts/build-base-tips.mjs'
import * as parser from '../../../scripts/game-data/stat-descriptions.mjs'
import * as text from '../../../scripts/game-data/stat-text.mjs'
import { baseTip, itemTip, type TipBase, type TipItem, type TipLine } from '@/web/woke/ui/tooltip/tip-content'

const { baseTips, unlink } = script as any
const { parseStatDescriptions } = parser as any
const { wordings } = text as any

const PASSIVE = wordings([parseStatDescriptions([
  'description', '\t1 base_global_chance_to_knockback_%', '\t1', '\t\t# "{0}% chance to [Knockback|Knock Enemies Back] on hit"', ''
].join('\n'))])

const TABLES = {
  bases: [
    { Id: 'Metadata/Items/Currency/CurrencyRerollRare', Name: 'Chaos Orb', DropLevel: 12, ItemClassesKey: 0 },
    { Id: 'Metadata/Items/Armours/BodyArmours/BodyInt16', Name: 'Vaal Regalia', DropLevel: 68, ItemClassesKey: 1 },
    { Id: 'Metadata/Items/Weapons/OneHandWeapons/OneHandSwords/Rapier1', Name: 'Rusted Spike', DropLevel: 1, ItemClassesKey: 2 },
    { Id: 'Metadata/Items/MapFragments/Primordial/QuestCleansingFireKey', Name: 'Polaric Invitation', DropLevel: 1, ItemClassesKey: 3 },
    { Id: 'Metadata/Items/MapFragments/Primordial/CurrencyCleansingFireKey', Name: 'Polaric Invitation', DropLevel: 1, ItemClassesKey: 3 },
    { Id: 'Metadata/Items/Jewels/JewelStr', Name: 'Crimson Jewel', DropLevel: 1, ItemClassesKey: 4 },
    { Id: 'Metadata/Items/Currency/AncestralTattooTasalio1', Name: 'Tattoo of the Tasalio Tideshifter', DropLevel: 1, ItemClassesKey: 0 },
    { Id: 'Metadata/Items/Amulets/Amulet1', Name: 'Coral Amulet', DropLevel: 1, ItemClassesKey: 5 }
  ],
  classes: [{ Id: 'StackableCurrency' }, { Id: 'Body Armour' }, { Id: 'One Hand Sword' }, { Id: 'MapFragment' }, { Id: 'Jewel' }, { Id: 'Amulet' }],
  armour: [{ BaseItemTypesKey: 1, ArmourMin: 0, ArmourMax: 0, EvasionMin: 0, EvasionMax: 0, EnergyShieldMin: 171, EnergyShieldMax: 197, WardMin: 0, WardMax: 0 }],
  weapons: [{ BaseItemTypesKey: 2, Critical: 550, Speed: 645, DamageMin: 5, DamageMax: 11 }],
  requirements: [
    { BaseItemTypesKey: 'Metadata/Items/Armours/BodyArmours/BodyInt16', ReqStr: 0, ReqDex: 0, ReqInt: 194 },
    { BaseItemTypesKey: 'Metadata/Items/Weapons/OneHandWeapons/OneHandSwords/Rapier1', ReqStr: 0, ReqDex: 20, ReqInt: 0 }
  ],
  currency: [
    { BaseItemTypesKey: 0, StackSize: 20, Description: 'Reforges a rare item with new random modifiers', Directions: 'Right click this item then left click a rare item to apply it.' },
    { BaseItemTypesKey: 6, StackSize: 10, Description: '', Directions: 'Right click this item then left click an allocated Passive Skill.' }
  ],
  tattoos: [{ Tattoo: 6, Override: 0 }],
  overrides: [{ Stats: [0], StatValues: [5], Limit: 0 }],
  limits: [{ Description: '1 Tasalio Tattoo' }],
  stats: [{ Id: 'base_global_chance_to_knockback_%' }]
}
const IT_TEXT: Record<string, string> = {
  'Metadata/Items/MapFragments/Primordial/CurrencyCleansingFireKey': 'Open portals to Polaric Void by using this item in a personal Map Device.',
  'Metadata/Items/Jewels/JewelStr': 'Place into an allocated Jewel Socket on the Passive Skill Tree.'
}
const NAMES = new Set(['Chaos Orb', 'Vaal Regalia', 'Rusted Spike', 'Polaric Invitation', 'Crimson Jewel', 'Tattoo of the Tasalio Tideshifter', 'Coral Amulet'])

describe('baseTips', () => {
  const { items, bases } = baseTips(TABLES, (id: string) => IT_TEXT[id], PASSIVE, NAMES)

  it('words currency from its currency row', () => {
    expect(items['Chaos Orb']).toEqual({ d: 'Reforges a rare item with new random modifiers', u: 'Right click this item then left click a rare item to apply it.', n: 20 })
  })

  it('words a tattoo by its passive, with its limit', () => {
    expect(items['Tattoo of the Tasalio Tideshifter'].d).toBe('5% chance to Knock Enemies Back on hit\nLimited to 1 Tasalio Tattoo')
  })

  it('takes a fragment\'s use from its item file, skipping the quest copy', () => {
    expect(items['Polaric Invitation']).toEqual({ u: 'Open portals to Polaric Void by using this item in a personal Map Device.' })
  })

  it('gives equipment its stats, and a level only with attribute requirements', () => {
    expect(bases['Vaal Regalia']).toEqual({ es: [171, 197], l: 68, i: 194 })
    expect(bases['Rusted Spike']).toEqual({ ph: [5, 11], at: 645, cr: 550, l: 1, d: 20 })
    expect(bases['Coral Amulet']).toEqual({})
  })

  it('keeps a jewel a base, not a currency', () => {
    expect(bases['Crimson Jewel']).toEqual({})
    expect(items['Crimson Jewel']).toBeUndefined()
  })

  it('unlinks the game\'s keyword links', () => {
    expect(unlink('Trigger [TriggerSummonedAncestorKaom::1|Summon Spirit of Kaom] on [Blind]')).toBe('Trigger Summon Spirit of Kaom on Blind')
  })
})

// The built files, as the tooltips show them (PoE 1: data/tips is PoE 1's only).
describe('tips/items.json and bases.json from the game', () => {
  const read = (f: string) => JSON.parse(readFileSync(join(__dirname, '../../public/data/tips', f), 'utf8'))
  const items: Record<string, TipItem> = read('items.json')
  const bases: Record<string, TipBase> = read('bases.json')
  const flat = (lines: TipLine[][]) => lines.flat().map(l => l.map(p => p.text).join(''))

  it('shows Chaos Orb as the game does', () => {
    expect(flat(itemTip('Chaos Orb', items['Chaos Orb'], 'item').sections))
      .toEqual(expect.arrayContaining(['Stack Size: 20', 'Reforges a rare item with new random modifiers', 'Right click this item then left click a rare item to apply it.']))
  })

  it('shows a base\'s stats and requirements', () => {
    const lines = flat(baseTip('Vaal Regalia', bases['Vaal Regalia']).sections)
    expect(lines.join('\n')).toMatch(/Energy Shield: 171-197/)
    expect(lines.join('\n')).toMatch(/194 Int/)
  })

  it('has text the old sources lacked: tattoos, invitations, keys, Logbook', () => {
    expect(items['Loyalty Tattoo of Kaom'].d).toContain('Limited to 1 Loyalty Tattoo')
    expect(items['Polaric Invitation'].u).toMatch(/^Open portals to Polaric Void/)
    expect(items['Ancient Reliquary Key'].u).toMatch(/Ancient Reliquary/)
    expect(items['Expedition Logbook'].u).toMatch(/Dannig/)
  })

  it('takes the current row of a name the game has twice', () => {
    expect(items['Silver Coin'].d).toMatch(/Halls of the Dead/)
    expect(items['Prime Chaotic Resonator'].n).toBe(10)
  })

  it('shows no "Disabled" reward on a retired card, and no stats card for Viscera parts', () => {
    expect(Object.values(items).filter(i => i.d === 'Disabled')).toEqual([])
    expect(items['Buried Treasure'].d).toBeUndefined()
    expect(bases['Arachnid Egg Sac']).toBeUndefined()
  })
})
