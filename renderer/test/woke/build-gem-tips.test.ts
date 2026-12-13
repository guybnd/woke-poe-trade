// scripts/build-gem-tips.mjs: gem tooltips (tips/gems.json) from the game's
// own tables and stat description files. Fixture rows stand in for the game
// here; the last block reads the built file.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import * as script from '../../scripts/build-gem-tips.mjs'
import * as parser from '../../../scripts/game-data/stat-descriptions.mjs'
import * as text from '../../../scripts/game-data/stat-text.mjs'
import { gemTip, roman, type TipGem, type TipLine } from '@/web/woke/ui/tooltip/tip-content'

const { gemTips, popupFiles, attribute, levelStats } = script as any
const { parseStatDescriptions } = parser as any
const { wordings } = text as any

const file = (...entries: string[][]) => parseStatDescriptions(entries.map(e => ['description', ...e, ''].join('\n')).join('\n'))
const GENERAL = file(
  ['\t1 number_of_chains', '\t1', '\t\t# "Chains {0:+d} Times"'],
  ['\t1 base_chance_to_shock_%', '\t1', '\t\t# "{0}% chance to Shock enemies"'],
  ['\t1 damage_+%', '\t1', '\t\t# "Supported Skills deal {0}% increased Damage"'],
  ['\t1 kill_enemy_on_hit_if_under_10%_life', '\t1', '\t\t# "Kill Enemies that have 10% Life or lower when Hit by Supported Skills"']
)
const SKILL = file(['\t2 spell_minimum_base_lightning_damage spell_maximum_base_lightning_damage', '\t1', '\t\t# # "Deals {0} to {1} Lightning Damage"'])
const BEAM = file(['\t1 number_of_chains', '\t1', '\t\t# "Beam Chains {0:+d} Times"'])
const TEXTS: Record<string, any> = {
  gem_stat_descriptions: wordings([GENERAL]),
  skill_stat_descriptions: wordings([GENERAL, SKILL]),
  beam_skill_stat_descriptions: wordings([GENERAL, SKILL, BEAM])
}

const STATS = ['spell_minimum_base_lightning_damage', 'spell_maximum_base_lightning_damage', 'number_of_chains', 'base_chance_to_shock_%', 'damage_+%', 'kill_enemy_on_hit_if_under_10%_life', 'is_area_damage']
const st = (id: string) => STATS.indexOf(id)

