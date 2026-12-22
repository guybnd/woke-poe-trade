import { describe, expect, it } from 'vitest'
import { autoNote } from '@/web/woke/loot-filter/auto-note'

describe('what a write nobody asked for says', () => {
  it('names what it brought', () => {
    expect(autoNote(['prices'])).toBe('Loot filter updated with new prices.')
    expect(autoNote(['net'])).toBe('Loot filter updated with a new safety net list.')
    expect(autoNote(['prices', 'update'])).toBe('Loot filter updated with new prices and an app update.')
    expect(autoNote(['prices', 'net', 'cluster'])).toBe('Loot filter updated with new prices, a new safety net list and new cluster jewel prices.')
  })
  it('says less when it does not know', () => {
    expect(autoNote([])).toBe('Loot filter updated.')
  })
})
