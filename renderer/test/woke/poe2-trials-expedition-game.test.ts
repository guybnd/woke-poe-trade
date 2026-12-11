// scripts/game-data/poe2-trials.mjs and poe2-expedition.mjs: PoE 2's trial
// modifiers and afflictions, and Expedition remnant and island mods, from the
// game's own tables. A real run on 0.5.5.10 matched poe2db's file row for row
// for trials (122 modifiers, 51 afflictions), 59 of 60 remnant mods and 21 of
// 24 island mods; the rest are the game's own wordings ("a random Curse",
// "Verisium Remnants in Area are Lucky"), and the one renamed remnant mod's
// rating moves (RENAMED_REMNANT_KEYS).
import { describe, expect, it } from 'vitest'
import * as trialsModule from '../../../scripts/game-data/poe2-trials.mjs'
import * as expeditionModule from '../../../scripts/game-data/poe2-expedition.mjs'
import { RENAMED_REMNANT_KEYS, remnantKey } from '@/web/woke/map-mods/poe2/expedition'
import { poe2State } from '@/web/woke/map-mods/poe2/state'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'

const { poe2Trials, trialText } = trialsModule as any
const { poe2Expedition } = expeditionModule as any

const rows = (list: Array<Record<string, unknown>>) => list.map((r, i) => ({ _index: i, ...r }))
const noFile = () => Object.assign(new Error('no file'), { name: 'NoFileInfoError' })
const desc = (...lines: string[]) => ['description', ...lines, ''].join('\n')

describe('poe2Trials', async () => {
  const game = {
    game: 'poe2',
    table: async (name: string) => ({
      UltimatumModifiers: rows([
        { Name: 'Reduced Recovery I', Tier: 1, Description: '20% reduced Life, Mana, and Energy Shield Recovery Rate' },
        { Name: 'Reduced Recovery II', Tier: 2, Description: '35% reduced Life, Mana, and Energy Shield Recovery Rate' },
        { Name: '', Tier: 1, Description: 'never offered' }
      ]),
      SanctumPersistentEffects: rows([
        { Name: 'Honed Claws', EffectCategory: 1, CurseDesc: 'Monsters deal 30% more [Damage]' },
        { Name: 'Death Toll', EffectCategory: 3, CurseDesc: 'Take {0} [Physical] Damage after completing the next Room' },
        { Name: 'Death Toll', EffectCategory: 3, CurseDesc: 'Take {0} [Physical] Damage after completing the next Room' },
        { Name: 'Ghastly Scythe', EffectCategory: 3, CurseDesc: 'Losing Honour ends the Trial\r\n(removed after 1 room)' },
        { Name: 'Ghastly Scythe', EffectCategory: 3, CurseDesc: 'Losing Honour ends the Trial\r\n(removed after 2 rooms)' },
        { Name: '[UNUSED]', EffectCategory: 1, CurseDesc: 'left in the files' },
        { Name: 'Glowing Orb', EffectCategory: 2, CurseDesc: 'a boon, not an affliction' },
        { Name: 'Pact of Pain', EffectCategory: 5, CurseDesc: 'a pact, not an affliction' }
      ])
    } as Record<string, unknown[]>)[name]
  }
  const { chaos, afflictions } = await poe2Trials(game)

  it('reads each Trial of Chaos modifier tier with its family', () => {
    expect(chaos).toEqual([
      { name: 'Reduced Recovery I', family: 'Reduced Recovery', tier: 1, text: '20% reduced Life, Mana, and Energy Shield Recovery Rate' },
      { name: 'Reduced Recovery II', family: 'Reduced Recovery', tier: 2, text: '35% reduced Life, Mana, and Energy Shield Recovery Rate' }
    ])
  })

  it('reads Minor and Major afflictions, each worded variant once, no boons, pacts or unused rows', () => {
    expect(afflictions).toEqual([
      { name: 'Honed Claws', major: false, text: 'Monsters deal 30% more Damage' },
      { name: 'Death Toll', major: true, text: 'Take # Physical Damage after completing the next Room' },
      { name: 'Ghastly Scythe', major: true, text: 'Losing Honour ends the Trial\n(removed after 1 room)' },
      { name: 'Ghastly Scythe', major: true, text: 'Losing Honour ends the Trial\n(removed after 2 rooms)' }
    ])
  })

  it('words text as the trial shows it', () => {
    expect(trialText('Take {0}  [Fire|Fire] Damage ')).toBe('Take # Fire Damage')
  })

  it('refuses PoE 1', async () => {
    await expect(poe2Trials({ game: 'poe1', table: async () => [] })).rejects.toThrow(/PoE 2 only/)
  })
})

