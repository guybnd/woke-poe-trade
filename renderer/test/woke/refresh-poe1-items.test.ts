// scripts/refresh-poe1-items.mjs: PoE 1's item list refreshed from the game's
// tables and the trade site's lists. Fixture rows stand in for both here.
import { describe, expect, it } from 'vitest'
import * as script from '../../scripts/refresh-poe1-items.mjs'

// Plain JS build script: its inferred types are too narrow for fixtures.
const { gameBases, refreshItems, tradeKeys, gemLevels: gemLevelsOf } = script as any

const bases = gameBases({
  classes: [{ Id: 'Body Armour' }, { Id: 'Viscera' }, { Id: 'Leaguestone' }, { Id: 'Ring' }, { Id: 'StackableCurrency' }, { Id: 'Jewel' }, { Id: 'CocoonedItem' }],
  bases: [
    { Id: 'Metadata/Items/Armours/BodyArmours/BodyStr1', Name: 'Plate Vest', ItemClassesKey: 0, Width: 2, Height: 3 },
    { Id: 'Metadata/Items/Armours/BodyArmours/BodyStr2', Name: 'Chestplate', ItemClassesKey: 0, Width: 2, Height: 3 },
    { Id: 'Metadata/Items/Viscera/Hoof', Name: 'Flaming Goat Hoof', ItemClassesKey: 1, Width: 2, Height: 2 },
    { Id: 'Metadata/Items/Leaguestones/Ambush', Name: 'Ambush Leaguestone', ItemClassesKey: 2, Width: 1, Height: 1 },
    { Id: 'Metadata/Items/Rings/Ring1', Name: 'Iron Ring', ItemClassesKey: 3, Width: 1, Height: 1 },
    { Id: 'Metadata/Items/Currency/Horizons', Name: 'Orb of Horizons', ItemClassesKey: 4, Width: 1, Height: 1 },
    { Id: 'Metadata/Items/Rings/RingDev', Name: 'Dev Ring', ItemClassesKey: 3, Width: 1, Height: 1 },
    { Id: 'Metadata/Items/Jewels/JewelStr', Name: 'Crimson Jewel', ItemClassesKey: 5, Width: 1, Height: 1 },
    { Id: 'Metadata/Items/Jewels/JewelPassiveTreeExpansionSmall', Name: 'Small Cluster Jewel', ItemClassesKey: 5, Width: 1, Height: 1 },
    { Id: 'Metadata/Items/Jewels/MyceliumCore', Name: 'Mycelium Core', ItemClassesKey: 5, Width: 1, Height: 1 },
    { Id: 'Metadata/Items/Cocooned/Quiver', Name: 'Enshrouded Quiver', ItemClassesKey: 6, Width: 2, Height: 3 }
  ],
  armour: [{ BaseItemTypesKey: 1, ArmourMin: 100, ArmourMax: 120, EvasionMin: 0, EvasionMax: 0, EnergyShieldMin: 0, EnergyShieldMax: 0, WardMin: 0, WardMax: 0 }]
})

const prev = [
  { name: 'Plate Vest', refName: 'Plate Vest', namespace: 'ITEM', craftable: { category: 'Body Armour' }, icon: 'x', w: 2, h: 3 },
  { name: 'Iron Ring', refName: 'Iron Ring', namespace: 'ITEM', craftable: { category: 'Ring' }, icon: 'x' },
  { name: 'Crimson Jewel', refName: 'Crimson Jewel', namespace: 'ITEM', craftable: { category: 'Jewel' }, icon: 'x' },
  { name: 'Small Cluster Jewel', refName: 'Small Cluster Jewel', namespace: 'ITEM', craftable: { category: 'Cluster Jewel' }, icon: 'x' },
  { name: 'Kaom\'s Heart', refName: 'Kaom\'s Heart', namespace: 'UNIQUE', unique: { base: 'Plate Vest' }, icon: 'x' },
  { name: 'Arc', refName: 'Arc', namespace: 'GEM', icon: 'x', gem: { maxLevel: 20 } },
  { name: 'Acid Slitherer', refName: 'Acid Slitherer', namespace: 'CAPTURED_BEAST', icon: 'orb' }
]

