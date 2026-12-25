import { describe, expect, it } from 'vitest'
// @ts-expect-error a build script, without types
import { basesIn, blocksIn, granted, kindsOf, passivesOf } from '../../scripts/build-poe2-granted-skills.mjs'

const LUA = `return {
[[
The Hallowed Monarch
Lavish Crown
Version: Pre 1.0.0
Version: Current
Implicits: 0
{version:2}{tags:skill}Grants Skill: Level (1-20) Holyflame Link
{version:1}(100-150)% increased Armour and Energy Shield
{version:2}(150-200)% increased Armour and Energy Shield
]],[[
Hinekora's Sight
Pearlescent Amulet
Version: Pre 1.0.0
Version: Current
{version:1}Grants Skill: Level (1-20) Future-Past
{tags:attack}+(300-600) to Accuracy Rating
]],[[
Guiding Palm
Shrine Sceptre
Variant: Fire (Pre 0.2.1 )
Variant: Fire
Variant: Cold
{variant:1,2}Grants Skill: Level (1-20) Purity of Fire
{variant:3}Grants Skill: Level (1-20) Purity of Ice
{variant:1}Allies in your Presence deal (1-2) to (3-4) added Attack Fire Damage
{variant:2}Allies in your Presence deal (15-23) to (28-35) added Attack Fire Damage
{variant:3}Allies in your Presence deal (15-23) to (28-35) added Attack Cold Damage
]]
}`

describe('the skills PoE 2 uniques grant, from Path of Building', () => {
  const found = blocksIn(LUA).map(kindsOf)
  it('has the version that drops now, and each kind its own skill', () => {
    const deals = (what: string) => ({ explicit: [`Allies in your Presence deal (15-23) to (28-35) added Attack ${what} Damage`] })
    expect(granted(found, { 'The Hallowed Monarch': { explicit: [] }, "Hinekora's Sight": {}, 'Guiding Palm': { ...deals('Cold'), variants: [deals('Fire')] } })).toEqual({
      'The Hallowed Monarch': [['Grants Skill: Level (1-20) Holyflame Link']],
      'Guiding Palm': [['Grants Skill: Level (1-20) Purity of Ice'], ['Grants Skill: Level (1-20) Purity of Fire']]
    })
  })
  it('names the passive and ascendancy of a skill, a choice by the passive it belongs to', () => {
    const classes = [{ ascendancies: [{ id: 'Shadow1', name: 'Assassin' }, { id: 'Ranger2', name: null }] }]
    const nodes = [{ name: 'Elusive Shade', asc: 'Shadow1', choiceOf: 1, skill: 'Into The Shadows' }, { name: 'Into the Shadows', asc: 'Shadow1', skill: 'Into The Shadows' }, { name: 'A', asc: 'Ranger2', skill: 'B' }, { name: 'C' }]
    expect(passivesOf({ classes, nodes })).toEqual({ 'Into The Shadows': ['Into the Shadows', 'Assassin'], B: ['A'] })
  })
  it('leaves out a unique the app has no data of', () => { expect(granted(found, {})).toEqual({}) })
  it('reads the bases, without the other lines they have', () => {
    const lua = 'itemBases["a"] = {\n\tname = "Akoyan Spear",\n\timplicit = "Grants Skill: Spear Throw\\n25% increased Melee Damage",\n}\nitemBases["b"] = {\n\tname = "Bone Ring",\n\timplicit = "+5 to all Attributes",\n}\n'
    expect([...basesIn(lua)]).toEqual([['Akoyan Spear', ['Grants Skill: Spear Throw']]])
  })
})
