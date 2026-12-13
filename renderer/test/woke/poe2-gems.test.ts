// scripts/game-data/poe2-gems.mjs: PoE 2's skill gems from the game's tables,
// in the shape of RePoE's skill_gems.json + skills.json, so
// build-poe2-gem-levels.mjs reads the game itself. A real run on 0.5.5.10 gave
// the same 856 gems as RePoE's files; the differences left are listed in the PR
// that added it (line order, reservation and cooldown RePoE leaves out).
import { describe, expect, it } from 'vitest'
import * as gemsModule from '../../../scripts/game-data/poe2-gems.mjs'
import * as build from '../../scripts/build-poe2-gem-levels.mjs'

const { poe2Gems } = gemsModule as any
const { readGems, costText } = build as any

const rows = (list: Array<Record<string, unknown>>) => list.map((r, i) => ({ _index: i, ...r }))
const noFile = () => Object.assign(new Error('no file'), { name: 'NoFileInfoError' })
const desc = (...lines: string[]) => ['description', ...lines, ''].join('\n')

const STATS = ['conv_%', 'radius', 'duration', 'knock_flag', 'min_fire', 'max_fire', 'only_main', 'steady_more_%', 'bolts', 'support_speed_+%']
const TABLES: Record<string, unknown[]> = {
  Stats: rows(STATS.map(Id => ({ Id }))),
  // Spark Bolt's requirement is all Int; Faster I needs none.
  SkillGems: rows([{ BaseItemType: 0, GemEffects: [0], ItemExperienceType: 0, StrengthRequirementPercent: 0, DexterityRequirementPercent: 0, IntelligenceRequirementPercent: 100 }, { BaseItemType: 1, GemEffects: [1], ItemExperienceType: 1 }]),
  // Spark Bolt's levels need character levels 0, 3, 6; Faster I has one level.
  ItemExperiencePerLevel: rows([
    { ItemExperienceType: 0, ItemCurrentLevel: 1, Level: 0 }, { ItemExperienceType: 0, ItemCurrentLevel: 2, Level: 3 },
    { ItemExperienceType: 0, ItemCurrentLevel: 3, Level: 6 }, { ItemExperienceType: 1, ItemCurrentLevel: 1, Level: 0 }
  ]),
  GemEffects: rows([{ Id: 'Spark', GrantedEffect: 0, AdditionalGrantedEffects: [] }, { Id: 'Faster', GrantedEffect: 1, AdditionalGrantedEffects: [] }]),
  GrantedEffects: rows([
    { Id: 'SparkPlayer', IsSupport: false, CastTime: 700, ActiveSkill: 0, StatSet: 0, AdditionalStatSets: [1], CostTypes: [0, 1] },
    { Id: 'SupportFasterPlayer', IsSupport: true, CastTime: 1000, ActiveSkill: null, StatSet: 2, AdditionalStatSets: [], CostTypes: [] }
  ]),
  GrantedEffectsPerLevel: rows([
    { GrantedEffect: 0, Level: 1, Cooldown: 400, Reservation: 0, CostAmounts: [10, 360] },
    { GrantedEffect: 0, Level: 2, Cooldown: 400, Reservation: 0, CostAmounts: [12, 360] },
    { GrantedEffect: 0, Level: 20, Cooldown: 400, Reservation: 0, CostAmounts: [44, 360] },
    { GrantedEffect: 1, Level: 1, Cooldown: 0, Reservation: 15, CostAmounts: [] }
  ]),
  GrantedEffectStatSets: rows([
    { Id: 'SparkPlayer', Label: 0, ImplicitStats: [3], ConstantStats: [0, 1, 6], ConstantStatsValues: [60, 10, 5], IgnoredStats: [] },
    { Id: 'SparkExplodePlayer', Label: 1, ImplicitStats: [], ConstantStats: [0, 1], ConstantStatsValues: [40, 10], IgnoredStats: [6] },
    { Id: 'SupportFasterPlayer', Label: null, ImplicitStats: [], ConstantStats: [9], ConstantStatsValues: [20], IgnoredStats: [] }
  ]),
  GrantedEffectStatSetsPerLevel: rows([
    { StatSet: 0, GemLevel: 1, SpellCritChance: 700, AttackCritChance: 0, FloatStats: [], BaseResolvedValues: [], AdditionalStats: [4, 5, 7], AdditionalStatsValues: [6, 32, 30] },
    { StatSet: 0, GemLevel: 2, SpellCritChance: 700, AttackCritChance: 0, FloatStats: [], BaseResolvedValues: [], AdditionalStats: [4, 5, 7], AdditionalStatsValues: [8, 40, 30] },
    { StatSet: 0, GemLevel: 20, SpellCritChance: 700, AttackCritChance: 0, FloatStats: [], BaseResolvedValues: [], AdditionalStats: [4, 5, 7], AdditionalStatsValues: [60, 100, 30] }
  ]),
  // AltStats: what quality also adds with the Gemling's Advanced Thaumaturgy.
  GrantedEffectQualityStats: rows([{ GrantedEffect: 0, Stats: [8], StatsValuesPermille: [50], ApplyToStatSets: [1], AltStats: [2], AltStatValuesPermille: [100], AltApplyToStatSets: [] }]),
  GrantedEffectLabels: rows([{ Id: 'Projectile' }, { Id: 'Explosion' }]),
  ActiveSkills: rows([{ StatDescription: 'Data/StatDescriptions/specific_skill_stat_descriptions/spark/statset_0.csd' }]),
  CostTypes: rows([{ Id: 'Mana' }, { Id: 'RagePerMinute' }]),
  SkillGemSupports: rows([{ SkillGem: 0, Supports: [1] }]),
  BaseItemTypes: rows([{ Id: 'Metadata/Items/Gem/SkillGemSpark', Name: 'Spark Bolt' }, { Id: 'Metadata/Items/Gem/SupportGemFaster', Name: 'Faster I' }])
}
const SKILL = [
  desc('\t1 conv_%', '\t1', '\t\t# "Converts {0}% of Physical damage to Fire damage"'),
  desc('\t1 radius', '\t1', '\t\t# "Radius is {0}"'),
  desc('\t1 duration', '\t1', '\t\t# "{0:+d}% increased Duration"'),
  desc('\t1 knock_flag', '\t1', '\t\t# "Knocks Back Enemies"'),
  desc('\t1 only_main', '\t1', '\t\t# "Main only {0}"'),
  desc('\t2 min_fire max_fire', '\t1', '\t\t# # "Deals {0} to {1} Fire Damage"'),
  desc('\t1 steady_more_%', '\t1', '\t\t# "{0}% more Damage"'),
  // The skill table's short form: never a tooltip line.
  desc('\t1 support_speed_+%', '\t1', '\t\t# table_only "Speed@{0}"')
].join('')
const FILES: Record<string, string> = {
  'data/statdescriptions/skill_stat_descriptions.csd': SKILL,
  'data/statdescriptions/specific_skill_stat_descriptions/spark/statset_0.csd': 'include "Data/StatDescriptions/skill_stat_descriptions.csd"\n',
  'data/statdescriptions/specific_skill_stat_descriptions/spark/statset_1.csd': 'include "Data/StatDescriptions/skill_stat_descriptions.csd"\n' +
    desc('\t1 bolts', '\t2', '\t\t1 "Fires {0:+d} bolt"', '\t\t# "Fires {0:+d} bolts"'),
  'data/statdescriptions/gem_stat_descriptions.csd': desc('\t1 support_speed_+%', '\t1', '\t\t# "Supported Skills have {0}% more Speed"')
}
const fakeGame = () => ({
  game: 'poe2',
  table: async (name: string) => TABLES[name],
  text: async (p: string) => { if (p in FILES) return FILES[p]; throw noFile() }
})

