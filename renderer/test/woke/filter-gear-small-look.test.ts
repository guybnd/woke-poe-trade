// Gear's Small look at high lines (Guy's G2a, 2026-11-29): Normal starts at
// least 10 points (×2 weight) over the line, Big and Beam over the one under.
import { describe, it, expect } from 'vitest'
import { loudAt, stepOf } from '@/web/woke/loot-filter/weights'

describe('Gear steps at high lines', () => {
  it('leaves the defaults alone at Strict and keeps Small from Uber up', () => {
    expect(loudAt(4)).toEqual([16, 64, 256])
    // Uber (+40, weight 16): Normal moves to +50.
    expect(loudAt(16)).toEqual([32, 64, 256])
    expect(stepOf(20, 16)).toBe(1)
    expect(stepOf(32, 16)).toBe(2)
    // Uber+ (+56, weight 48): Normal +66, Big +76, Beam +86.
    expect(loudAt(48)).toEqual([96, 192, 384])
    expect(stepOf(60, 48)).toBe(1)
  })
})
