// The game-file reader behind public/data/pantheon-data.json.
import { describe, expect, it } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import * as script from '../../scripts/build-pantheon-data.mjs'
import * as parser from '../../../scripts/game-data/stat-descriptions.mjs'
import * as statText from '../../../scripts/game-data/stat-text.mjs'

const { pantheons } = script as any
const { parseStatDescriptions } = parser as any
const { wordings } = statText as any

const TEXT = wordings([parseStatDescriptions([
  'description', '\t1 base_stun_recovery_+%', '\t1', '\t\t1|# "{0}% increased Stun and Block Recovery"', '',
  'description', '\t1 avoid_blind_%', '\t1', '\t\t100 "Cannot be [Blind|Blinded]"', '',
  'description', '\t1 cannot_be_maimed', '\t1', '\t\t# "You cannot be Maimed"', '',
  'description', '\t1 long_power', '\t1', '\t\t# "You cannot be Stunned if you\'ve been Stunned or Blocked\\na Stunning Hit"', ''
].join('\n'))])
const STATS = ['base_stun_recovery_+%', 'avoid_blind_%', 'cannot_be_maimed', 'long_power'].map(Id => ({ Id }))

describe('pantheon reader', () => {
  const gods = pantheons({
    layout: [
      { Id: 'TheBrineKing', IsMajorGod: true, IsDisabled: false, GodName1: 'Soul of the Brine King', Effect1_StatsKeys: [3], Effect1_Values: [1], GodName2: 'Merveil, the Returned', Effect2_StatsKeys: [0], Effect2_Values: [30], GodName3: '', Effect3_StatsKeys: [], GodName4: '' },
      { Id: 'Minor God 1', IsMajorGod: false, IsDisabled: true, GodName1: '' },
      { Id: 'Garukhan', IsMajorGod: false, IsDisabled: false, GodName1: 'Soul of Garukhan', Effect1_StatsKeys: [0], Effect1_Values: [10], GodName2: 'Stalker of the Endless Dunes', Effect2_StatsKeys: [1, 2], Effect2_Values: [100, 1] }
    ],
    souls: [{ PanelLayout: 2, WorldArea: 1 }, { PanelLayout: 0, WorldArea: 0 }],
    areas: [{ Name: 'Underground Sea' }, { Name: 'Dig' }],
    stats: STATS
  }, TEXT)

  it('reads each god with its own soul first, skipping empty slots', () => {
    expect(gods.map((g: any) => [g.id, g.name, g.major])).toEqual([['TheBrineKing', 'The Brine King', true], ['Garukhan', 'Garukhan', false]])
  })
  it("words each soul's power in its stat order, one line per power", () => {
    expect(gods[0].souls[0]).toEqual({ name: 'Soul of the Brine King', lines: ["You cannot be Stunned if you've been Stunned or Blocked a Stunning Hit"] })
    expect(gods[1].souls[1].lines).toEqual(['Cannot be Blinded', 'You cannot be Maimed'])
  })
  it('gives each upgrade soul its map, and the base soul none', () => {
    expect(gods[0].souls[1]).toEqual({ name: 'Merveil, the Returned', lines: ['30% increased Stun and Block Recovery'], map: 'Underground Sea' })
    expect(gods[1].souls[1].map).toBe('Dig')
    expect(gods[1].souls[0].map).toBeUndefined()
  })
})

describe('pantheon-data.json from the game files', () => {
  const data = JSON.parse(readFileSync(join(__dirname, '../../public/data/pantheon-data.json'), 'utf8'))
  it('has a map for every upgrade soul', () => {
    const souls = data.gods.flatMap((g: any) => g.souls.slice(1))
    expect(souls).toHaveLength(20)
    expect(souls.filter((s: any) => !s.map)).toEqual([])
    expect(souls.find((s: any) => s.name === 'Mutewind Leader').map).toBe('Iceberg')
  })
})