describe('poe2Gems', async () => {
  const { gems, skills } = await poe2Gems(fakeGame(), [1, 20])
  const spark = skills.SparkPlayer
  const [main, explode] = spark.stat_sets

  it('reads each gem, the skills it grants and its recommended supports', () => {
    expect(gems['Metadata/Items/Gem/SkillGemSpark']).toEqual({
      base_item: { id: 'Metadata/Items/Gem/SkillGemSpark', display_name: 'Spark Bolt', release_state: 'released' },
      grants_skills: ['SparkPlayer'],
      recommended_supports: ['Metadata/Items/Gem/SupportGemFaster'],
      required_levels: [0, 0, 3, 6],
      attributes: [0, 0, 100]
    })
  })

  it('reads costs, cooldown and reservation for the wanted levels only', () => {
    expect(spark.cast_time).toBe(700)
    expect(spark.per_level).toEqual({ 1: { costs: { Mana: 10, RagePerMinute: 360 }, cooldown: 400 }, 20: { costs: { Mana: 44, RagePerMinute: 360 }, cooldown: 400 } })
    expect(skills.SupportFasterPlayer.per_level[1]).toEqual({ reservations: { spirit: 15 } })
  })

  it('words fixed stats, flags and level stats that never change as the fixed text', () => {
    expect(main.label).toEqual(['Projectile'])
    expect(main.static.crit_chance).toBe(700)
    expect(main.static.stat_text).toEqual({
      'conv_%': 'Converts 60% of Physical damage to Fire damage',
      radius: 'Radius is 10',
      knock_flag: 'Knocks Back Enemies',
      only_main: 'Main only 5',
      'steady_more_%': '30% more Damage'
    })
    expect(main.per_level[1].stat_text).toEqual({ 'min_fire\nmax_fire': 'Deals 6 to 32 Fire Damage' })
    expect(main.per_level[20].stat_text).toEqual({ 'min_fire\nmax_fire': 'Deals 60 to 100 Fire Damage' })
    expect(main.per_level[2]).toBeUndefined()
  })

  it("gives another set set 0's stats added to its own, less the ignored ones", () => {
    expect(explode.label).toEqual(['Explosion'])
    expect(explode.static.stat_text).toEqual({
      'conv_%': 'Converts 100% of Physical damage to Fire damage',
      radius: 'Radius is 20',
      knock_flag: 'Knocks Back Enemies',
      'steady_more_%': '30% more Damage'
    })
    expect(explode.per_level[1].stat_text).toEqual({ 'min_fire\nmax_fire': 'Deals 6 to 32 Fire Damage' })
  })

  it("puts the quality line on the first set, worded by the improved set's own file", () => {
    expect(main.static.quality_stats).toEqual([{ stat: 'Fires +{bolts} bolt', stats: { bolts: 50 } }])
    expect(explode.static.quality_stats).toBeUndefined()
  })

  it("reads the Gemling's extra quality stats (AltStats) as alt_quality_stats, and the builder words them at 20%", () => {
    expect(main.static.alt_quality_stats).toEqual([{ stat: '+{duration}% increased Duration', stats: { duration: 100 } }])
    expect(explode.static.alt_quality_stats).toBeUndefined()
    const out = readGems(gems, skills, new Set(['Spark Bolt', 'Faster I']))
    expect(out['Spark Bolt'].quality).toBe('Fires +1 bolt')
    expect(out['Spark Bolt'].altQuality).toBe('+2% increased Duration')
    // A skill without AltStats gets none.
    expect(out['Faster I'].altQuality).toBeUndefined()
  })

  it("words a support with gem_stat_descriptions, never the table's short form, and gives it no cast time", () => {
    const sup = skills.SupportFasterPlayer
    expect(sup.is_support).toBe(true)
    expect(sup.cast_time).toBeUndefined()
    expect(sup.stat_sets[0].static.stat_text).toEqual({ 'support_speed_+%': 'Supported Skills have 20% more Speed' })
  })

  it('feeds build-poe2-gem-levels the same as RePoE does', () => {
    const out = readGems(gems, skills, new Set(['Spark Bolt', 'Faster I']))
    expect(out['Spark Bolt'].levels[1].cost).toBe('10 Mana, 6 Rage per second')
    expect(out['Spark Bolt'].supports).toEqual(['Faster I'])
  })

  it('reads the character level each gem level needs, shared table to the top', () => {
    expect(gems['Metadata/Items/Gem/SupportGemFaster'].required_levels).toEqual([0, 0])
    const out = readGems(gems, skills, new Set(['Spark Bolt', 'Faster I']))
    expect(out['Spark Bolt'].requires).toEqual([0, 0, 3, 6])
    // A one-level support needs none.
    expect(out['Faster I'].requires).toEqual([0, 0])
    // Its Str/Dex/Int split; a gem with none keeps no attributes.
    expect(out['Spark Bolt'].attributes).toEqual([0, 0, 100])
    expect(out['Faster I'].attributes).toBeUndefined()
    const hoisted = build.hoistRequires({ a: { requires: [0, 0, 3] }, b: { requires: [0, 0, 3], cast: 1 }, c: { requires: [0, 5] } })
    expect(hoisted).toEqual({ requires: [0, 0, 3], gems: { a: {}, b: { cast: 1 }, c: { requires: [0, 5] } } })
  })
})