describe('poe2Expedition', async () => {
  const STATS = ['expedition_relic_pack_size_+%', 'expedition_relic_elites_curse_on_hit', 'map_expedition_explosives_+%', 'map_expedition_boss', 'map_expedition_relics_lucky', 'map_expedition_chest_markers']
  const stat = (id: string) => STATS.indexOf(id)
  function mod (Id: string, Domain: number, GenerationType: number, Level: number, st: Array<[string, number, number]>, weights: number[]) {
    const row: Record<string, unknown> = { Id, Domain, GenerationType, Level, SpawnWeight_Values: weights }
    for (let k = 1; k <= 8; k++) { row[`Stat${k}`] = st[k - 1] ? stat(st[k - 1][0]) : null; row[`Stat${k}Value`] = st[k - 1] ? [st[k - 1][1], st[k - 1][2]] : [0, 0] }
    return row
  }
  const TABLES: Record<string, unknown[]> = {
    Stats: rows(STATS.map(Id => ({ Id }))),
    Mods: rows([
      // The mod the build finds the remnant domain by (an implicit: not read as a remnant mod).
      mod('ExpeditionRelicDownsideAvoidDamage', 29, 3, 1, [], []),
      mod('ExpeditionRelicUpsidePackSize', 29, 2, 1, [['expedition_relic_pack_size_+%', 20, 20]], [1]),
      mod('ExpeditionRelicUpsidePackSizeAgain', 29, 2, 1, [['expedition_relic_pack_size_+%', 20, 20]], [1]),
      mod('ExpeditionRelicDownsideElitesRandomCurseOnHit', 29, 1, 1, [['expedition_relic_elites_curse_on_hit', 1, 1]], [1]),
      mod('ExpeditionLogbookMapExpeditionExplosives', 6, 23, 1, [['map_expedition_explosives_+%', 25, 50]], [0, 1]),
      mod('ExpeditionLogbookMapExpeditionSagaContainsBoss3', 6, 23, 75, [['map_expedition_boss', 3, 3]], [0, 0]),
      mod('ExpeditionLogbookMapExpeditionRemnantGenerationIsLuckyAldursSaga', 6, 23, 1, [['map_expedition_relics_lucky', 1, 1]], [1]),
      // A biome's fixed chest markers: no weight, never on a Logbook roll.
      mod('MapExpeditionCommonChestCount', 6, 23, 1, [['map_expedition_chest_markers', 12, 36]], [0]),
      // Another area mod: not an island mod.
      mod('MapExpeditionExplosivesOnMap', 6, 1, 1, [['map_expedition_explosives_+%', 25, 50]], [1])
    ])
  }
  const FILES: Record<string, string> = {
    'data/statdescriptions/expedition_relic_stat_descriptions.csd': [
      desc('\t1 expedition_relic_pack_size_+%', '\t1', '\t\t# "<enchanted>{{{0}%}} increased Pack size"'),
      desc('\t1 expedition_relic_elites_curse_on_hit', '\t2', '\t\t1 "Runic Monsters apply a random Curse on Hit"', '\t\t# "Runic Monsters apply {0} random Curses on Hit"')
    ].join(''),
    'data/statdescriptions/map_stat_descriptions.csd': [
      desc('\t1 map_expedition_explosives_+%', '\t1', '\t\t# "{0}% increased number of Expedition Explosives"'),
      desc('\t1 map_expedition_boss', '\t1', '\t\t3 "Area contains Uhtred, Covetous Traitor"'),
      desc('\t1 map_expedition_relics_lucky', '\t1', '\t\t# "Verisium Remnants in Area are [Lucky]"'),
      desc('\t1 map_expedition_chest_markers', '\t1', '\t\t# "Area contains {0} additional Common Chest Markers"')
    ].join('')
  }
  const game = {
    game: 'poe2',
    table: async (name: string) => TABLES[name],
    text: async (p: string) => { if (p in FILES) return FILES[p]; throw noFile() }
  }
  const { remnant, island } = await poe2Expedition(game)

  it('reads remnant mods: suffix upside, prefix downside, the same lines once, emphasis off', () => {
    expect(remnant).toEqual([
      { lines: ['20% increased Pack size'], kind: 'S', id: 'ExpeditionRelicUpsidePackSize' },
      { lines: ['Runic Monsters apply a random Curse on Hit'], kind: 'P', id: 'ExpeditionRelicDownsideElitesRandomCurseOnHit' }
    ])
  })

  it('reads the island mods a Logbook rolls, and the Saga bosses with their level', () => {
    expect(island).toEqual([
      { lines: ['(25-50)% increased number of Expedition Explosives'] },
      { lines: ['Area contains Uhtred, Covetous Traitor'], boss: 'Uhtred', level: 75 },
      { lines: ['Verisium Remnants in Area are Lucky'] }
    ])
  })

  it('refuses PoE 1', async () => {
    await expect(poe2Expedition({ game: 'poe1', table: async () => [] })).rejects.toThrow(/PoE 2 only/)
  })
})

describe('renamed remnant ratings', () => {
  const data = JSON.parse(readFileSync(join(__dirname, '../../public/data/poe2/expedition-mods.json'), 'utf8'))

  it('moves a rating once, so clearing the new line sticks', () => {
    const owner = { poe2: { expedition: { ratings: { 'Runic Monsters apply 1 random Curse on Hit': 'deadly' } } } } as any
    expect(poe2State(owner).expedition.ratings).toEqual({ 'Runic Monsters apply a random Curse on Hit': 'deadly' })
    owner.poe2.expedition.ratings = { 'Runic Monsters apply 1 random Curse on Hit': 'good' }
    expect(poe2State(owner).expedition.ratings).toEqual({ 'Runic Monsters apply 1 random Curse on Hit': 'good' })
  })

  it('every new line is a remnant mod in the data, every old one gone', () => {
    const keys = new Set(data.remnant.map(remnantKey))
    for (const [was, now] of Object.entries(RENAMED_REMNANT_KEYS)) {
      for (const k of now) expect(keys.has(k), k).toBe(true)
      expect(keys.has(was), was).toBe(false)
    }
  })
})
