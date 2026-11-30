import { describe, expect, it } from 'vitest'
import { emptyRun, isSpecialMap, smallSample, topDrop, worthWithout, WITHOUT_MIN_SHARE } from '@/web/woke/net-worth/runs'
import type { RunGlance } from '@/web/woke/net-worth/runs'
import { runsLookup } from '@/web/woke/search/lookups/runs'
import type { LookupContext } from '@/web/woke/search/lookups/types'

describe('the small-sample note', () => {
  it('leaves "without the top drop" out when the drop barely moves the profit', () => {
    // A friend's run: 27 maps, ~350 div profit (93c a div), best drop 2 crystals for 1.7 div.
    const profit = 350 * 93
    const top = { name: 'Maraketh Enshrouding Crystal', chaos: 1.7 * 93 }
    expect(smallSample(27, profit, top)?.few).toBe(true)
    expect(worthWithout(top, profit)).toBe(false)
  })

  it('keeps it when the drop is a real part of the profit', () => {
    expect(worthWithout({ name: 'Mageblood', chaos: 100 }, 100 / WITHOUT_MIN_SHARE)).toBe(true)
    expect(worthWithout({ name: 'Mageblood', chaos: 600 }, 1000)).toBe(true)
  })

  it('never without a top drop; always on a losing run', () => {
    expect(worthWithout(null, 1000)).toBe(false)
    expect(worthWithout({ name: 'x', chaos: 10 }, 0)).toBe(true)
    expect(worthWithout({ name: 'x', chaos: 500 }, -50)).toBe(true)
  })

  it('Ctrl+Space leaves the sliver out too', () => {
    const rows = runsLookup({ name: 'Maps', startAt: 0, at: 1, maps: 27, profitChaos: 350 * 93, top: { name: 'Maraketh Enshrouding Crystal', chaos: 1.7 * 93 } } as unknown as RunGlance)('run', { now: 2, divine: 93 } as unknown as LookupContext)
    expect(JSON.stringify(rows)).toContain('Per map')
    expect(JSON.stringify(rows)).not.toContain('without Maraketh')
  })
})

describe('special maps are drops, plain maps restocks', () => {
  it('tells them apart', () => {
    for (const n of ['Map (Tier 16)', 'Blighted Map (Tier 2)', 'Blight-ravaged Map (Tier 15)', 'Memory-Influenced Map (Tier 16)']) expect(isSpecialMap(n)).toBe(false)
    for (const n of ['Nightmare Map', 'Valdo Map', 'The Purifier Map (Tier 16)']) expect(isSpecialMap(n)).toBe(true)
    expect(isSpecialMap('Divine Orb')).toBe(false)
    // As the stash labels them (itemLabel): tier and rarity tails.
    for (const n of ['Map (Tier 16) (T16)', 'Map (T16)', 'Map (Tier 16) (T16, rare)', 'Blighted Map (Tier 16) (T16)', 'Map (T16, magic)']) expect(isSpecialMap(n)).toBe(false)
    for (const n of ['Nightmare Map (T17, rare)', 'Valdo Map (T16, rare)']) expect(isSpecialMap(n)).toBe(true)
  })

  it('a Nightmare Map that came in can be the top drop; a plain map never', () => {
    const run = emptyRun('r', 'L', 'Maps', 0)
    run.tally = {
      a: { name: 'Map (Tier 16)', icon: '', added: 20, removed: 0, addedChaos: 2000, removedChaos: 0, cost: true },
      b: { name: 'Nightmare Map', icon: '', added: 2, removed: 0, addedChaos: 600, removedChaos: 0, cost: true },
      c: { name: 'The Wrath', icon: '', added: 6, removed: 0, addedChaos: 40, removedChaos: 0 }
    }
    expect(topDrop(run)?.name).toBe('Nightmare Map')
  })
})
