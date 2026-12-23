// Guy 2026-12-16 (WOKEPOET-1025), PoE 2: league-mechanic currency shows
// through Very strict, rares of drop tier 3+ and magic of drop tier 4+ show
// through Very strict, and an exceptional unique counts as its base's price
// times its kind's multiplier (twice corrupted ×50, extra socket ×25,
// quality 21%+ ×5 rising), at least Small through Uber strict.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { poe2Filter, setupPoe2Filter, teardownPoe2Filter, verdict } from '../../helpers/poe2/poe2-filter'
import { setTuning } from '@/web/woke/loot-filter/tuning'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { EXCEPTIONAL_KINDS } from '@/web/woke/loot-filter/exceptional-uniques'
import { scaled } from '@/web/woke/loot-filter/loot-strictness'
import { stacksFor } from '@/web/woke/loot-filter/loot-steps'
import type { CurrencyItem } from '@/web/woke/loot-filter/loot-item'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'

beforeAll(setupPoe2Filter, 60000)
afterAll(() => { teardownPoe2Filter(); setTuning('std') })

const LV = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']
const IN_MAPS = 80

// A real PoE 2 copy (testing/fixtures/poe2/UniqueItem.txt), with what makes it exceptional.
const eternalSpark = (extra: { sockets?: number, quality?: number, corrupted?: 'once' | 'twice' } = {}) => [
  'Item Class: Foci', 'Rarity: Unique', 'The Eternal Spark', 'Crystal Focus', '--------',
  ...(extra.quality ? [`Quality: +${extra.quality}% (augmented)`] : []), 'Energy Shield: 44 (augmented)', '--------',
  'Requires: Level 26, 43 (augmented) Int', '--------',
  ...(extra.sockets ? [`Sockets: ${Array(extra.sockets).fill('S').join(' ')} `, '--------'] : []),
  'Item Level: 81', '--------',
  '56(50-70)% increased Energy Shield',
  ...(extra.corrupted ? ['--------', extra.corrupted === 'twice' ? 'Twice Corrupted' : 'Corrupted'] : [])
]
const stepOf = (v: { visibility: string, tier: string | null }) => v.visibility === 'Hide' ? 0 : Number(/^s(\d)$/.exec(v.tier ?? '')?.[1] ?? 1)

describe('exceptional uniques in PoE 2', () => {
  for (const tuning of ['std', 'woke'] as const) {
    it(`${tuning}: every kind shows at least Small through Uber strict, by its own rule`, () => {
      setTuning(tuning)
      for (const lv of LV.slice(0, 6)) {
        const doc = poe2Filter(lv)
        for (const x of [{ sockets: 2 }, { quality: 21 }, { quality: 28 }, { corrupted: 'twice' as const }]) {
          const v = verdict(doc, eternalSpark(x), IN_MAPS)
          expect(v.visibility, `${lv} ${JSON.stringify(x)}`).toBe('Show')
          expect(v.note, `${lv} ${JSON.stringify(x)}`).toMatch(/exceptional unique/)
        }
      }
    })
  }

  it('louder than the plain unique, and the bigger multiplier louder still', () => {
    setTuning('std')
    for (const lv of ['3-STRICT', '6-UBER-PLUS-STRICT']) {
      const doc = poe2Filter(lv)
      const plain = stepOf(verdict(doc, eternalSpark(), IN_MAPS))
      const q21 = stepOf(verdict(doc, eternalSpark({ quality: 21 }), IN_MAPS))
      const sock = stepOf(verdict(doc, eternalSpark({ sockets: 2 }), IN_MAPS))
      const twice = stepOf(verdict(doc, eternalSpark({ corrupted: 'twice' }), IN_MAPS))
      expect(q21, lv).toBeGreaterThanOrEqual(plain)
      expect(sock, lv).toBeGreaterThanOrEqual(q21)
      expect(twice, lv).toBeGreaterThanOrEqual(sock)
      expect(twice, lv).toBeGreaterThan(plain)
    }
  })

  it('one socket is the Focus\'s own roll; a corruption\'s extra socket counts less (×12, Guy 2026-12-17)', () => {
    const doc = poe2Filter('5-UBER-STRICT')
    expect(verdict(doc, eternalSpark({ sockets: 1 }), IN_MAPS).note).not.toMatch(/exceptional/)
    expect(verdict(doc, eternalSpark({ sockets: 2, corrupted: 'once' }), IN_MAPS).note).toMatch(/extra socket, corrupted \(×12\)/)
  })

  it('an Off Uniques section or step doesn\'t hide them', () => {
    const doc: FilterDoc = poe2Filter('5-UBER-STRICT', p => {
      p.currency.catMode = { ...p.currency.catMode, uniqplain: 'off', uniqchase: 'off' }
      p.currency.offBy = { ...p.currency.offBy, uniques: [1, 2, 3, 4] }
    })
    for (const x of [{ sockets: 2 }, { corrupted: 'twice' as const }, { quality: 21 }]) {
      const v = verdict(doc, eternalSpark(x), IN_MAPS)
      expect(v.visibility).toBe('Show')
      expect(v.note).toMatch(/exceptional unique/)
    }
  })

  it('the kinds go biggest multiplier first (first match wins)', () => {
    const m = EXCEPTIONAL_KINDS.map(k => k.mult)
    expect(m).toEqual([...m].sort((a, b) => b - a))
    expect(EXCEPTIONAL_KINDS.find(k => k.id === 'twice')?.mult).toBe(50)
    expect(EXCEPTIONAL_KINDS.find(k => k.id === 'socket')?.mult).toBe(25)
  })
})