const tradeItems = [
  { id: 'armour', label: 'Armour', entries: [
    { type: 'Plate Vest' }, { type: 'Chestplate' },
    { type: 'Chestplate', name: 'Skysunder', text: 'Skysunder Chestplate', flags: { unique: true } },
    { type: 'Plate Vest', name: 'Kaom\'s Heart', text: 'Kaom\'s Heart Plate Vest', flags: { unique: true } },
    { type: 'Plate Vest', name: 'Old One', text: 'Old One Plate Vest (Legacy)', disc: 'legacy', flags: { unique: true } },
    // Kaom's Heart on a second base: its line goes next to the first.
    { type: 'Chestplate', name: 'Kaom\'s Heart', text: 'Kaom\'s Heart Chestplate', flags: { unique: true } },
    { type: 'Plate Vest', name: 'Odd One', text: 'Odd One Plate Vest', disc: 'odd', flags: { unique: true } }
  ] },
  { id: 'viscera', label: 'Viscera', entries: [{ type: 'Flaming Goat Hoof' }] },
  { id: 'leaguestone', label: 'Leaguestones', entries: [{ type: 'Ambush Leaguestone' }] },
  { id: 'jewel', label: 'Jewels', entries: [{ type: 'Mycelium Core' }, { type: 'Mycelium Core', name: 'Putrid Seed', text: 'Putrid Seed Mycelium Core', flags: { unique: true } }] },
  { id: 'enshrouded', label: 'Enshrouded Item', entries: [{ type: 'Enshrouded Quiver' }] },
  { id: 'currency', label: 'Currency', entries: [{ type: 'Orb of Horizons' }] },
  { id: 'gem', label: 'Gems', entries: [{ type: 'Arcane Link' }, { type: 'Fireball', text: 'Fireball of Radiation', disc: 'alt_x' }, { type: 'Vaal Arcane Link' }, { type: 'Arc' }, { type: 'Empower Support' }, { type: 'Blood and Sand' }, { type: 'Brand New Gem' }] },
  { id: 'card', label: 'Cards', entries: [{ type: 'The Doctor' }] },
  { id: 'monster', label: 'Itemised Monsters', entries: [{ type: 'Shield Crab' }] }
]
const tradeStatic = [{ id: 'Currency', label: 'Currency', entries: [{ id: 'horizon', text: 'Orb of Horizons', image: '/gen/image/h.png' }] }]
// Last league the site already listed these: they no longer drop, or the file has them.
const seen = tradeKeys(tradeItems).filter((k: string) => /Orb of Horizons|Ambush Leaguestone|^\|Plate Vest$|Kaom's Heart Plate/.test(k))
const categories = ['Body Armour', 'Ring', 'Jewel', 'Cluster Jewel', 'Viscera']
// The gems' experience tables: Arcane Link's ends at 20, Empower's at 3
// (exceptional), Blood and Sand's at 6; Fireball's variants share its table.
const gemLevels = gemLevelsOf({
  bases: [{ Name: 'Arcane Link' }, { Name: 'Fireball' }, { Name: 'Empower Support' }, { Name: 'Blood and Sand' }, { Name: 'Vaal Arcane Link' }],
  gemEffects: [{ Name: 'Arcane Link' }, { Name: 'Fireball' }, { Name: 'Fireball of Radiation' }, { Name: 'Empower Support' }, { Name: 'Blood and Sand' }, { Name: 'Vaal Arcane Link' }],
  skillGems: [
    { BaseItemTypesKey: 0, GemVariants: [0], ItemExperienceType: 0 },
    { BaseItemTypesKey: 1, GemVariants: [1, 2], ItemExperienceType: 0 },
    { BaseItemTypesKey: 2, GemVariants: [3], ItemExperienceType: 1 },
    { BaseItemTypesKey: 3, GemVariants: [4], ItemExperienceType: 2 },
    { BaseItemTypesKey: 4, GemVariants: [5], ItemExperienceType: 0 }
  ],
  xp: [
    ...Array.from({ length: 20 }, (_, i) => ({ ItemExperienceType: 0, ItemCurrentLevel: i + 1 })),
    ...Array.from({ length: 3 }, (_, i) => ({ ItemExperienceType: 1, ItemCurrentLevel: i + 1 })),
    ...Array.from({ length: 6 }, (_, i) => ({ ItemExperienceType: 2, ItemCurrentLevel: i + 1 }))
  ]
})

describe('refresh-poe1-items', () => {
  const { lines, report, seen: nowSeen } = refreshItems(prev, { bases, tradeItems, tradeStatic, seen, categories, gemLevels, disenchant: new Map([['Skysunder', 15.371]]) })
  const added = lines.filter((l: any) => !prev.some(p => JSON.stringify(p) === JSON.stringify(l)))
  const byName = (n: string) => added.find((l: any) => l.name === n)

  it('keeps every line as it was, in its order', () => {
    expect(lines.filter((l: any) => !added.includes(l))).toEqual(prev)
  })

  it('adds a new base with its class category, armour and size', () => {
    expect(byName('Chestplate')).toEqual({ name: 'Chestplate', refName: 'Chestplate', namespace: 'ITEM', craftable: { category: 'Body Armour' }, armour: { ar: [100, 120] }, icon: '', w: 2, h: 3 })
  })

  it('names a class the file never had after its trade group, when the price check knows it (Viscera)', () => {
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

  it('adds a unique\'s new base right after its other lines', () => {
    const at = lines.findIndex((l: any) => l.name === 'Kaom\'s Heart')
    expect(lines[at + 1]).toEqual({ name: 'Kaom\'s Heart', refName: 'Kaom\'s Heart', namespace: 'UNIQUE', unique: { base: 'Chestplate' }, icon: '' })
  })

  it('adds gems: transfigured with its normal gem, Vaal as Vaal', () => {
    expect(byName('Arcane Link')).toMatchObject({ namespace: 'GEM', gem: { maxLevel: 20 } })
    expect(byName('Fireball of Radiation')).toMatchObject({ namespace: 'GEM', tradeDisc: 'alt_x', gem: { transfigured: true, normalVariant: 'Fireball', maxLevel: 20 } })
    expect(byName('Vaal Arcane Link')).toMatchObject({ namespace: 'GEM', gem: { vaal: true, maxLevel: 20 } })
    expect(report.gems).not.toContain('Arc')
  })

  it('gives a gem the max level its experience table ends at (exceptional 3, Blood and Sand 6)', () => {
    expect(byName('Empower Support')).toMatchObject({ gem: { maxLevel: 3 } })
    expect(byName('Blood and Sand')).toMatchObject({ gem: { maxLevel: 6 } })
    // No table for it: reported, never guessed.
    expect(byName('Brand New Gem')).toBeUndefined()
    expect(report.skipped.unknownGem).toEqual(['Brand New Gem'])
    expect(nowSeen).not.toContain('|Brand New Gem')
  })

  it('adds cards and captured beasts, beasts with the orb art', () => {
    expect(byName('The Doctor')).toMatchObject({ namespace: 'DIVINATION_CARD', exchangeable: true })
    expect(byName('Shield Crab')).toEqual({ name: 'Shield Crab', refName: 'Shield Crab', namespace: 'CAPTURED_BEAST', icon: 'orb' })
  })

  it('skips what needs a hand-made line, and keeps it out of the seen list so the next refresh reports it again', () => {
    expect(report.skipped.mixedClass).toEqual(['Mycelium Core (Jewel)'])
    expect(report.skipped.unknownClass).toEqual(['Enshrouded Quiver (CocoonedItem, site: Enshrouded Item)'])
    expect(report.skipped.unknownBase).toEqual(['Putrid Seed (Mycelium Core)'])
    expect(report.skipped.unhandled).toEqual(['Odd One (Plate Vest, odd)'])
    for (const n of ['Mycelium Core', 'Enshrouded Quiver', 'Putrid Seed', 'Odd One']) expect(byName(n)).toBeUndefined()
    expect(nowSeen).not.toContain('|Mycelium Core')
    expect(nowSeen).not.toContain('Putrid Seed|Putrid Seed Mycelium Core')
    expect(nowSeen).toContain('|Chestplate')
    expect(nowSeen).toContain('Old One|Old One Plate Vest (Legacy)')
    const again = refreshItems(lines, { bases, tradeItems, tradeStatic, categories, gemLevels, seen: nowSeen })
    expect(again.report.skipped.mixedClass).toEqual(['Mycelium Core (Jewel)'])
  })

  it('remembers what one short reply leaves out, so it doesn\'t come back as new', () => {
    const short = tradeItems.map((g: any) => ({ ...g, entries: g.entries.slice(1) }))
    expect(refreshItems(lines, { bases, tradeItems: short, tradeStatic, categories, gemLevels, seen: ['|Long Gone'] }).seen).toContain('|Long Gone')
  })
  it('a second refresh with the new list as seen adds nothing', () => {
    const again = refreshItems(lines, { bases, tradeItems, tradeStatic, categories, gemLevels, seen: tradeKeys(tradeItems) })
    expect(again.lines).toEqual(lines)
  })

  it('an entry the site moves to another group is not new', () => {
    const moved = tradeItems.map(g => g.id === 'leaguestone' ? { ...g, id: 'other' } : g)
    expect(refreshItems(prev, { bases, tradeItems: moved, tradeStatic, categories, gemLevels, seen }).report.items).not.toContain('Ambush Leaguestone')
  })

  it('reports a new variant of a base it has no rule for (a Chart place), never marking it seen', () => {
    const items = [...tradeItems, { id: 'map', label: 'Maps', entries: [{ type: 'Chart', disc: 'newplace', text: 'Chart (New Place)' }] }]
    const r = refreshItems(prev, { bases, tradeItems: items, tradeStatic, categories, gemLevels, seen })
    expect(r.report.skipped.unhandled).toContain('Chart (New Place)')
    expect(r.seen).not.toContain('|Chart (New Place)')
  })

  it('gives a new class under the site\'s Currency group no category, as the file\'s currency', () => {
    const b = gameBases({ classes: [{ Id: 'NewCurrencyClass' }], bases: [{ Id: 'Metadata/Items/Currency/Shiny', Name: 'Shiny Omen', ItemClassesKey: 0, Width: 1, Height: 1 }], armour: [] })
    const r = refreshItems([], { bases: b, tradeItems: [{ id: 'currency', label: 'Currency', entries: [{ type: 'Shiny Omen' }] }], tradeStatic: [], categories: ['Currency'], seen: [] })
    expect(r.lines).toEqual([{ name: 'Shiny Omen', refName: 'Shiny Omen', namespace: 'ITEM', icon: '' }])
  })

  it('puts a second line next to its own kind, past another kind with the name', () => {
    const p = [
      { name: 'Lioneye', refName: 'Lioneye', namespace: 'UNIQUE', unique: { base: 'Plate Vest' }, icon: 'x' },
      { name: 'Lioneye', refName: 'Lioneye', namespace: 'DIVINATION_CARD', icon: 'x' },
      ...prev,
      { name: 'Chestplate', refName: 'Chestplate', namespace: 'ITEM', craftable: { category: 'Body Armour' }, icon: 'x', w: 2, h: 3 }
    ]
    const items = [{ id: 'armour', label: 'Armour', entries: [{ type: 'Chestplate', name: 'Lioneye', text: 'Lioneye Chestplate', flags: { unique: true } }] }]
    const r = refreshItems(p, { bases, tradeItems: items, tradeStatic, categories, gemLevels, seen: [] })
    expect(r.lines.slice(0, 3).map((l: any) => l.namespace)).toEqual(['UNIQUE', 'UNIQUE', 'DIVINATION_CARD'])
  })

  it('leaves out dev and placeholder bases', () => {
    expect(bases.has('Dev Ring')).toBe(false)
  })
})
