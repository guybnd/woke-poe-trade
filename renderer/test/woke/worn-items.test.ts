// Worn items from pathofexile.com's character window, read like a PoB build's.
import { beforeAll, describe, expect, it } from 'vitest'
import { parseClipboard, type ParsedItem } from '@/parser'
import { pobItemText } from '@/web/woke/pob-builds/item-text'
import fs from 'fs'
import path from 'path'
import { characterEntry, cleanMod, wornItem } from '../../../main/src/woke/personal/worn-items'
import { loadGameData } from '../helpers/game-data'

beforeAll(loadGameData)

const TIMEPIECE = {
  inventoryId: 'Amulet',
  frameType: 3,
  name: 'Warped Timepiece',
  typeLine: 'Turquoise Amulet',
  baseType: 'Turquoise Amulet',
  ilvl: 84,
  identified: true,
  enchantMods: ['Allocates Window of Opportunity'],
  implicitMods: ['+21 to Dexterity and Intelligence'],
  explicitMods: [
    '23% increased [AttackSpeed|Attack Speed]',
    '22% increased Cast Speed',
    '13% increased Movement Speed',
    '19% reduced Skill Effect Duration',
    'Debuffs on you expire 100% faster'
  ]
}

const RING = {
  inventoryId: 'Ring2',
  frameType: 2,
  name: 'Gale Knuckle',
  typeLine: 'Prismatic Ring',
  baseType: 'Prismatic Ring',
  ilvl: 82,
  implicitMods: ['+10% to all Elemental Resistances'],
  fracturedMods: ['+70 to maximum Life'],
  explicitMods: ['+40% to Fire Resistance'],
  craftedMods: ['+25 to Strength'],
  influences: { hunter: true },
  corrupted: true
}

// What Ctrl + Alt + C gives for the amulet in game.
const COPIED = `Item Class: Amulets
Rarity: Unique
Warped Timepiece
Turquoise Amulet
--------
Requirements:
Level: 36
--------
Item Level: 84
--------
Allocates Window of Opportunity (enchant)
--------
{ Implicit Modifier — Attribute }
+21(16-24) to Dexterity and Intelligence
--------
{ Unique Modifier — Attack, Speed }
23(15-25)% increased Attack Speed
{ Unique Modifier — Caster, Speed }
22(15-25)% increased Cast Speed
{ Unique Modifier — Speed }
13(10-15)% increased Movement Speed
{ Unique Modifier }
19(20-15)% reduced Skill Effect Duration
{ Unique Modifier }
Debuffs on you expire 100% faster
--------
And the moments in-between, like falling grains of sand,
gather up and comprise the shape of your life.
`

// What the price check reads off an item: each stat's total, and its defences.
function numbers (item: ParsedItem) {
  const stats = item.statsByType.map(c => [c.stat.ref, c.sources.reduce((sum, s) => sum + (s.contributes?.value ?? s.stat.roll?.value ?? 0), 0)])
  return { stats: Object.fromEntries(stats), armour: item.armourAR, evasion: item.armourEV, energyShield: item.armourES }
}

