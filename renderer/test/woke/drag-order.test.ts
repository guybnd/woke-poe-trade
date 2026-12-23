import { describe, expect, it } from 'vitest'
import { landingAt, makeRoom, moved } from '@/web/ui/drag-order'

// Three rows, 10 apart; the middle one is tall.
const rows = [{ start: 0, end: 20 }, { start: 30, end: 90 }, { start: 100, end: 120 }]

describe('a row dragged in a list', () => {
  it('lands past a neighbour once its edge is over that one\'s middle', () => {
    expect(landingAt(rows, 0, 40)).toBe(0)
    expect(landingAt(rows, 0, 41)).toBe(1)
    expect(landingAt(rows, 0, 500)).toBe(2)
    expect(landingAt(rows, 2, -39)).toBe(2)
    expect(landingAt(rows, 2, -41)).toBe(1)
    expect(landingAt(rows, 2, -500)).toBe(0)
  })
  it('a tall row passes short ones both ways', () => {
    expect(landingAt(rows, 1, 21)).toBe(2)
    expect(landingAt(rows, 1, -21)).toBe(0)
    expect(landingAt(rows, 1, 0)).toBe(1)
  })
  it('the others make exactly the room it needs', () => {
    expect(makeRoom(rows, 0, 2)).toEqual([0, -30, -30])
    expect(makeRoom(rows, 2, 0)).toEqual([30, 30, 0])
    expect(makeRoom(rows, 1, 2)).toEqual([0, 0, -70])
    expect(makeRoom(rows, 1, 1)).toEqual([0, 0, 0])
    expect(makeRoom([rows[0]], 0, 0)).toEqual([0])
  })
  it('moves one item and leaves the list it was given', () => {
    const list = ['a', 'b', 'c']
    expect(moved(list, 0, 2)).toEqual(['b', 'c', 'a'])
    expect(moved(list, 2, 0)).toEqual(['c', 'a', 'b'])
    expect(list).toEqual(['a', 'b', 'c'])
  })
})
