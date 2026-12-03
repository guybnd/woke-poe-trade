// scripts/game-data/stat-text.mjs: stats written as the game's text (a gem's
// "Deals 6 to 32 Lightning Damage"), from its stat description files.
import { describe, expect, it } from 'vitest'
import * as parser from '../../../scripts/game-data/stat-descriptions.mjs'
import * as text from '../../../scripts/game-data/stat-text.mjs'

const { parseStatDescriptions } = parser as any
const { wordings, roundTo } = text as any

const file = (...entries: string[][]) => parseStatDescriptions(entries.map(e => ['description', ...e, ''].join('\n')).join('\n'))

// stat_descriptions.csd (general), then a skill file that includes it.
const GENERAL = file(
  ['\t1 base_skill_effect_duration', '\t1', '\t\t# "Lasts {0} seconds" milliseconds_to_seconds_2dp 1'],
  ['\t1 number_of_chains', '\t1', '\t\t# "Chains {0:+d} Times"'],
  ['\t1 damage_+%', '\t2', '\t\t1|# "{0}% increased Damage"', '\t\t#|-1 "{0}% reduced Damage" negate 1']
)
const SKILL = file(
  ['\t2 spell_minimum_base_lightning_damage spell_maximum_base_lightning_damage', '\t1', '\t\t# # "Deals {0} to {1} Lightning Damage"'],
  ['\t1 base_skill_effect_duration', '\t3',
    '\t\t# gem_quality "{0:+d} seconds to Base duration" milliseconds_to_seconds_2dp 1',
    '\t\t1000 "Base duration is {0} second" milliseconds_to_seconds_2dp 1',
    '\t\t# "Base duration is {0} seconds" milliseconds_to_seconds_2dp 1'],
  ['\t1 damage_over_time_per_minute', '\t1', '\t\t# "Deals {0} Base Chaos Damage per second" per_minute_to_per_second 1'],
  ['\t1 strange_stat', '\t1', '\t\t# "Strange {0}" no_such_handler 1']
)

describe('wordings', () => {
  const w = wordings([GENERAL, SKILL])

  it('words stats, the more specific file winning', () => {
    expect(w.lines({ spell_minimum_base_lightning_damage: 6, spell_maximum_base_lightning_damage: 32, base_skill_effect_duration: 4000 }))
      .toEqual(['Deals 6 to 32 Lightning Damage', 'Base duration is 4.00 seconds'])
    expect(w.lines({ base_skill_effect_duration: 1000 })).toEqual(['Base duration is 1.00 second'])
  })

  it('keeps the order the stats are given in', () => {
    expect(w.lines({ number_of_chains: 4, spell_minimum_base_lightning_damage: 6, spell_maximum_base_lightning_damage: 32 }))
      .toEqual(['Chains +4 Times', 'Deals 6 to 32 Lightning Damage'])
  })

  it('picks the wording the value fits, after its handlers', () => {
    expect(w.lines({ 'damage_+%': 4 })).toEqual(['4% increased Damage'])
    expect(w.lines({ 'damage_+%': -10 })).toEqual(['10% reduced Damage'])
  })

  it('writes no line for stats that are all 0 or that have no wording', () => {
    expect(w.lines({ 'damage_+%': 0, some_flag: 1 })).toEqual([])
  })

  it('uses quality wordings only for quality lines', () => {
    expect(w.lines({ base_skill_effect_duration: 100 }, { quality: true })).toEqual(['# seconds to Base duration'])
    expect(w.lines({ 'damage_+%': 1000 }, { quality: true })).toEqual(['#% increased Damage'])
  })

  it('rounds per second values to one place, a true half to even', () => {
    expect(w.lines({ damage_over_time_per_minute: 105315 })).toEqual(['Deals 1755.2 Base Chaos Damage per second'])
    expect(w.lines({ damage_over_time_per_minute: 122427 })).toEqual(['Deals 2040.5 Base Chaos Damage per second'])
  })

  it('shows no line for a stat a more specific file marks no_description', () => {
    const hiding = parseStatDescriptions('no_description number_of_chains\n')
    expect(wordings([GENERAL, hiding]).lines({ number_of_chains: 4, 'damage_+%': 4 })).toEqual(['4% increased Damage'])
  })

  it('words a roll range, low to high, with one sign', () => {
    expect(w.lines({ number_of_chains: [1, 3] })).toEqual(['Chains +(1-3) Times'])
    expect(w.lines({ 'damage_+%': [-30, -20] })).toEqual(['(20-30)% reduced Damage'])
    expect(w.lines({ 'damage_+%': [5, 5] })).toEqual(['5% increased Damage'])
    // Across the increased/reduced split: the high end's wording, not no line.
    expect(w.lines({ 'damage_+%': [0, 5] })).toEqual(['(0-5)% increased Damage'])
    expect(w.lines({ 'damage_+%': [-5, 0] })).toEqual(['(0-5)% reduced Damage'])
  })

  it("orders lines by the files instead when asked, as an item's mod lines show", () => {
    expect(w.lines({ 'damage_+%': 4, number_of_chains: 2 }, { fileOrder: true })).toEqual(['Chains +2 Times', '4% increased Damage'])
    expect(w.lines({ base_skill_effect_duration: 4000, number_of_chains: 2 }, { fileOrder: true })).toEqual(['Chains +2 Times', 'Base duration is 4.00 seconds'])
  })

  it('names the stats each line words, when asked', () => {
    expect(w.lines({ spell_minimum_base_lightning_damage: 6, spell_maximum_base_lightning_damage: 32 }, { withIds: true }))
      .toEqual([[['spell_minimum_base_lightning_damage', 'spell_maximum_base_lightning_damage'], 'Deals 6 to 32 Lightning Damage']])
  })

  it('writes a template of stat ids and handlers, the sign only for numbers 0 or above', () => {
    expect(w.lines({ base_skill_effect_duration: 100 }, { template: true, quality: true })).toEqual(['+{base_skill_effect_duration/milliseconds_to_seconds_2dp} seconds to Base duration'])
    expect(w.lines({ base_skill_effect_duration: -100 }, { template: true, quality: true })).toEqual(['{base_skill_effect_duration/milliseconds_to_seconds_2dp} seconds to Base duration'])
    expect(w.lines({ 'damage_+%': -10 }, { template: true })).toEqual(['{damage_+%/negate}% reduced Damage'])
  })

  it("never uses a skill table's short table_only wording", () => {
    const table = file(['	1 number_of_chains', '	2', '		# table_only "Chains@{0}"', '		# "Chains {0} more times"'])
    expect(table[0].English.map((e: any) => [e.condition, e.table_only])).toEqual([[[{}], true], [[{}], undefined]])
    expect(wordings([GENERAL, table]).lines({ number_of_chains: 2 })).toEqual(['Chains 2 more times'])
  })

  it('stops on a handler it does not know', () => {
    expect(() => w.lines({ strange_stat: 1 })).toThrow(/no_such_handler/)
  })
})

describe('roundTo', () => {
  it('rounds the exact value, a true half to even', () => {
    expect([roundTo(1755.25, 1), roundTo(258.95, 1), roundTo(143.05, 1), roundTo(2.5, 0), roundTo(3.5, 0), roundTo(-1755.25, 1), roundTo(22.5, 0)])
      .toEqual([1755.2, 258.9, 143.1, 2, 4, -1755.2, 22])
  })
})
