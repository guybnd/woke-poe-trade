// A gem's instant card: its poe.ninja price and the corruption targets a Vaal
// Orb can reach (WOKEPOET-916), with real gem copies from PoE 1 and PoE 2.
import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest'
vi.mock('@/web/background/IPC', () => ({ Host: { isElectron: false, proxy: async () => new Response('{}'), onEvent: () => {}, sendEvent: () => {} } }))
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ language: 'en', apiLatencySeconds: 2, accountName: '' }), poeWebApi: () => 'www.pathofexile.com', rootFontPx: () => 16 }))
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { fixture, loadGameData, parseItem } from '../helpers/game-data'
import { gemTargets, itemGemTargets } from '@/web/woke/gem-versions/targets'
import { listVersions, type NinjaGemRow } from '@/web/woke/gem-versions/versions'
import { instantCardKind, gemRowIsOwn } from '@/web/woke/price-insight/ninja-first'
import { exactDetailsId } from '@/web/price-check/trends/getDetailsId'

const row = (name: string, variant: string, chaos: number): NinjaGemRow => ({ name, variant, chaos })

// Tempest Shield on poe.ninja, Guy's screenshot 2026-11-21 (as gem-vaal-ev.test.ts).
const TEMPEST = [
  row('Tempest Shield', '1', 1), row('Tempest Shield', '1/20', 7), row('Tempest Shield', '1/23c', 10),
  row('Tempest Shield', '20/20', 116), row('Tempest Shield', '20/20c', 119), row('Tempest Shield', '20/23c', 180),
  row('Tempest Shield', '21c', 200), row('Tempest Shield', '21/20c', 483), row('Tempest Shield', '21/23c', 1680)
]
const CLEAN_20_20 = { level: 20, quality: 20, corrupted: false, vaal: false }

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

// Its real poe.ninja rows on 2026-11-16, and a 20/23c for the quality target.
const EYE_ROWS = [
  row('Eye of Winter of Transience', '21/23c', 155), row('Eye of Winter of Transience', '21/20c', 90),
  row('Eye of Winter of Transience', '21c', 30), row('Eye of Winter of Transience', '20/20', 25),
  row('Eye of Winter of Transience', '20/20c', 20), row('Eye of Winter of Transience', '20/23c', 60),
  row('Eye of Winter of Transience', '1/20', 10), row('Eye of Winter of Transience', '1', 3)
]
const ENLIGHTEN_ROWS = [
  row('Enlighten Support', '1', 2), row('Enlighten Support', '3', 1100), row('Enlighten Support', '3c', 1000),
  row('Enlighten Support', '4c', 9000)
]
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
const MULTISTRIKE_ROWS = [
  row('Multistrike Support', '1/20', 5), row('Multistrike Support', '1/23c', 8), row('Multistrike Support', '20/20', 20),
  row('Multistrike Support', '21/20c', 60)
]
// Awakened Multistrike's "5/20c" at 300c is in the recorded poe.ninja overview (testing/fixtures/http/poe.ninja).
const AWAKENED_ROWS = [
  row('Awakened Multistrike Support', '1/20', 10), row('Awakened Multistrike Support', '1/23c', 12),
  row('Awakened Multistrike Support', '5/20', 200), row('Awakened Multistrike Support', '5/20c', 300),
  row('Awakened Multistrike Support', '6/20c', 1500)
]
const rowsFrom = (rows: NinjaGemRow[]) => (ns: string, name: string) => ns === 'GEM' ? rows.filter(r => r.name === name) : []

describe('corruption targets', () => {
  it('a clean 20/20: one level more at 20%, and quality 23', () => {
    const t = gemTargets(listVersions(TEMPEST, [], CLEAN_20_20), CLEAN_20_20)
    expect(t.map(x => [x.label, x.chaos])).toEqual([['21/20', 483], ['20/23', 180]])
    expect(t.map(x => x.key)).toEqual(['21/20c', '20/23c'])
  })

  it('only versions poe.ninja prices, and only what one Vaal Orb can reach', () => {
    // No 20/23c row: the level target alone.
    const noQ = TEMPEST.filter(r => r.variant !== '20/23c')
    expect(gemTargets(listVersions(noQ, [], CLEAN_20_20), CLEAN_20_20).map(x => x.label)).toEqual(['21/20'])
    // A 1/20: 2/20 isn't listed, 1/23 is.
    const low = { level: 1, quality: 20, corrupted: false, vaal: false }
    expect(gemTargets(listVersions(TEMPEST, [], low), low).map(x => x.label)).toEqual(['1/23'])
    // A 20/0: level 21 with no quality; quality from 0 can't reach 23, and 21/23 takes two corruptions.
    const plain = { level: 20, quality: 0, corrupted: false, vaal: false }
    expect(gemTargets(listVersions([...TEMPEST, row('Tempest Shield', '20', 24)], [], plain), plain).map(x => `${x.label} ${x.chaos}`)).toEqual(['Lv 21 200'])
  })

  it('none for a corrupted or Vaal gem', () => {
    const v = listVersions(TEMPEST, [], CLEAN_20_20)
    expect(gemTargets(v, { ...CLEAN_20_20, corrupted: true })).toEqual([])
    expect(gemTargets(v, { ...CLEAN_20_20, vaal: true })).toEqual([])
  })
})

