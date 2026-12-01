// Base ranks, the paper doll (Guy's pick B, 2026-12-01): rank choices, the
// moves they make, the keys and what a slot shows.
import { describe, expect, it } from 'vitest'
import { DOLL, GROUPS, WEAPONS, catsOf, choicesFor, laneOfKey, movesFor, slotKey, sortBases } from '@/web/woke/loot-filter/base-ranks-view'

describe('base ranks view', () => {
  it('offers the exotic lanes only to exotic bases, and no Unranked there', () => {
    expect(choicesFor(true)).toEqual(['exotichi', 'exotic', 'r1', 'r2', 'r3', 'never'])
    expect(choicesFor(false)).toEqual(['r1', 'r2', 'r3', 'none', 'never'])
  })

  it('moves a ranked exotic base back to an exotic lane by dropping its rank first', () => {
    expect(movesFor('r1', 'exotic', true)).toEqual(['none', 'exotic'])
    expect(movesFor('exotic', 'exotichi', true)).toEqual(['exotichi'])
    expect(movesFor('r2', 'exotic', false)).toEqual([])
    expect(movesFor('exotic', 'none', true)).toEqual([])
    expect(movesFor('r1', 'never', false)).toEqual(['never'])
    expect(movesFor('r1', 'r1', false)).toEqual([])
  })

  it('reads the rank keys', () => {
    expect(laneOfKey('Digit1', false)).toBe('r1')
    expect(laneOfKey('Digit0', false)).toBe('none')
    expect(laneOfKey('KeyX', false)).toBe('never')
    expect(laneOfKey('Digit1', true)).toBe('exotichi')
    expect(laneOfKey('Digit3', true)).toBeNull()
    expect(laneOfKey('KeyQ', false)).toBeNull()
  })

  it('shows a slot, all weapons, one kind, or everything', () => {
    expect(catsOf(null, null)).toBeNull()
    expect(catsOf('weapon', null)).toEqual(WEAPONS)
    expect(catsOf('weapon', 'Bow')).toEqual(['Bow'])
    expect(catsOf('ring', null)).toEqual(['Ring'])
    expect(DOLL.filter(d => slotKey(d.key) === 'ring')).toHaveLength(2)
    // Every doll slot's categories are folded categories in All gear too.
    const cats = new Set(GROUPS.flatMap(g => g.cats))
    for (const d of DOLL) for (const c of d.cats) expect(cats.has(c)).toBe(true)
  })

  it('sorts by rank, then highest drop level, then name', () => {
    const lane: Record<string, 'r1' | 'r2'> = { a: 'r2', b: 'r1', c: 'r1', d: 'r1' }
    const lvl: Record<string, number> = { a: 80, b: 40, c: 70, d: 70 }
    expect(sortBases(['a', 'b', 'c', 'd'], x => lane[x], x => lvl[x])).toEqual(['c', 'd', 'b', 'a'])
  })
})
