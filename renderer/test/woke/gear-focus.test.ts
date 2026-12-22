// The Craft window's item type in a material's tooltip (gear-focus.ts): its
// lines first and lit, the others kept; a faint line when none fits (Guy's
// picks C + N1, 2026-12-22). Real tooltips from both games.
import { describe, expect, it } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'
import { essenceSections } from '@/web/woke/ui/tooltip/essence-tip'
import { poe2SlotLines } from '@/web/woke/ui/tooltip/gear-groups'
import { focusGear, gearKind, tagFits } from '@/web/woke/ui/tooltip/gear-focus'
import type { TipModel } from '@/web/woke/ui/tooltip/tip-content'

const DATA = path.join(__dirname, '../../public/data')
const essences = JSON.parse(fs.readFileSync(path.join(DATA, 'tips/essences.json'), 'utf8'))
const poe2Text = JSON.parse(fs.readFileSync(path.join(DATA, 'poe2/item-text.json'), 'utf8'))

const poe1Tip = (name: string): TipModel => ({ name, frame: 'currency', sections: essenceSections(essences[name]) })
const poe2Tip = (name: string): TipModel => ({ name, frame: 'currency', sections: [poe2SlotLines(poe2Text.stackables[name].text, 'mod')] })
// Each slot row as "Tags: text", with a * on the lit ones.
const rows = (m: TipModel) => m.sections.flat().filter(l => l[0]?.tags).map(l => `${l[0].focus ? '*' : ''}${l[0].tags!.map(t => t[0]).join('/')}`)
const plain = (m: TipModel) => m.sections.flat().filter(l => !l[0]?.tags).map(l => l.map(p => p.text).join(''))