describe('worn items', () => {
  it('strips the site markup from mods', () => {
    expect(cleanMod('23% increased [AttackSpeed|Attack Speed]')).toBe('23% increased Attack Speed')
    expect(cleanMod('Adds [Fire] Damage')).toBe('Adds Fire Damage')
  })

  it('keeps fractured, crafted, influence and corruption', () => {
    const ring = wornItem(RING)
    expect(ring).toMatchObject({ rarity: 'RARE', name: 'Gale Knuckle', base: 'Prismatic Ring', mods: ['+70 to maximum Life', '+40% to Fire Resistance', '+25 to Strength'], modKinds: ['fractured', '', 'crafted'], influences: ['Hunter'], corrupted: true })
    expect(parseClipboard(pobItemText(ring)).isOk()).toBe(true)
  })

  it('the amulet you wear reads the same as its copy from the game', () => {
    const yours = parseClipboard(pobItemText(wornItem(TIMEPIECE)))._unsafeUnwrap()
    const copied = numbers(parseClipboard(COPIED)._unsafeUnwrap())
    expect(Object.keys(copied.stats).length).toBeGreaterThan(5)
    expect(numbers(yours)).toEqual(copied)
  })

  it('an armour with two increased Energy Shield mods reads the same as its copy', () => {
    const copied = fs.readFileSync(path.resolve(__dirname, '../../../testing/fixtures/items/rare-body-armour-es.txt'), 'utf8').replace(/\r\n/g, '\n')
    const checked = parseClipboard(copied)._unsafeUnwrap()
    const worn = wornItem({
      inventoryId: 'BodyArmour',
      frameType: 2,
      name: 'Doom Shell',
      typeLine: 'Twilight Regalia',
      baseType: 'Twilight Regalia',
      ilvl: 86,
      properties: [{ name: 'Quality', values: [['+20%', 1]] }, { name: 'Energy Shield', values: [['1210', 1]] }],
      sockets: [0, 0, 0, 0, 0, 0].map(() => ({ group: 0, sColour: 'B' })),
      explicitMods: ['120% increased Energy Shield', '42% increased Energy Shield', '18% increased Stun and Block Recovery', '+120 to maximum Life', '+34% to Fire Resistance', '+34% to Cold Resistance', '+31% to Chaos Resistance']
    })
    const yours = parseClipboard(pobItemText(worn))._unsafeUnwrap()
    expect(numbers(yours)).toEqual(numbers(checked))
  })

  it('keeps a jewel\'s radius', () => {
    const jewel = wornItem({ frameType: 3, name: 'Elegant Hubris', typeLine: 'Timeless Jewel', baseType: 'Timeless Jewel', properties: [{ name: 'Radius', values: [['Large', 0]], displayMode: 0 }], explicitMods: ['Commissioned 148980 coins to commemorate Caspiro'] })
    expect(jewel.radius).toBe('Large')
    expect(wornItem({ frameType: 2, name: 'X', typeLine: 'Leather Belt', baseType: 'Leather Belt' }).radius).toBeUndefined()
  })

  it('reads foil uniques, normal bases by their base and Foulborn mods', () => {
    const items = [
      { ...TIMEPIECE, frameType: 10 },
      { inventoryId: 'Belt', frameType: 0, typeLine: 'Synthesised Leather Belt', baseType: 'Leather Belt', implicitMods: ['+30 to maximum Life'] },
      { ...TIMEPIECE, inventoryId: 'Ring', frameType: 42, name: '<<set:MS>>Odd', typeLine: 'Gold Ring' },
      { ...TIMEPIECE, inventoryId: 'Ring2', mutatedMods: ['+1 to Level of all Skill Gems'] }
    ].map(wornItem)
    expect(items.map(x => x.rarity)).toEqual(['UNIQUE', 'NORMAL', 'UNIQUE', 'UNIQUE'])
    expect(items[1].name).toBe('Leather Belt')
    expect(items[2].name).toBe('Odd')
    expect(items[3].mods).toContain('+1 to Level of all Skill Gems')
    expect(parseClipboard(pobItemText(items[1])).isOk()).toBe(true)
  })
})

describe('the character to read', () => {
  it('picks the last played character, else the log name, else your highest in the league', () => {
    const list = [{ name: 'Std', league: 'Standard', level: 98 }, { name: 'Low', league: 'Keepers', level: 40 }, { name: 'Main', league: 'Keepers', level: 92 }]
    expect(characterEntry(JSON.stringify([...list, { name: 'Now', league: 'Keepers', level: 1, lastActive: true }]), '', 'Keepers')?.name).toBe('Now')
    expect(characterEntry(JSON.stringify({ characters: list }), 'Low', 'Keepers')?.name).toBe('Low')
    expect(characterEntry(JSON.stringify(list), 'Stranger', 'Keepers')?.name).toBe('Main')
    expect(characterEntry(JSON.stringify(list), '', null)?.name).toBe('Std')
    expect(characterEntry('nope', 'X', null)).toBeNull()
  })
})

describe('a worn Vestigial unique', () => {
  it('marks the item and its inherited implicit, and keeps the plain base', () => {
    const item = wornItem({
      frameType: 3,
      name: "Geofri's Crest",
      typeLine: 'Vestigial Great Crown',
      baseType: 'Great Crown',
      vestigial: true,
      inventoryId: 'Helm',
      implicitMods: [{ description: '10% increased Movement Speed', flags: { vestigial: true } }],
      explicitMods: ['+29% to Fire Resistance']
    })
    expect(item.vestigial).toBe(true)
    expect(item.base).toBe('Great Crown')
    expect(item.implicitKinds).toEqual(['vestigial'])
  })
})
