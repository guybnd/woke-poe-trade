// scripts/build-craft-data.mjs: the crafting bench and Harvest crafts from the
// game's own tables. Fixture tables stand in for the game here.
import { describe, expect, it } from 'vitest'
import * as script from '../../scripts/build-craft-data.mjs'
import * as tiers from '../../scripts/build-mod-tiers.mjs'

// Plain JS build scripts: their inferred types are too narrow for fixtures.
const { buildCraftData, pack, familyOf, plainMarkup } = script as any
const { sources } = tiers as any

const en = (string: string, format: string[]) => ({ string, format, index_handlers: format.map(() => []), condition: format.map(() => ({})) })
const src = sources({
  stat_translations: [{ ids: ['base_maximum_life'], English: [en('{0} to maximum Life', ['+#'])] }],
  gems: {},
  mods: { HelenaMasterIncreasedLife1: { generation_type: 'prefix', stats: [{ id: 'base_maximum_life', min: 15, max: 25 }] } },
  base_items: {},
  item_classes: {}
})

// A stand-in for openGame('poe1'): the tables the build reads.
const TABLES: Record<string, any[]> = {
  CraftingBenchOptions: [
    { AddMod: 0, AddEnchantment: null, Name: '', IsDisabled: false, RecipeIds: [], Cost_BaseItemTypes: [0], Cost_Values: [1], CraftingItemClassCategories: [0] },
    // The same craft listed again for another item list: one row, both lists.
    { AddMod: 0, AddEnchantment: null, Name: '', IsDisabled: false, RecipeIds: [], Cost_BaseItemTypes: [0], Cost_Values: [1], CraftingItemClassCategories: [1] },
    { AddMod: null, AddEnchantment: null, Name: 'Six Linked Sockets', IsDisabled: false, RecipeIds: [77], Cost_BaseItemTypes: [1], Cost_Values: [1500], CraftingItemClassCategories: [0] },
    // Switched off in the game: left out.
    { AddMod: null, AddEnchantment: null, Name: 'Area contains 4 additional Shrines', IsDisabled: true, RecipeIds: [], Cost_BaseItemTypes: [1], Cost_Values: [4], CraftingItemClassCategories: [0] }
  ],
  Mods: [{ Id: 'HelenaMasterIncreasedLife1' }],
  BaseItemTypes: [{ Name: 'Orb of Alteration' }, { Name: 'Orb of Fusing' }],
  CraftingItemClassCategories: [{ Text: 'Body Armour' }, { Text: 'Helmet' }],
  RecipeUnlockDisplay: [{ RecipeId: 77, Description: 'Socket Links - Rank 5', UnlockDescription: '', UnlockArea: 0 }],
  WorldAreas: [{ Name: 'The Grand Arena' }],
  HarvestCraftOptions: [{ Text: '<white>{Reforge} a Rare item with random modifiers, including a <craftingfire>{Fire} modifier', LifeforceTypes: [1, 5], LifeforceCosts: [50, 1] }]
}
const game = { table: async (name: string) => TABLES[name] }

describe('buildCraftData', () => {
  it('builds bench rows with the game\'s wording, cost, item lists and unlock', async () => {
    const built = await buildCraftData(game, src)
    expect(built.bench).toEqual([
      { f: '# to maximum Life', t: '+(15–25) to maximum Life', c: [[1, 'Orb of Alteration']], i: ['Body Armour', 'Helmet'], u: 'Default', s: 'p' },
      { f: 'Socket Links', t: 'Six Linked Sockets', c: [[1500, 'Orb of Fusing']], i: ['Body Armour'], u: 'The Grand Arena' }
    ])
    expect(built.harvest).toEqual([{ t: 'Reforge a Rare item with random modifiers, including a Fire modifier', c: [[50, 'Wild Crystallised Lifeforce'], [1, 'Crystallised Rancour']] }])
  })

  it('packs names once, rows under their family', async () => {
    const data = pack(await buildCraftData(game, src))
    expect(data.cur).toEqual(['Orb of Alteration', 'Orb of Fusing', 'Wild Crystallised Lifeforce', 'Crystallised Rancour'])
    expect(data.bench[0]).toEqual({ f: '# to maximum Life', s: 'p', r: [['+(15–25) to maximum Life', [[1, 0]], [0, 1], 'Default']] })
  })
})

describe('helpers', () => {
  it('turns a mod\'s values into # for its family, keeping the wording\'s own numbers', () => {
    const s = sources({
      stat_translations: [
        { ids: ['base_movement_velocity_+%'], English: [en('{0}% increased Movement Speed', ['#'])] },
        { ids: ['onslaught_on_kill_%'], English: [en('{0}% chance to gain Onslaught for 4 seconds on Kill', ['#'])] }
      ],
      gems: {}, mods: {}, base_items: {}, item_classes: {}
    })
    const mod = { stats: [{ id: 'base_movement_velocity_+%', min: 8, max: 10 }, { id: 'onslaught_on_kill_%', min: 10, max: 10 }] }
    // The app's stat strings say "for 4 seconds": the mod tip matches on this.
    expect(familyOf(s, mod)).toBe('#% increased Movement Speed / #% chance to gain Onslaught for 4 seconds on Kill')
    expect(familyOf(src, src.mods.HelenaMasterIncreasedLife1)).toBe('# to maximum Life')
  })

  it('drops the game\'s markup from Harvest texts', () => {
    expect(plainMarkup('<white>{Reforge} a Rare item, including a <craftingfire>{Fire} modifier')).toBe('Reforge a Rare item, including a Fire modifier')
  })
})
