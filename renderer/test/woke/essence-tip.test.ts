// An essence tooltip's mod per slot (tooltip audit pick I6), and the game-file
// reader behind tips/essences.json.
import { describe, expect, it } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'
import { essenceSections, slotLabel } from '@/web/woke/ui/tooltip/essence-tip'
import * as script from '../../scripts/build-essence-data.mjs'
import * as parser from '../../../scripts/game-data/stat-descriptions.mjs'
import * as statText from '../../../scripts/game-data/stat-text.mjs'
import * as modText from '../../../scripts/game-data/mod-text.mjs'

const { essenceTips, grouped } = script as any
const { parseStatDescriptions } = parser as any
const { wordings } = statText as any
const { modValues } = modText as any

const data = JSON.parse(fs.readFileSync(path.join(__dirname, '../../public/data/tips/essences.json'), 'utf8'))
const text = (name: string) => essenceSections(data[name]).flat().map(l => l.map(p => p.text).join(''))

describe('essence tooltip', () => {
  it('names slot groups in words', () => {
    expect(slotLabel(['Bow', 'Claw', 'Dagger', 'One Handed Axe', 'One Handed Mace', 'One Handed Sword', 'Sceptre', 'Staff', 'Thrusting One Handed Sword', 'Two Handed Axe', 'Two Handed Mace', 'Two Handed Sword', 'Wand'])).toBe('Weapons')
    expect(slotLabel(['Boots', 'Gloves', 'Helmet'])).toBe('Boots, Gloves, Helmet')
    expect(slotLabel(['Body Armour', 'Boots', 'Gloves', 'Helmet', 'Shield', 'Quiver'])).toBe('Armour, Quiver')
  })
  it('lists what an essence forces, by slot', () => {
    const lines = text('Deafening Essence of Greed')
    expect(lines[0]).toBe('Forces one of these, by slot:')
    expect(lines.some(l => l.startsWith('Body Armour: +(') && l.endsWith('to maximum Life'))).toBe(true)
    expect(lines.some(l => l.startsWith('Weapons: '))).toBe(true)
  })
  it('marks each row prefix or suffix from the game files (PoE 1)', () => {
    const rows = essenceSections(data['Deafening Essence of Greed']).flat().filter(l => l[0]?.tags)
    const by = (start: string) => rows.find(l => l[0].text.startsWith(start))?.[0].affix
    expect(by('Body Armour')).toBe('P') // +# to maximum Life
    expect(by('Jewellery') ?? by('Amulet')).toBe('S') // Life regeneration
    expect(rows.every(l => l[0].affix === 'P' || l[0].affix === 'S')).toBe(true)
  })

  it('has an entry for every tier of every essence', () => {
    expect(Object.keys(data).length).toBeGreaterThanOrEqual(100)
    expect(text('Essence of Hysteria').length).toBeGreaterThan(3)
  })
})

describe('essence data reader', () => {
  const words = wordings([parseStatDescriptions([
    'description', '\t1 base_cold_damage_resistance_%', '\t1', '\t\t# "{0:+d}% to [Resistances|Cold Resistance]"', '',
    'description', '\t1 cold_damage_+%', '\t2', '\t\t1|# "{0}% increased Cold Damage"', '\t\t#|-1 "{0}% reduced Cold Damage" negate 1', ''
  ].join('\n'))])
  const tables = {
    essences: [{ BaseItemTypesKey: 0, Belt_ModsKey: 0, Boots_ModsKey: 0, Ring_ModsKey: 1, Amulet_ModsKey: null }],
    bases: [{ Name: 'Whispering Essence of Hatred' }],
    mods: [
      { Id: 'ColdResist1', StatsKey1: 0, Stat1Min: 6, Stat1Max: 11 },
      { Id: 'ColdPct1', StatsKey1: 1, Stat1Min: 3, Stat1Max: 7 }
    ],
    stats: [{ Id: 'base_cold_damage_resistance_%' }, { Id: 'cold_damage_+%' }]
  }

  it('words each slot\'s mod with its roll range, and groups equal slots', () => {
    expect(essenceTips(tables, words, modValues)).toEqual({
      'Whispering Essence of Hatred': [[['Belt', 'Boots'], ['+(6-11)% to Cold Resistance']], [['Ring'], ['(3-7)% increased Cold Damage']]]
    })
  })

  it('keeps each mod\'s prefix or suffix (GenerationType 1 / 2), and splits slots with the same text but another affix', () => {
    const gen = { ...tables, mods: [{ ...tables.mods[0], GenerationType: 2 }, { ...tables.mods[1], GenerationType: 1 }] }
    expect(essenceTips(gen, words, modValues)).toEqual({
      'Whispering Essence of Hatred': [[['Belt', 'Boots'], ['+(6-11)% to Cold Resistance'], 'S'], [['Ring'], ['(3-7)% increased Cold Damage'], 'P']]
    })
    expect(grouped({ Belt: 'a', Ring: 'b' }, { a: ['A'], b: ['A'] }, { a: 'P', b: 'S' })).toEqual([[['Belt'], ['A'], 'P'], [['Ring'], ['A'], 'S']])
  })

  it('groups slots in the order first seen', () => {
    expect(grouped({ Belt: 'a', Ring: 'b', Boots: 'a' }, { a: ['A'], b: ['B'] })).toEqual([[['Belt', 'Boots'], ['A']], [['Ring'], ['B']]])
  })

  it('has the 3.30 essence from the game files', () => {
    expect(text('Essence of Desolation').length).toBeGreaterThan(3)
  })
})
