// PoE 1 lab helmet enchants and a Deepwater belt mod print their rolled number
// ("Spark fires 2 additional Projectiles", "Exerts 1 additional Attack"), but
// stats.ndjson had only the value-1 words ("Spark fires an additional
// Projectile") or the plural ones, so the line went unread: no filter, no
// search. Lines are the game's own text for the current mods (3.30 Mods +
// stat_descriptions); trade ids are the game's stat hashes, checked against
// the live trade stat list (data hunt 2026-12-20). The wordings come from
// refresh-poe1-stats.mjs (one-stat descriptions take every wording); the
// three lines no data line had are kept by hand.
import { describe, it, expect, beforeAll } from 'vitest'
import { loadGameData, parseItem } from '../helpers/game-data'
import { ModifierType } from '@/parser/modifiers'
import { refreshStats, oneNumberHashes } from '../../scripts/refresh-poe1-stats.mjs'
import { statHash } from '../../scripts/poe2-stat-build.mjs'

const helmet = (line: string) => parseItem([
  'Item Class: Helmets', 'Rarity: Normal', 'Hubris Circlet', '--------',
  'Energy Shield: 154', '--------', 'Requirements:', 'Level: 69', 'Int: 154', '--------',
  'Item Level: 84', '--------', `${line} (enchant)`, '--------', ''
].join('\n'))

const belt = (line: string) => parseItem([
  'Item Class: Belts', 'Rarity: Rare', 'Kraken Lock', 'Heavy Belt', '--------',
  'Requirements:', 'Level: 44', '--------', 'Item Level: 84', '--------',
  '{ Implicit Modifier — Attribute }', '+30(25-35) to Strength', '--------',
  '{ Prefix Modifier "Dual" }', line, '--------', ''
].join('\n'))

// [game line, trade id, numbers on the line]
const LINES: Array<[string, string, number[]]> = [
  ['Throw up to 1 additional Trap if dual wielding', 'explicit.stat_2130824945', [1]],
  ['Artillery Ballista fires 2 additional Arrows', 'enchant.stat_3283028259', [2]],
  ["Battlemage's Cry Exerts 1 additional Attack", 'enchant.stat_931713173', [1]],
  ['Burning Arrow has +20% chance to Ignite', 'enchant.stat_2226973351', [20]],
  ['Caustic Arrow has 14% chance to inflict Withered on Hit for 2 seconds base Duration', 'enchant.stat_1993913925', [14, 2]],
  ['Cobra Lash Chains 2 additional times', 'enchant.stat_1471796012', [2]],
  ['Cremation can have up to 1 additional Geyser at a time', 'enchant.stat_3503624267', [1]],
  ['Dash has +1 Cooldown Use', 'enchant.stat_4172171622', [1]],
  ['Desecrate Spawns 2 additional corpses', 'enchant.stat_3655654928', [2]],
  ['Divine Ire Damages 2 additional nearby Enemies when gaining Stages', 'enchant.stat_1477213724', [2]],
  ['Dominating Blow can summon 2 additional Magic Sentinels of Dominance', 'enchant.stat_1095160683', [2]],
  ['Elemental Hit has +20% chance to Freeze, Shock and Ignite', 'enchant.stat_3205997967', [20]],
  ['Enduring Cry grants 1 additional Endurance Charge to you and Allied Players', 'enchant.stat_2977067558', [1]],
  ['Explosive Trap causes 2 additional smaller explosions', 'enchant.stat_3078026860', [2]],
  ['Fireball has +20% chance to Ignite', 'enchant.stat_2098790581', [20]],
  ['Flamethrower Trap has 2 additional Flames', 'enchant.stat_1452255482', [2]],
  ['Frost Shield has +1 Cooldown Use', 'enchant.stat_915160899', [1]],
  ['Frozen Legion has +1 Cooldown Use', 'enchant.stat_2876793597', [1]],
  ['Hexblast has +10% chance to remove a Hex', 'enchant.stat_120598364', [10]],
  ['Holy Flame Totem fires 2 additional Projectiles', 'enchant.stat_775200811', [2]],
  ['Ice Nova has +20% chance to Freeze', 'enchant.stat_3269321994', [20]],
  ['Kinetic Bolt changes direction 1 additional time', 'enchant.stat_1460506005', [1]],
  ['Lightning Arrow hits 1 additional Enemy', 'enchant.stat_1901955093', [1]],
  ['Lightning Strike fires 2 additional Projectiles', 'enchant.stat_1213035889', [2]],
  ['Lightning Strike pierces 2 additional Targets', 'enchant.stat_3134777190', [2]],
  ['Lightning Trap pierces 2 additional Targets', 'enchant.stat_3764410821', [2]],
  ['Molten Strike fires 2 additional Projectiles', 'enchant.stat_995860222', [2]],
  ['Perforate creates +1 Spike', 'enchant.stat_3342959456', [1]],
  ['Power Siphon fires at up to 1 additional target', 'enchant.stat_1177831984', [1]],
  ['Rallying Cry Exerts 1 additional Attack', 'enchant.stat_2080441723', [1]],
  ['Scourge Arrow creates +1 Spore Pod', 'enchant.stat_1044970549', [1]],
  ['Shrapnel Ballista Pierces 4 additional Targets', 'enchant.stat_1494168614', [4]],
  ['Spark fires 2 additional Projectiles', 'enchant.stat_186513618', [2]],
  ['Spectral Shield Throw fires 2 additional Shard Projectiles', 'enchant.stat_3608981617', [2]],
  ['Split Arrow fires 2 additional Projectiles', 'enchant.stat_2278715446', [2]],
  ['Static Strike has +1 maximum Beam Target', 'enchant.stat_2537202749', [1]],
  ['Tempest Shield chains an additional 2 times', 'enchant.stat_3096183736', [2]],
  ['Toxic Rain fires 1 additional Arrow', 'enchant.stat_2140127102', [1]],
  ['Volcanic Fissure fires 2 additional Projectiles', 'enchant.stat_1460853241', [2]],
  ["Wild Strike's Beam Chains an additional 4 times", 'enchant.stat_2447447843', [4]]
]

