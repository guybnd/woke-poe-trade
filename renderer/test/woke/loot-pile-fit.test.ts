// The Drops preview's labels fit the ground (Guy's pick, WOKEPOET-1093):
// one wider than the column shrinks just enough, never cut; others keep
// game size. Both games share the pile (CurrencyPile).
import { describe, expect, it } from 'vitest'
import { fitScale, labelBox } from '@/web/woke/loot-filter/shower'

describe('Drops preview label fit', () => {
  it('a label that fits keeps its size', () => {
    expect(fitScale(200, 280)).toBe(1)
    expect(fitScale(274, 280)).toBe(1)
  })

  it('a long label shrinks to sit inside the ground', () => {
    // PoE 1's "Tattoo of the Arohongui Warrior" ran off a 280 px column on master.
    for (const name of ['Tattoo of the Arohongui Warrior', 'Omen of Homogenising Coronation', '5x Lesser Essence of the Infinite']) {
      const w = labelBox(name, 45, 1).w
      const f = fitScale(w, 260)
      expect(f).toBeLessThan(1)
      expect(labelBox(name, 45, f).w).toBeLessThanOrEqual(260)
    }
  })

  it('never shrinks below half, and leaves a zero-width ground alone', () => {
    expect(fitScale(2000, 100)).toBe(0.5)
    expect(fitScale(300, 0)).toBe(1)
  })
})
