// Craft on a unique (Guy, 20 Dec, pick B): runes whose every line only changes
// crafting fold away. Real PoE 2 rune lines from the game data (body armour).
// PoE 1 has no runes: the unique view there has no Socketed at all (fake-game spec).
import { describe, it, expect } from 'vitest'
import { craftOnly } from '@/web/woke/craft/rune-craft-only'

describe('craftOnly', () => {
  it('runes that only change crafting', () => {
    expect(craftOnly({ lines: ['1 Suffix Modifier allowed'] })).toBe(true) // Serle's Triumph
    expect(craftOnly({ lines: ['Can roll Soul modifiers'] })).toBe(true) // Medved's Tending
    expect(craftOnly({ lines: ['Can have 1 additional Crafted Modifiers'] })).toBe(true) // Astrid's Creativity
  })
  it('runes that do something on any item stay', () => {
    expect(craftOnly({ lines: ['90 to maximum Life'] })).toBe(false) // Perfect Body Rune
    expect(craftOnly({ lines: ['Corrupting will always result in change', '1% increased Maximum Life for each Corrupted Item Equipped'] })).toBe(false) // Atziri's Soul Core of Vitality
    expect(craftOnly({ lines: ['Transforms all Fire and Cold modifiers on Item into equivalent Lightning modifiers'] })).toBe(false) // Aldur's: not known, kept
    expect(craftOnly({ lines: [] })).toBe(false)
  })
})
