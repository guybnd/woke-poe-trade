// Which gems get the instant poe.ninja card (WOKEPOET-916), with real gem
// copies from PoE 1 and PoE 2.
import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest'
vi.mock('@/web/background/IPC', () => ({ Host: { isElectron: false, proxy: async () => new Response('{}'), onEvent: () => {}, sendEvent: () => {} } }))
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ language: 'en', apiLatencySeconds: 2, accountName: '' }), poeWebApi: () => 'www.pathofexile.com', rootFontPx: () => 16 }))
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { fixture, loadGameData, parseItem } from '../helpers/game-data'
import { instantCardKind, gemRowIsOwn } from '@/web/woke/price-insight/ninja-first'
import { exactDetailsId } from '@/web/price-check/trends/getDetailsId'

const row = (name: string, variant: string, chaos: number): NinjaGemRow => ({ name, variant, chaos })

// A real PoE 1 copy (gem-versions.spec.ts), clean: 20/20.
const EYE_OF_WINTER = `Item Class: Skill Gems
Rarity: Gem
Eye of Winter of Transience
--------
Projectile, Spell, Cold, Duration
Level: 20 (Max)
Cost: 20 Mana
Cast Time: 0.70 sec
Quality: +20% (augmented)
--------
Requirements:
Level: 72
Int: 155
--------
Fires a projectile.
--------
Experience: 1/1
--------
Place into an item socket of the right colour to gain this skill. Right click to remove from a socket.`

// Gem copies in the game's format: a 15/20 Multistrike and a 5/20 (its top level) Awakened Multistrike.
const MULTISTRIKE_15 = `Item Class: Support Gems
Rarity: Gem
Multistrike Support
--------
Attack, Melee, Support
Level: 15
Cost & Reservation Multiplier: 140%
Quality: +20% (augmented)
--------
Requirements:
Level: 59
Str: 99
--------
Supports melee attack skills, making them repeat two additional times when used.
--------
Experience: 1/1
--------
This is a Support Gem. It does not grant a bonus to your character, but to skills in sockets connected to it. Place into an item socket connected to a socket containing the Skill Gem you wish to augment. Right click to remove from a socket.`
const AWAKENED_MULTISTRIKE_5 = `Item Class: Support Gems
Rarity: Gem
Awakened Multistrike Support
--------
Attack, Melee, Support
Level: 5 (Max)
Cost & Reservation Multiplier: 150%
Quality: +20% (augmented)
--------
Requirements:
Level: 80
Str: 154
--------
Supports melee attack skills, making them repeat two additional times when used.
--------
Experience: 1/1
--------
This is a Support Gem. It does not grant a bonus to your character, but to skills in sockets connected to it. Place into an item socket connected to a socket containing the Skill Gem you wish to augment. Right click to remove from a socket.`

describe('PoE 1 gems', () => {
  beforeAll(async () => {
    Data.useGameData('poe1')
    await loadGameData()
  })

  it('a clean 20/20 skill gem gets the card', () => {
    const item = parseItem(EYE_OF_WINTER)
    expect(instantCardKind(item, exactDetailsId(item)?.variant)).toBe(true)
    expect(exactDetailsId(item)).toMatchObject({ ns: 'GEM', variant: '20/20' })
  })

  it('a corrupted copy of it is priced as corrupted', () => {
    const item = parseItem(`${EYE_OF_WINTER}\n--------\nCorrupted`)
    expect(exactDetailsId(item)?.variant).toBe('20/20c')
  })

  it('an exceptional support gets it at its own level (real Enlighten copy)', () => {
    const item = parseItem(fixture('items/gem-enlighten.txt'))
    expect(instantCardKind(item, exactDetailsId(item)?.variant)).toBe(true)
    expect(exactDetailsId(item)?.variant).toBe('3')
  })

  it('a level 1 transfigured gem gets the card', () => {
    const item = parseItem(fixture('items/gem-transfigured.txt'))
    expect(instantCardKind(item, exactDetailsId(item)?.variant)).toBe(true)
  })

  // Review of the first build: poe.ninja prices a gem under 20 as its level 1 row
  // ("1/20"), so a 15/20 or a 5/20 Awakened Multistrike got the card at the level 1
  // price. They keep the window.
  it('a 15/20 gem gets the window, not its level 1 row', () => {
    const item = parseItem(MULTISTRIKE_15)
    expect(exactDetailsId(item)?.variant).toBe('1/20')
    expect(instantCardKind(item, exactDetailsId(item)?.variant)).toBe(false)
  })

  it('a 5/20 Awakened Multistrike (top level 5, not an Empower/Enlighten/Enhance) gets the window', () => {
    const item = parseItem(AWAKENED_MULTISTRIKE_5)
    expect(item.gemLevel).toBe(5)
    expect(exactDetailsId(item)?.variant).toBe('1/20')
    expect(instantCardKind(item, exactDetailsId(item)?.variant)).toBe(false)
  })

  it("poe.ninja's row is the gem's own only at the gem's level", () => {
    expect(gemRowIsOwn(20, '20/20')).toBe(true)
    expect(gemRowIsOwn(21, '21/20c')).toBe(true)
    expect(gemRowIsOwn(3, '3')).toBe(true)
    expect(gemRowIsOwn(1, '1')).toBe(true)
    expect(gemRowIsOwn(15, '1/20')).toBe(false)
    expect(gemRowIsOwn(5, '1/20')).toBe(false)
    expect(gemRowIsOwn(20, undefined)).toBe(false)
  })

  it('other items keep their own rule', () => {
    expect(instantCardKind({ info: { namespace: 'UNIQUE', refName: 'Headhunter' }, category: 'Belt' })).toBe(false)
    expect(instantCardKind({ info: { namespace: 'ITEM', refName: 'Chaos Orb', tradeTag: 'chaos' } })).toBe(true)
  })
})

describe('PoE 2 gems', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })
  afterAll(() => { Data.useGameData('poe1') })

  it('a lineage support gets the card by name', () => {
    const item = parseItem(fixture('poe2/LineageSupportGem.txt'))
    expect(instantCardKind(item, exactDetailsId(item)?.variant)).toBe(true)
    expect(exactDetailsId(item)).toEqual({ ns: 'GEM', name: "Ahn's Citadel", variant: undefined })
  })

  // 1.0's copy: a new lineage gem, no "Level:" line, and new Category/Cost
  // Multiplier/Support Requirements lines.
  it("a lineage support new in 1.0 (Silas' Hunger) parses and gets its card", () => {
    const item = parseItem(fixture('poe2/LineageSupportGem-1.0.txt'))
    expect(item.category).toBe('Gem')
    expect(item.info.refName).toBe("Silas' Hunger")
    expect(exactDetailsId(item)).toEqual({ ns: 'GEM', name: "Silas' Hunger", variant: undefined })
    expect(instantCardKind(item, exactDetailsId(item)?.variant)).toBe(true)
  })

  it('an uncut gem stays the currency card it was', () => {
    const item = parseItem(fixture('poe2/UncutSkillGem.txt'))
    expect(item.category).not.toBe('Gem')
  })
})
