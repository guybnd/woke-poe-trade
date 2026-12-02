// scripts/game-data/stat-descriptions.mjs: the game's stat description files
// read into RePoE's stat_translations shape (the mod builds' wording).
import { describe, expect, it } from 'vitest'
import * as parser from '../../../scripts/game-data/stat-descriptions.mjs'

const { parseStatDescriptions } = parser as any

// The file's layout, with a French block that must be skipped.
const FILE = [
  'description',
  '\t1 base_maximum_life',
  '\t1',
  '\t\t# "{0:+d} to maximum Life"',
  '\tlang "French"',
  '\t1',
  '\t\t# "{0:+d} à la Vie maximale"',
  '',
  'description',
  '\t1 number_of_additional_arrows',
  '\t2',
  '\t\t1 "Bow [Attack|Attacks] fire an additional Arrow"',
  '\t\t2|# "Bow [Attack|Attacks] fire {0} additional Arrows" canonical_line',
  '',
  'description',
  '\t2 life_regeneration_rate_per_minute_% local_x',
  '\t1',
  '\t\t#|-1 1|99# "Regenerate {0}% of Life per second\\nand {}" per_minute_to_per_second 1 negate 2',
  ''
].join('\n')

describe('parseStatDescriptions', () => {
  const out = parseStatDescriptions(FILE)

  it('reads English wordings and skips other languages', () => {
    expect(out[0]).toEqual({ ids: ['base_maximum_life'], English: [{ condition: [{}], format: ['+#'], index_handlers: [[]], string: '{0} to maximum Life' }] })
  })

  it('reads value conditions and wordings with no number', () => {
    expect(out[1].English.map((e: any) => [e.condition, e.format])).toEqual([
      [[{ min: 1, max: 1 }], ['ignore']],
      [[{ min: 2 }], ['#']]
    ])
  })

  it('reads handlers by stat, line breaks, bare {} and the odd stray #', () => {
    expect(out[2].English[0]).toEqual({
      condition: [{ max: -1 }, { min: 1, max: 99 }],
      format: ['#', '#'],
      index_handlers: [['per_minute_to_per_second'], ['negate']],
      string: 'Regenerate {0}% of Life per second\nand {1}'
    })
  })
})
