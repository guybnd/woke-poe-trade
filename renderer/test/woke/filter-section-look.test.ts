// A section's full look (Guy 2026-11-30): size, edge, ground, sound and beam
// on Small to Big for every item in it; Tink stays Tink; an item's own look wins.
import { describe, it, expect } from 'vitest'
import { compileCurrency } from '@/web/woke/loot-filter/loot-rules'
import { currencyLook } from '@/web/woke/loot-filter/loot-looks'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import type { CurrencyItem } from '@/web/woke/loot-filter/loot-item'
import { readStyle } from '@/web/woke/loot-filter/edits'

const sec = { fontSize: 22, border: [10, 20, 30, 255] as [number, number, number, number], background: [40, 50, 60, 255] as [number, number, number, number], sound: { id: '7', volume: 200 }, effect: { color: 'Blue', temp: false } }

describe('a section look', () => {
  it('goes on every step from Small to Big, not Tink', () => {
    const c = { ...defaultCurrency(), cats: { orbs: sec } }
    for (const s of [1, 2, 3, 4] as const) expect(currencyLook(s, 'orbs', c)).toMatchObject(sec)
    const tink = currencyLook(5, 'orbs', c)
    expect(tink.fontSize).not.toBe(22)
    expect(currencyLook(2, 'essences', c).fontSize).not.toBe(22)
  })
  it('is in the filter, and an item with its own look keeps it', () => {
    const items: CurrencyItem[] = [
      { name: 'Chaos Orb', cls: 'Stackable Currency', type: 'currency', tier: null, cat: 'orbs', chaos: 1, est: false, full: 20 },
      { name: 'Orb of Alchemy', cls: 'Stackable Currency', type: 'currency', tier: null, cat: 'orbs', chaos: 1, est: false, full: 20 }
    ]
    const c = { ...defaultCurrency(), on: true, cats: { orbs: sec }, items: { 'Orb of Alchemy': { look: { fontSize: 40 } } } }
    const out = compileCurrency(c, items)
    const shown = out.blocks.filter(b => b.visibility === 'Show' && b.tier !== 's5')
    const chaos = shown.find(b => b.conditions.some(x => x.key === 'BaseType' && x.values.includes('Chaos Orb')))!
    expect(readStyle(chaos.actions)).toMatchObject({ fontSize: 22, sound: sec.sound, effect: sec.effect })
    const alch = shown.find(b => b.conditions.some(x => x.key === 'BaseType' && x.values.includes('Orb of Alchemy')))!
    expect(readStyle(alch.actions).fontSize).toBe(40)
  })
})
