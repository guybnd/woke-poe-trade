// The game-file reader behind public/data/bestiary-data.json.
import { describe, expect, it } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import * as script from '../../scripts/build-bestiary-data.mjs'
import * as parser from '../../../scripts/game-data/stat-descriptions.mjs'
import * as statText from '../../../scripts/game-data/stat-text.mjs'
import * as modText from '../../../scripts/game-data/mod-text.mjs'

const { recipes, denDrops } = script as any
const { parseStatDescriptions } = parser as any
const { wordings } = statText as any
const { modValues } = modText as any

const TEXT = wordings([parseStatDescriptions([
  'description', '\t1 flask_poison_immunity_duration', '\t1', '\t\t# "Grants Immunity to Poison for {0} seconds if used while Poisoned"', ''
].join('\n'))])

const TABLES = {
  recipes: [
    { Category: 0, Description: 'Ring', Notes: '', BestiaryRecipeComponentKeys: [0], GameMode: 1, FlaskMod: null },
    { Category: 1, Description: 'Adds "of the Antitoxin"', Notes: 'Requires Flask to have no existing Suffix', BestiaryRecipeComponentKeys: [2], GameMode: 1, FlaskMod: 0 },
    { Category: 2, Description: 'A stack of [Thread|Threads]', Notes: '', BestiaryRecipeComponentKeys: [0, 1], GameMode: 0, FlaskMod: null },
    { Category: 3, Description: 'Rhoa Talisman', Notes: '', BestiaryRecipeComponentKeys: [0], GameMode: 2, FlaskMod: null },
    { Category: 4, Description: "to Farrul's Den", Notes: '', BestiaryRecipeComponentKeys: [1], GameMode: 1, FlaskMod: null }
  ],
  components: [{ BestiaryCapturableMonstersKey: 0 }, { BestiaryCapturableMonstersKey: 1 }, { BestiaryCapturableMonstersKey: null, BestiaryFamiliesKey: 4 }],
  categories: [{ Text: 'Create a Unique' }, { Text: 'Add a Mod to a Life or Mana Flask' }, { Text: 'Create an Item' }, { Text: 'Create a Talisman' }, { Text: 'Open a Portal' }],
  capturable: [{ MonsterVarietiesKey: 1 }, { MonsterVarietiesKey: 0 }],
  varieties: [{ Name: 'Farric Tiger Alpha' }, { Name: 'Farric Flame Hellion Alpha' }],
  mods: [{ Id: 'FlaskPoisonImmunity1', StatsKey1: 0, Stat1Min: 6, Stat1Max: 8 }],
  stats: [{ Id: 'flask_poison_immunity_duration' }]
}

describe('bestiary reader', () => {
  const list = recipes(TABLES, TEXT, modValues)
  it('reads each recipe with its group, result and named beasts, without game link markup', () => {
    expect(list[0]).toEqual({ g: 'Create a Unique', r: 'Ring', b: ['Farric Flame Hellion Alpha'] })
    expect(list[2]).toEqual({ g: 'Create an Item', r: 'A stack of Threads', b: ['Farric Flame Hellion Alpha', 'Farric Tiger Alpha'] })
  })
  it("counts a slot with no named beast as a red beast slot, and words a flask recipe's mod after its notes", () => {
    expect(list[1]).toEqual({
      g: 'Add a Mod to a Life or Mana Flask',
      r: 'Adds "of the Antitoxin"',
      n: ['Requires Flask to have no existing Suffix', 'Grants Immunity to Poison for (6-8) seconds if used while Poisoned'],
      b: [],
      red: 1
    })
  })
  it('stops on a slot that is neither a named beast nor any red beast', () => {
    const t = { ...TABLES, components: [...TABLES.components, { BestiaryCapturableMonstersKey: null, BestiaryGenusKey: 7 }], recipes: [{ ...TABLES.recipes[0], Id: 'Odd', BestiaryRecipeComponentKeys: [3] }] }
    expect(() => recipes(t, TEXT, modValues)).toThrow(/Odd/)
  })
  it("leaves out Ruthless's own recipes", () => {
    expect(list.map((r: any) => r.r)).not.toContain('Rhoa Talisman')
  })
  it("finds each spirit boss's uniques from the den portals", () => {
    const words = [{ Wordlist: 6, Text: "Farrul's Fur" }, { Wordlist: 6, Text: "Farrul's Bite" }, { Wordlist: 1, Text: "Farrul's" }, { Wordlist: 6, Text: 'Kaom\'s Heart' }]
    expect(denDrops(list, words)).toEqual({ Farrul: ["Farrul's Bite", "Farrul's Fur"] })
  })
})

describe('bestiary-data.json from the game files', () => {
  const data = JSON.parse(readFileSync(join(__dirname, '../../public/data/bestiary-data.json'), 'utf8'))
  it('has the recipes, the 3.29 talisman one and all four dens', () => {
    expect(data.recipes.length).toBeGreaterThanOrEqual(75)
    expect(data.recipes.find((r: any) => r.g === 'Create a Unique' && r.r === 'Talisman').b).toEqual(['Black Mórrigan'])
    expect(Object.keys(data.dens)).toEqual(['Craiceann', 'Farrul', 'Fenumus', 'Saqawal'])
    expect(Object.values(data.dens).every((d: any) => d.length === 4)).toBe(true)
  })
})
