// Precursor tablets (PoE 2) show at every strictness, priced or not. poe.ninja
// prices no plain tablet, and since PR 1557 the day-one table guesses none, so
// nothing about a tablet's price may hide it (Guy, 15 Dec: are tablets always
// shown?). Our PoE 2 filter, real tablets.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { LEVEL_IDS } from '@/web/woke/loot-filter/strictness'
import { fixture } from '../../helpers/game-data'
import { poe2Filter, poe2Unpriced, setupPoe2Filter, teardownPoe2Filter, verdict } from '../../helpers/poe2/poe2-filter'

beforeAll(setupPoe2Filter, 60_000)
afterAll(teardownPoe2Filter)

const plain = (base: string) => ['Item Class: Tablet', 'Rarity: Normal', base, '--------', 'Item Level: 80'].join('\n')
const TABLETS: Record<string, string> = {
  'Abyss Tablet (normal)': plain('Abyss Tablet'),
  'Breach Tablet (normal)': plain('Breach Tablet'),
  'Delirium Tablet (normal)': plain('Delirium Tablet'),
  'Ritual Tablet (normal)': plain('Ritual Tablet'),
  'Expedition Tablet (magic)': fixture('poe2/TabletMagic.txt'),
  'Expedition Tablet (rare)': fixture('poe2/TabletRareRemnant.txt'),
  'Expedition Tablet (rare, corrupted)': fixture('poe2/TabletCorruptedFiveMods.txt')
}

describe('Precursor tablets show at every strictness (PoE 2)', () => {
  it.each([['day-one prices', poe2Filter], ['no prices at all', poe2Unpriced]] as const)('normal to rare, %s', (_, filter) => {
    const hidden: string[] = []
    for (const level of LEVEL_IDS) {
      const doc = filter(level)
      for (const [label, text] of Object.entries(TABLETS)) {
        const v = verdict(doc, text.split(/\r?\n/), 82)
        // By a rule of the tablets' own, not a catch-all.
        const own = v.block?.conditions.some(c => (c.key === 'Class' && c.values.includes('Tablet')) || (c.key === 'BaseType' && c.values.some(b => / Tablet$/.test(b))))
        if (v.visibility !== 'Show' || !own) hidden.push(`${label} @ ${level}: ${v.visibility} ${v.type} ${v.tier}`)
      }
    }
    expect(hidden).toEqual([])
  })
})