// Arc (active, beam file), Arc of Surging (its transfigured form, a "copy"
// of arc's file), Culling Strike (a support).
const TABLES = {
  skillGems: [
    { BaseItemTypesKey: 0, GemVariants: [0, 1], GemColour: 3, ItemExperienceType: 0, StrengthRequirementPercent: 0, DexterityRequirementPercent: 0, IntelligenceRequirementPercent: 100 },
    { BaseItemTypesKey: 1, GemVariants: [2], GemColour: 2, ItemExperienceType: 1, StrengthRequirementPercent: 0, DexterityRequirementPercent: 100, IntelligenceRequirementPercent: 0 }
  ],
  gemEffects: [
    { Name: '', GrantedEffect: 0, GemTags: [0, 1, 2] },
    { Name: 'Arc of Surging', GrantedEffect: 1, GemTags: [0, 2] },
    { Name: '', GrantedEffect: 2, GemTags: [3] }
  ],
  gemTags: [{ Id: 'spell' }, { Id: 'chaining' }, { Id: 'lightning' }, { Id: 'support_gem' }],
  bases: [{ Name: 'Arc' }, { Name: 'Culling Strike Support' }],
  effects: [
    { IsSupport: false, ActiveSkill: 0, CastTime: 600, StatSet1: 0 },
    { IsSupport: false, ActiveSkill: 1, CastTime: 600, StatSet1: 1 },
    { IsSupport: true, ActiveSkill: null, CastTime: 0, StatSet1: 2 }
  ],
  activeSkills: [{ Id: 'arc', Description: 'An arc of [Lightning|lightning].' }, { Id: 'arc_alt_x', Description: 'Splits.' }],
  effectLevels: [
    { GrantedEffect: 0, Level: 1, PlayerLevelReq: 12, CostMultiplier: 100, CostAmounts: [10], CostTypes: [0] },
    { GrantedEffect: 0, Level: 2, PlayerLevelReq: 15, CostMultiplier: 100, CostAmounts: [11], CostTypes: [0] },
    { GrantedEffect: 0, Level: 3, PlayerLevelReq: 19, CostMultiplier: 100, CostAmounts: [13], CostTypes: [0] },
    { GrantedEffect: 0, Level: 4, PlayerLevelReq: 23, CostMultiplier: 100, CostAmounts: [14], CostTypes: [0] },
    { GrantedEffect: 1, Level: 1, PlayerLevelReq: 12, CostMultiplier: 100, CostAmounts: [900], CostTypes: [1] },
    { GrantedEffect: 2, Level: 1, PlayerLevelReq: 18, CostMultiplier: 110, CostAmounts: [], CostTypes: [] },
    { GrantedEffect: 2, Level: 2, PlayerLevelReq: 20, CostMultiplier: 110, CostAmounts: [], CostTypes: [] }
  ],
  costTypes: [{ Id: 'Mana', FormatText: '{0} Mana', Divisor: 1 }, { Id: 'ManaPerMinute', FormatText: '{0} Mana per second', Divisor: 60 }],
  statSets: [
    { ImplicitStats: [st('is_area_damage')], ConstantStats: [st('base_chance_to_shock_%')], ConstantStatsValues: [10] },
    { ImplicitStats: [], ConstantStats: [st('number_of_chains')], ConstantStatsValues: [2] },
    { ImplicitStats: [st('kill_enemy_on_hit_if_under_10%_life')], ConstantStats: [], ConstantStatsValues: [] }
  ],
  statSetLevels: [
    { StatSet: 0, GemLevel: 1, FloatStats: [st('spell_minimum_base_lightning_damage'), st('spell_maximum_base_lightning_damage')], BaseResolvedValues: [6, 32], FloatStatsValues: [0.3, 1.7], AdditionalStats: [st('number_of_chains')], AdditionalStatsValues: [4], AdditionalFlags: [] },
    { StatSet: 0, GemLevel: 2, FloatStats: [st('spell_minimum_base_lightning_damage'), st('spell_maximum_base_lightning_damage')], BaseResolvedValues: [7, 41], FloatStatsValues: [0.3, 1.7], AdditionalStats: [st('number_of_chains')], AdditionalStatsValues: [4], AdditionalFlags: [] },
    { StatSet: 0, GemLevel: 3, FloatStats: [st('spell_minimum_base_lightning_damage'), st('spell_maximum_base_lightning_damage')], BaseResolvedValues: [10, 56], FloatStatsValues: [0.3, 1.7], AdditionalStats: [st('number_of_chains')], AdditionalStatsValues: [5], AdditionalFlags: [] },
    { StatSet: 1, GemLevel: 1, FloatStats: [], BaseResolvedValues: [], FloatStatsValues: [], AdditionalStats: [st('number_of_chains')], AdditionalStatsValues: [1], AdditionalFlags: [] },
    { StatSet: 2, GemLevel: 1, FloatStats: [], BaseResolvedValues: [], FloatStatsValues: [], AdditionalStats: [st('damage_+%')], AdditionalStatsValues: [0], AdditionalFlags: [] },
    { StatSet: 2, GemLevel: 2, FloatStats: [], BaseResolvedValues: [], FloatStatsValues: [], AdditionalStats: [st('damage_+%')], AdditionalStatsValues: [2], AdditionalFlags: [] }
  ],
  stats: STATS.map(Id => ({ Id })),
  quality: [{ GrantedEffectsKey: 2, StatsKeys: [st('damage_+%')], StatsValuesPermille: [500] }, { GrantedEffectsKey: 0, StatsKeys: [st('number_of_chains')], StatsValuesPermille: [50] }],
  // Arc levels to 2 with experience (3 with a corruption); the support to 1.
  xp: [{ ItemExperienceType: 0, ItemCurrentLevel: 2 }, { ItemExperienceType: 1, ItemCurrentLevel: 1 }]
}
const POPUP = popupFiles('arc "Metadata/StatDescriptions/beam_skill_stat_descriptions.csd"\n\tsome_filter\ncopy arc_alt_x arc\n')
const NAMES = new Set(['Arc', 'Arc of Surging', 'Culling Strike Support'])

describe('gemTips', () => {
  const warnings: string[] = []
  const gems = gemTips(TABLES, (f: string) => TEXTS[f], POPUP, NAMES, (m: string) => warnings.push(m))

  it('builds an active gem: colour, tags, description, cast time, levels to the corrupted one', () => {
    expect(gems.Arc).toEqual({
      c: 'b',
      t: ['Spell', 'Chaining', 'Lightning'],
      d: 'An arc of lightning.',
      ct: 600,
      st: ['10% chance to Shock enemies'],
      lv: {
        1: { r: 12, a: { i: 33 }, c: '10 Mana', x: ['Deals 6 to 32 Lightning Damage', 'Beam Chains +4 Times'] },
        2: { r: 15, a: { i: 39 }, c: '11 Mana', x: ['Deals 7 to 41 Lightning Damage', 'Beam Chains +4 Times'] },
        3: { r: 19, a: { i: 48 }, c: '13 Mana', x: ['Deals 10 to 56 Lightning Damage', 'Beam Chains +5 Times'] }
      }
    })
  })

  it('gives a transfigured gem its base skill\'s wording file, and per second costs', () => {
    expect(gems['Arc of Surging'].st).toEqual(['Beam Chains +3 Times'])
    expect(gems['Arc of Surging'].lv[1].c).toEqual('15 Mana per second')
  })

  it('builds a support: cost multiplier, a line from level 2, quality', () => {
    expect(gems['Culling Strike Support']).toEqual({
      c: 'g',
      s: 1,
      t: [],
      cm: 110,
      st: ['Kill Enemies that have 10% Life or lower when Hit by Supported Skills'],
      q: [{ t: 'Supported Skills deal #% increased Damage', v: [500] }],
      lv: {
        1: { r: 18, a: { d: 33 } },
        2: { r: 20, a: { d: 36 }, x: ['Supported Skills deal 2% increased Damage'] }
      }
    })
    expect(warnings).toEqual([])
  })
})

