// scripts/build-item-skills.mjs: the texts of skills only items grant
// (tips/item-skills.json, poe2/item-skills.json). Fixture rows stand in for the
// game here; the last blocks read the built files.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import * as script from '../../scripts/build-item-skills.mjs'
import * as parser from '../../../scripts/game-data/stat-descriptions.mjs'
import * as text from '../../../scripts/game-data/stat-text.mjs'

const { linesIn, parseGrant, nameIndex, leadingName, effectText, levelSets, skillRow, modGrants, chooseEffect, qualityLines, shape, addsTo, poe2Granted } = script as any
const { parseStatDescriptions } = parser as any
const { wordings } = text as any

const words = wordings([parseStatDescriptions([
  ['\t2 min_fire max_fire', '\t1', '\t\t# # "Deals {0} to {1} Fire Damage"'],
  ['\t1 chains', '\t1', '\t\t# "Chains {0:+d} Times"'],
  ['\t1 ignite_%', '\t1', '\t\t# "{0}% chance to Ignite"'],
  ['\t1 fury_level', '\t1', '\t\t# "Triggers Level {0} [Fury::7|Great Fury] when Equipped"'],
  ['\t1 toad_support', '\t1', '\t\t# "Socketed Gems are Supported by Level {0} Hextoad"']
].map(e => ['description', ...e, ''].join('\n')).join('\n'))])
const STATS = ['min_fire', 'max_fire', 'chains', 'ignite_%', 'fury_level', 'toad_support']
const st = (id: string) => STATS.indexOf(id)
const level = (GemLevel: number, min: number, max: number) => ({ StatSet: 0, GemLevel, FloatStats: [st('min_fire'), st('max_fire')], BaseResolvedValues: [min, max], AdditionalStats: [], AdditionalStatsValues: [], AdditionalFlags: [] })

// Fury (0, only items grant it), Hextoad (1, a support) and the Toad it brings (2).
const T = {
  stats: STATS.map(Id => ({ Id })),
  effects: [
    { Id: 'Fury', IsSupport: false, ActiveSkill: 0, CastTime: 500, StatSet1: 0 },
    { Id: 'SupportHextoad', IsSupport: true, ActiveSkill: null, CastTime: 0, StatSet1: 0 },
    { Id: 'Toad', IsSupport: false, ActiveSkill: 1, CastTime: 0, StatSet1: 0 }
  ],
  activeSkills: [{ Id: 'fury', DisplayedName: 'Fury', Description: 'A [Fire|fiery] burst.' }, { Id: 'toad', DisplayedName: 'Bursting Toad' }],
  effectLevels: [
    { GrantedEffect: 0, Level: 7, CostAmounts: [5], CostTypes: [0] },
    { GrantedEffect: 0, Level: 8, CostAmounts: [], CostTypes: [] },
    { GrantedEffect: 0, Level: 41, CostAmounts: [], CostTypes: [] },
    { GrantedEffect: 1, Level: 3, CostAmounts: [], CostTypes: [] },
    { GrantedEffect: 2, Level: 3, CostAmounts: [], CostTypes: [] }
  ],
  costTypes: [{ Id: 'Mana', FormatText: '{0} Mana', Divisor: 1 }],
  statSets: [{ ImplicitStats: [], ConstantStats: [st('ignite_%')], ConstantStatsValues: [10] }],
  statSetLevels: [level(7, 50, 75), level(8, 60, 90), level(41, 900, 950)],
  gemEffects: [],
  gemTags: [],
  skillGems: [],
  quality: [{ GrantedEffectsKey: 0, StatsKeys: [st('ignite_%'), st('chains')], StatsValuesPermille: [500, 45] }]
}
const sets = levelSets(T, () => words, new Map())

describe('item lines', () => {
  it('collects every line but flavour and drops', () => {
    expect(linesIn({ A: { m: ['one\ntwo'], f: 'flavour', from: ['a boss'] }, B: [['three']] })).toEqual(['one', 'two', 'three'])
  })

  it('reads what a line grants, with its level or range', () => {
    expect(parseGrant('Triggers Level 7 [Fury|Fury] when Equipped')).toEqual({ support: false, levels: [7, 7], rest: 'Fury when Equipped' })
    expect(parseGrant('Socketed Gems are Supported by Level (1-35) Trap')).toEqual({ support: true, levels: [1, 35], rest: 'Trap' })
    expect(parseGrant('Grants Skill: Fury')).toEqual({ support: false, rest: 'Fury' })
    expect(parseGrant('+50 to maximum Life')).toBeUndefined()
  })

  it('takes the longest known name, whatever its spaces and capitals', () => {
    const names = nameIndex(['Animate Guardian', "Animate Guardian's Weapon", 'Bloodmoon Crystals', '[DNT] Test'])
    expect(leadingName("Animate Guardian's Weapon Skill", names).name).toBe("Animate Guardian's Weapon")
    expect(leadingName('Blood Moon Crystals, on Hit', names)).toEqual({ name: 'Bloodmoon Crystals', said: 'Blood Moon Crystals' })
    expect(leadingName('Something Else', names)).toBeUndefined()
    expect(names.size).toBe(3)
  })
})

