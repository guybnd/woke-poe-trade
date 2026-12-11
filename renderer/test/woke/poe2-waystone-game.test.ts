// scripts/game-data/poe2-waystone.mjs: PoE 2's waystone and tablet mods from
// the game's own tables, in the shape of public/data/poe2/waystone-mods.json.
// A real run on 0.5.5.10 matched 48 of poe2db's 52 waystone families and 72 of
// its 82 tablet mods; the rest are the game's singular wordings ("Rare
// Monsters have 1 additional Modifier", as GGG's trade site words it too),
// whose ratings Map mods moves (RENAMED_KEYS).
import { describe, expect, it } from 'vitest'
import * as waystoneModule from '../../../scripts/game-data/poe2-waystone.mjs'
import { RENAMED_KEYS, moveRenamedRatings } from '@/web/woke/map-mods/poe2/waystone-rules'
import type { ModRating } from '@/web/woke/map-mods/rules'
import { poe2State } from '@/web/woke/map-mods/poe2/state'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'

const { poe2WaystoneMods, template } = waystoneModule as any

const rows = (list: Array<Record<string, unknown>>) => list.map((r, i) => ({ _index: i, ...r }))
const noFile = () => Object.assign(new Error('no file'), { name: 'NoFileInfoError' })
const desc = (...lines: string[]) => ['description', ...lines, ''].join('\n')