describe('league-mechanic currency in PoE 2', () => {
  const item = (name: string, cat: string, chaos: number) => ({ name, cls: 'Stackable Currency', type: 'currency', tier: null, cat, chaos, full: 50, est: false }) as CurrencyItem
  const one = (it: CurrencyItem, n: number) => stacksFor(it, scaled(defaultCurrency(), LV[n]))[0] === 1
  for (const tuning of ['std', 'woke'] as const) {
    it(`${tuning}: every stack of splinters, Verisium and Expedition currency shows through Very strict; price decides from Uber`, () => {
      setTuning(tuning)
      for (const it of [item('Breach Splinter', 'splinters2', 0.001), item('Verisium', 'verisium2', 0.001), item('Exotic Coinage', 'exped2', 0.001)]) {
        for (const n of [0, 1, 2, 3, 4]) expect(one(it, n), `${it.name} at ${LV[n]}`).toBe(true)
        expect(one(it, 5), it.name).toBe(false)
      }
    })
  }

  it('the whole filter shows one Breach Splinter at Very strict, in maps', () => {
    setTuning('std')
    const v = verdict(poe2Filter('4-VERY-STRICT'), ['Item Class: Stackable Currency', 'Rarity: Currency', 'Breach Splinter', '--------', 'Stack Size: 1/300'], IN_MAPS)
    expect(v.visibility).toBe('Show')
  })
})

describe('drop tier 3+ rares and 4+ magic in PoE 2', () => {
  const unid = (rarity: string, tier: number, base = 'Rusted Greathelm', cls = 'Helmets') => [
    `Item Class: ${cls}`, `Rarity: ${rarity}`, base, '--------', 'Item Level: 82', '--------', `Unidentified (Tier ${tier})`
  ]
  for (const tuning of ['std', 'woke'] as const) {
    it(`${tuning}: show through Very strict on a plain base; tier 1 rares and tier 3 magic don't get the pin`, () => {
      setTuning(tuning)
      for (const lv of LV.slice(0, 5)) {
        const doc = poe2Filter(lv)
        expect(verdict(doc, unid('Rare', 3), IN_MAPS).visibility, `${lv} rare t3`).toBe('Show')
        expect(verdict(doc, unid('Rare', 5), IN_MAPS).visibility, `${lv} rare t5`).toBe('Show')
        expect(verdict(doc, unid('Magic', 4), IN_MAPS).visibility, `${lv} magic t4`).toBe('Show')
      }
      const vs = poe2Filter('4-VERY-STRICT')
      expect(verdict(vs, unid('Magic', 3), IN_MAPS).note).not.toMatch(/drop tier/)
      expect(verdict(vs, unid('Rare', 1), IN_MAPS).note).not.toMatch(/drop tier/)
    })
  }
})