describe('PoE 1 lab enchants and the Deepwater trap mod read with their rolled number', () => {
  beforeAll(loadGameData)

  it.each(LINES)('%s', (line, tradeId, nums) => {
    // Deepwater's ducat-crafted belt mod is an explicit line.
    const belted = tradeId.startsWith('explicit.')
    const item = belted ? belt(line) : helmet(line)
    const type = belted ? ModifierType.Explicit : ModifierType.Enchant
    expect(item.unknownModifiers.map(u => u.text)).toEqual([])
    const stat = item.statsByType.find(s => s.type === type && s.stat.trade.ids[type]?.includes(tradeId))
    expect(stat, line).toBeDefined()
    // One number: it is the roll. Two (Caustic Arrow's 14% for 2 seconds):
    // the average, which the trade site stores (checked live: 8 finds, 14 doesn't).
    const want = nums.length === 2 ? (nums[0] + nums[1]) / 2 : nums[0] ?? 1
    expect(stat!.sources[0].contributes?.value, line).toBe(want)
  })

  it('reads the 0.5 and 1.5 second Rune Blast enchants as two lines', () => {
    const half = helmet('Rune Blast teleports you to the detonated Rune if you have not detonated Runes in the past 0.5 seconds')
    const one = helmet('Rune Blast teleports you to the detonated Rune if you have not detonated Runes in the past 1.5 seconds')
    expect(half.statsByType[0].stat.trade.ids.enchant).toEqual(['enchant.stat_1296244953'])
    expect(one.statsByType[0].stat.trade.ids.enchant).toEqual(['enchant.stat_242209782'])
  })

  it('reads the Hexblast enchant', () => {
    for (const n of [10, 15]) {
      const item = helmet(`Hexblast has +${n}% chance to remove a Hex`)
      expect(item.statsByType[0].stat.trade.ids.enchant).toEqual(['enchant.stat_120598364'])
      expect(item.statsByType[0].sources[0].contributes?.value).toBe(n)
    }
  })
})