const STATS = [
  'map_monsters_%_all_damage_to_gain_as_fire', 'map_map_item_drop_chance_+%_final_from_map', 'map_monster_potency_+%_final_from_map',
  'map_monsters_critical_strike_multiplier_+', 'map_num_extra_abysses', 'map_number_of_magic_packs_+%', 'map_additional_shrines',
  'map_rare_monster_num_additional_modifiers', 'map_overrun', 'map_pack_size_+%_final_from_map'
]
const TAGS = ['default', 'map_key_low', 'map_key_medium', 'map', 'tower_augment_breach']
const stat = (id: string) => STATS.indexOf(id)
const tag = (id: string) => TAGS.indexOf(id)
// A Mods row: stats as [id, min, max], spawn as [tag, weight].
function mod (Id: string, Domain: number, GenerationType: number, Name: string, st: Array<[string, number, number]>, spawn: Array<[string, number]>) {
  const row: Record<string, unknown> = { Id, Domain, GenerationType, Name, SpawnWeight_Tags: spawn.map(s => tag(s[0])), SpawnWeight_Values: spawn.map(s => s[1]) }
  for (let k = 1; k <= 8; k++) { row[`Stat${k}`] = st[k - 1] ? stat(st[k - 1][0]) : null; row[`Stat${k}Value`] = st[k - 1] ? [st[k - 1][1], st[k - 1][2]] : [0, 0] }
  return row
}
const TABLES: Record<string, unknown[]> = {
  Stats: rows(STATS.map(Id => ({ Id }))),
  Tags: rows(TAGS.map(Id => ({ Id }))),
  Mods: rows([
    // Two tiers of one waystone family, with their rewards.
    mod('MapMonsterDamageAsFire2', 6, 1, 'Infernal', [['map_monsters_%_all_damage_to_gain_as_fire', 10, 14], ['map_map_item_drop_chance_+%_final_from_map', 15, 15], ['map_monster_potency_+%_final_from_map', 16, 16]], [['map_key_medium', 1], ['default', 0]]),
    mod('MapMonsterDamageAsFire1', 6, 1, 'Infernal', [['map_monsters_%_all_damage_to_gain_as_fire', 5, 9], ['map_map_item_drop_chance_+%_final_from_map', 15, 15], ['map_monster_potency_+%_final_from_map', 16, 16]], [['map_key_low', 1], ['default', 0]]),
    // An older copy's wording kept (COPY_WORDING).
    mod('MapMonsterCrit1', 6, 2, 'of Destruction', [['map_monsters_critical_strike_multiplier_+', 26, 30]], [['map_key_low', 1]]),
    // No spawn weight, but a Map mod that sits on waystones.
    mod('MapRareMonstersAdditionalModifier1', 6, 2, '', [['map_rare_monster_num_additional_modifiers', 1, 1]], [['default', 0]]),
    // Not waystone mods: a unique map's, and an area mod that isn't a Map one.
    mod('MapUniqueThing', 6, 3, '', [['map_num_extra_abysses', 1, 1]], [['default', 1]]),
    mod('HideoutAbyss', 6, 1, '', [['map_num_extra_abysses', 1, 1]], []),
    // Desecrated: its magic pack stat is its Magic and Rare reward; lines kept
    // in the old file's order.
    mod('MapAbyssalOverrun', 28, 1, 'Abyssal', [['map_num_extra_abysses', 14, 18], ['map_overrun', 1, 1], ['map_number_of_magic_packs_+%', 40, 40], ['map_pack_size_+%_final_from_map', 10, 10]], [['map', 1]]),
    // Tablets: every type, and one type only.
    mod('TabletShrine', 34, 2, 'of the Devoted', [['map_additional_shrines', 1, 1]], [['default', 1]]),
    mod('TabletBreachShrine', 34, 2, 'of Worship', [['map_additional_shrines', 1, 2]], [['tower_augment_breach', 1], ['default', 0]]),
    // The mod the build finds the tablet domain by (an implicit: not read as a tablet mod).
    mod('TowerAddIrradiatedToMapsImplicit', 34, 3, '', [], [])
  ])
}
const FILES: Record<string, string> = {
  'data/statdescriptions/stat_descriptions.csd': [
    desc('\t1 map_monsters_critical_strike_multiplier_+', '\t1', '\t\t# "Monsters have {0:+d}% [CriticalDamageBonus|Critical Damage Bonus]"'),
    desc('\t1 map_num_extra_abysses', '\t1', '\t\t# "Area contains {0} additional [ContainsAbyss|Abysses]"')
  ].join(''),
  'data/statdescriptions/map_stat_descriptions.csd': 'include "Data/StatDescriptions/stat_descriptions.csd"\n' + [
    desc('\t1 map_monsters_%_all_damage_to_gain_as_fire', '\t1', '\t\t# "Monsters deal {0}% of Damage as Extra [Fire]"'),
    desc('\t1 map_rare_monster_num_additional_modifiers', '\t2', '\t\t1 "Rare Monsters have {0} additional Modifier"', '\t\t# "Rare Monsters have {0} additional Modifiers"'),
    desc('\t1 map_overrun', '\t1', '\t\t# "Area is overrun by the Abyssal"')
  ].join(''),
  'data/statdescriptions/tablet_stat_descriptions.csd': desc('\t1 map_additional_shrines', '\t2', '\t\t1 "Map contains an additional Shrine"', '\t\t# "Map contains {0} additional Shrines"')
}
const fakeGame = () => ({
  game: 'poe2',
  table: async (name: string) => TABLES[name],
  text: async (p: string) => { if (p in FILES) return FILES[p]; throw noFile() }
})
const OLD = { waystone: [{ lines: ['Area is overrun by the Abyssal', 'Area contains # additional Abysses'], source: 'desecrated' }], tablet: [] }

describe('poe2WaystoneMods', async () => {
  const { waystone, tablet } = await poe2WaystoneMods(fakeGame(), OLD)
  const find = (first: string) => waystone.find((f: any) => f.lines[0] === first)

  it('groups a waystone mod\'s tiers, weakest first, with its rewards apart from its lines', () => {
    expect(find('Monsters deal #% of Damage as Extra Fire')).toEqual({
      lines: ['Monsters deal #% of Damage as Extra Fire'], kind: 'P', source: 'waystone', rewards: { effect: 16, waystones: 15 }, tiers: [[[5, 9]], [[10, 14]]]
    })
  })

  it('keeps the wording a copied waystone shows, and the Map mods the game gives no weight', () => {
    expect(find('#% to Monster Critical Damage Bonus')).toMatchObject({ kind: 'S', tiers: [[[26, 30]]] })
    expect(find('Rare Monsters have # additional Modifier')).toMatchObject({ kind: 'S', rewards: {}, tiers: [[[1, 1]]] })
  })

  it('leaves out unique map and non-Map area mods', () => {
    expect(waystone.filter((f: any) => f.source === 'waystone').map((f: any) => f.lines[0]).sort()).toEqual([
      '#% to Monster Critical Damage Bonus', 'Monsters deal #% of Damage as Extra Fire', 'Rare Monsters have # additional Modifier'
    ])
  })

  it('reads a desecrated mod\'s pack stat as its reward, and keeps the old file\'s line order', () => {
    expect(find('Area is overrun by the Abyssal')).toEqual({
      lines: ['Area is overrun by the Abyssal', 'Area contains # additional Abysses'], kind: 'P', source: 'desecrated', rewards: { pack: 10, magicRare: 40 }, tiers: [[[14, 18]]]
    })
  })

  it('reads tablet mods: every tablet, or its own type', () => {
    expect(tablet).toEqual([
      { lines: ['Map contains an additional Shrine'], kind: 'S', name: 'of the Devoted', rolls: [], tablets: null },
      { lines: ['Map contains # additional Shrines'], kind: 'S', name: 'of Worship', rolls: [[1, 2]], tablets: ['Breach'] }
    ])
  })

  it('refuses PoE 1', async () => {
    await expect(poe2WaystoneMods({ game: 'poe1', table: async () => [] })).rejects.toThrow(/PoE 2 only/)
  })
})

