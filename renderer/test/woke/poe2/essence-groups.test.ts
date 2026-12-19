// PoE 2 essences: their one-paragraph text split into a line per gear group,
// each with its tags (Guy's tooltip colour pick 5C, 2026-12-19, WOKEPOET-1076).
import { describe, expect, it } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'
import { poe2StackableTip } from '@/web/woke/ui/tooltip/poe2/tip'
import { Poe2ItemText } from '@/assets/data/poe2/wiki'

const json = (f: string) => JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data', f), 'utf8'))

describe('PoE 2 essence gear groups', () => {
  it('PoE 2 Perfect Essence of Flames: one line per group, each with its tags', () => {
    const text = new Poe2ItemText(json('poe2/item-text.json'))
    const tip = poe2StackableTip('Perfect Essence of Flames', text.stackable('Perfect Essence of Flames')!)
    const lines = tip.sections.flat()
    expect(lines.map(l => l.map(p => p.text).join(''))).toEqual([
      'Removes a random modifier and augments a Rare item with a new guaranteed modifier',
      'One Handed Melee Weapon or Bow: Gain (15-20)% of Damage as Extra Fire Damage',
      'Two Handed Melee Weapon or Crossbow: Gain (25-33)% of Damage as Extra Fire Damage',
      'Right click this item then left click a Rare item to apply it.'
    ])
    expect(lines[1][0].tags).toEqual([['One Handed Melee Weapon', 'Cutlass'], ['Bow', 'Crude Bow']])
    expect(lines[2][0].tags).toEqual([['Two Handed Melee Weapon', 'Jagged Greataxe'], ['Crossbow', 'Makeshift Crossbow']])
  })
})