describe('PoE 1 gems', () => {
  beforeAll(async () => {
    Data.useGameData('poe1')
    await loadGameData()
  })

  it('a clean 20/20 skill gem gets the card and its targets', () => {
    const item = parseItem(EYE_OF_WINTER)
    expect(instantCardKind(item, exactDetailsId(item)?.variant)).toBe(true)
    expect(exactDetailsId(item)).toMatchObject({ ns: 'GEM', variant: '20/20' })
    expect(itemGemTargets(item, rowsFrom(EYE_ROWS)).map(t => `${t.label} ${t.chaos}`)).toEqual(['21/20 90', '20/23 60'])
  })

  it('a corrupted copy of it has a price but no targets', () => {
    const item = parseItem(`${EYE_OF_WINTER}\n--------\nCorrupted`)
    expect(exactDetailsId(item)?.variant).toBe('20/20c')
    expect(itemGemTargets(item, rowsFrom(EYE_ROWS))).toEqual([])
  })

  it('an exceptional support at its top level: the level over it (real Enlighten copy)', () => {
    const item = parseItem(fixture('items/gem-enlighten.txt'))
    expect(instantCardKind(item, exactDetailsId(item)?.variant)).toBe(true)
    expect(exactDetailsId(item)?.variant).toBe('3')
    expect(itemGemTargets(item, rowsFrom(ENLIGHTEN_ROWS)).map(t => `${t.label} ${t.chaos}`)).toEqual(['Lv 4 9000'])
  })

  it('a level 1 transfigured gem: the card, no targets poe.ninja prices', () => {
    const item = parseItem(fixture('items/gem-transfigured.txt'))
    expect(instantCardKind(item, exactDetailsId(item)?.variant)).toBe(true)
    expect(itemGemTargets(item, rowsFrom([row('Ice Nova of Frostbolts', '1', 30)]))).toEqual([])
  })

  // Review of the first build: poe.ninja prices a gem under 20 as its level 1 row
  // ("1/20"), so a 15/20 or a 5/20 Awakened Multistrike got the card at the level 1
  // price and an impossible "1/23" target. They keep the window, as on master.
  it('a 15/20 gem gets the window, not its level 1 row, and no targets', () => {
    const item = parseItem(MULTISTRIKE_15)
    expect(exactDetailsId(item)?.variant).toBe('1/20')
    expect(instantCardKind(item, exactDetailsId(item)?.variant)).toBe(false)
    expect(itemGemTargets(item, rowsFrom(MULTISTRIKE_ROWS))).toEqual([])
  })

  it('a 5/20 Awakened Multistrike (top level 5, not an Empower/Enlighten/Enhance) gets the window and no targets', () => {
    const item = parseItem(AWAKENED_MULTISTRIKE_5)
    expect(item.gemLevel).toBe(5)
    expect(exactDetailsId(item)?.variant).toBe('1/20')
    expect(instantCardKind(item, exactDetailsId(item)?.variant)).toBe(false)
    expect(itemGemTargets(item, rowsFrom(AWAKENED_ROWS))).toEqual([])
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

  it('a lineage support gets the card by name, with no corruption targets', () => {
    const item = parseItem(fixture('poe2/LineageSupportGem.txt'))
    expect(instantCardKind(item, exactDetailsId(item)?.variant)).toBe(true)
    expect(exactDetailsId(item)).toEqual({ ns: 'GEM', name: "Ahn's Citadel", variant: undefined })
    // Even with level rows to read, PoE 2 shows none (poe.ninja has no gem versions there).
    expect(itemGemTargets(item, rowsFrom([row("Ahn's Citadel", '1', 40), row("Ahn's Citadel", '2c', 400)]))).toEqual([])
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
    expect(itemGemTargets(item, () => [])).toEqual([])
  })
})
