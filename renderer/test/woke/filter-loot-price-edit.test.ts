import { describe, expect, it } from 'vitest'
import { openText, priceAfterEdit } from '@/web/woke/loot-filter/price-edit'

describe('Alt+F card price box', () => {
  it('leaving it as it opened keeps poe.ninja, even when the box rounded it', () => {
    const ninja = 0.4712
    const opened = openText(ninja)
    expect(opened).toBe('0.471')
    expect(priceAfterEdit(opened, opened, ninja)).toBe('keep')
    // v-model on a number input hands back a number once typed in.
    expect(priceAfterEdit(opened, 0.471, ninja)).toBe('keep')
  })
  it('leaving your own price as it opened keeps it unrounded', () => {
    expect(priceAfterEdit(openText(0.4652), '0.465', 0.5)).toBe('keep')
  })
  it('a new number is your price; poe.ninja\'s exact price clears yours', () => {
    expect(priceAfterEdit('0.471', '0.6', 0.4712)).toBe(0.6)
    expect(priceAfterEdit('2', '0.4712', 0.4712)).toBe(null)
  })
  it('empty, zero or junk changes nothing', () => {
    for (const t of ['', '0', '-1', 'abc']) expect(priceAfterEdit('0.471', t, 0.4712)).toBe('keep')
  })
})
