// scripts/build-base-facts.mjs: PoE 1's base facts and stack sizes from the game's files.
import { describe, expect, it } from 'vitest'
import { baseFactRows, stackRows, DEFAULT_STACK as SCRIPT_DEFAULT } from '../../scripts/build-base-facts.mjs'
import { BASE_FACTS } from '@/web/woke/loot-filter/base-facts'
import { DEFAULT_STACK, fullStack } from '@/web/woke/loot-filter/stack-sizes'

const base = (name: string, level: number, more = {}) => ({ id: `Metadata/${name}${level}`, name, cls: 'Quiver', tags: ['quiver'], level, w: 2, h: 3, ...more })

describe('base facts from the game', () => {
  it('reads the copy of a base that drops, not a retired one or the Royale mode\'s', () => {
    const rows = baseFactRows([
      base('Fire Arrow Quiver', 22, { tags: ['quiver', 'not_for_sale'] }), base('Fire Arrow Quiver', 9),
      base('Fire Arrow Quiver', 50, { id: 'Metadata/Items/Quivers/QuiverRoyale1' })
    ], { 'Fire Arrow Quiver': [22, 2, 3] }, new Set(['Fire Arrow Quiver']))
    expect(rows).toEqual({ 'Fire Arrow Quiver': [9, 2, 3] })
  })
  it('adds a new base of a class it has, and keeps a name the game or the item data lost', () => {
    const rows = baseFactRows([base('Old Quiver', 5), base('New Quiver', 80), base('Hidden Quiver', 1), base('New Card', 1, { cls: 'DivinationCard' })],
      { 'Old Quiver': [4, 2, 3], 'Ethereal Bow': [1, 2, 3] }, new Set(['Old Quiver', 'New Quiver', 'New Card']))
    expect(rows).toEqual({ 'Old Quiver': [5, 2, 3], 'New Quiver': [80, 2, 3], 'Ethereal Bow': [1, 2, 3] })
  })
  it('adds a new base with the "not for sale" mark ordinary drops have too', () => {
    const rows = baseFactRows([base('Old Quiver', 5), base('Sold Out Quiver', 80, { tags: ['not_for_sale'] }), base('Gone Quiver', 3, { tags: ['trade_market_legacy_item'] })],
      { 'Old Quiver': [5, 2, 3] }, new Set(['Old Quiver', 'Sold Out Quiver', 'Gone Quiver']))
    expect(rows).toEqual({ 'Old Quiver': [5, 2, 3], 'Sold Out Quiver': [80, 2, 3] })
  })
  it('lists stacks that aren\'t the default, and keeps retired names', () => {
    expect(SCRIPT_DEFAULT).toBe(DEFAULT_STACK)
    expect(stackRows([{ name: 'Chaos Orb', stack: 20 }, { name: 'Essence', stack: 10 }, { name: '[DNT] Orb', stack: 5 }], { 'Chaos Orb': 10, 'Essence': 9, 'Prophecy': 1 }))
      .toEqual({ 'Chaos Orb': 20, 'Prophecy': 1 })
  })
  it('ships what the game has', () => {
    expect(BASE_FACTS['Stygian Vise']).toEqual([75, 2, 1])
    expect(BASE_FACTS['Fire Arrow Quiver']).toEqual([9, 2, 3])
    expect([fullStack('Divine Orb'), fullStack('Scroll of Wisdom'), fullStack('Ambush Scarab')]).toEqual([20, 40, 20])
  })
})