describe('template', () => {
  it('turns numbers and ranges into # with their rolls', () => {
    expect(template('Monsters have +(26-30)% to stuff 5 times')).toEqual({ text: 'Monsters have #% to stuff # times', rolls: [[26, 30], [5, 5]] })
  })
})

describe('renamed ratings', () => {
  const data = JSON.parse(readFileSync(join(__dirname, '../../public/data/poe2/waystone-mods.json'), 'utf8'))

  it('moves a rating to the new line, keeping an old line that is still there', () => {
    const r: Record<string, ModRating> = { 'Rare Monsters have # additional Modifiers': 'deadly', 'Map contains # additional Shrines': 'good' }
    moveRenamedRatings(r, RENAMED_KEYS.waystone)
    moveRenamedRatings(r, RENAMED_KEYS.tablet)
    expect(r).toEqual({ 'Rare Monsters have # additional Modifier': 'deadly', 'Map contains # additional Shrines': 'good', 'Map contains an additional Shrine': 'good' })
  })

  it('never overwrites a rating already saved under the new line', () => {
    const r: Record<string, ModRating> = { 'Monsters inflict # Grasping Vines on Hit': 'deadly', 'Monsters inflict # Grasping Vine on Hit': 'good' }
    moveRenamedRatings(r, RENAMED_KEYS.waystone)
    expect(r).toEqual({ 'Monsters inflict # Grasping Vine on Hit': 'good' })
  })

  it('a saved config is moved when Map mods reads it', () => {
    const owner = { poe2: { waystone: { ratings: { 'Area contains # additional Incubator Queens': 'warn' } } } } as any
    expect(poe2State(owner).waystone.ratings).toEqual({ 'Area contains an additional Incubator Queen': 'warn' })
  })

  it('moves once: a rating cleared on the new line stays cleared', () => {
    const owner = { poe2: { tablet: { ratings: { 'Map contains # additional Shrines': 'deadly' } } } } as any
    expect(poe2State(owner).tablet.ratings['Map contains an additional Shrine']).toBe('deadly')
    delete owner.poe2.tablet.ratings['Map contains an additional Shrine']
    expect(poe2State(owner).tablet.ratings).toEqual({ 'Map contains # additional Shrines': 'deadly' })
  })

  it('a new config has nothing to move', () => {
    const owner = {} as any
    poe2State(owner)
    owner.poe2.tablet.ratings['Map contains # additional Shrines'] = 'good'
    expect(poe2State(owner).tablet.ratings).toEqual({ 'Map contains # additional Shrines': 'good' })
  })

  it('every new line is a first line in the data', () => {
    for (const kind of ['waystone', 'tablet'] as const) {
      const firsts = new Set(data[kind].map((f: { lines: string[] }) => f.lines[0]))
      for (const [was, now] of Object.entries(RENAMED_KEYS[kind])) {
        for (const l of now) expect(firsts.has(l), `${kind}: ${l}`).toBe(true)
        if (!now.includes(was)) expect(firsts.has(was), `${kind}: ${was} is still in the data`).toBe(false)
      }
    }
  })
})