describe('refresh-poe1-stats: wordings of a one-number stat', () => {
  const v = (string: string, value: number) => ({ condition: [{ min: value, max: value }], format: ['#'], string })
  // Real descriptions (3.30 stat_descriptions), cut to what the rule reads.
  const spark = { ids: ['spark_num_of_additional_projectiles'], English: [{ condition: [{ min: 1, max: 1 }], format: ['ignore'], string: 'Spark fires an additional Projectile' }, { condition: [{ min: 2 }], format: ['#'], string: 'Spark fires {0} additional Projectiles' }] }
  const trap = { ids: ['throw_X_additional_traps_if_dual_wielding'], English: [v('Throw up to {0} additional Trap if dual wielding', 1), { condition: [{ min: 2 }], format: ['#'], string: 'Throw up to {0} additional Traps if dual wielding' }] }
  const unholy = { ids: ['unholy_might_on_block_%', 'unholy_might_on_block_ms'], English: [{ condition: [{ min: 1, max: 99 }, {}], format: ['#', '#'], string: '{0}% chance to gain Unholy Might on Block for {1} seconds' }, { condition: [{ min: 100 }, {}], format: ['ignore', '#'], string: 'Gain Unholy Might on Block for {1} seconds' }] }
  const id = (kind: string, e: { ids: string[] }) => `${kind}.stat_${statHash(e.ids)}`
  const oneNumber = oneNumberHashes({ stat_descriptions: [spark, trap, unholy] })

  it('knows which stats print one number', () => {
    expect(oneNumber.has(statHash(spark.ids))).toBe(true)
    expect(oneNumber.has(statHash(trap.ids))).toBe(true)
    expect(oneNumber.has(statHash(unholy.ids))).toBe(false)
  })

  it('adds the plural to an enchant line kept by its value-1 words, and the value-1 words with a number', () => {
    const prev = [
      { ref: 'Spark fires an additional Projectile', better: 0, matchers: [{ string: 'Spark fires an additional Projectile', value: 1 }], trade: { ids: { enchant: [id('enchant', spark)] } } },
      { ref: 'Throw up to # additional Trap if dual wielding', better: 1, matchers: [{ string: 'Throw up to # additional Traps if dual wielding' }], trade: { ids: { explicit: [id('explicit', trap)] } } },
      { ref: '#% chance to gain Unholy Might on Block for # seconds', better: 1, matchers: [{ string: '#% chance to gain Unholy Might on Block for # seconds' }], trade: { ids: { explicit: [id('explicit', unholy)] } } }
    ]
    const fresh = [
      { ref: 'Spark fires an additional Projectile', better: 1, id: spark.ids[0], matchers: [{ string: 'Spark fires # additional Projectiles' }, { string: 'Spark fires an additional Projectile', value: 1 }], trade: { ids: { enchant: [id('enchant', spark)] } } },
      { ref: 'Throw up to # additional Trap if dual wielding', better: 1, id: trap.ids[0], matchers: [{ string: 'Throw up to # additional Traps if dual wielding' }, { string: 'Throw up to # additional Trap if dual wielding', value: 1 }], trade: { ids: { explicit: [id('explicit', trap)] } } },
      { ref: '#% chance to gain Unholy Might on Block for # seconds', better: 1, id: unholy.ids[0], matchers: [{ string: '#% chance to gain Unholy Might on Block for # seconds' }, { string: 'Gain Unholy Might on Block for # seconds', value: 100 }], trade: { ids: { explicit: [id('explicit', unholy)] } } }
    ]
    const { lines, report } = refreshStats(prev, fresh, [], oneNumber)
    expect(report.newWordings).toBe(2)
    expect(lines[0].matchers.map((m: { string: string }) => m.string)).toContain('Spark fires # additional Projectiles')
    // It reads a number now, so the price check compares it (2 vs 3 Projectiles).
    expect(lines[0].better).toBe(1)
    expect(lines[1].matchers).toContainEqual({ string: 'Throw up to # additional Trap if dual wielding', value: 1 })
    // Two stats: the "#" is the duration, the 100 the chance. Left out.
    expect(lines[2].matchers).toHaveLength(1)
  })

  // Grafts left the game in 3.30, and only Valdo maps contain Alva.
  it('leaves out options that need no line, and still names others it can\'t place', () => {
    const { lines, report } = refreshStats([], [], [
      ['implicit.pseudo_graft_skill_gem|2428126196', 'Uses level # Enervating Grasp'],
      ['explicit.stat_3187151138|3', 'Area contains Alva'],
      ['explicit.stat_3187151138|5', 'Area contains Niko'],
      ['explicit.stat_1|2', 'Some new option']
    ])
    expect(lines).toEqual([])
    expect(report.unplacedOptions).toEqual(['explicit.stat_3187151138|5', 'explicit.stat_1|2'])
  })
})
