// The game-file reader behind public/data/map-bonuses.json.
import { describe, expect, it } from 'vitest'
import * as script from '../../scripts/build-map-bonuses.mjs'
import * as parser from '../../../scripts/game-data/stat-descriptions.mjs'
import * as statText from '../../../scripts/game-data/stat-text.mjs'
import * as modText from '../../../scripts/game-data/mod-text.mjs'

const { mapBonuses } = script as any
const { parseStatDescriptions } = parser as any
const { wordings } = statText as any
const { modValues } = modText as any

const TEXT = wordings([parseStatDescriptions([
  'description', '\t1 map_packs_are_totems', '\t1', '\t\t# "Area contains many Totems"', '',
  'description', '\t1 map_monsters_life_+%', '\t1', '\t\t# "{0}% more Monster Life"', '',
  'description', '\t1 map_scarab_drop_chance_+%_final_from_uber_mod', '\t1', '\t\t1|# "{0}% more [Thread|Threads] found in Area"', ''
].join('\n'))])
const STATS = ['map_drop_scaling_+%', 'map_item_drop_rarity_+%', 'map_pack_size_+%', 'map_packs_are_totems', 'map_monsters_life_+%',
  'map_scarab_drop_chance_+%_final_from_uber_mod', 'map_currency_drop_chance_+%_final_from_uber_mod']
const TAGS = ['default', 'low_tier_map', 'mid_tier_map', 'top_tier_map', 'uber_tier_map'].map(Id => ({ Id }))
const tag = (id: string) => TAGS.findIndex(t => t.Id === id)
const mod = (Id: string, Name: string, weights: Array<[string, number]>, stats: Array<[string, number, number]>, GenerationType = 1, Domain = 5) => ({
  Id, Name, Domain, GenerationType,
  SpawnWeight_TagsKeys: weights.map(([t]) => tag(t)), SpawnWeight_Values: weights.map(([, v]) => v),
  ...Object.fromEntries(stats.flatMap(([id, min, max], i) => [[`StatsKey${i + 1}`, STATS.indexOf(id)], [`Stat${i + 1}Min`, min], [`Stat${i + 1}Max`, max]]))
})
const MODS = [
  mod('MapTotemsMapWorlds', 'Ceremonial', [['uber_tier_map', 0], ['default', 1000]],
    [['map_drop_scaling_+%', 10, 10], ['map_item_drop_rarity_+%', 6, 6], ['map_pack_size_+%', 4, 4], ['map_packs_are_totems', 1, 1]]),
  mod('MapTotemsMap2Tier', 'Ceremonial', [['default', 0]], [['map_drop_scaling_+%', 12, 12], ['map_packs_are_totems', 1, 1]]),
  mod('MapLifeUber', 'Fecund', [['uber_tier_map', 500], ['default', 0]],
    [['map_drop_scaling_+%', 13, 13], ['map_monsters_life_+%', 90, 100], ['map_scarab_drop_chance_+%_final_from_uber_mod', 35, 35], ['map_currency_drop_chance_+%_final_from_uber_mod', 0, 0]]),
  mod('MapLifeTop', 'Fecund', [['top_tier_map', 200], ['default', 0]], [['map_monsters_life_+%', 90, 100]], 1),
  mod('SomeImplicit', 'Implicit', [['default', 1000]], [['map_packs_are_totems', 1, 1]], 3),
  mod('NotOnTopMaps', 'Lowly', [['uber_tier_map', 0], ['top_tier_map', 0], ['default', 1000]], [['map_monsters_life_+%', 10, 10]]),
  mod('CrucibleMod', 'Crucible', [['default', 1000]], [['map_packs_are_totems', 1, 1]], 1, 33)
]

describe('map bonus reader', () => {
  const { mods, unmatched } = mapBonuses({ mods: MODS, tags: TAGS, stats: STATS.map(Id => ({ Id })) }, TEXT, modValues, (l: string) => l.replace(/\d+/g, '#'))
  it('reads the bonuses off the stats the map does not word, and the tiers off the spawn weights', () => {
    expect(mods[0]).toEqual({ n: 'Ceremonial', g: 1, t: ['low', 'mid', 'top'], lines: ['Area contains many Totems'], refs: ['Area contains many Totems'], d: 10, r: 6, p: 4 })
  })
  it('skips mods no current map rolls, implicits, and other domains', () => {
    expect(mods.map((m: any) => m.n)).toEqual(['Ceremonial', 'Fecund', 'Fecund', 'Lowly'])
  })
  it("takes the first spawn tag a tier's map has", () => {
    expect(mods[3].t).toEqual(['low', 'mid'])
  })
  it('stops on a ranged bonus rather than keep one end', () => {
    const ranged = [mod('Ranged', 'Ranged', [['default', 1000]], [['map_pack_size_+%', 20, 50], ['map_packs_are_totems', 1, 1]])]
    expect(() => mapBonuses({ mods: ranged, tags: TAGS, stats: STATS.map(Id => ({ Id })) }, TEXT, modValues, () => null)).toThrow(/20-50/)
  })
  it("names a T17 mod's more-loot bonus by its wording, skipping a 0", () => {
    expect(mods[1]).toMatchObject({ t: ['t17'], lines: ['(90-100)% more Monster Life'], d: 13, m: { threads: 35 } })
  })
  it('keeps a T1-16 copy of a T17 mod with other bonuses apart', () => {
    expect(mods[2]).toMatchObject({ t: ['top'], d: 0 })
    expect(unmatched).toEqual([])
  })
})
