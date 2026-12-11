// PoE 2's item reader (parser/poe2/steps.ts, WOKEPOET-731) on real PoE 2
// copies (testing/fixtures/poe2, from Exiled Exchange 2's tests).
import { describe, it, expect, beforeAll } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, fixtureFiles, parseItem } from '../helpers/game-data'
import { ItemCategory, ItemRarity } from '@/parser'
import { ModifierType } from '@/parser/modifiers'
import { POE1_STEPS, useGameReader } from '@/parser/Parser'
import { buildSteps, POE2_READER } from '@/parser/poe2/steps'

const read = (name: string) => parseItem(fixture(`poe2/${name}.txt`))

beforeAll(async () => {
  Data.useGameData('poe2')
  await Data.init('en')
  useGameReader(POE2_READER)
})

describe('PoE 2 copies', () => {
  // A pre-0.5 "Delirium Precursor Tablet": since 0.5 the base is "Delirium
  // Tablet" (the Tablet* copies are Expedition Tablets), so this base no longer drops.
  // A 0.5 charm: 1.0 words its "#% increased Charges" as "#% increased maximum
  // Charges" (same stat), so the old line no longer reads.
  const KNOWN_GAPS = new Set(['TwoLineOneImplicitItem.txt', 'CharmQuality.txt'])

  it('reads every copy but the known gaps, with no mod left unread', () => {
    for (const f of fixtureFiles('poe2', '.txt').filter(f => !KNOWN_GAPS.has(f))) {
      const item = parseItem(fixture(`poe2/${f}`))
      expect(item.info, f).toBeTruthy()
      // A waystone mod and two Berek's Grip lines the data lacks are the allowed misses.
      if (f !== 'RareMap.txt' && f !== 'UniqueVariantRing.txt') expect(item.unknownModifiers.map(u => u.text), f).toEqual([])
    }
  })

  it('reads a rare bow: base, rarity, item level, mods', () => {
    const item = read('RareItem')
    expect(item.rarity).toBe(ItemRarity.Rare)
    expect(item.info.refName).toBe('Rider Bow')
    expect(item.category).toBe(ItemCategory.Bow)
    expect(item.itemLevel).toBe(80)
    expect(item.statsByType.length).toBe(5)
  })

  it('reads rune sockets and what the runes give apart from the mods', () => {
    const item = read('HighDamageRareItem')
    expect(item.runeSockets).toBe(2)
    expect(item.runeMods).toEqual(['36% increased Physical Damage'])
    expect(item.unknownModifiers).toEqual([])
  })

  it('reads Spirit and the granted skill', () => {
    const item = read('SpectreIncSpirit')
    expect(item.spirit).toBe(152)
    expect(item.grantedSkills).toEqual(['Level 17 Purity of Lightning'])
  })

  it('reads a waystone: tier on the base, and its numbers', () => {
    const item = read('RareMapFakeAllProps')
    expect(item.category).toBe(ItemCategory.Map)
    expect(item.info.refName).toBe('Waystone (Tier 16)')
    expect(item.mapTier).toBe(16)
    expect(item.waystone).toEqual({ revives: 0, packSize: 20, magicMonsters: 30, rareMonsters: 71, dropChance: 90, itemRarity: 17, monsterRarity: 32, effectiveness: 45 })
  })

  it('names PoE 2 classes our way where they mean the same', () => {
    expect(read('MagicItem').category).toBe(ItemCategory.TwoHandedMace)
    expect(read('MetaSkillGem').category).toBe(ItemCategory.Gem)
  })

  it('reads an unidentified item\'s tier', () => {
    const item = read('UnidentifiedTier')
    expect(item.isUnidentified).toBe(true)
    expect(item.unidentifiedTier).toBe(4)
  })

  it('flags fractured items, with or without the mod marked', () => {
    expect(read('FracturedItem').isFractured).toBe(true)
    expect(read('FracturedItemNoModMarked').isFractured).toBe(true)
    expect(read('RareItem').isFractured).toBeFalsy()
  })

  it('reads a mod marked " (fractured)" as the fractured mod, and only that one', () => {
    const types = (name: string) => read(name).newMods.map(m => m.info.type)
    const marked = read('FracturedItem')
    const frac = marked.newMods.filter(m => m.info.type === ModifierType.Fractured)
    expect(frac.map(m => m.stats[0].stat.ref)).toEqual(['Adds # to # Physical Damage'])
    expect(frac[0].info.generation).toBe('prefix')
    expect(frac[0].info.tier).toBe(1)
    expect(marked.unknownModifiers).toEqual([])
    // No mod marked: no fractured mod, the item still fractured.
    expect(types('FracturedItemNoModMarked')).not.toContain(ModifierType.Fractured)
    // The header form already worked and still does.
    expect(types('NewExplicitTypeDefinitions')).toContain(ModifierType.Fractured)
  })

  it('reads desecrated mods as the prefixes and suffixes they are, and flags the item', () => {
    for (const name of ['BowThreeAugments', 'ItemAllTheModifierTypes', 'NewExplicitTypeDefinitions', 'ArmourHighValueRareItem']) {
      const item = read(name)
      expect(item.isDesecrated, name).toBe(true)
      expect(item.unknownModifiers, name).toEqual([])
    }
    expect(read('RareItem').isDesecrated).toBeFalsy()
  })

  // 0.5 tablets (copies from Exiled Exchange 2 issues 1068, 1070, 1071).
  it('reads 0.5 tablets: base, rarity, every mod', () => {
    for (const [name, rarity, mods] of [
      ['TabletCorruptedFiveMods', ItemRarity.Rare, 5],
      ['TabletRareRemnant', ItemRarity.Rare, 4],
      ['TabletMagic', ItemRarity.Magic, 2]
    ] as const) {
      const item = read(name)
      expect(item.info.refName, name).toBe('Expedition Tablet')
      expect(item.rarity, name).toBe(rarity)
      expect(item.unknownModifiers.map(u => u.text), name).toEqual([])
      expect(item.newMods.filter(m => m.info.type !== 'implicit').length, name).toBe(mods)
    }
    expect(read('TabletCorruptedFiveMods').isCorrupted).toBe(true)
  })

  // Exiled Exchange 2 issue 966. EE2 put the keystones in a "filter" stat group
  // our reader can't resolve; the refresh splits it (refresh-poe2-data.mjs).
  it('reads a keystone line on a unique', () => {
    const item = read('UniqueKeystone')
    expect(item.unknownModifiers.map(u => u.text)).toEqual([])
    expect(item.newMods.some(m => m.stats.some(s => s.stat.ref === 'Blood Magic'))).toBe(true)
  })
})

describe('PoE 1 is untouched', () => {
  it('the PoE 2 wording sheet has every PoE 1 key, of the same type', async () => {
    const poe1 = (await import('../../public/data/en/client_strings.js')).default as unknown as Record<string, unknown>
    const poe2 = Data.CLIENT_STRINGS as unknown as Record<string, unknown>
    for (const [key, value] of Object.entries(poe1)) {
      const kind = (v: unknown) => v instanceof RegExp ? 'regexp' : Array.isArray(v) ? 'array' : typeof v
      expect(kind(poe2[key]), key).toBe(kind(value))
    }
  })

  it('builds PoE 2\'s list from PoE 1\'s without changing it', () => {
    const before = [...POE1_STEPS]
    buildSteps()
    expect(POE1_STEPS).toEqual(before)
  })

  // Last: it puts PoE 1's data back.
  it('reads a PoE 1 copy as before once the PoE 2 reader is off', async () => {
    useGameReader(null)
    Data.useGameData('poe1')
    await Data.init('en')
    const item = parseItem(fixture('items/' + fixtureFiles('items', '.txt')[0]))
    expect(item.info).toBeTruthy()
  })
})
