// PoB build rules in the PoE 2 loot filter (PoB builds › Filter in PoE 2):
// real PoE 2 items against our PoE 2 filter, and PoE 1's rules as before.
import { describe, it, expect, afterAll, beforeAll } from 'vitest'
import fs from 'fs'
import path from 'path'
import { fixture } from '../helpers/game-data'
import { serializeFilter } from '@/web/woke/loot-filter/parse'
import { CATEGORY_CLASSES2, POE2_BUILD_RULES, WEAPON_CLASSES2, buildRuleBlocks } from '@/web/woke/loot-filter/build-rules'
import type { BuildRuleInput, BuildRuleSwitches } from '@/web/woke/loot-filter/build-rules'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { matchItem } from '@/web/woke/loot-filter/match'
import { poe2Composed, setupPoe2Filter, teardownPoe2Filter } from '../helpers/poe2/poe2-filter'

const input = (over: Partial<BuildRuleInput> = {}): BuildRuleInput => ({
  buildName: 'Wand build',
  gems: ['Chaos Bolt'],
  linkColours: ['b', 'b', 'g'],
  uniqueBases: ['Crystal Focus'],
  rareBases: ['Withered Wand'],
  weaponClasses: ['Wands'],
  ...over
})

type On = Partial<BuildRuleSwitches>
const ALL_OFF: BuildRuleSwitches = { gems: false, links: false, uniques: false, bases: false, hideWeapons: false }
// The filter the app writes with this build and these switches.
const withBuild = (on: On = { uniques: true, bases: true, hideWeapons: true }, over: Partial<BuildRuleInput> = {}) =>
  poe2Composed('3-STRICT', undefined, input(over), null, { buildRules: { ...ALL_OFF, ...on } }).doc
const classesOf = (cats: string[]) => [...new Set(cats.flatMap(c => CATEGORY_CLASSES2[c]))]

const item = (file: string, areaLevel: number) => ({ ...itemFacts(fixture(file), null), areaLevel })

describe('PoE 2 build rules', () => {
  beforeAll(setupPoe2Filter, 60_000)
  afterAll(teardownPoe2Filter)

  it('a flail build hides a magic bow while levelling and keeps a real PoE 2 flail', () => {
    const doc = withBuild({ hideWeapons: true }, { weaponClasses: classesOf(['Flail']) })
    const bow = matchItem(doc, { ...item('poe2/HunterPrefixBow.txt', 30), rarity: 'Magic' as const })
    expect(bow.final?.block.tier).toBe('otherweapons')
    expect(bow.visibility).toBe('Hide')
    const flail = matchItem(doc, { ...item('poe2/RareFlail.txt', 30), rarity: 'Magic' as const })
    expect(flail.final?.block.tier).not.toBe('otherweapons')
  })

  it('a wand build hides a real PoE 2 magic flail while levelling', () => {
    const flail = matchItem(withBuild({ uniques: false, bases: false, hideWeapons: true }), { ...item('poe2/RareFlail.txt', 30), rarity: 'Magic' as const })
    expect(flail.final?.block.tier).toBe('otherweapons')
    expect(flail.visibility).toBe('Hide')
  })

  it('a dagger build hides the other weapons but not daggers (1.0: daggers, swords and axes drop)', () => {
    const [hide] = buildRuleBlocks(input({ weaponClasses: classesOf(['Dagger']) }), { ...ALL_OFF, hideWeapons: true }, POE2_BUILD_RULES)
    const classes = hide.conditions.find(c => c.key === 'Class')!.values
    expect(classes).toEqual(WEAPON_CLASSES2.filter(c => c !== 'Daggers'))
    expect(classes).toEqual(expect.arrayContaining(['One Hand Swords', 'Two Hand Swords', 'One Hand Axes', 'Two Hand Axes']))
  })

  it('every weapon class the rule may name is one the 1.0 game has', () => {
    const file = JSON.parse(fs.readFileSync(path.join(__dirname, '../../public/data/poe2/filter-names.json'), 'utf8')) as { classes: string[] }
    expect(WEAPON_CLASSES2.filter(c => !file.classes.includes(c))).toEqual([])
    expect(WEAPON_CLASSES2).toEqual(expect.arrayContaining(['Daggers', 'One Hand Swords', 'Two Hand Swords', 'One Hand Axes', 'Two Hand Axes']))
  })

  it('makes no gem or link rules, and levelling ends at area level 65', () => {
    const blocks = withBuild().blocks.filter(b => b.type === 'woke->build')
    expect(blocks.map(b => b.tier)).toEqual(['uniques', 'bases', 'otherweapons'])
    const hide = blocks[2]
    expect(hide.conditions.find(c => c.key === 'AreaLevel')?.values).toEqual(['65'])
    const classes = hide.conditions.find(c => c.key === 'Class')!.values
    expect(classes).toContain('Bows')
    expect(classes).not.toContain('Wands')
    expect(classes.every(c => WEAPON_CLASSES2.includes(c))).toBe(true)
  })

  it('a real PoE 2 unique on the build\'s base is shown by the build rule', () => {
    const m = matchItem(withBuild(), item('poe2/UniqueItem.txt', 70))
    expect(m.final?.block.tier).toBe('uniques')
    expect(m.visibility).toBe('Show')
  })

  it('a real PoE 2 rare wand base is shown; a magic bow is hidden while levelling only', () => {
    expect(matchItem(withBuild(), item('poe2/WandRareItem.txt', 75)).final?.block.tier).toBe('bases')
    const bow = (lvl: number) => matchItem(withBuild(), { ...item('poe2/HunterPrefixBow.txt', lvl), rarity: 'Magic' as const })
    expect(bow(30).final?.block.tier).toBe('otherweapons')
    expect(bow(30).visibility).toBe('Hide')
    expect(bow(70).final?.block.tier).not.toBe('otherweapons')
  })

  it('writes them at the top of the file; off writes nothing', () => {
    const text = serializeFilter(withBuild())
    expect(text.indexOf('woke: bases of the uniques in your build')).toBeLessThan(text.indexOf('$type->woke->weights'))
    expect(withBuild({}).blocks.filter(b => b.type === 'woke->build')).toEqual([])
  })
})

describe('PoE 1 build rules unchanged', () => {
  it('keeps area level 68, PoE 1 weapon classes, gems and links', () => {
    const blocks = buildRuleBlocks(input({ gems: ['Fireball'], linkColours: ['r', 'r', 'g', 'b'], weaponClasses: ['Wands'] }),
      { gems: true, links: true, uniques: true, bases: true, hideWeapons: true })
    expect(blocks.some(b => b.tier === 'gems')).toBe(true)
    expect(blocks.some(b => b.tier?.startsWith('links'))).toBe(true)
    const hide = blocks.find(b => b.tier === 'otherweapons')!
    expect(hide.conditions.find(c => c.key === 'AreaLevel')?.values).toEqual(['68'])
    expect(hide.conditions.find(c => c.key === 'Class')!.values).toContain('Rune Daggers')
  })
})
