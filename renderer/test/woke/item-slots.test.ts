// The slots of a build an item of each category goes in.
import { describe, expect, it } from 'vitest'
import { ItemCategory } from '@/parser'
import { slotsFor } from '@/web/woke/pob-builds/item-slots'

describe('slotsFor', () => {
  it('knows gear, and nothing else', () => {
    expect(slotsFor(ItemCategory.Ring)).toContain('Ring 2')
    expect(slotsFor(ItemCategory.Wand)).toEqual(['Weapon 1'])
    expect(slotsFor(ItemCategory.Shield)).toEqual(['Weapon 2'])
    expect(slotsFor(ItemCategory.Map)).toEqual([])
    // PoE 2's weapons and off-hands.
    for (const c of [ItemCategory.Crossbow, ItemCategory.Spear, ItemCategory.Flail, ItemCategory.Talisman]) expect(slotsFor(c)).toEqual(['Weapon 1'])
    expect(slotsFor(ItemCategory.Focus)).toEqual(['Weapon 2'])
    expect(slotsFor(ItemCategory.Buckler)).toEqual(['Weapon 2'])
    expect(slotsFor(undefined)).toEqual([])
  })
})
