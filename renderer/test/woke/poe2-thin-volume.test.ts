// A PoE 2 poe.ninja exchange row traded under 0.05 divines is thin straight
// away (Guy's pick P3 A, 2026-12-01), shown as PoE 1's thin prices are.
import { afterAll, describe, expect, it } from 'vitest'
import * as Data from '@/assets/data'
import { ninjaDoubt, THIN_VOLUME_DIV } from '@/web/woke/shared/price-trust'
import { doubtText, volText } from '@/web/woke/price-insight/ninja-trust'

const reply = {
  core: { rates: { exalted: 411.9, chaos: 13.36 }, primary: 'divine' },
  items: [{ id: 'alch', name: 'Orb of Alchemy' }, { id: 'rare', name: 'Rare Omen' }, { id: 'old', name: 'Old Row' }],
  lines: [
    { id: 'alch', primaryValue: 0.009172, volumePrimaryValue: 37.67 },
    { id: 'rare', primaryValue: 2, volumePrimaryValue: 0.0312 },
    { id: 'old', primaryValue: 1 }
  ]
}

describe('poe.ninja PoE 2 volume', () => {
  afterAll(() => Data.useGameData('poe1'))

  it('keeps each exchange row\'s traded volume, last in its dense row', async () => {
    const { exchangeRows, denseBlock } = await import('@/web/background/poe2/ninja')
    const rows = exchangeRows('Currency', reply)!
    expect(rows.find(r => r.name === 'Orb of Alchemy')?.vol).toBe(37.67)
    expect(rows.find(r => r.name === 'Rare Omen')?.vol).toBe(0.0312)
    expect(rows.find(r => r.name === 'Old Row')?.vol).toBeUndefined()
    const block = denseBlock('Currency', rows)
    // Lookups find a row by '{"name":..,"chaos":' and read to its first "}".
    expect(block).toContain('{"name":"Rare Omen","chaos":26.72,"graph":[],"vol":0.0312}')
    expect(block).toContain('{"name":"Old Row","chaos":13.36,"graph":[]}')
  })

  it('a row traded under 0.05 div is thin in PoE 2', () => {
    Data.useGameData('poe2')
    expect(THIN_VOLUME_DIV).toBe(0.05)
    expect(ninjaDoubt({ chaos: 26.72, vol: 0.0312 })).toEqual({ kind: 'thin', gaps: 0, vol: 0.0312 })
    expect(ninjaDoubt({ chaos: 0.12, vol: 37.67 })).toBeNull()
    expect(ninjaDoubt({ chaos: 1, vol: undefined })).toBeNull()
  })

  it('says how little traded', () => {
    expect(doubtText({ kind: 'thin', gaps: 0, vol: 0.0312 }, String)).toBe('Thin market: only 0.031 div traded on poe.ninja, so one listing can set it.')
    expect(volText(0)).toBe('0 div')
    // PoE 1's line stays.
    expect(doubtText({ kind: 'thin', gaps: 4 }, String)).toMatch(/no price on 4 of the last 7 days/)
  })

  it('PoE 1 never reads a volume', () => {
    Data.useGameData('poe1')
    expect(ninjaDoubt({ chaos: 5, vol: 0.001 })).toBeNull()
  })
})