describe('skill rows', () => {
  it('has the shape of a gems.json row, without requirements, to level 40', () => {
    expect(skillRow(T, sets, 0)).toEqual({
      c: 'w',
      t: [],
      d: 'A fiery burst.',
      ct: 500,
      st: ['10% chance to Ignite'],
      lv: { 7: { c: '5 Mana', x: ['Deals 50 to 75 Fire Damage'] }, 8: { x: ['Deals 60 to 90 Fire Damage'] } }
    })
  })

  it('tells lines every level has from the others', () => {
    expect(effectText(T, sets, 0, [7, 8]).fixed).toEqual(['10% chance to Ignite'])
    // Alone, a level has nothing to differ from.
    expect(effectText(T, sets, 0, [7]).fixed).toHaveLength(2)
  })
})

describe('which skill a mod grants', () => {
  const mods = [
    { Id: 'Fury7', GrantedEffectsPerLevelKeys: [0], StatsKey1: st('fury_level'), Stat1Min: 7, Stat1Max: 7 },
    { Id: 'Toad3', GrantedEffectsPerLevelKeys: [3, 4], StatsKey1: st('toad_support'), Stat1Min: 3, Stat1Max: 3 },
    { Id: 'None', GrantedEffectsPerLevelKeys: [], StatsKey1: st('chains'), Stat1Min: 1, Stat1Max: 1 }
  ]

  it('uses the name the line gives, and hides a skill its support brings', () => {
    const grants = modGrants(T, mods, words, new Set(['Triggers Level 7 Great Fury when Equipped']))
    expect(grants).toEqual([
      { effect: 0, level: 7, support: false, names: ['Great Fury'], line: true, mod: 'Fury7' },
      { effect: 1, level: 3, support: true, names: [], line: false, mod: 'Toad3' },
      { effect: 2, level: 3, support: false, names: ['Bursting Toad'], line: false, mod: 'Toad3', hidden: true }
    ])
  })

  it('prefers the effect with the levels asked for, then our item lines, then more mods', () => {
    const g = (effect: number, line = false) => ({ effect, line })
    const all = () => true
    expect(chooseEffect([g(1), g(1), g(2, true)], new Set(), all)).toEqual([2, 1])
    expect(chooseEffect([g(1), g(2), g(2)], new Set(), all)).toEqual([2, 1])
    expect(chooseEffect([g(1), g(2, true)], new Set([20]), (e: number) => e === 1)).toEqual([1, 2])
  })
})

describe('quality', () => {
  it('drops what is left of a whole, and lines that come to nothing', () => {
    expect(qualityLines(T, sets, 0, 20)).toEqual(['10% chance to Ignite'])
    // 11.5 and 1.035
    expect(qualityLines(T, sets, 0, 23)).toEqual(['11% chance to Ignite', 'Chains +1 Times'])
  })

  it('marks a line worded like the gem\'s own total as an addition', () => {
    const own = new Set(['Base radius is 1.5 metres', 'Maximum 3 Raised Spectres', '20% increased Damage'].map(shape))
    expect(addsTo('Base radius is 0.3 metres', own)).toBe('Base radius is +0.3 metres')
    expect(addsTo('Maximum 1 Raised Spectre', own)).toBe('Maximum +1 Raised Spectre')
    expect(addsTo('10% increased Damage', own)).toBe('10% increased Damage')
    expect(addsTo('5% chance to Shock', own)).toBe('5% chance to Shock')
  })
})

