// Guy's tooltip colour picks (2026-12-19, WOKEPOET-1076): coloured words and
// rolls (element-words.ts), buff keywords (keywords.ts BUFFS) and gear-group
// tags (gear-groups.ts), checked with real text from each game.
import { describe, expect, it } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'
import { elementParts } from '@/web/woke/ui/element-words'
import { BUFFS } from '@/web/woke/ui/tooltip/keywords'
import { GEAR_ART, poe2SlotLine, poe2SlotLines } from '@/web/woke/ui/tooltip/gear-groups'
import { essenceSections } from '@/web/woke/ui/tooltip/essence-tip'

const DATA = path.join(__dirname, '../../public/data')
const json = (f: string) => JSON.parse(fs.readFileSync(path.join(DATA, f), 'utf8'))
const names = (f: string) => new Set(fs.readFileSync(path.join(DATA, f), 'utf8').split(/\r?\n/).filter(Boolean).map(l => JSON.parse(l).refName))
const coloured = (text: string) => elementParts(text).filter(p => p.ele).map(p => `${p.text}=${p.ele}`)

describe('coloured words', () => {
  it('PoE 1 Dawnbreaker: damage types and Ignite in their colour', () => {
    expect(coloured('15% of Cold Damage taken as Fire Damage')).toEqual(['Cold=cold', 'Fire=fire'])
    expect(coloured('14% of Physical Damage taken as Fire Damage')).toEqual(['Physical=physical', 'Fire=fire'])
    expect(coloured('Unaffected by Ignite')).toEqual(['Ignite=fire'])
  })

  it('PoE 2 Vile Robe: Life and Energy Shield, the roll bright and its range apart', () => {
    expect(elementParts('+130(120-149) to maximum Life')).toEqual([
      { text: '+' }, { text: '130', roll: true }, { text: '(120-149)', range: true }, { text: ' to maximum ' }, { text: 'Life', ele: 'life' }
    ])
    expect(coloured('68(65-78)% increased Energy Shield')).toEqual(['Energy Shield=es'])
  })

  it('ailments take their element; poison and bleeding their own', () => {
    expect(coloured('Shocked Ground, Frozen, Chilled, Poisoned, Bleeding')).toEqual(['Shocked=lightning', 'Frozen=cold', 'Chilled=cold', 'Poisoned=poison', 'Bleeding=bleed'])
  })

  it('leaves lower case words, longer words and a range with no roll alone', () => {
    expect(coloured('Monsters fire 2 additional Projectiles')).toEqual([])
    expect(coloured('Firestorm, Lifeforce')).toEqual([])
    expect(elementParts('Gain (15-20)% of Damage').some(p => p.roll || p.range)).toBe(false)
  })
})

describe('buff keywords', () => {
  it('names keywords the games really have', () => {
    const ids = new Set([...Object.keys(json('tips/keywords.json').k), ...Object.keys(json('poe2/keywords.json').k)])
    expect([...BUFFS].filter(id => !ids.has(id))).toEqual([])
  })
})

describe('gear-group tags', () => {
  it('every tag art is a real base of its game', () => {
    const p1 = names('en/items.ndjson')
    const p2 = names('poe2/en/items.ndjson')
    expect(Object.values(GEAR_ART.poe1).filter(n => !p1.has(n))).toEqual([])
    expect(Object.values(GEAR_ART.poe2).filter(n => !p2.has(n))).toEqual([])
  })

  // The Perfect Essence of Flames tooltip: poe2/essence-groups.test.ts.
  it('PoE 2 rune lines and plural groups', () => {
    expect(poe2SlotLine('Daggers: 40% increased Freeze Buildup', 'mod')[0].tags).toEqual([['Daggers', 'Arcane Dirk']])
    expect(poe2SlotLine('Belt, Boots, Gloves or Helmet: +20 to maximum Life', 'mod')[0].tags?.map(t => t[0])).toEqual(['Belt', 'Boots', 'Gloves', 'Helmet'])
    expect(poe2SlotLine('+90 to maximum Life', 'mod')).toEqual([{ text: '+90 to maximum Life', tone: 'mod' }])
    // A group word at the end of the effect before the next group stays in the effect.
    const lines = poe2SlotLines('Lead Gloves: 30% increased Armour Boots: 10% increased Movement Speed', 'text')
    expect(lines.map(l => l.map(p => p.text).join(''))).toEqual(['Lead', 'Gloves: 30% increased Armour', 'Boots: 10% increased Movement Speed'])
  })

  it('PoE 1 essence: its slot words as tags with art', () => {
    const lines = essenceSections(json('tips/essences.json')['Deafening Essence of Greed']).flat()
    const body = lines.find(l => l[0].text === 'Body Armour: ')!
    expect(body[0].tags).toEqual([['Body Armour', 'Plate Vest']])
    expect(lines.find(l => l[0].text === 'Weapons: ')![0].tags).toEqual([['Weapons', 'Rusted Sword']])
  })
})

describe('review fixes', () => {
  it('PoE 2 Mystic Alloy: "Caster Weapon" is one group, not Weapon after "Caster"', () => {
    const lines = poe2SlotLines('Boots: +(10-15) to Spirit Quiver: (25-35)% chance to Chain an additional time Caster Weapon: +1 to maximum number of Elemental Infusions', 'text')
    expect(lines.map(l => l[0].text)).toEqual(['Boots: ', 'Quiver: ', 'Caster Weapon: '])
    expect(lines[1][1].text).toBe('(25-35)% chance to Chain an additional time')
  })
  it('rune groups the game words by hand count get tags', () => {
    expect(poe2SlotLine('One Hand Maces: 10% increased Stun Buildup', 'mod')[0].tags).toEqual([['One Hand Maces', 'Wooden Club']])
    expect(poe2SlotLine('All Equipment: +5 to all Attributes', 'mod')[0].tags).toEqual([['All Equipment', 'Rusted Cuirass']])
  })
  it('more ailment word forms', () => {
    expect(coloured('Chilling, Shocking, Igniting, Poisonous')).toEqual(['Chilling=cold', 'Shocking=lightning', 'Igniting=fire', 'Poisonous=poison'])
    // Dawnbreaker as the item data has it now.
    expect(coloured('Scorch Enemies in Close Range when you Block')).toEqual(['Scorch=fire'])
  })
})
