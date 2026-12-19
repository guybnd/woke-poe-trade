// Regex library rows (Guy's pick A, 2026-12-19): an old patch is a clock chip, a string
// past the game's 250 limit a red scissors chip, and a thin meter under any string from
// 200 characters. One rule for PoE 1 and PoE 2 (both lists use the same row).
import { describe, it, expect } from 'vitest'
import { GAME_PATCH, LENGTH_METER_FROM, MAX_SEARCH_LENGTH, rowMarks, starterEntries } from '@/web/woke/regex-library/widget'
import { POE2_STARTERS } from '@/web/woke/regex-library/poe2/starters'

const entry = (text: string, patch?: string, negate?: boolean) => ({ text, patch, negate })

describe('regex library row marks', () => {
  it('a short string in the game patch has no marks', () => {
    expect(rowMarks(entry('"!eflec"', GAME_PATCH))).toEqual({ oldPatch: null, length: 8, tooLong: false, meter: null })
    // Unstamped (saved before patch stamps): no clock.
    expect(rowMarks(entry('"!eflec"')).oldPatch).toBeNull()
  })

  it('a string saved in another patch shows that patch on the clock chip', () => {
    expect(rowMarks(entry('"!eflec"', '3.29'), '3.30').oldPatch).toBe('3.29')
    expect(rowMarks(entry('"!eflec"', '3.30'), '3.30').oldPatch).toBeNull()
  })

  it('the meter starts at 200 characters; past 250 it is the scissors chip and a full meter', () => {
    expect(rowMarks(entry('x'.repeat(LENGTH_METER_FROM - 1))).meter).toBeNull()
    expect(rowMarks(entry('x'.repeat(LENGTH_METER_FROM))).meter).toBeCloseTo(LENGTH_METER_FROM / MAX_SEARCH_LENGTH)
    const limit = rowMarks(entry('x'.repeat(MAX_SEARCH_LENGTH)))
    expect(limit.tooLong).toBe(false)
    expect(limit.meter).toBe(1)
    const long = rowMarks(entry('x'.repeat(262), '3.29'), '3.30')
    expect(long).toEqual({ oldPatch: '3.29', length: 262, tooLong: true, meter: 1 })
  })

  it('counts the string as it goes into the stash search (a "not" string gains its "!" and quotes)', () => {
    const text = 'x'.repeat(MAX_SEARCH_LENGTH - 1)
    expect(rowMarks(entry(text)).tooLong).toBe(false)
    expect(rowMarks(entry(text, undefined, true)).tooLong).toBe(true)
  })

  it("PoE 1's and PoE 2's starters carry no marks", () => {
    for (const e of [...starterEntries(), ...POE2_STARTERS]) {
      const m = rowMarks(e)
      expect(m.tooLong, e.name).toBe(false)
      expect(m.oldPatch, e.name).toBeNull()
    }
  })
})