describe('craft tooltip: the crafted item type first', () => {
  it('PoE 2 Runic Alloy on a Utility Belt: Belt first and lit, Ring and Amulet kept', () => {
    const m = focusGear(poe2Tip('Runic Alloy'), 'Belts', 'poe2')
    expect(rows(m)).toEqual(['*Belt', 'Ring', 'Amulet'])
    expect(plain(m)).not.toContain('Nothing here for Belt')
  })
  it('PoE 1 Deafening Essence of Greed on a Leather Belt: Belt first, the rest in order', () => {
    const m = focusGear(poe1Tip('Deafening Essence of Greed'), 'Belts', 'poe1')
    expect(rows(m)).toEqual(['*Belt', 'Amulet/Ring', 'Body Armour', 'Boots/Gloves/Helmet', 'Weapons', 'Quiver', 'Shield'])
    // The heading line stays above the rows.
    expect(plain(m)[0]).toBe('Forces one of these, by slot:')
  })
  it('PoE 1 groups: a one-hand axe is a weapon, a warstaff a staff', () => {
    expect(rows(focusGear(poe1Tip('Deafening Essence of Greed'), 'One Hand Axes', 'poe1'))[0]).toBe('*Weapons')
    expect(tagFits('One-handed Axe', gearKind('One Hand Axes'), 'poe1')).toBe(true)
    expect(tagFits('Rapier', gearKind('Thrusting One Hand Swords'), 'poe1')).toBe(true)
    expect(tagFits('Staff', gearKind('Warstaves'), 'poe1')).toBe(true)
    expect(tagFits('Jewellery', 'Belt', 'poe1')).toBe(true)
  })
  it('PoE 2 groups: a spear is a martial weapon, not a caster one; Jewellery leaves out belts', () => {
    expect(tagFits('Martial Weapon', gearKind('Spears'), 'poe2')).toBe(true)
    expect(tagFits('Caster Weapon', gearKind('Spears'), 'poe2')).toBe(false)
    expect(tagFits('Wand', gearKind('Wands'), 'poe2')).toBe(true)
    expect(tagFits('Staves', gearKind('Staves'), 'poe2')).toBe(true)
    expect(tagFits('Armour', gearKind('Foci'), 'poe2')).toBe(true)
    expect(tagFits('Jewellery', 'Belt', 'poe2')).toBe(false)
    expect(tagFits('One Hand Maces', gearKind('One Hand Maces'), 'poe2')).toBe(true)
  })
  it('PoE 2 shields: 1.0 has Tower Shields, Targes and Crest Shields, each a shield and armour', () => {
    for (const c of ['Tower Shields', 'Targes', 'Crest Shields']) {
      expect(tagFits('Shields', gearKind(c), 'poe2'), c).toBe(true)
      expect(tagFits('Armour', gearKind(c), 'poe2'), c).toBe(true)
    }
    // "Tower and Crest Shields:" and "Bucklers and Targes:" are read as tags now.
    const lines = poe2SlotLines('Tower and Crest Shields: +25% of Armour also applies to Elemental Damage Bucklers and Targes: 15% increased Block chance', 'mod')
    expect(lines.map(l => l[0].tags?.map(t => t[0]))).toEqual([['Tower Shields', 'Crest Shields'], ['Bucklers', 'Targes']])
    const m = focusGear({ name: 'x', frame: 'currency', sections: [lines] }, 'Targes', 'poe2')
    expect(rows(m)).toEqual(['*Bucklers/Targes', 'Tower Shields/Crest Shields'])
    expect(rows(focusGear({ name: 'x', frame: 'currency', sections: [lines] }, 'Tower Shields', 'poe2'))[0]).toBe('*Tower Shields/Crest Shields')
  })
  it('no line for the item: all kept as they were, with one faint line saying so', () => {
    const before = poe2Tip('Runic Alloy')
    const m = focusGear(before, 'Body Armours', 'poe2')
    expect(rows(m)).toEqual(['Ring', 'Amulet', 'Belt'])
    expect(plain(m).at(-1)).toBe('Nothing here for Body Armour')
    expect(m.sections.flat().at(-1)![0].tone).toBe('faint')
    // In a section of its own, never inside a list's block.
    expect(m.sections.at(-1)).toHaveLength(1)
    // The model it was given is not changed (tooltips are cached).
    expect(rows(before)).toEqual(['Ring', 'Amulet', 'Belt'])
    expect(plain(before)).not.toContain('Nothing here for Body Armour')
  })
  it('a tooltip with no item-type lines is left alone', () => {
    const m: TipModel = { name: 'Chaos Orb', frame: 'currency', sections: [[[{ text: 'Reforges a rare item', tone: 'text' }]]] }
    expect(focusGear(m, 'Belts', 'poe2')).toBe(m)
  })
  it('every item-type word in the real tooltips is understood, in both games', () => {
    // PoE 2: every tag of every item's text.
    const unknown = new Set<string>()
    const known = (label: string, game: 'poe1' | 'poe2') => ['Belts', 'Body Armours', 'One Hand Maces', 'Two Hand Swords', 'Bows', 'Crossbows', 'Wands', 'Staves', 'Quarterstaves', 'Spears', 'Talismans', 'Flails', 'Daggers', 'Claws', 'Sceptres', 'Foci', 'Quivers', 'Shields', 'Bucklers', 'Helmets', 'Gloves', 'Boots', 'Rings', 'Amulets', 'Traps', 'One Hand Swords', 'One Hand Axes', 'Two Hand Axes', 'Two Hand Maces', 'Thrusting One Hand Swords', 'Warstaves', 'Rune Daggers', 'Tower Shields', 'Targes', 'Crest Shields']
      .some(c => tagFits(label, gearKind(c), game))
    for (const v of [poe2Text.stackables, poe2Text.flasks].flatMap(g => Object.values<{ text?: string }>(g))) {
      if (!v.text) continue
      for (const line of poe2SlotLines(v.text, 'mod')) for (const [label] of line[0].tags ?? []) if (!known(label, 'poe2')) unknown.add(label)
    }
    for (const name of Object.keys(essences)) {
      for (const line of essenceSections(essences[name]).flat()) for (const [label] of line[0].tags ?? []) if (!known(label, 'poe1')) unknown.add(`poe1 ${label}`)
    }
    expect([...unknown]).toEqual([])
  })
})