describe('a stat over two lines (bug hunt POB-4, POB-5)', () => {
  const { wrapsOnto } = gemsModule as any
  it('is one wrapped sentence only when the first line stops mid-sentence', () => {
    expect(wrapsOnto('Ignites as though dealing 30% of', 'Overkill damage as unscalable Fire damage')).toBe(true)
    expect(wrapsOnto('Blades disintegrate 65% slower against', 'Normal and Magic monsters')).toBe(true)
    expect(wrapsOnto('100% of Explosion Physical Damage', 'Converted to Cold Damage')).toBe(true)
    expect(wrapsOnto('trigger a secondary explosion at their location', 'Secondary explosions cannot Consume Freeze')).toBe(false)
    expect(wrapsOnto('Shockwave radius is 3.2 metres', 'Shocked Ground radius is 3.2 metres')).toBe(false)
    // Quality templates: "up to {stat}" then a new sentence.
    expect(wrapsOnto('Stores {a}% of damage per second of [Poison|Poisons], up to {b}', 'Deals unscalable [Physical] damage')).toBe(false)
    expect(wrapsOnto('[Exposure] lowers Total [ElementalDamage|Elemental]', '[Resistances] by an additional {c}%')).toBe(true)
  })

  it('labels each sentence, and the next line shown when the first is a repeat', () => {
    const gems = { G: { base_item: { id: 'G', display_name: 'Gem', release_state: 'released' }, grants_skills: ['S'] } }
    const skills = {
      S: {
        stat_sets: [{ static: {} }, {
          label: ['Explosion'],
          static: {
            stat_text: {
              a: 'Shockwave radius is 3 metres\nShocked Ground radius is 3 metres',
              b: 'Shockwave radius is 3 metres\nIgnites as though dealing 30% of\nOverkill damage'
            }
          }
        }]
      }
    }
    expect(readGems(gems, skills, new Set(['Gem'])).Gem.static).toEqual([
      'Explosion: Shockwave radius is 3 metres',
      'Explosion: Shocked Ground radius is 3 metres',
      'Explosion: Ignites as though dealing 30% of Overkill damage'
    ])
  })
})

describe('costText', () => {
  it('writes a share of a pool as a percent', () => {
    expect(costText({ ManaPercentPerMinute: 60 })).toBe('1% Mana per second')
    expect(costText({ Mana: 10, WardPerMinute: 600 })).toBe('10 Mana')
  })
})