describe('popupFiles', () => {
  it('reads each skill\'s file and copies, in any order', () => {
    const files = popupFiles('copy b_alt a\ncopy c_alt b_alt\na "Metadata/StatDescriptions/buff_skill_stat_descriptions.csd"\n\tfilter\n')
    expect([...files]).toEqual([['a', 'buff_skill_stat_descriptions'], ['b_alt', 'buff_skill_stat_descriptions'], ['c_alt', 'buff_skill_stat_descriptions']])
  })
})

describe('attribute', () => {
  it('follows the game\'s requirements, a half to even, none under 14', () => {
    expect([attribute(12, false, 100), attribute(15, false, 100), attribute(20, true, 60), attribute(1, false, 100), attribute(72, true, 250), attribute(10, false, 33)])
      .toEqual([33, 39, 22, 0, 259, 0])
  })
})

describe('levelStats', () => {
  it('lists damage first and adds a stat given twice', () => {
    const v = levelStats(
      { ImplicitStats: [1], ConstantStats: [0], ConstantStatsValues: [26] },
      { FloatStats: [2], BaseResolvedValues: [9], AdditionalStats: [0], AdditionalStatsValues: [1], AdditionalFlags: [] },
      (k: number) => ['active_skill_base_area_of_effect_radius', 'is_area_damage', 'spell_minimum_base_fire_damage'][k]
    )
    expect(v).toEqual({ spell_minimum_base_fire_damage: 9, active_skill_base_area_of_effect_radius: 27, is_area_damage: 1 })
    expect(Object.keys(v)[0]).toBe('spell_minimum_base_fire_damage')
  })
})

// The built file, as the tooltip shows it (PoE 1: data/tips is PoE 1's only).
describe('tips/gems.json from the game', () => {
  const gems: Record<string, TipGem> = JSON.parse(readFileSync(join(__dirname, '../../public/data/tips/gems.json'), 'utf8'))
  const items = readFileSync(join(__dirname, '../../public/data/en/items.ndjson'), 'utf8').trim().split('\n').map(l => JSON.parse(l))
  const flat = (lines: TipLine[][]) => lines.flat().map(l => l.map(p => p.text).join(''))

  it('has every gem the app knows', () => {
    expect(items.filter(i => i.namespace === 'GEM' && !gems[i.name]).map(i => i.name)).toEqual([])
  })

  it('shows Arc at level 20 as the game does', () => {
    const arc = gemTip('Arc', gems.Arc, '20/20')
    // PoE 1 gems come from vendors: no PoE 2 uncut gem badge.
    expect(arc.source).toBeUndefined()
    expect([1, 4, 9, 13, 14, 20].map(roman)).toEqual(['I', 'IV', 'IX', 'XIII', 'XIV', 'XX'])
    const lines = flat(arc.sections)
    expect(lines).toEqual(expect.arrayContaining(['Level: 20', 'Cost: 29 Mana', 'Cast Time: 0.60 sec', 'Requires Level 70, 155 Int', 'Deals 198 to 1122 Lightning Damage', 'Chains +7 Times']))
  })

  it('gives levelled exceptional and stance gems all their levels', () => {
    expect(Object.keys(gems['Empower Support'].lv)).toEqual(['1', '2', '3', '4'])
    expect(Object.keys(gems['Blood and Sand'].lv)).toHaveLength(7)
    expect(Object.keys(gems.Portal.lv)).toEqual(['1', '2'])
  })

  it('words transfigured and Vaal gems', () => {
    expect(gems['Arc of Surging'].lv['20'].x).toEqual(expect.arrayContaining([expect.stringMatching(/^Deals \d+ to \d+ Lightning Damage$/)]))
    expect(gems['Vaal Arc'].st).toEqual(expect.arrayContaining(['100% chance to Shock enemies']))
  })

  it('takes the current Convocation, not the old one left in the tables', () => {
    expect(Object.keys(gems.Convocation.lv)).toEqual(['1', '2'])
    expect(gems.Convocation.st).toContain('Regenerate 2% of Life per second')
  })

  it('hides what the game hides: a golem\'s size, a brand\'s base attach limit', () => {
    const all = JSON.stringify([gems['Summon Chaos Golem'], gems['Penance Brand']])
    expect(all).not.toMatch(/Character Size|Your Skills can have/)
  })

  it('keeps a quality line\'s own word for a stat that lowers', () => {
    const lines = flat(gemTip('Conductivity', gems.Conductivity, '1/20').sections)
    expect(lines).toContain('Shocks on Cursed enemies have 20% increased Duration')
  })
})
