// Gold's Small step at Very strict and up (Guy 2026-12-19: "why i cant press
// on small on gold to enable it"): Strictness squeezes it out, and turning it
// on again (goldSmall) brings small piles back.
import { describe, it, expect, afterEach } from 'vitest'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { matchItem } from '@/web/woke/loot-filter/match'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { applyCurrency } from '@/web/woke/loot-filter/currency-weights'
import { defaultCurrency, normalizeCurrency } from '@/web/woke/loot-filter/currency-settings'
import { scaled } from '@/web/woke/loot-filter/loot-strictness'
import type { PriceLookup } from '@/web/woke/loot-filter/economy'
import { setTuning } from '@/web/woke/loot-filter/tuning'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { neverSink } from '../helpers/neversink'

const lookup: PriceLookup = (_g, base) => base === 'Divine Orb' ? { chaos: 160, thin: false } : base === 'Chaos Orb' ? { chaos: 1, thin: false } : null
const gold = (n: number): ItemFacts => ({ name: 'Gold', baseType: 'Gold', stackSize: n, areaLevel: 83, influences: [], explicitModNames: [] } as ItemFacts)
const cfg = { ...defaultCurrency(), on: true, gold: [200, 500, 3000, 10000, 50000] as [number, number, number, number, number] }

describe('gold Small at Very strict', () => {
  afterEach(() => { setTuning('std'); lootGame.value = 'poe1' })

  for (const game of ['poe1', 'poe2'] as const) {
    it(`${game}: Strictness squeezes Small out, goldSmall keeps it`, () => {
      lootGame.value = game
      setTuning('woke')
      const off = scaled(cfg, '4-VERY-STRICT').gold
      expect(off[0]).toBe(off[1])
      const on = scaled({ ...cfg, goldSmall: true }, '4-VERY-STRICT').gold
      expect(on[0]).toBeLessThan(on[1])
      // Below Very strict it changes nothing.
      expect(scaled({ ...cfg, goldSmall: true }, '3-STRICT').gold).toEqual(scaled(cfg, '3-STRICT').gold)
    })
  }

  it('a small pile hides at Very strict, and shows on Small once turned on', () => {
    setTuning('woke')
    const step = (c: typeof cfg & { goldSmall?: true }, n: number) => {
      const doc = parseFilter(neverSink('4-VERY-STRICT'))
      applyCurrency(doc, c, lookup)
      const hit = matchItem(doc, gold(n))
      return hit.visibility === 'Hide' ? 0 : Number(hit.final?.block.tier?.slice(1))
    }
    const small = Math.round(scaled(cfg, '4-VERY-STRICT').gold[1] * 0.9)
    expect(step(cfg, small)).toBe(0)
    expect(step({ ...cfg, goldSmall: true }, small)).toBe(1)
  })

  it('is kept when settings are saved and loaded', () => {
    expect(normalizeCurrency({ ...cfg, goldSmall: true }).goldSmall).toBe(true)
    expect(normalizeCurrency(cfg).goldSmall).toBeUndefined()
  })
})
