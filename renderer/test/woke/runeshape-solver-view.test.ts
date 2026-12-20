// Expedition Solver's window (PoE 2 only; the tool isn't there in PoE 1):
// the two scan tiles, the carried-rune grid slots and the area chip.
import { describe, it, expect } from 'vitest'
import { areaChipLabel, carriedSlot, solverTiles } from '@/web/woke/runeshape/solver-view'

describe('solverTiles', () => {
  it('lights nothing while off', () => {
    expect(solverTiles({ running: false, readOnce: false, paused: false })).toEqual({ read: 'off', watch: 'off' })
    // A stale read-once flag with nothing running lights nothing either.
    expect(solverTiles({ running: false, readOnce: true, paused: true })).toEqual({ read: 'off', watch: 'off' })
  })

  it('lights Read once for the one-off read, Watch for Expedition mode', () => {
    expect(solverTiles({ running: true, readOnce: true, paused: false })).toEqual({ read: 'on', watch: 'off' })
    expect(solverTiles({ running: true, readOnce: false, paused: false })).toEqual({ read: 'off', watch: 'on' })
  })

  it('shows paused while another scan has the screen', () => {
    expect(solverTiles({ running: true, readOnce: false, paused: true })).toEqual({ read: 'off', watch: 'paused' })
  })
})

describe('carriedSlot', () => {
  it('gives a named rune its icon, short name and effect hover', () => {
    const s = carriedSlot('power')
    expect(s.name).toBe('Power')
    expect(s.icon).toBe('/images/runeshape/power.png')
    expect(s.title).toMatch(/^Power Rune: /)
  })

  it('falls back to a framed letter for a rune with no icon art', () => {
    const s = carriedSlot('bait')
    expect(s.icon).toBeNull()
    expect(s.glyph).toBe('B')
    expect(s.name).toBe('Bait')
  })

  it('shows ? for a gilded rune the scan could not name', () => {
    const s = carriedSlot('glyph:abc123')
    expect(s.icon).toBeNull()
    expect(s.glyph).toBe('?')
    expect(s.name).toBe('Unnamed rune')
  })
})

describe('areaChipLabel', () => {
  it('says auto for the built-in place, set for one set by hand', () => {
    expect(areaChipLabel(null)).toBe('Area: auto')
    expect(areaChipLabel({ x: 0.1, y: 0.1, width: 0.2, height: 0.4 })).toBe('Area: set')
  })
})
