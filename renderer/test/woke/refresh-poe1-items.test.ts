// scripts/refresh-poe1-items.mjs: PoE 1's item list refreshed from the game's
// tables and the trade site's lists. Fixture rows stand in for both here.
import { describe, expect, it } from 'vitest'
import * as script from '../../scripts/refresh-poe1-items.mjs'

// Plain JS build script: its inferred types are too narrow for fixtures.
const { gameBases, refreshItems, tradeKeys } = script as any

const bases = gameBases({
  classes: [{ Id: 'Body Armour' }, { Id: 'Viscera' }, { Id: 'Leaguestone' }, { Id: 'Ring' }, { Id: 'StackableCurrency' }],
  bases: [
    { Id: 'Metadata/Items/Armours/BodyArmours/BodyStr1', Name: 'Plate Vest', ItemClassesKey: 0, Width: 2, Height: 3 },
    { Id: 'Metadata/Items/Armours/BodyArmours/BodyStr2', Name: 'Chestplate', ItemClassesKey: 0, Width: 2, Height: 3 },
    { Id: 'Metadata/Items/Viscera/Hoof', Name: 'Flaming Goat Hoof', ItemClassesKey: 1, Width: 2, Height: 2 },
    { Id: 'Metadata/Items/Leaguestones/Ambush', Name: 'Ambush Leaguestone', ItemClassesKey: 2, Width: 1, Height: 1 },
    { Id: 'Metadata/Items/Rings/Ring1', Name: 'Iron Ring', ItemClassesKey: 3, Width: 1, Height: 1 },
    { Id: 'Metadata/Items/Currency/Horizons', Name: 'Orb of Horizons', ItemClassesKey: 4, Width: 1, Height: 1 },
    { Id: 'Metadata/Items/Rings/RingDev', Name: 'Dev Ring', ItemClassesKey: 3, Width: 1, Height: 1 }
  ],
  armour: [{ BaseItemTypesKey: 1, ArmourMin: 100, ArmourMax: 120, EvasionMin: 0, EvasionMax: 0, EnergyShieldMin: 0, EnergyShieldMax: 0, WardMin: 0, WardMax: 0 }]
})

const prev = [
  { name: 'Plate Vest', refName: 'Plate Vest', namespace: 'ITEM', craftable: { category: 'Body Armour' }, icon: 'x', w: 2, h: 3 },
  { name: 'Iron Ring', refName: 'Iron Ring', namespace: 'ITEM', craftable: { category: 'Ring' }, icon: 'x' },
  { name: 'Kaom\'s Heart', refName: 'Kaom\'s Heart', namespace: 'UNIQUE', unique: { base: 'Plate Vest' }, icon: 'x' }
]

const tradeItems = [
  { id: 'armour', label: 'Armour', entries: [
    { type: 'Plate Vest' }, { type: 'Chestplate' },
    { type: 'Chestplate', name: 'Skysunder', text: 'Skysunder Chestplate', flags: { unique: true } },
    { type: 'Plate Vest', name: 'Kaom\'s Heart', text: 'Kaom\'s Heart Plate Vest', flags: { unique: true } },
    { type: 'Plate Vest', name: 'Old One', text: 'Old One Plate Vest (Legacy)', disc: 'legacy', flags: { unique: true } }
  ] },
  { id: 'viscera', label: 'Viscera', entries: [{ type: 'Flaming Goat Hoof' }] },
  { id: 'leaguestone', label: 'Leaguestones', entries: [{ type: 'Ambush Leaguestone' }] },
  { id: 'currency', label: 'Currency', entries: [{ type: 'Orb of Horizons' }] },
  { id: 'gem', label: 'Gems', entries: [{ type: 'Arcane Link' }, { type: 'Fireball', text: 'Fireball of Radiation', disc: 'alt_x' }] },
  { id: 'card', label: 'Cards', entries: [{ type: 'The Doctor' }] },
  { id: 'monster', label: 'Itemised Monsters', entries: [{ type: 'Shield Crab' }] }
]
const tradeStatic = [{ id: 'Currency', label: 'Currency', entries: [{ id: 'horizon', text: 'Orb of Horizons', image: '/gen/image/h.png' }] }]
// Last league the site already listed these: they no longer drop, or the file has them.
const seen = tradeKeys(tradeItems).filter((k: string) => /Orb of Horizons|Ambush Leaguestone|Plate Vest$|Kaom/.test(k))

describe('refresh-poe1-items', () => {
  const { lines, report } = refreshItems(prev, { bases, tradeItems, tradeStatic, seen, disenchant: new Map([['Skysunder', 15.371]]) })
  const added = lines.slice(prev.length)
  const byName = (n: string) => added.find((l: any) => l.name === n)

  it('keeps every line as it was', () => {
    expect(lines.slice(0, prev.length)).toEqual(prev)
  })

  it('adds a new base with its class category, armour and size', () => {
    expect(byName('Chestplate')).toEqual({ name: 'Chestplate', refName: 'Chestplate', namespace: 'ITEM', craftable: { category: 'Body Armour' }, armour: { ar: [100, 120] }, icon: '', w: 2, h: 3 })
  })

  it('names a class the file never had after its trade group (Viscera)', () => {
    expect(byName('Flaming Goat Hoof')).toMatchObject({ namespace: 'ITEM', craftable: { category: 'Viscera' }, w: 2, h: 2 })
  })

  it('leaves out what the site listed at the last refresh (items that no longer drop)', () => {
    expect(byName('Orb of Horizons')).toBeUndefined()
    expect(byName('Ambush Leaguestone')).toBeUndefined()
  })

  it('adds a new unique with its disenchant value, never a Legacy one', () => {
    expect(byName('Skysunder')).toEqual({ name: 'Skysunder', refName: 'Skysunder', namespace: 'UNIQUE', unique: { base: 'Chestplate', disenchantValue: 15.37 }, icon: '' })
    expect(byName('Old One')).toBeUndefined()
    expect(report.skipped.legacy).toBe(1)
  })

  it('adds gems, a transfigured one with its normal gem', () => {
    expect(byName('Arcane Link')).toMatchObject({ namespace: 'GEM', gem: { maxLevel: 20 } })
    expect(byName('Fireball of Radiation')).toMatchObject({ namespace: 'GEM', tradeDisc: 'alt_x', gem: { transfigured: true, normalVariant: 'Fireball', maxLevel: 20 } })
  })

  it('adds cards and captured beasts', () => {
    expect(byName('The Doctor')).toMatchObject({ namespace: 'DIVINATION_CARD', exchangeable: true })
    expect(byName('Shield Crab')).toEqual({ name: 'Shield Crab', refName: 'Shield Crab', namespace: 'CAPTURED_BEAST', icon: '' })
  })

  it('a second refresh with the new list as seen adds nothing', () => {
    const again = refreshItems(lines, { bases, tradeItems, tradeStatic, seen: tradeKeys(tradeItems) })
    expect(again.lines).toEqual(lines)
  })

  it('leaves out dev and placeholder bases', () => {
    expect(bases.has('Dev Ring')).toBe(false)
  })
})
