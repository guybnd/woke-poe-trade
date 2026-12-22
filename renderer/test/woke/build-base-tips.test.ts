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

const { baseTips, unlink, visceraTips, visceraMarkup, tierLabel, mergeViscera, visceraLines } = script as any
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

// 3.30 Viscera: slot from the base's tag, versions from VisceraMod<file><tier>.
describe('visceraTips', () => {
  const words = wordings([parseStatDescriptions([
    'description', '\t1 cold_resistance_%', '\t1', '\t\t# "+{0}% to Cold Resistance"', '',
    'description', '\t1 life_%', '\t1', '\t\t# "{0}% more Maximum Life"', ''
  ].join('\n'))])
  const t = {
    bases: [
      { Id: 'Metadata/Items/Viscera/VisceraBrutus', ItemClassesKey: 0, TagsKeys: [1] },
      { Id: 'Metadata/Items/Viscera/VisceraCovenQueen', ItemClassesKey: 0, TagsKeys: [1] },
      { Id: 'Metadata/Items/Currency/CurrencyRerollRare', ItemClassesKey: 1, TagsKeys: [] }
    ],
    classes: [{ Id: 'Viscera' }, { Id: 'StackableCurrency' }],
    tags: [{ Id: 'default' }, { Id: 'viscera_head' }],
    stats: [{ Id: 'cold_resistance_%' }, { Id: 'life_%' }],
    mods: [
      { Id: 'VisceraModBrutusHigh', StatsKey1: 0, Stat1Min: 30, Stat1Max: 40 },
      { Id: 'VisceraModBrutusLow', StatsKey1: 0, Stat1Min: 10, Stat1Max: 15 },
      { Id: 'VisceraModBrutusMed', StatsKey1: 0, Stat1Min: 20, Stat1Max: 25 },
      { Id: 'VisceraModBrutusQueen', StatsKey1: 1, Stat1Min: 5, Stat1Max: 7 }
    ]
  }
  const byBase = visceraTips(t, words)

  it('reads the slot and the versions, Lesser to Greater', () => {
    expect(byBase.get(0)).toEqual({ slot: 'Head', tiers: [
      { label: 'Lesser', lines: ['+(10-15)% to Cold Resistance'] },
      { label: 'Standard', lines: ['+(20-25)% to Cold Resistance'] },
      { label: 'Greater', lines: ['+(30-40)% to Cold Resistance'] }
    ] })
  })

  it('gives a <Boss>Queen mod to the Coven Queen\'s Crown, named for the boss', () => {
    expect(byBase.get(1)).toEqual({ slot: 'Head', tiers: [{ label: 'Brutus', lines: ['(5-7)% more Maximum Life'] }] })
  })

  it('names versions: no suffix beside Uber is Standard, numbers are variants', () => {
    expect(['', 'Uber', '1', 'High2', 'Low'].map(tierLabel)).toEqual(['Standard', 'Uber', 'Variant 1', 'Greater 2', 'Lesser'])
  })

  it('merges the versions of bases that share a name (Artificial Appendage)', () => {
    const v = (l: string) => ({ slot: 'Upper Limb', tiers: [{ label: 'Standard', lines: [l] }] })
    expect(mergeViscera([v('a'), v('b')]).tiers).toEqual([{ label: 'Variant 1', lines: ['a'] }, { label: 'Variant 2', lines: ['b'] }])
  })

  it('never drops a version: grants a skill unworded, keeps the chance a wording drops at 100', () => {
    const w = wordings([parseStatDescriptions([
      'description', '\t1 charge_on_stun_%', '\t2', '\t\t1|99 "{0}% chance to gain an Endurance Charge on Stun"', '\t\t100|# "Gain an Endurance Charge on Stun"', ''
    ].join('\n'))])
    expect(visceraLines({ local_display_grant_level_x_petrification_statue: [20, 20] }, w)).toEqual(['Grants Level 20 Petrification Statue'])
    expect(visceraLines({ charge_on_stun_: [0, 0], local_display_grant_level_x_petrification_statue: [0, 0] }, w)).toEqual([])
    expect(visceraLines({ 'charge_on_stun_%': [75, 100] }, w)).toEqual(['(75-100)% chance to gain an Endurance Charge on Stun'])
  })

  it('writes one version plain, several each under its name', () => {
    expect(visceraMarkup({ slot: 'Torso', tiers: [{ label: 'Lesser', lines: ['a'] }] })).toBe('<default>{Torso}\n<augmented>{a}')
    expect(visceraMarkup({ slot: 'Torso', tiers: [{ label: 'Lesser', lines: ['extra (-6--4)%'] }, { label: 'Greater', lines: ['b\nc'] }] }))
      .toBe('<default>{Torso}\n<default>{Lesser: }<augmented>{extra -(6-4)%}\n<default>{Greater: }<augmented>{b}\n<augmented>{c}')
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

  it('gives every Viscera its slot, versions and use (Guy, 22 Dec: name-only tooltips)', () => {
    const viscera = readFileSync(join(__dirname, '../../public/data/en/items.ndjson'), 'utf8').split('\n').filter(Boolean)
      .map(l => JSON.parse(l)).filter(i => i.craftable?.category === 'Viscera').map(i => i.name as string)
    expect(viscera.length).toBeGreaterThan(150)
    expect(viscera.filter(n => !/^<default>\{(Head|Torso|Upper Limb|Lower Limb)\}\n<(augmented|default)>/.test(items[n]?.d ?? ''))).toEqual([])
    expect(viscera.filter(n => items[n].u !== 'Take this to the Wickerman in a town or hideout to attach it.')).toEqual([])
    // The game's copy of a Ghostly Claw (testing/fixtures/items/viscera-ghostly-claw.txt).
    expect(flat(itemTip('Ghostly Claw', items['Ghostly Claw'], 'item').sections))
      .toEqual(expect.arrayContaining(['Upper Limb', 'Standard: (8-12)% chance to gain Elusive on Kill']))
    expect(items["Coven Queen's Crown"].d).toContain('<default>{Brutus: }<augmented>{(5-7)% more Maximum Life}')
    expect(Object.values(items).filter(i => /\{Queen: \}/.test(i.d ?? ''))).toEqual([])
    // Review finds: no blank or bare-number labels, shared names merged, no version lost.
    expect(viscera.filter(n => /\{(\d*): \}/.test(items[n].d!))).toEqual([])
    expect(items['Artificial Appendage'].d).toContain('Variant 3: ')
    expect(items['Chimeral Eye'].d).toContain('Grants Level 20 Petrification Statue')
    expect(items['Defaced Bust'].d).toContain('(75-100)% chance to gain an Endurance Charge')
    expect(items['Vaal Appendage'].d).toContain('+(0.2-0.3) metres')
  })

  it('shows no "Disabled" reward on a retired card, and no stats card for Viscera parts', () => {
    expect(bases['Ghostly Claw']).toBeUndefined()
    expect(Object.values(items).filter(i => i.d === 'Disabled')).toEqual([])
    expect(items['Buried Treasure'].d).toBeUndefined()
    expect(bases['Arachnid Egg Sac']).toBeUndefined()
  })
})
