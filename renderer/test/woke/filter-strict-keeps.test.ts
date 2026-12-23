// Guy 2026-12-16 (WOKEPOET-1025), PoE 1: league-mechanic currency
// (splinters, lifeforce, Expedition) shows through Very strict, and rares of
// drop tier 3+ and magic of drop tier 4+ show through Very strict. PoE 1 has
// no exceptional uniques: their PoE 2 rules never get written here.
import { afterEach, beforeAll, describe, expect, it } from 'vitest'
import { matchItem } from '@/web/woke/loot-filter/match'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { loadOwnTables } from '@/web/woke/loot-filter/own-lists'
import { setTuning } from '@/web/woke/loot-filter/tuning'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { scaled } from '@/web/woke/loot-filter/loot-strictness'
import { stacksFor } from '@/web/woke/loot-filter/loot-steps'
import type { CurrencyItem } from '@/web/woke/loot-filter/loot-item'
import { loadGameData } from '../helpers/game-data'
import { ownFilter } from '../helpers/own-filter'

beforeAll(async () => { await loadGameData(); await loadOwnTables() }, 60000)
afterEach(() => setTuning('std'))

const LV = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']
const IN_MAPS = 80
const at = (level: string, lines: string[], tuning?: 'woke') => {
  const m = matchItem(ownFilter(level, undefined, {}, tuning), { ...itemFacts(lines.join('\n'), null), areaLevel: IN_MAPS })
  return { visibility: m.visibility, note: m.final?.block.comment ?? '' }
}

describe('league-mechanic currency in PoE 1', () => {
  const item = (name: string, cat: string, chaos: number, cls = 'Stackable Currency') => ({ name, cls, type: 'currency', tier: null, cat, chaos, full: 100, est: false }) as CurrencyItem
  const one = (it: CurrencyItem, n: number) => stacksFor(it, scaled(defaultCurrency(), LV[n]))[0] === 1
  for (const tuning of ['std', 'woke'] as const) {
    it(`${tuning}: every stack of splinters, lifeforce and Expedition currency shows through Very strict; price decides from Uber`, () => {
      setTuning(tuning)
      const mech = [
        item('Timeless Karui Splinter', 'splinters', 0.01),
        item('Wild Crystallised Lifeforce', 'harvest', 0.001),
        item('Exotic Coinage', 'expedition', 0.01),
        item('Splinter of Xoph', 'fragother', 0.01, 'Map Fragments'),
        item('Simulacrum Splinter', 'splinters', 0.05)
      ]
      for (const it of mech) {
        for (const n of [0, 1, 2, 3, 4]) expect(one(it, n), `${it.name} at ${LV[n]}`).toBe(true)
        // Standard keeps every fragment at every level (fragmentsAlways).
        if (!(tuning === 'std' && it.cls === 'Map Fragments')) expect(one(it, 5), it.name).toBe(false)
      }
      // Shards stay out: price decides from Very strict as before.
      expect(one(item('Transmutation Shard', 'orbs', 0.001), 4)).toBe(false)
    })
  }

  it('the whole filter shows one Timeless Karui Splinter at Very strict, in maps', () => {
    const v = at('4-VERY-STRICT', ['Item Class: Stackable Currency', 'Rarity: Currency', 'Timeless Karui Splinter', '--------', 'Stack Size: 1/100'])
    expect(v.visibility).toBe('Show')
  })
})

describe('drop tier 3+ rares and 4+ magic in PoE 1', () => {
  // The copy the game gives (3.30): "Unidentified (Tier N)" is the drop tier.
  const unid = (rarity: string, tier: number) => [
    'Item Class: Helmets', `Rarity: ${rarity}`, 'Iron Hat', '--------', 'Armour: 9', '--------', 'Item Level: 84', '--------', `Unidentified (Tier ${tier})`
  ]
  for (const tuning of [undefined, 'woke'] as const) {
    it(`${tuning ?? 'std'}: show through Very strict on a plain base`, () => {
      for (const lv of LV.slice(0, 5)) {
        expect(at(lv, unid('Rare', 3), tuning).visibility, `${lv} rare t3`).toBe('Show')
        expect(at(lv, unid('Magic', 4), tuning).visibility, `${lv} magic t4`).toBe('Show')
      }
      // A tier 1 rare or tier 3 magic doesn't get the pin.
      expect(at('4-VERY-STRICT', unid('Rare', 1), tuning).note).not.toMatch(/drop tier/)
      expect(at('4-VERY-STRICT', unid('Magic', 3), tuning).note).not.toMatch(/drop tier/)
    })
  }
})

describe('exceptional uniques are PoE 2 only', () => {
  it('no PoE 1 filter has their rules', () => {
    for (const lv of LV) expect(ownFilter(lv).blocks.some(b => /exceptional unique/.test(b.comment ?? ''))).toBe(false)
  })
})