describe('poe2Granted', () => {
  const names = ['Chaos Bolt', 'Skeletal Warrior', 'Spark', 'Spark', 'Crater']
  const t = {
    bases: [...names.map((Name, i) => ({ Id: `Metadata/Items/Gems/${i === 3 ? 'UniqueTriggeredSpark' : `Gem${i}`}`, Name })), { Id: 'wand', Name: 'Wand' }, { Id: 'x', Name: '[DNT] Staff' }],
    skillGems: names.map((_, i) => ({ BaseItemType: i, GemEffects: [i] })),
    gemEffects: names.map((_, i) => ({ GrantedEffect: i })),
    effects: names.map((_, i) => ({ IsSupport: i === 4, ActiveSkill: i })),
    activeSkills: names.map((n, i) => ({ DisplayedName: i === 1 ? 'Skeletal Warrior Minion' : n })),
    inherent: [{ BaseItemType: 5, SkillsGranted: [0, 1] }, { BaseItemType: 6, SkillsGranted: [2] }]
  }

  it('takes an item\'s own skills by both names, and the gem made for a trigger', () => {
    const { gems, ambiguous, unknown } = poe2Granted(t, ['Trigger Spark on Hit', 'Trigger Crater on Hit', 'Grants Skill: Level 5 Chaos Bolt'])
    expect([...gems]).toEqual([['Chaos Bolt', 0], ['Skeletal Warrior', 1], ['Skeletal Warrior Minion', 1], ['Spark', 3]])
    expect(ambiguous).toEqual(['Spark: took UniqueTriggeredSpark, not Gem2'])
    expect(unknown).toEqual(['Trigger Crater on Hit'])
  })
  it('finds a gem by its skill\'s name', () => {
    const { gems } = poe2Granted({ ...t, activeSkills: names.map((n, i) => ({ DisplayedName: i === 2 ? 'Load Spark' : n })) }, ['Grants Skill: Level (1-20) Load Spark'])
    expect(gems.get('Load Spark')).toBe(2)
  })
})

const built = (file: string) => JSON.parse(readFileSync(join(__dirname, '../../public/data', file), 'utf8'))
const inOrder = (o: object) => expect(Object.keys(o)).toEqual(Object.keys(o).sort((a, b) => a < b ? -1 : 1))

describe('tips/item-skills.json from the game (PoE 1)', () => {
  const gems = built('tips/gems.json')
  const { skills, quality, more } = built('tips/item-skills.json')

  it('holds only what gems.json lacks', () => {
    expect(Object.keys(skills).filter(n => gems[n])).toEqual([])
    expect(Object.keys(quality).filter(n => !gems[n])).toEqual([])
    for (const [name, rows] of Object.entries<object>(more)) {
      const top = Math.max(...Object.keys(gems[name].lv).map(Number))
      expect(Object.keys(rows).filter(l => Number(l) <= top || Number(l) > 40), name).toEqual([])
    }
    for (const part of [skills, quality, more]) inOrder(part)
  })

  it('has Abberath\'s Fury as the boots trigger it', () => {
    const fury = skills["Abberath's Fury"]
    expect(fury.lv[7].x).toContain('Deals 50 to 75 Fire Damage')
    expect(fury.lv[7].r).toBeUndefined()
  })

  it('agrees with Path of Building on Blight 25 and on quality', () => {
    expect(more.Blight[25]).toEqual({ c: '5 Mana', x: ['Deals 744.4 Base Chaos Damage per second', '+0.8 metres to radius'] })
    expect(quality.Blight).toEqual({ 20: ['+0.80 seconds to Base duration'], 23: ['+0.92 seconds to Base duration'] })
    expect(quality.Arc[20]).toEqual(['Chains +1 Times'])
  })

  it('leaves no placeholder or link in a line', () => {
    expect(JSON.stringify({ skills, quality, more })).not.toMatch(/\{\d|\[[A-Za-z]+\||"#|#%|DNT/)
  })
})

describe('poe2/item-skills.json from the game (PoE 2)', () => {
  const { gems, levels } = built('poe2/item-skills.json')

  it('holds only what the two PoE 2 files lack, or have of a support of that name', () => {
    const text = built('poe2/item-text.json').gems
    const old = built('poe2/gem-levels.json').gems
    expect(Object.keys(gems).filter(n => text[n] && text[n].class !== 'support')).toEqual([])
    expect(Object.keys(levels).filter(n => old[n] && text[n]?.class !== 'support')).toEqual([])
    inOrder(gems)
    inOrder(levels)
  })

  it('agrees with Path of Building on Soulrend and Exsanguinate', () => {
    expect(levels.Soulrend.levels[20].lines[0]).toBe('Deals 49 to 91 Chaos Damage')
    expect(levels.Exsanguinate.levels[20].lines[0]).toBe('Deals 223 to 335 Physical Damage')
  })
})
