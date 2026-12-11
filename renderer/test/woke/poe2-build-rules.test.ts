// PoB build rules in the PoE 2 loot filter (PoB builds › Filter in PoE 2):
// real PoE 2 items against NeverSink's PoE 2 filter, and PoE 1's rules as before.
import { describe, it, expect, beforeAll } from 'vitest'
import fs from 'fs'
import path from 'path'
import * as Data from '@/assets/data'
import { fixture } from '../helpers/game-data'

import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { insertBuildBlocks, buildRuleBlocks } from '@/web/woke/loot-filter/build-rules'
import type { BuildRuleInput } from '@/web/woke/loot-filter/build-rules'
import { applyEdits2, defaultPoe2Loot, normalizePoe2Loot } from '@/web/woke/loot-filter/poe2/edits'
import { buildRuleBlocks2, normalizeBuild2, weaponClassesOf2, WEAPON_CLASSES2 } from '@/web/woke/loot-filter/poe2/build-rules2'
import { itemFacts2, matchItem2 } from '@/web/woke/loot-filter/poe2/match'
import { readSections } from '@/web/woke/loot-filter/poe2/sections'
import { loot2Verdict } from '@/web/woke/loot-filter/poe2/verdict'

const NS2 = parseFilter(fs.readFileSync(path.join(__dirname, '../../../testing/fixtures/filters/neversink2-regular-trimmed.filter'), 'utf8'))

const input = (over: Partial<BuildRuleInput> = {}): BuildRuleInput => ({
  buildName: 'Wand build',
  gems: ['Chaos Bolt'],
  linkColours: ['b', 'b', 'g'],
  uniqueBases: ['Crystal Focus'],
  rareBases: ['Withered Wand'],
  weaponClasses: ['Wands'],
  ...over
})

function withBuild (on = { uniques: true, bases: true, hideWeapons: true }) {
  const doc = applyEdits2(NS2, defaultPoe2Loot())
  insertBuildBlocks(doc, buildRuleBlocks2(input(), on))
  return doc
}

const item = (file: string, areaLevel: number) => ({ ...itemFacts2(fixture(file), null), areaLevel })

describe('PoE 2 build rules', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
  })

  it('maps PoE 2 weapon bases to the classes its filter names', () => {
    expect(weaponClassesOf2(['Withered Wand', 'Rider Bow', 'Crystal Focus'])).toEqual(['Wands', 'Bows'])
    expect(WEAPON_CLASSES2).not.toContain('Claws')
  })

  it("flails, daggers, axes and swords count as the build's weapon", () => {
    expect(weaponClassesOf2(['Great Flail', 'Arcane Dirk', 'Broadsword', 'Arched Greataxe'])).toEqual(['Flails', 'Daggers', 'One Hand Swords', 'Two Hand Axes'])
  })

  it('a flail build hides a magic bow while levelling and keeps a real PoE 2 flail', () => {
    const doc = applyEdits2(NS2, defaultPoe2Loot())
    insertBuildBlocks(doc, buildRuleBlocks2(input({ weaponClasses: weaponClassesOf2(['Great Flail']) }), { uniques: false, bases: false, hideWeapons: true }))
    const bow = matchItem2(doc, { ...item('poe2/HunterPrefixBow.txt', 30), rarity: 'Magic' as const })
    expect(bow.final?.block.tier).toBe('otherweapons')
    expect(bow.visibility).toBe('Hide')
    const flail = matchItem2(doc, { ...item('poe2/RareFlail.txt', 30), rarity: 'Magic' as const })
    expect(flail.final?.block.tier).not.toBe('otherweapons')
  })

  it('a wand build hides a real PoE 2 magic flail while levelling', () => {
    const flail = matchItem2(withBuild({ uniques: false, bases: false, hideWeapons: true }), { ...item('poe2/RareFlail.txt', 30), rarity: 'Magic' as const })
    expect(flail.final?.block.tier).toBe('otherweapons')
    expect(flail.visibility).toBe('Hide')
  })

  it('a dagger build hides the other weapons but not daggers (1.0: daggers, swords and axes drop)', () => {
    const [hide] = buildRuleBlocks2(input({ weaponClasses: weaponClassesOf2(['Arcane Dirk']) }), { uniques: false, bases: false, hideWeapons: true })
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
    const blocks = buildRuleBlocks2(input(), { uniques: true, bases: true, hideWeapons: true })
    expect(blocks.map(b => b.tier)).toEqual(['uniques', 'bases', 'otherweapons'])
    const hide = blocks[2]
    expect(hide.conditions.find(c => c.key === 'AreaLevel')?.values).toEqual(['65'])
    const classes = hide.conditions.find(c => c.key === 'Class')!.values
    expect(classes).toContain('Bows')
    expect(classes).not.toContain('Wands')
    expect(classes.every(c => WEAPON_CLASSES2.includes(c))).toBe(true)
    expect(buildRuleBlocks2(null, normalizeBuild2(null))).toEqual([])
  })

  it('a real PoE 2 unique on the build\'s base is shown by the build rule', () => {
    const m = matchItem2(withBuild(), item('poe2/UniqueItem.txt', 70))
    expect(m.final?.block.tier).toBe('uniques')
    expect(m.visibility).toBe('Show')
  })

  it('a real PoE 2 rare wand base is shown; a magic bow is hidden while levelling only', () => {
    expect(matchItem2(withBuild(), item('poe2/WandRareItem.txt', 75)).final?.block.tier).toBe('bases')
    const bow = (lvl: number) => matchItem2(withBuild(), { ...item('poe2/HunterPrefixBow.txt', lvl), rarity: 'Magic' as const })
    expect(bow(30).final?.block.tier).toBe('otherweapons')
    expect(bow(30).visibility).toBe('Hide')
    expect(bow(70).final?.block.tier).not.toBe('otherweapons')
  })

  it('the rules stay out of the editor\'s sections, and the chip names them', () => {
    const doc = withBuild()
    expect(readSections(doc).some(s => s.type === 'woke->build')).toBe(false)
    const m = matchItem2(doc, { ...item('poe2/HunterPrefixBow.txt', 30), rarity: 'Magic' as const })
    expect(loot2Verdict(m, readSections(doc), false)?.title).toBe("Hidden by your PoB build's rule (PoB builds › Filter).")
  })

  it('writes them at the top of the file; off writes nothing', () => {
    const text = serializeFilter(withBuild())
    expect(text.indexOf('woke: bases of the uniques in your build')).toBeLessThan(text.search(/\$type->(?!woke)/))
    expect(serializeFilter(withBuild({ uniques: false, bases: false, hideWeapons: false }))).toBe(serializeFilter(NS2))
  })

  it('old PoE 2 settings get the switches (uniques on)', () => {
    const s = normalizePoe2Loot({ ns: { level: 2 }, vis: {}, moves: [] })
    expect(s.buildRules).toEqual({ uniques: true, bases: false, hideWeapons: false })
    expect(s.savedBuildSig).toBe('')
    expect(normalizePoe2Loot({ buildRules: { bases: true, uniques: 'x' } }).buildRules).toEqual({ uniques: true, bases: true, hideWeapons: false })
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
